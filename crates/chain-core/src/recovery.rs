//! Emergency asset recovery incident registry (safe prototype only).
//!
//! This module records incident workflow and audit events. It does NOT freeze
//! balances, authenticate operators, verify threshold signatures, burn tokens,
//! mint replacements, or persist events. Callers must not expose these methods
//! as privileged APIs until authorization and consensus integration exist.

use std::collections::BTreeMap;

const MAX_ID_LEN: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryError {
    InvalidIdentifier,
    DuplicateIncident,
    UnknownIncident,
    InvalidTransition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncidentStatus {
    Detected,
    ContainmentRecorded,
    Verified,
    RecoveryApproved,
    Closed,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incident {
    pub id: String,
    pub asset_id: String,
    pub opened_at_height: u64,
    pub status: IncidentStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryEventKind {
    IncidentOpened {
        asset_id: String,
        evidence_hash: [u8; 32],
    },
    ContainmentRecorded {
        scope: String,
        evidence_hash: [u8; 32],
    },
    VerificationRecorded {
        evidence_hash: [u8; 32],
    },
    RecoveryApprovalRecorded {
        proposal_hash: [u8; 32],
    },
    IncidentClosed {
        evidence_hash: [u8; 32],
    },
    IncidentRejected {
        evidence_hash: [u8; 32],
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryEvent {
    pub sequence: u64,
    pub incident_id: String,
    pub kind: RecoveryEventKind,
}

/// In-memory append-only incident workflow log. Fields are private so callers
/// cannot directly rewrite the event list or status map.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecoveryRegistry {
    incidents: BTreeMap<String, Incident>,
    events: Vec<RecoveryEvent>,
}

impl RecoveryRegistry {
    fn valid_id(value: &str) -> bool {
        !value.trim().is_empty() && value.len() <= MAX_ID_LEN
    }

    fn append(&mut self, incident_id: &str, kind: RecoveryEventKind) -> Result<(), RecoveryError> {
        let sequence =
            u64::try_from(self.events.len()).map_err(|_| RecoveryError::InvalidTransition)?;
        self.events.push(RecoveryEvent {
            sequence,
            incident_id: incident_id.to_string(),
            kind,
        });
        Ok(())
    }

    pub fn open_incident(
        &mut self,
        incident_id: String,
        asset_id: String,
        height: u64,
        evidence_hash: [u8; 32],
    ) -> Result<(), RecoveryError> {
        if !Self::valid_id(&incident_id) || !Self::valid_id(&asset_id) {
            return Err(RecoveryError::InvalidIdentifier);
        }
        if self.incidents.contains_key(&incident_id) {
            return Err(RecoveryError::DuplicateIncident);
        }
        self.incidents.insert(
            incident_id.clone(),
            Incident {
                id: incident_id.clone(),
                asset_id: asset_id.clone(),
                opened_at_height: height,
                status: IncidentStatus::Detected,
            },
        );
        self.append(
            &incident_id,
            RecoveryEventKind::IncidentOpened {
                asset_id,
                evidence_hash,
            },
        )
    }

    /// Records a proposed containment action; it does not actually pause/freeze assets.
    pub fn record_containment(
        &mut self,
        incident_id: &str,
        scope: String,
        evidence_hash: [u8; 32],
    ) -> Result<(), RecoveryError> {
        if !Self::valid_id(&scope) {
            return Err(RecoveryError::InvalidIdentifier);
        }
        let incident = self
            .incidents
            .get(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?;
        if incident.status != IncidentStatus::Detected {
            return Err(RecoveryError::InvalidTransition);
        }
        self.append(
            incident_id,
            RecoveryEventKind::ContainmentRecorded {
                scope,
                evidence_hash,
            },
        )?;
        self.incidents
            .get_mut(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?
            .status = IncidentStatus::ContainmentRecorded;
        Ok(())
    }

    pub fn record_verification(
        &mut self,
        incident_id: &str,
        evidence_hash: [u8; 32],
    ) -> Result<(), RecoveryError> {
        let incident = self
            .incidents
            .get(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?;
        if incident.status != IncidentStatus::ContainmentRecorded {
            return Err(RecoveryError::InvalidTransition);
        }
        self.append(
            incident_id,
            RecoveryEventKind::VerificationRecorded { evidence_hash },
        )?;
        self.incidents
            .get_mut(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?
            .status = IncidentStatus::Verified;
        Ok(())
    }

    /// Records an approval reference only. No threshold certificate is verified here.
    pub fn record_recovery_approval(
        &mut self,
        incident_id: &str,
        proposal_hash: [u8; 32],
    ) -> Result<(), RecoveryError> {
        let incident = self
            .incidents
            .get(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?;
        if incident.status != IncidentStatus::Verified {
            return Err(RecoveryError::InvalidTransition);
        }
        self.append(
            incident_id,
            RecoveryEventKind::RecoveryApprovalRecorded { proposal_hash },
        )?;
        self.incidents
            .get_mut(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?
            .status = IncidentStatus::RecoveryApproved;
        Ok(())
    }

    pub fn close_incident(
        &mut self,
        incident_id: &str,
        evidence_hash: [u8; 32],
    ) -> Result<(), RecoveryError> {
        let incident = self
            .incidents
            .get(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?;
        if !matches!(
            incident.status,
            IncidentStatus::Verified | IncidentStatus::RecoveryApproved
        ) {
            return Err(RecoveryError::InvalidTransition);
        }
        self.append(
            incident_id,
            RecoveryEventKind::IncidentClosed { evidence_hash },
        )?;
        self.incidents
            .get_mut(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?
            .status = IncidentStatus::Closed;
        Ok(())
    }

    pub fn reject_incident(
        &mut self,
        incident_id: &str,
        evidence_hash: [u8; 32],
    ) -> Result<(), RecoveryError> {
        let incident = self
            .incidents
            .get(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?;
        if matches!(
            incident.status,
            IncidentStatus::Closed | IncidentStatus::Rejected
        ) {
            return Err(RecoveryError::InvalidTransition);
        }
        self.append(
            incident_id,
            RecoveryEventKind::IncidentRejected { evidence_hash },
        )?;
        self.incidents
            .get_mut(incident_id)
            .ok_or(RecoveryError::UnknownIncident)?
            .status = IncidentStatus::Rejected;
        Ok(())
    }

    pub fn incident(&self, incident_id: &str) -> Option<&Incident> {
        self.incidents.get(incident_id)
    }

    pub fn events(&self) -> &[RecoveryEvent] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(byte: u8) -> [u8; 32] {
        [byte; 32]
    }

    #[test]
    fn records_ordered_incident_lifecycle_without_moving_assets() {
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("inc-1".into(), "FLY".into(), 42, hash(1))
            .unwrap();
        registry
            .record_containment("inc-1", "asset:FLY".into(), hash(2))
            .unwrap();
        registry.record_verification("inc-1", hash(3)).unwrap();
        registry.record_recovery_approval("inc-1", hash(4)).unwrap();
        assert_eq!(
            registry.incident("inc-1").unwrap().status,
            IncidentStatus::RecoveryApproved
        );
        assert_eq!(registry.events().len(), 4);
        for (i, event) in registry.events().iter().enumerate() {
            assert_eq!(event.sequence, i as u64);
        }
        // Deliberately no burn/mint/freeze execution API exists in this module.
    }

    #[test]
    fn duplicate_incident_and_replay_transitions_are_rejected() {
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("inc-1".into(), "FLY".into(), 1, hash(1))
            .unwrap();
        assert_eq!(
            registry.open_incident("inc-1".into(), "FLY".into(), 1, hash(1)),
            Err(RecoveryError::DuplicateIncident)
        );
        assert_eq!(
            registry.record_verification("inc-1", hash(2)),
            Err(RecoveryError::InvalidTransition)
        );
        registry
            .record_containment("inc-1", "asset:FLY".into(), hash(2))
            .unwrap();
        registry.record_verification("inc-1", hash(3)).unwrap();
        assert_eq!(
            registry.record_verification("inc-1", hash(3)),
            Err(RecoveryError::InvalidTransition)
        );
        assert_eq!(registry.events().len(), 3);
    }

    #[test]
    fn invalid_identifiers_and_unknown_incidents_are_rejected() {
        let mut registry = RecoveryRegistry::default();
        assert_eq!(
            registry.open_incident(" ".into(), "FLY".into(), 0, hash(0)),
            Err(RecoveryError::InvalidIdentifier)
        );
        assert_eq!(
            registry.record_containment("missing", "asset:FLY".into(), hash(0)),
            Err(RecoveryError::UnknownIncident)
        );
    }

    #[test]
    fn rejected_incident_cannot_be_reopened_or_advanced() {
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("inc-2".into(), "TOKEN".into(), 9, hash(1))
            .unwrap();
        registry.reject_incident("inc-2", hash(2)).unwrap();
        assert_eq!(
            registry.incident("inc-2").unwrap().status,
            IncidentStatus::Rejected
        );
        assert_eq!(
            registry.record_containment("inc-2", "asset:TOKEN".into(), hash(3)),
            Err(RecoveryError::InvalidTransition)
        );
    }
}
