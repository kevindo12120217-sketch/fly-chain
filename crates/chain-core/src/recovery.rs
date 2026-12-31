//! Emergency asset recovery incident registry (safe prototype only).
//!
//! This module records incident workflow and audit events, verifies 4-of-7
//! Ed25519 proposal certificates, and provides a durable single-process
//! snapshot wrapper. It does NOT freeze balances, burn tokens, mint
//! replacements, or provide consensus-replicated storage or production key
//! governance. State-changing methods require trusted caller authorization.

use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::{AtomicU64, Ordering},
};

const MAX_ID_LEN: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryError {
    InvalidIdentifier,
    DuplicateIncident,
    UnknownIncident,
    InvalidTransition,
    ClaimAlreadyUsed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IncidentStatus {
    Detected,
    ContainmentRecorded,
    Verified,
    RecoveryApproved,
    Closed,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Incident {
    pub id: String,
    pub asset_id: String,
    pub opened_at_height: u64,
    pub status: IncidentStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecoveryEvent {
    pub sequence: u64,
    pub incident_id: String,
    pub kind: RecoveryEventKind,
}

/// In-memory append-only incident workflow log. Fields are private so callers
/// cannot directly rewrite the event list or status map.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecoveryRegistry {
    incidents: BTreeMap<String, Incident>,
    events: Vec<RecoveryEvent>,
    used_claim_nonces: BTreeSet<(String, u64)>,
}

impl RecoveryRegistry {
    fn valid_id(value: &str) -> bool {
        !value.trim().is_empty() && value.len() <= MAX_ID_LEN
    }

    /// Validate persisted state against its append-only event history before
    /// accepting it after restart. This detects malformed/internally inconsistent
    /// snapshots, but does not provide external anti-rollback protection.
    fn validate_snapshot(&self) -> bool {
        let mut statuses = BTreeMap::<String, IncidentStatus>::new();
        for (index, event) in self.events.iter().enumerate() {
            if u64::try_from(index).ok() != Some(event.sequence) {
                return false;
            }
            let Some(incident) = self.incidents.get(&event.incident_id) else {
                return false;
            };
            let current = statuses.get(&event.incident_id).copied();
            let next = match &event.kind {
                RecoveryEventKind::IncidentOpened { asset_id, .. } => {
                    if current.is_some() || asset_id != &incident.asset_id {
                        return false;
                    }
                    IncidentStatus::Detected
                }
                RecoveryEventKind::ContainmentRecorded { .. } => {
                    if current != Some(IncidentStatus::Detected) {
                        return false;
                    }
                    IncidentStatus::ContainmentRecorded
                }
                RecoveryEventKind::VerificationRecorded { .. } => {
                    if current != Some(IncidentStatus::ContainmentRecorded) {
                        return false;
                    }
                    IncidentStatus::Verified
                }
                RecoveryEventKind::RecoveryApprovalRecorded { .. } => {
                    if current != Some(IncidentStatus::Verified) {
                        return false;
                    }
                    IncidentStatus::RecoveryApproved
                }
                RecoveryEventKind::IncidentClosed { .. } => {
                    if !matches!(
                        current,
                        Some(IncidentStatus::Verified | IncidentStatus::RecoveryApproved)
                    ) {
                        return false;
                    }
                    IncidentStatus::Closed
                }
                RecoveryEventKind::IncidentRejected { .. } => {
                    if matches!(
                        current,
                        None | Some(IncidentStatus::Closed | IncidentStatus::Rejected)
                    ) {
                        return false;
                    }
                    IncidentStatus::Rejected
                }
            };
            statuses.insert(event.incident_id.clone(), next);
        }

        self.incidents.iter().all(|(id, incident)| {
            Self::valid_id(id)
                && Self::valid_id(&incident.id)
                && Self::valid_id(&incident.asset_id)
                && id == &incident.id
                && statuses.get(id).copied() == Some(incident.status)
        }) && self
            .used_claim_nonces
            .iter()
            .all(|(id, _)| self.incidents.contains_key(id))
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

    #[allow(dead_code)] // Internal lifecycle hook is intentionally not wired to production callers yet.
    pub(crate) fn open_incident(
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

    /// Records a 4-of-7 approved containment request. No asset state is changed.
    pub(crate) fn record_council_containment(
        &mut self,
        council: &RecoveryCouncil,
        proposal: &ContainmentProposal,
        signatures: &[RecoveryCouncilSignature],
        current_height: u64,
        expected_policy_version: u32,
    ) -> Result<[u8; 32], RecoveryError> {
        let incident = self
            .incidents
            .get(&proposal.incident_id)
            .ok_or(RecoveryError::UnknownIncident)?;
        if incident.status != IncidentStatus::Detected || incident.asset_id != proposal.asset_id {
            return Err(RecoveryError::InvalidTransition);
        }
        let claim_key = (proposal.incident_id.clone(), proposal.action_nonce);
        if self.used_claim_nonces.contains(&claim_key) {
            return Err(RecoveryError::ClaimAlreadyUsed);
        }
        council.verify_containment(
            proposal,
            signatures,
            current_height,
            expected_policy_version,
        )?;
        let proposal_hash: [u8; 32] = Sha256::digest(proposal.signing_bytes()?).into();
        self.append(
            &proposal.incident_id,
            RecoveryEventKind::ContainmentRecorded {
                scope: proposal.scope.clone(),
                evidence_hash: proposal_hash,
            },
        )?;
        self.used_claim_nonces.insert(claim_key);
        self.incidents
            .get_mut(&proposal.incident_id)
            .ok_or(RecoveryError::UnknownIncident)?
            .status = IncidentStatus::ContainmentRecorded;
        Ok(proposal_hash)
    }

    /// Records a proposed containment action; it does not actually pause/freeze assets.
    #[allow(dead_code)] // Unauthenticated convenience path is retained only for internal tests.
    pub(crate) fn record_containment(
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

    #[allow(dead_code)] // Verification authority integration remains a production blocker.
    pub(crate) fn record_verification(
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
    #[allow(dead_code)] // Workflow hook is not wired to consensus authorization yet.
    pub(crate) fn record_recovery_approval(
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

    #[allow(dead_code)] // Lifecycle hook is not wired to authenticated production callers.
    pub(crate) fn close_incident(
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

    #[allow(dead_code)] // Lifecycle hook is not wired to authenticated production callers.
    pub(crate) fn reject_incident(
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

    /// Verifies a 4-of-7 council certificate and atomically records a one-time
    /// recovery claim. This authorizes a proposal record only; it does not mint
    /// tokens or transfer balances.
    pub(crate) fn approve_recovery_proposal(
        &mut self,
        council: &RecoveryCouncil,
        proposal: &RecoveryProposal,
        signatures: &[RecoveryCouncilSignature],
        current_height: u64,
        expected_policy_version: u32,
    ) -> Result<[u8; 32], RecoveryError> {
        let incident = self
            .incidents
            .get(&proposal.incident_id)
            .ok_or(RecoveryError::UnknownIncident)?;
        if incident.status != IncidentStatus::Verified || incident.asset_id != proposal.asset_id {
            return Err(RecoveryError::InvalidTransition);
        }
        let claim_key = (proposal.incident_id.clone(), proposal.claim_nonce);
        if self.used_claim_nonces.contains(&claim_key) {
            return Err(RecoveryError::ClaimAlreadyUsed);
        }
        council.verify(
            proposal,
            signatures,
            current_height,
            expected_policy_version,
        )?;
        let bytes = proposal.signing_bytes()?;
        let proposal_hash: [u8; 32] = Sha256::digest(&bytes).into();
        self.append(
            &proposal.incident_id,
            RecoveryEventKind::RecoveryApprovalRecorded { proposal_hash },
        )?;
        self.used_claim_nonces.insert(claim_key);
        self.incidents
            .get_mut(&proposal.incident_id)
            .ok_or(RecoveryError::UnknownIncident)?
            .status = IncidentStatus::RecoveryApproved;
        Ok(proposal_hash)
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

/// Council-authorized containment request. This records authorization only;
/// it does not execute a token freeze or alter consensus state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainmentProposal {
    pub chain_id: String,
    pub incident_id: String,
    pub asset_id: String,
    pub scope: String,
    pub action_nonce: u64,
    pub expiry_height: u64,
    pub policy_version: u32,
}

impl ContainmentProposal {
    pub fn signing_bytes(&self) -> Result<Vec<u8>, RecoveryError> {
        if !RecoveryRegistry::valid_id(&self.chain_id)
            || !RecoveryRegistry::valid_id(&self.incident_id)
            || !RecoveryRegistry::valid_id(&self.asset_id)
            || !RecoveryRegistry::valid_id(&self.scope)
        {
            return Err(RecoveryError::InvalidIdentifier);
        }
        let mut out = b"FLY_CONTAINMENT_PROPOSAL_V1".to_vec();
        fn put(out: &mut Vec<u8>, bytes: &[u8]) {
            out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            out.extend_from_slice(bytes);
        }
        put(&mut out, self.chain_id.as_bytes());
        put(&mut out, self.incident_id.as_bytes());
        put(&mut out, self.asset_id.as_bytes());
        put(&mut out, self.scope.as_bytes());
        out.extend_from_slice(&self.action_nonce.to_le_bytes());
        out.extend_from_slice(&self.expiry_height.to_le_bytes());
        out.extend_from_slice(&self.policy_version.to_le_bytes());
        Ok(out)
    }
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

    /// Verify a 4-of-7 council certificate for an exact containment request.
    pub fn verify_containment(
        &self,
        proposal: &ContainmentProposal,
        signatures: &[RecoveryCouncilSignature],
        current_height: u64,
        expected_policy_version: u32,
    ) -> Result<(), RecoveryError> {
        use ed25519_dalek::{Signature, VerifyingKey};
        let message = proposal.signing_bytes()?;
        if proposal.chain_id != self.chain_id
            || proposal.expiry_height < current_height
            || proposal.policy_version != expected_policy_version
        {
            return Err(RecoveryError::InvalidTransition);
        }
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
    fn council_containment_requires_four_signatures_and_binds_scope() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let proposal = ContainmentProposal {
            chain_id: "fly-test-1".into(),
            incident_id: "incident-9".into(),
            asset_id: "FLY".into(),
            scope: "freeze:FLY".into(),
            action_nonce: 77,
            expiry_height: 100,
            policy_version: 1,
        };
        let bytes = proposal.signing_bytes().unwrap();
        let signatures: Vec<_> = keys
            .iter()
            .take(4)
            .map(|k| RecoveryCouncilSignature {
                signer_address: crate::address_from_public_key(&k.verifying_key().to_bytes()),
                signature: k.sign(&bytes).to_bytes(),
            })
            .collect();
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("incident-9".into(), "FLY".into(), 10, [1; 32])
            .unwrap();
        assert!(registry
            .record_council_containment(&council, &proposal, &signatures, 50, 1)
            .is_ok());
        assert_eq!(
            registry.incident("incident-9").unwrap().status,
            IncidentStatus::ContainmentRecorded
        );
        assert_eq!(registry.events().len(), 2);
        // This is an authorization/audit record only, not an executed freeze.
    }

    #[test]
    fn council_containment_rejects_replay_and_modified_scope() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let proposal = ContainmentProposal {
            chain_id: "fly-test-1".into(),
            incident_id: "incident-9".into(),
            asset_id: "FLY".into(),
            scope: "freeze:FLY".into(),
            action_nonce: 77,
            expiry_height: 100,
            policy_version: 1,
        };
        let bytes = proposal.signing_bytes().unwrap();
        let signatures: Vec<_> = keys
            .iter()
            .take(4)
            .map(|k| RecoveryCouncilSignature {
                signer_address: crate::address_from_public_key(&k.verifying_key().to_bytes()),
                signature: k.sign(&bytes).to_bytes(),
            })
            .collect();
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("incident-9".into(), "FLY".into(), 10, [1; 32])
            .unwrap();
        registry
            .record_council_containment(&council, &proposal, &signatures, 50, 1)
            .unwrap();
        assert_eq!(
            registry.record_council_containment(&council, &proposal, &signatures, 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
        let mut changed = proposal.clone();
        changed.scope = "freeze:OTHER".into();
        assert_eq!(
            council.verify_containment(&changed, &signatures, 50, 1),
            Err(RecoveryError::InvalidTransition)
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
    fn registry_requires_verified_incident_and_consumes_claim_nonce_once() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let p = proposal();
        let sigs = approvals(&keys, &p, 4);
        let mut registry = RecoveryRegistry::default();

        assert_eq!(
            registry.approve_recovery_proposal(&council, &p, &sigs, 50, 1),
            Err(RecoveryError::UnknownIncident)
        );
        registry
            .open_incident("incident-9".into(), "FLY".into(), 10, [1; 32])
            .unwrap();
        assert_eq!(
            registry.approve_recovery_proposal(&council, &p, &sigs, 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
        registry
            .record_containment("incident-9", "asset:FLY".into(), [2; 32])
            .unwrap();
        registry.record_verification("incident-9", [3; 32]).unwrap();

        let expected_hash: [u8; 32] = Sha256::digest(p.signing_bytes().unwrap()).into();
        assert_eq!(
            registry.approve_recovery_proposal(&council, &p, &sigs, 50, 1),
            Ok(expected_hash)
        );
        assert_eq!(
            registry.incident("incident-9").unwrap().status,
            IncidentStatus::RecoveryApproved
        );
        assert_eq!(
            registry.approve_recovery_proposal(&council, &p, &sigs, 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
    }

    #[test]
    fn failed_signature_does_not_consume_claim_nonce() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let p = proposal();
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("incident-9".into(), "FLY".into(), 10, [1; 32])
            .unwrap();
        registry
            .record_containment("incident-9", "asset:FLY".into(), [2; 32])
            .unwrap();
        registry.record_verification("incident-9", [3; 32]).unwrap();

        assert_eq!(
            registry.approve_recovery_proposal(&council, &p, &approvals(&keys, &p, 3), 50, 1),
            Err(RecoveryError::InvalidTransition)
        );
        assert_eq!(
            registry.incident("incident-9").unwrap().status,
            IncidentStatus::Verified
        );
        assert_eq!(
            registry.approve_recovery_proposal(&council, &p, &approvals(&keys, &p, 4), 50, 1),
            Ok(Sha256::digest(p.signing_bytes().unwrap()).into())
        );
    }

    #[test]
    fn proposal_for_wrong_asset_cannot_be_approved() {
        let keys = council_keys();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let mut p = proposal();
        p.asset_id = "OTHER".into();
        let sigs = approvals(&keys, &p, 4);
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("incident-9".into(), "FLY".into(), 10, [1; 32])
            .unwrap();
        registry
            .record_containment("incident-9", "asset:FLY".into(), [2; 32])
            .unwrap();
        registry.record_verification("incident-9", [3; 32]).unwrap();
        assert_eq!(
            registry.approve_recovery_proposal(&council, &p, &sigs, 50, 1),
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

static RECOVERY_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn unique_recovery_temp_path(path: &std::path::Path) -> std::path::PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    let sequence = RECOVERY_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    name.push(format!(
        ".{{}}.{{}}.{{}}.recovery-tmp",
        std::process::id(),
        timestamp,
        sequence
    ));
    path.with_file_name(name)
}

const RECOVERY_STORE_MAGIC: &[u8; 8] = b"FLYRECV1";
const MAX_RECOVERY_STORE_BYTES: u64 = 16 * 1024 * 1024;

/// Durable single-process wrapper. Each mutation is applied to a clone, written
/// to a synced temporary file, atomically renamed, then published in memory.
/// This is not a consensus-replicated or multi-process database.
pub struct PersistentRecoveryRegistry {
    path: std::path::PathBuf,
    registry: RecoveryRegistry,
    // Held for the lifetime of the store so separate processes cannot race
    // snapshot reads, updates, or atomic renames for the same path.
    _lock_file: std::fs::File,
    // Any persistence failure is treated as uncertain because rename may have
    // succeeded before a later directory-sync error was reported.
    poisoned: bool,
}

#[derive(Debug)]
pub enum RecoveryStorageError {
    Io(std::io::Error),
    InvalidMagic,
    UnsupportedVersion(u32),
    StoreTooLarge,
    UnsafePath,
    Encoding(String),
    Recovery(RecoveryError),
    InvalidState,
    PersistenceUncertain,
}

impl From<std::io::Error> for RecoveryStorageError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl PersistentRecoveryRegistry {
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, RecoveryStorageError> {
        use fs2::FileExt;
        use std::fs::{self, OpenOptions};

        let path = path.as_ref().to_path_buf();
        let lock_path = path.with_extension("recovery-lock");
        if let Some(parent) = lock_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut lock_options = OpenOptions::new();
        lock_options.create(true).read(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // Refuse a symlink at the final lock-file component atomically
            // with open(2), rather than checking the path before opening it.
            lock_options
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
        }
        let lock_file = lock_options.open(&lock_path).map_err(|error| {
            #[cfg(unix)]
            if error.raw_os_error() == Some(libc::ELOOP) {
                return RecoveryStorageError::UnsafePath;
            }
            RecoveryStorageError::Io(error)
        })?;
        if !lock_file.metadata()?.is_file() {
            return Err(RecoveryStorageError::UnsafePath);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            lock_file.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        lock_file.try_lock_exclusive()?;

        let mut snapshot_options = OpenOptions::new();
        snapshot_options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // O_NOFOLLOW closes the symlink check/open race for the final
            // snapshot path component. Ancestor-directory traversal is separate.
            snapshot_options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
        }
        let mut snapshot_file = match snapshot_options.open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let store = Self {
                    path,
                    registry: RecoveryRegistry::default(),
                    _lock_file: lock_file,
                    poisoned: false,
                };
                store.persist(&store.registry)?;
                return Ok(store);
            }
            Err(error) => {
                #[cfg(unix)]
                if error.raw_os_error() == Some(libc::ELOOP) {
                    return Err(RecoveryStorageError::UnsafePath);
                }
                return Err(RecoveryStorageError::Io(error));
            }
        };

        // Inspect and read the same opened file descriptor. Do not perform a
        // path metadata check followed by a separate path-based read.
        let metadata = snapshot_file.metadata()?;
        if !metadata.is_file() {
            return Err(RecoveryStorageError::UnsafePath);
        }
        if metadata.len() > MAX_RECOVERY_STORE_BYTES {
            return Err(RecoveryStorageError::StoreTooLarge);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            snapshot_file.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        use std::io::Read;
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        snapshot_file
            .by_ref()
            .take(MAX_RECOVERY_STORE_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_RECOVERY_STORE_BYTES {
            return Err(RecoveryStorageError::StoreTooLarge);
        }
        if bytes.len() < RECOVERY_STORE_MAGIC.len()
            || &bytes[..RECOVERY_STORE_MAGIC.len()] != RECOVERY_STORE_MAGIC
        {
            return Err(RecoveryStorageError::InvalidMagic);
        }
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Snapshot {
            version: u32,
            registry: RecoveryRegistry,
        }
        let snapshot: Snapshot = postcard::from_bytes(&bytes[RECOVERY_STORE_MAGIC.len()..])
            .map_err(|e| RecoveryStorageError::Encoding(e.to_string()))?;
        if snapshot.version != 1 {
            return Err(RecoveryStorageError::UnsupportedVersion(snapshot.version));
        }
        if !snapshot.registry.validate_snapshot() {
            return Err(RecoveryStorageError::InvalidState);
        }
        Ok(Self {
            path,
            registry: snapshot.registry,
            _lock_file: lock_file,
            poisoned: false,
        })
    }

    pub fn registry(&self) -> &RecoveryRegistry {
        &self.registry
    }

    #[allow(dead_code)] // Only used by lifecycle hooks not yet wired to production callers.
    fn commit<F>(&mut self, operation: F) -> Result<(), RecoveryStorageError>
    where
        F: FnOnce(&mut RecoveryRegistry) -> Result<(), RecoveryError>,
    {
        self.commit_with(operation)
    }

    fn commit_with<T, F>(&mut self, operation: F) -> Result<T, RecoveryStorageError>
    where
        F: FnOnce(&mut RecoveryRegistry) -> Result<T, RecoveryError>,
    {
        if self.poisoned {
            return Err(RecoveryStorageError::PersistenceUncertain);
        }
        let mut next = self.registry.clone();
        let result = operation(&mut next).map_err(RecoveryStorageError::Recovery)?;
        if self.persist(&next).is_err() {
            // The write may have been renamed successfully even if directory
            // synchronization failed. Never permit another mutation in-process.
            self.poisoned = true;
            return Err(RecoveryStorageError::PersistenceUncertain);
        }
        self.registry = next;
        Ok(result)
    }

    fn persist(&self, registry: &RecoveryRegistry) -> Result<(), RecoveryStorageError> {
        use std::{
            fs::{self, File, OpenOptions},
            io::Write,
        };
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Snapshot {
            version: u32,
            registry: RecoveryRegistry,
        }
        let payload = postcard::to_allocvec(&Snapshot {
            version: 1,
            registry: registry.clone(),
        })
        .map_err(|e| RecoveryStorageError::Encoding(e.to_string()))?;
        if payload.len() as u64 + RECOVERY_STORE_MAGIC.len() as u64 > MAX_RECOVERY_STORE_BYTES {
            return Err(RecoveryStorageError::StoreTooLarge);
        }
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        // Never delete or reuse a predictable stale temp path: a crash-left
        // file or attacker-created symlink must not block or redirect a write.
        let temp = unique_recovery_temp_path(&self.path);
        let mut temp_options = OpenOptions::new();
        temp_options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            temp_options.mode(0o600);
        }
        let mut file: File = temp_options.open(&temp)?;
        let write_result = file
            .write_all(RECOVERY_STORE_MAGIC)
            .and_then(|_| file.write_all(&payload))
            .and_then(|_| file.sync_all());
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temp);
            return Err(RecoveryStorageError::Io(error));
        }
        drop(file);
        if let Err(error) = fs::rename(&temp, &self.path) {
            let _ = fs::remove_file(&temp);
            return Err(RecoveryStorageError::Io(error));
        }
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                #[cfg(unix)]
                File::open(parent)?.sync_all()?;
            }
        }
        Ok(())
    }

    #[allow(dead_code)] // Internal lifecycle hook is not exposed to production callers.
    pub(crate) fn open_incident(
        &mut self,
        id: String,
        asset: String,
        height: u64,
        evidence: [u8; 32],
    ) -> Result<(), RecoveryStorageError> {
        self.commit(|r| r.open_incident(id, asset, height, evidence))
    }

    #[allow(dead_code)] // Unauthenticated convenience path is intentionally not wired.
    pub(crate) fn record_containment(
        &mut self,
        id: &str,
        scope: String,
        evidence: [u8; 32],
    ) -> Result<(), RecoveryStorageError> {
        self.commit(|r| r.record_containment(id, scope, evidence))
    }

    pub fn record_council_containment(
        &mut self,
        council: &RecoveryCouncil,
        proposal: &ContainmentProposal,
        signatures: &[RecoveryCouncilSignature],
        height: u64,
        policy_version: u32,
    ) -> Result<[u8; 32], RecoveryStorageError> {
        self.commit_with(|next| {
            next.record_council_containment(council, proposal, signatures, height, policy_version)
        })
    }

    #[allow(dead_code)] // Verification authority integration remains a production blocker.
    pub(crate) fn record_verification(
        &mut self,
        id: &str,
        evidence: [u8; 32],
    ) -> Result<(), RecoveryStorageError> {
        self.commit(|r| r.record_verification(id, evidence))
    }

    pub fn approve_recovery_proposal(
        &mut self,
        council: &RecoveryCouncil,
        proposal: &RecoveryProposal,
        signatures: &[RecoveryCouncilSignature],
        height: u64,
        policy_version: u32,
    ) -> Result<[u8; 32], RecoveryStorageError> {
        self.commit_with(|next| {
            next.approve_recovery_proposal(council, proposal, signatures, height, policy_version)
        })
    }

    /// Persistently closes an incident after the registry's transition checks.
    #[allow(dead_code)] // Lifecycle hook is not wired to authenticated production callers.
    pub(crate) fn close_incident(
        &mut self,
        id: &str,
        evidence: [u8; 32],
    ) -> Result<(), RecoveryStorageError> {
        self.commit(|r| r.close_incident(id, evidence))
    }

    /// Persistently rejects an incident after the registry's transition checks.
    #[allow(dead_code)] // Lifecycle hook is not wired to authenticated production callers.
    pub(crate) fn reject_incident(
        &mut self,
        id: &str,
        evidence: [u8; 32],
    ) -> Result<(), RecoveryStorageError> {
        self.commit(|r| r.reject_incident(id, evidence))
    }
}

#[cfg(test)]
mod persistent_tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn temp_path() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("fly-recovery-{}-{stamp}.bin", std::process::id()))
    }

    #[test]
    fn stale_recovery_temp_file_is_preserved_and_does_not_block_open() {
        let path = temp_path();
        let stale_temp = path.with_extension("recovery-tmp");
        fs::write(&stale_temp, b"preserve-recovery-temp").unwrap();

        let store = PersistentRecoveryRegistry::open(&path).unwrap();
        assert_eq!(fs::read(&stale_temp).unwrap(), b"preserve-recovery-temp");
        drop(store);

        let _ = fs::remove_file(&stale_temp);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("recovery-lock"));
    }

    #[test]
    fn persistent_registry_rejects_a_second_process_lock() {
        let path = temp_path();
        let first = PersistentRecoveryRegistry::open(&path).unwrap();
        let second = PersistentRecoveryRegistry::open(&path);
        assert!(matches!(second, Err(RecoveryStorageError::Io(_))));
        drop(first);
        assert!(PersistentRecoveryRegistry::open(&path).is_ok());
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("recovery-lock"));
    }

    #[cfg(unix)]
    #[test]
    fn persistent_registry_rejects_symlink_store_path() {
        use std::os::unix::fs::symlink;

        let target = temp_path();
        let link = temp_path();
        fs::write(&target, b"not-a-store").unwrap();
        symlink(&target, &link).unwrap();

        assert!(matches!(
            PersistentRecoveryRegistry::open(&link),
            Err(RecoveryStorageError::UnsafePath)
        ));

        let _ = fs::remove_file(&link);
        let _ = fs::remove_file(&target);
        let _ = fs::remove_file(link.with_extension("recovery-lock"));
    }

    #[cfg(unix)]
    #[test]
    fn persistent_registry_rejects_fifo_store_path_without_blocking() {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};

        let path = temp_path();
        let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
        // A FIFO must be rejected without waiting for a writer to connect.
        let result = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
        assert_eq!(
            result,
            0,
            "mkfifo failed: {}",
            std::io::Error::last_os_error()
        );
        assert!(matches!(
            PersistentRecoveryRegistry::open(&path),
            Err(RecoveryStorageError::UnsafePath)
        ));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("recovery-lock"));
    }

    #[cfg(unix)]
    #[test]
    fn persistent_registry_rejects_fifo_lock_path() {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};

        let store_path = temp_path();
        let lock_path = store_path.with_extension("recovery-lock");
        let c_path = CString::new(lock_path.as_os_str().as_bytes()).unwrap();
        let result = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
        assert_eq!(
            result,
            0,
            "mkfifo failed: {}",
            std::io::Error::last_os_error()
        );
        assert!(matches!(
            PersistentRecoveryRegistry::open(&store_path),
            Err(RecoveryStorageError::UnsafePath)
        ));
        let _ = fs::remove_file(&lock_path);
    }

    #[cfg(unix)]
    #[test]
    fn persistent_registry_rejects_symlink_lock_path() {
        use std::os::unix::fs::symlink;

        let target = temp_path();
        let store_path = temp_path();
        let lock_path = store_path.with_extension("recovery-lock");
        fs::write(&target, b"lock-target").unwrap();
        symlink(&target, &lock_path).unwrap();

        assert!(matches!(
            PersistentRecoveryRegistry::open(&store_path),
            Err(RecoveryStorageError::UnsafePath)
        ));

        let _ = fs::remove_file(&lock_path);
        let _ = fs::remove_file(&target);
    }

    #[test]
    fn persistent_registry_rejects_inconsistent_snapshot_event_sequence() {
        #[derive(serde::Serialize)]
        struct Snapshot<'a> {
            version: u32,
            registry: &'a RecoveryRegistry,
        }

        let path = temp_path();
        let mut registry = RecoveryRegistry::default();
        registry
            .open_incident("snapshot-1".into(), "FLY".into(), 3, [4; 32])
            .unwrap();
        registry.events[0].sequence = 9;
        let payload = postcard::to_allocvec(&Snapshot {
            version: 1,
            registry: &registry,
        })
        .unwrap();
        let mut bytes = RECOVERY_STORE_MAGIC.to_vec();
        bytes.extend_from_slice(&payload);
        fs::write(&path, bytes).unwrap();

        assert!(matches!(
            PersistentRecoveryRegistry::open(&path),
            Err(RecoveryStorageError::InvalidState)
        ));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("recovery-lock"));
    }

    #[test]
    fn persistent_registry_fails_closed_after_persistence_uncertainty() {
        let path = temp_path();
        let mut store = PersistentRecoveryRegistry::open(&path).unwrap();
        store.poisoned = true;
        assert!(matches!(
            store.commit(|_| Ok(())),
            Err(RecoveryStorageError::PersistenceUncertain)
        ));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("recovery-lock"));
    }

    #[test]
    fn incident_and_claim_nonce_survive_restart() {
        let path = temp_path();
        {
            let mut store = PersistentRecoveryRegistry::open(&path).unwrap();
            store
                .open_incident("persist-1".into(), "FLY".into(), 7, [1; 32])
                .unwrap();
            store
                .record_containment("persist-1", "asset:FLY".into(), [2; 32])
                .unwrap();
            store.record_verification("persist-1", [3; 32]).unwrap();

            let keys: Vec<_> = (21u8..=27)
                .map(|n| SigningKey::from_bytes(&[n; 32]))
                .collect();
            let council = RecoveryCouncil::new(
                "fly-test-1",
                keys.iter().map(|k| k.verifying_key().to_bytes()),
            )
            .unwrap();
            let proposal = RecoveryProposal {
                chain_id: "fly-test-1".into(),
                incident_id: "persist-1".into(),
                asset_id: "FLY".into(),
                amount: 50,
                destination: "victim-safe".into(),
                claim_nonce: 8,
                expiry_height: 99,
                policy_version: 1,
            };
            let bytes = proposal.signing_bytes().unwrap();
            let signatures: Vec<_> = keys
                .iter()
                .take(4)
                .map(|k| RecoveryCouncilSignature {
                    signer_address: crate::address_from_public_key(&k.verifying_key().to_bytes()),
                    signature: k.sign(&bytes).to_bytes(),
                })
                .collect();
            store
                .approve_recovery_proposal(&council, &proposal, &signatures, 20, 1)
                .unwrap();
        }
        let reopened = PersistentRecoveryRegistry::open(&path).unwrap();
        assert_eq!(
            reopened.registry().incident("persist-1").unwrap().status,
            IncidentStatus::RecoveryApproved
        );
        assert_eq!(reopened.registry().events().len(), 4);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn council_containment_survives_restart_and_cannot_be_replayed() {
        let path = temp_path();
        let keys: Vec<_> = (31u8..=37)
            .map(|n| SigningKey::from_bytes(&[n; 32]))
            .collect();
        let council = RecoveryCouncil::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let proposal = ContainmentProposal {
            chain_id: "fly-test-1".into(),
            incident_id: "persist-containment".into(),
            asset_id: "FLY".into(),
            scope: "freeze:FLY".into(),
            action_nonce: 91,
            expiry_height: 100,
            policy_version: 1,
        };
        let bytes = proposal.signing_bytes().unwrap();
        let signatures: Vec<_> = keys
            .iter()
            .take(4)
            .map(|k| RecoveryCouncilSignature {
                signer_address: crate::address_from_public_key(&k.verifying_key().to_bytes()),
                signature: k.sign(&bytes).to_bytes(),
            })
            .collect();

        {
            let mut store = PersistentRecoveryRegistry::open(&path).unwrap();
            store
                .open_incident("persist-containment".into(), "FLY".into(), 7, [1; 32])
                .unwrap();
            store
                .record_council_containment(&council, &proposal, &signatures, 20, 1)
                .unwrap();
        }

        let mut reopened = PersistentRecoveryRegistry::open(&path).unwrap();
        assert_eq!(
            reopened
                .registry()
                .incident("persist-containment")
                .unwrap()
                .status,
            IncidentStatus::ContainmentRecorded
        );
        assert_eq!(reopened.registry().events().len(), 2);
        assert!(matches!(
            reopened.record_council_containment(&council, &proposal, &signatures, 20, 1),
            Err(RecoveryStorageError::Recovery(
                RecoveryError::InvalidTransition
            ))
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn close_and_reject_transitions_survive_restart() {
        let path = temp_path();
        {
            let mut store = PersistentRecoveryRegistry::open(&path).unwrap();
            store
                .open_incident("close-me".into(), "FLY".into(), 1, [1; 32])
                .unwrap();
            store
                .record_containment("close-me", "asset:FLY".into(), [2; 32])
                .unwrap();
            store.record_verification("close-me", [3; 32]).unwrap();
            store.close_incident("close-me", [4; 32]).unwrap();

            store
                .open_incident("reject-me".into(), "FLY".into(), 2, [5; 32])
                .unwrap();
            store.reject_incident("reject-me", [6; 32]).unwrap();
        }
        let reopened = PersistentRecoveryRegistry::open(&path).unwrap();
        assert_eq!(
            reopened.registry().incident("close-me").unwrap().status,
            IncidentStatus::Closed
        );
        assert_eq!(
            reopened.registry().incident("reject-me").unwrap().status,
            IncidentStatus::Rejected
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn corrupted_recovery_store_is_rejected() {
        let path = temp_path();
        fs::write(&path, b"not-a-recovery-store").unwrap();
        assert!(matches!(
            PersistentRecoveryRegistry::open(&path),
            Err(RecoveryStorageError::InvalidMagic)
        ));
        let _ = fs::remove_file(path);
    }
}
