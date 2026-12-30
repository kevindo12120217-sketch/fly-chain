//! Static validator quorum-certificate verification for FLY CHAIN.
//!
//! This is a consensus building block, not a complete BFT consensus protocol.
//! It verifies that a block has a >2/3 certificate from a configured validator set.
//! It does not implement networking, proposal rounds, locking, view changes,
//! validator rotation, slashing, or fork-choice. Do not treat it as production consensus.

use std::collections::{BTreeMap, BTreeSet};

use ed25519_dalek::{Signature, VerifyingKey};

use crate::{address_from_public_key, BlockHash, SignedBlock};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsensusError {
    EmptyValidatorSet,
    InvalidPublicKey,
    DuplicateValidator,
    WrongChain,
    UnknownValidator,
    DuplicateSignature,
    InvalidSignature,
    InsufficientQuorum,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatorSet {
    chain_id: String,
    validators: BTreeMap<String, [u8; 32]>,
}

impl ValidatorSet {
    pub fn new<I>(chain_id: impl Into<String>, public_keys: I) -> Result<Self, ConsensusError>
    where
        I: IntoIterator<Item = [u8; 32]>,
    {
        let chain_id = chain_id.into();
        let mut validators = BTreeMap::new();
        for public_key in public_keys {
            VerifyingKey::from_bytes(&public_key).map_err(|_| ConsensusError::InvalidPublicKey)?;
            let address = address_from_public_key(&public_key);
            if validators.insert(address, public_key).is_some() {
                return Err(ConsensusError::DuplicateValidator);
            }
        }
        if validators.is_empty() {
            return Err(ConsensusError::EmptyValidatorSet);
        }
        Ok(Self {
            chain_id,
            validators,
        })
    }

    pub fn len(&self) -> usize {
        self.validators.len()
    }

    pub fn is_empty(&self) -> bool {
        self.validators.is_empty()
    }

    /// Strict >2/3 threshold: floor(2N/3) + 1.
    pub fn quorum_size(&self) -> usize {
        (self.validators.len() * 2) / 3 + 1
    }

    pub fn contains(&self, address: &str) -> bool {
        self.validators.contains_key(address)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ValidatorSignature {
    pub validator_address: String,
    #[serde(with = "serde_big_array::BigArray")]
    pub signature: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CertifiedBlock {
    pub signed_block: SignedBlock,
    pub certificates: Vec<ValidatorSignature>,
}

pub fn block_certificate_signing_bytes(chain_id: &str, block_hash: &BlockHash) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(32 + chain_id.len());
    bytes.extend_from_slice(b"FLY_BLOCK_CERT_V1");
    bytes.extend_from_slice(&(chain_id.len() as u64).to_le_bytes());
    bytes.extend_from_slice(chain_id.as_bytes());
    bytes.extend_from_slice(block_hash);
    bytes
}

impl CertifiedBlock {
    /// Verifies transaction signatures and a unique >2/3 validator certificate.
    pub fn verify(
        &self,
        expected_chain_id: &str,
        validators: &ValidatorSet,
    ) -> Result<(), ConsensusError> {
        if validators.chain_id != expected_chain_id
            || self.signed_block.block.header.chain_id != expected_chain_id
        {
            return Err(ConsensusError::WrongChain);
        }

        self.signed_block
            .verify(expected_chain_id)
            .map_err(|_| ConsensusError::InvalidSignature)?;

        let block_hash = self.signed_block.block.hash();
        let message = block_certificate_signing_bytes(expected_chain_id, &block_hash);
        let mut seen = BTreeSet::new();

        for certificate in &self.certificates {
            if !seen.insert(certificate.validator_address.as_str()) {
                return Err(ConsensusError::DuplicateSignature);
            }
            let public_key = validators
                .validators
                .get(&certificate.validator_address)
                .ok_or(ConsensusError::UnknownValidator)?;
            let verifying_key = VerifyingKey::from_bytes(public_key)
                .map_err(|_| ConsensusError::InvalidPublicKey)?;
            let signature = Signature::from_bytes(&certificate.signature);
            verifying_key
                .verify_strict(&message, &signature)
                .map_err(|_| ConsensusError::InvalidSignature)?;
        }

        if seen.len() < validators.quorum_size() {
            return Err(ConsensusError::InsufficientQuorum);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{address_from_public_key, Block, SignedTransaction, Transaction};
    use ed25519_dalek::{Signer, SigningKey};

    fn keys() -> Vec<SigningKey> {
        (1u8..=4)
            .map(|n| SigningKey::from_bytes(&[n; 32]))
            .collect()
    }

    fn validator_set(keys: &[SigningKey]) -> ValidatorSet {
        ValidatorSet::new(
            "fly-test-1",
            keys.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap()
    }

    fn certified(keys: &[SigningKey], count: usize) -> CertifiedBlock {
        let sender_key = SigningKey::from_bytes(&[99u8; 32]);
        let public_key = sender_key.verifying_key().to_bytes();
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: address_from_public_key(&public_key),
            to: "fly1recipient".into(),
            nonce: 0,
            amount: 5,
            fee: 1,
        };
        let tx_signature = sender_key.sign(&crate::auth::signing_bytes(&tx)).to_bytes();
        let signed_tx = SignedTransaction {
            transaction: tx.clone(),
            public_key,
            signature: tx_signature,
        };
        let block = Block::new("fly-test-1", 1, [0; 32], 1_000, vec![tx]);
        let signed_block = SignedBlock {
            block,
            signed_transactions: vec![signed_tx],
        };
        let message = block_certificate_signing_bytes("fly-test-1", &signed_block.block.hash());
        let certificates = keys
            .iter()
            .take(count)
            .map(|key| ValidatorSignature {
                validator_address: address_from_public_key(&key.verifying_key().to_bytes()),
                signature: key.sign(&message).to_bytes(),
            })
            .collect();
        CertifiedBlock {
            signed_block,
            certificates,
        }
    }

    #[test]
    fn four_validators_require_three_signatures() {
        let keys = keys();
        let set = validator_set(&keys);
        assert_eq!(set.quorum_size(), 3);
        assert_eq!(certified(&keys, 3).verify("fly-test-1", &set), Ok(()));
    }

    #[test]
    fn insufficient_quorum_is_rejected() {
        let keys = keys();
        let set = validator_set(&keys);
        assert_eq!(
            certified(&keys, 2).verify("fly-test-1", &set),
            Err(ConsensusError::InsufficientQuorum)
        );
    }

    #[test]
    fn duplicate_validator_signature_is_rejected() {
        let keys = keys();
        let set = validator_set(&keys);
        let mut block = certified(&keys, 3);
        block.certificates[1] = block.certificates[0].clone();
        assert_eq!(
            block.verify("fly-test-1", &set),
            Err(ConsensusError::DuplicateSignature)
        );
    }

    #[test]
    fn unknown_validator_is_rejected() {
        let keys = keys();
        let set = validator_set(&keys);
        let mut block = certified(&keys, 3);
        block.certificates[0].validator_address = "not-a-validator".into();
        assert_eq!(
            block.verify("fly-test-1", &set),
            Err(ConsensusError::UnknownValidator)
        );
    }

    #[test]
    fn tampered_block_invalidates_certificate() {
        let keys = keys();
        let set = validator_set(&keys);
        let mut block = certified(&keys, 3);
        block.signed_block.block.transactions[0].amount += 1;
        assert_eq!(
            block.verify("fly-test-1", &set),
            Err(ConsensusError::InvalidSignature)
        );
    }

    #[test]
    fn certificate_cannot_be_replayed_on_another_chain() {
        let keys = keys();
        let set = validator_set(&keys);
        assert_eq!(
            certified(&keys, 3).verify("fly-mainnet", &set),
            Err(ConsensusError::WrongChain)
        );
    }

    #[test]
    fn empty_validator_set_is_rejected() {
        assert_eq!(
            ValidatorSet::new("fly-test-1", Vec::<[u8; 32]>::new()),
            Err(ConsensusError::EmptyValidatorSet)
        );
    }
}
