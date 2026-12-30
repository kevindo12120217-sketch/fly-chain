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

/// Proposed recovery authorization. All fields are included in the signed payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryProposal {
    pub chain_id: String,
    pub incident_id: String,
    pub asset_id: String,
    pub amount: u128,
    pub destination: String,
    pub claim_nonce: u64,
    pub expiry_height: u64,
    pub policy_version: u32,
}

impl RecoveryProposal {
    pub fn signing_bytes(&self) -> Result<Vec<u8>, RecoveryError> {
        if !RecoveryRegistry::valid_id(&self.chain_id)
            || !RecoveryRegistry::valid_id(&self.incident_id)
            || !RecoveryRegistry::valid_id(&self.asset_id)
            || !RecoveryRegistry::valid_id(&self.destination)
            || self.amount == 0
        {
            return Err(RecoveryError::InvalidIdentifier);
        }
        let mut out = b"FLY_RECOVERY_PROPOSAL_V1".to_vec();
        fn put(out: &mut Vec<u8>, bytes: &[u8]) {
            out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            out.extend_from_slice(bytes);
        }
        put(&mut out, self.chain_id.as_bytes());
        put(&mut out, self.incident_id.as_bytes());
        put(&mut out, self.asset_id.as_bytes());
        out.extend_from_slice(&self.amount.to_le_bytes());
        put(&mut out, self.destination.as_bytes());
        out.extend_from_slice(&self.claim_nonce.to_le_bytes());
        out.extend_from_slice(&self.expiry_height.to_le_bytes());
        out.extend_from_slice(&self.policy_version.to_le_bytes());
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryCouncilSignature {
    pub signer_address: String,
    pub signature: [u8; 64],
}

/// Fixed 4-of-7 Ed25519 recovery council. Membership is immutable after
/// construction; key rotation requires deploying a separately governed policy.
/// This verifies cryptographic authorization only, not organizational independence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryCouncil {
    chain_id: String,
    members: BTreeMap<String, [u8; 32]>,
}

impl RecoveryCouncil {
    pub const MEMBER_COUNT: usize = 7;
    pub const THRESHOLD: usize = 4;

    pub fn new<I>(chain_id: impl Into<String>, public_keys: I) -> Result<Self, RecoveryError>
    where
        I: IntoIterator<Item = [u8; 32]>,
    {
        use ed25519_dalek::VerifyingKey;
        let chain_id = chain_id.into();
        if !RecoveryRegistry::valid_id(&chain_id) {
            return Err(RecoveryError::InvalidIdentifier);
        }
        let mut members = BTreeMap::new();
        for key in public_keys {
            VerifyingKey::from_bytes(&key).map_err(|_| RecoveryError::InvalidIdentifier)?;
            let address = crate::address_from_public_key(&key);
            if members.insert(address, key).is_some() {
                return Err(RecoveryError::InvalidIdentifier);
            }
        }
        if members.len() != Self::MEMBER_COUNT {
            return Err(RecoveryError::InvalidIdentifier);
        }
        Ok(Self { chain_id, members })
    }

    pub fn verify(
        &self,
        proposal: &RecoveryProposal,
        signatures: &[RecoveryCouncilSignature],
        current_height: u64,
        expected_policy_version: u32,
    ) -> Result<(), RecoveryError> {
        use ed25519_dalek::{Signature, VerifyingKey};
        use std::collections::BTreeSet;

        if proposal.chain_id != self.chain_id
            || proposal.expiry_height < current_height
            || proposal.policy_version != expected_policy_version
        {
            return Err(RecoveryError::InvalidTransition);
        }
        let message = proposal.signing_bytes()?;
        let mut seen = BTreeSet::new();
        for approval in signatures {
            if !seen.insert(approval.signer_address.as_str()) {
                return Err(RecoveryError::InvalidTransition);
            }
            let key = self
                .members
                .get(&approval.signer_address)
                .ok_or(RecoveryError::InvalidTransition)?;
            let verifying_key =
                VerifyingKey::from_bytes(key).map_err(|_| RecoveryError::InvalidTransition)?;
            verifying_key
                .verify_strict(&message, &Signature::from_bytes(&approval.signature))
                .map_err(|_| RecoveryError::InvalidTransition)?;
        }
        if seen.len() < Self::THRESHOLD {
            return Err(RecoveryError::InvalidTransition);
        }
        Ok(())
    }
}

#[cfg(test)]
mod council_tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn council_keys() -> Vec<SigningKey> {
        (11u8..=17)
            .map(|n| SigningKey::from_bytes(&[n; 32]))
            .collect()
    }

    fn proposal() -> RecoveryProposal {
        RecoveryProposal {
            chain_id: "fly-test-1".into(),
            incident_id: "incident-9".into(),
            asset_id: "FLY".into(),
            amount: 500,
            destination: "safe-victim-address".into(),
            claim_nonce: 3,
            expiry_height: 100,
            policy_version: 1,
        }
    }

    fn approvals(
        keys: &[SigningKey],
        proposal: &RecoveryProposal,
        count: usize,
    ) -> Vec<RecoveryCouncilSignature> {
        let message = proposal.signing_bytes().unwrap();
        keys.iter()
            .take(count)
            .map(|key| {
                let public = key.verifying_key().to_bytes();
                RecoveryCouncilSignature {
                    signer_address: crate::address_from_public_key(&public),
                    signature: key.sign(&message).to_bytes(),
                }
            })
            .collect()
    }

    #[test]
    fn four_independent_valid_signatures_authorize_exact_proposal() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        assert_eq!(
            council.verify(&proposal(), &approvals(&keys, &proposal(), 4), 50, 1),
            Ok(())
        );
    }

    #[test]
    fn fewer_than_four_signatures_are_rejected() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        assert_eq!(
            council.verify(&proposal(), &approvals(&keys, &proposal(), 3), 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
    }

    #[test]
    fn signatures_cannot_be_reused_for_changed_amount_or_destination() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let signatures = approvals(&keys, &proposal(), 4);
        let mut changed = proposal();
        changed.amount += 1;
        assert_eq!(
            council.verify(&changed, &signatures, 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
        let mut changed_destination = proposal();
        changed_destination.destination = "attacker".into();
        assert_eq!(
            council.verify(&changed_destination, &signatures, 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
    }

    #[test]
    fn expired_wrong_chain_and_wrong_policy_are_rejected() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let p = proposal();
        let sigs = approvals(&keys, &p, 4);
        assert_eq!(
            council.verify(&p, &sigs, 101, 1),
            Err(RecoveryError::InvalidTransition)
        );
        assert_eq!(
            council.verify(&p, &sigs, 50, 2),
            Err(RecoveryError::InvalidTransition)
        );
        let mut wrong_chain = p.clone();
        wrong_chain.chain_id = "other-chain".into();
        assert_eq!(
            council.verify(&wrong_chain, &sigs, 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
    }

    #[test]
    fn duplicate_signer_is_rejected() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let mut sigs = approvals(&keys, &proposal(), 4);
        sigs[1] = sigs[0].clone();
        assert_eq!(
            council.verify(&proposal(), &sigs, 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
    }
}
