//! Ed25519 transaction authentication for the FLY CHAIN prototype.
//!
//! Addresses are currently a prototype convention: "fly1" + lowercase hex
//! SHA-256(public_key). This is NOT a finalized address standard.
//! Secret-key generation/storage and wallet integration are out of scope.

use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::{Block, Transaction};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthenticationError {
    WrongChain,
    InvalidPublicKey,
    InvalidSignature,
    SenderDoesNotMatchPublicKey,
    TransactionSetMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SignedTransaction {
    pub transaction: Transaction,
    pub public_key: [u8; 32],
    #[serde(with = "serde_big_array::BigArray")]
    pub signature: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SignedBlock {
    pub block: Block,
    /// Must correspond one-to-one and in order with block.transactions.
    pub signed_transactions: Vec<SignedTransaction>,
}

/// Derive the current prototype address from an Ed25519 public key.
/// This format must be versioned and reviewed before any production use.
pub fn address_from_public_key(public_key: &[u8; 32]) -> String {
    let digest = Sha256::digest(public_key);
    let mut address = String::from("fly1");
    for byte in digest {
        use core::fmt::Write;
        let _ = write!(&mut address, "{byte:02x}");
    }
    address
}

/// Canonical, domain-separated bytes that wallets sign.
/// Every variable-length field is length-prefixed; integers are little-endian.
pub fn signing_bytes(transaction: &Transaction) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"FLY_TX_ED25519_V1");
    put_bytes(&mut bytes, transaction.chain_id.as_bytes());
    put_bytes(&mut bytes, transaction.from.as_bytes());
    put_bytes(&mut bytes, transaction.to.as_bytes());
    bytes.extend_from_slice(&transaction.nonce.to_le_bytes());
    bytes.extend_from_slice(&transaction.amount.to_le_bytes());
    bytes.extend_from_slice(&transaction.fee.to_le_bytes());
    bytes
}

fn put_bytes(output: &mut Vec<u8>, value: &[u8]) {
    output.extend_from_slice(&(value.len() as u64).to_le_bytes());
    output.extend_from_slice(value);
}

impl SignedTransaction {
    /// Verify chain binding, sender/public-key binding, and Ed25519 signature.
    pub fn verify(&self, expected_chain_id: &str) -> Result<(), AuthenticationError> {
        if self.transaction.chain_id != expected_chain_id {
            return Err(AuthenticationError::WrongChain);
        }
        let verifying_key = VerifyingKey::from_bytes(&self.public_key)
            .map_err(|_| AuthenticationError::InvalidPublicKey)?;
        if self.transaction.from != address_from_public_key(&self.public_key) {
            return Err(AuthenticationError::SenderDoesNotMatchPublicKey);
        }
        let signature = Signature::from_bytes(&self.signature);
        verifying_key
            .verify_strict(&signing_bytes(&self.transaction), &signature)
            .map_err(|_| AuthenticationError::InvalidSignature)
    }
}

impl SignedBlock {
    /// Ensure the authenticated transactions exactly match the block payload.
    pub fn verify(&self, expected_chain_id: &str) -> Result<(), AuthenticationError> {
        if self.block.header.chain_id != expected_chain_id {
            return Err(AuthenticationError::WrongChain);
        }
        if self.signed_transactions.len() != self.block.transactions.len() {
            return Err(AuthenticationError::TransactionSetMismatch);
        }
        for (signed, included) in self
            .signed_transactions
            .iter()
            .zip(&self.block.transactions)
        {
            if &signed.transaction != included {
                return Err(AuthenticationError::TransactionSetMismatch);
            }
            signed.verify(expected_chain_id)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn signed_payment() -> (SigningKey, SignedTransaction) {
        let signing_key = SigningKey::from_bytes(&[7u8; 32]);
        let public_key = signing_key.verifying_key().to_bytes();
        let transaction = Transaction {
            chain_id: "fly-test-1".into(),
            from: address_from_public_key(&public_key),
            to: "fly1recipient".into(),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        let signature = signing_key.sign(&signing_bytes(&transaction)).to_bytes();
        let signed = SignedTransaction {
            transaction,
            public_key,
            signature,
        };
        (signing_key, signed)
    }

    #[test]
    fn valid_signature_is_accepted() {
        let (_, signed) = signed_payment();
        assert_eq!(signed.verify("fly-test-1"), Ok(()));
    }

    #[test]
    fn signature_cannot_be_replayed_on_another_chain() {
        let (_, mut signed) = signed_payment();
        signed.transaction.chain_id = "fly-mainnet".into();
        assert_eq!(
            signed.verify("fly-test-1"),
            Err(AuthenticationError::WrongChain)
        );
        assert_eq!(
            signed.verify("fly-mainnet"),
            Err(AuthenticationError::InvalidSignature)
        );
    }

    #[test]
    fn changing_amount_invalidates_signature() {
        let (_, mut signed) = signed_payment();
        signed.transaction.amount += 1;
        assert_eq!(
            signed.verify("fly-test-1"),
            Err(AuthenticationError::InvalidSignature)
        );
    }

    #[test]
    fn public_key_must_match_sender_address() {
        let (_, mut signed) = signed_payment();
        signed.transaction.from = "fly1somebodyelse".into();
        assert_eq!(
            signed.verify("fly-test-1"),
            Err(AuthenticationError::SenderDoesNotMatchPublicKey)
        );
    }

    #[test]
    fn signing_payload_is_domain_separated() {
        let (_, signed) = signed_payment();
        assert!(signing_bytes(&signed.transaction).starts_with(b"FLY_TX_ED25519_V1"));
    }
}
