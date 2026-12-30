//! FLY Wallet cryptographic core prototype.
//!
//! This crate provides encrypted local key material and chain-bound Ed25519
//! transaction signing. It is not yet a mobile application or audited wallet.
//! Platform secure hardware, biometric gating, mnemonic recovery, shielded
//! transactions, and independent security review remain integration/release gates.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use ed25519_dalek::{Signer, SigningKey};
use fly_chain_core::auth::signing_bytes;
use fly_chain_core::{address_from_public_key, SignedTransaction, Transaction};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

const KEYSTORE_VERSION: u32 = 2;
const KDF_MEMORY_KIB: u32 = 64 * 1024;
const KDF_ITERATIONS: u32 = 3;
const KDF_LANES: u32 = 1;
const SALT_BYTES: usize = 16;
const NONCE_BYTES: usize = 24;
const SEED_BYTES: usize = 32;
const MIN_PASSPHRASE_BYTES: usize = 12;
const MAX_PASSPHRASE_BYTES: usize = 1024;
const KEYSTORE_AAD: &[u8] = b"FLY_WALLET_KEYSTORE_V2";
const MAX_CHAIN_ID_BYTES: usize = 64;
const FLY_ADDRESS_PREFIX: &str = "fly1";
const FLY_ADDRESS_HEX_BYTES: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalletError {
    RandomnessUnavailable,
    PassphraseTooShort,
    PassphraseTooLong,
    InvalidKeystore,
    UnsupportedKeystoreVersion,
    KeyDerivationFailed,
    EncryptionFailed,
    DecryptionFailed,
    WrongChainOrSender,
    InvalidRecipient,
    ZeroAmount,
    InvalidChainId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedKeystore {
    version: u32,
    salt: [u8; SALT_BYTES],
    nonce: [u8; NONCE_BYTES],
    ciphertext: Vec<u8>,
}

/// Secret seed bytes are zeroized when this value is dropped.
pub struct UnlockedWallet {
    seed: [u8; SEED_BYTES],
}

impl Drop for UnlockedWallet {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}

impl UnlockedWallet {
    /// Create a new random self-custody wallet key.
    pub fn generate() -> Result<Self, WalletError> {
        let mut seed = [0u8; SEED_BYTES];
        getrandom::getrandom(&mut seed).map_err(|_| WalletError::RandomnessUnavailable)?;
        Ok(Self { seed })
    }

    /// Restore from exactly 32 bytes of high-entropy secret material.
    /// This low-level method is not a mnemonic/seed-phrase recovery interface.
    pub fn from_secret_bytes(seed: [u8; SEED_BYTES]) -> Self {
        Self { seed }
    }

    pub fn public_key(&self) -> [u8; 32] {
        SigningKey::from_bytes(&self.seed)
            .verifying_key()
            .to_bytes()
    }

    pub fn address(&self) -> String {
        address_from_public_key(&self.public_key())
    }

    /// Encrypt this wallet into a portable local keystore.
    /// The passphrase is never stored in the returned keystore.
    pub fn encrypt(&self, passphrase: &str) -> Result<EncryptedKeystore, WalletError> {
        validate_passphrase(passphrase)?;
        let mut salt = [0u8; SALT_BYTES];
        let mut nonce = [0u8; NONCE_BYTES];
        getrandom::getrandom(&mut salt).map_err(|_| WalletError::RandomnessUnavailable)?;
        getrandom::getrandom(&mut nonce).map_err(|_| WalletError::RandomnessUnavailable)?;
        let key = derive_key(passphrase, &salt)?;
        let cipher = XChaCha20Poly1305::new_from_slice(&key[..])
            .map_err(|_| WalletError::EncryptionFailed)?;
        let encrypted = cipher
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: &self.seed,
                    aad: KEYSTORE_AAD,
                },
            )
            .map_err(|_| WalletError::EncryptionFailed)?;
        Ok(EncryptedKeystore {
            version: KEYSTORE_VERSION,
            salt,
            nonce,
            ciphertext: encrypted,
        })
    }

    /// Sign only a transaction whose chain ID and sender match this wallet.
    pub fn sign_transaction(
        &self,
        transaction: Transaction,
        expected_chain_id: &str,
    ) -> Result<SignedTransaction, WalletError> {
        if expected_chain_id.is_empty()
            || expected_chain_id.len() > MAX_CHAIN_ID_BYTES
            || transaction.chain_id != expected_chain_id
        {
            return Err(WalletError::InvalidChainId);
        }
        if transaction.amount == 0 {
            return Err(WalletError::ZeroAmount);
        }
        if !is_canonical_fly_address(&transaction.to) {
            return Err(WalletError::InvalidRecipient);
        }
        let public_key = self.public_key();
        if transaction.from != address_from_public_key(&public_key) {
            return Err(WalletError::WrongChainOrSender);
        }
        let signing_key = SigningKey::from_bytes(&self.seed);
        let signature = signing_key.sign(&signing_bytes(&transaction)).to_bytes();
        Ok(SignedTransaction {
            transaction,
            public_key,
            signature,
        })
    }
}

impl EncryptedKeystore {
    /// Unlock a keystore after authenticating its encryption passphrase.
    pub fn unlock(&self, passphrase: &str) -> Result<UnlockedWallet, WalletError> {
        validate_passphrase(passphrase)?;
        if self.version != KEYSTORE_VERSION {
            return Err(WalletError::UnsupportedKeystoreVersion);
        }
        if self.ciphertext.len() != SEED_BYTES + 16 {
            return Err(WalletError::InvalidKeystore);
        }
        let key = derive_key(passphrase, &self.salt)?;
        let cipher = XChaCha20Poly1305::new_from_slice(&key[..])
            .map_err(|_| WalletError::DecryptionFailed)?;
        let plaintext = Zeroizing::new(
            cipher
                .decrypt(
                    XNonce::from_slice(&self.nonce),
                    Payload {
                        msg: &self.ciphertext,
                        aad: KEYSTORE_AAD,
                    },
                )
                .map_err(|_| WalletError::DecryptionFailed)?,
        );
        let seed: [u8; SEED_BYTES] = plaintext
            .as_slice()
            .try_into()
            .map_err(|_| WalletError::InvalidKeystore)?;
        Ok(UnlockedWallet { seed })
    }

    /// Encode the encrypted keystore for local file storage or platform storage.
    pub fn to_bytes(&self) -> Result<Vec<u8>, WalletError> {
        postcard::to_allocvec(self).map_err(|_| WalletError::InvalidKeystore)
    }

    /// Decode a keystore with strict size limits before accepting it.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WalletError> {
        if bytes.len() > 4096 {
            return Err(WalletError::InvalidKeystore);
        }
        let (keystore, remaining): (Self, &[u8]) =
            postcard::take_from_bytes(bytes).map_err(|_| WalletError::InvalidKeystore)?;
        if !remaining.is_empty() {
            return Err(WalletError::InvalidKeystore);
        }
        if keystore.version != KEYSTORE_VERSION {
            return Err(WalletError::UnsupportedKeystoreVersion);
        }
        if keystore.ciphertext.len() != SEED_BYTES + 16 {
            return Err(WalletError::InvalidKeystore);
        }
        Ok(keystore)
    }
}

fn is_canonical_fly_address(address: &str) -> bool {
    let Some(hex) = address.strip_prefix(FLY_ADDRESS_PREFIX) else {
        return false;
    };
    hex.len() == FLY_ADDRESS_HEX_BYTES
        && hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn validate_passphrase(passphrase: &str) -> Result<(), WalletError> {
    let length = passphrase.as_bytes().len();
    if length < MIN_PASSPHRASE_BYTES {
        return Err(WalletError::PassphraseTooShort);
    }
    if length > MAX_PASSPHRASE_BYTES {
        return Err(WalletError::PassphraseTooLong);
    }
    Ok(())
}

fn derive_key(
    passphrase: &str,
    salt: &[u8; SALT_BYTES],
) -> Result<Zeroizing<[u8; 32]>, WalletError> {
    let params = Params::new(KDF_MEMORY_KIB, KDF_ITERATIONS, KDF_LANES, Some(32))
        .map_err(|_| WalletError::KeyDerivationFailed)?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, &mut key[..])
        .map_err(|_| WalletError::KeyDerivationFailed)?;
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &str = "correct-horse-battery-staple";

    #[test]
    fn generated_wallet_encrypts_and_unlocks_with_same_address() {
        let wallet = UnlockedWallet::generate().unwrap();
        let address = wallet.address();
        let encrypted = wallet.encrypt(PASSWORD).unwrap();
        let restored = encrypted.unlock(PASSWORD).unwrap();
        assert_eq!(restored.address(), address);
    }

    #[test]
    fn wrong_passphrase_cannot_unlock() {
        let wallet = UnlockedWallet::generate().unwrap();
        let encrypted = wallet.encrypt(PASSWORD).unwrap();
        assert!(matches!(
            encrypted.unlock("incorrect-passphrase"),
            Err(WalletError::DecryptionFailed)
        ));
    }

    #[test]
    fn encrypted_keystore_round_trips() {
        let wallet = UnlockedWallet::generate().unwrap();
        let encrypted = wallet.encrypt(PASSWORD).unwrap();
        let bytes = encrypted.to_bytes().unwrap();
        let decoded = EncryptedKeystore::from_bytes(&bytes).unwrap();
        assert_eq!(
            decoded.unlock(PASSWORD).unwrap().address(),
            wallet.address()
        );
    }

    #[test]
    fn short_passphrase_is_rejected() {
        let wallet = UnlockedWallet::generate().unwrap();
        assert_eq!(
            wallet.encrypt("short"),
            Err(WalletError::PassphraseTooShort)
        );
    }

    #[test]
    fn excessively_long_passphrase_is_rejected_before_kdf() {
        let wallet = UnlockedWallet::generate().unwrap();
        assert_eq!(
            wallet.encrypt(&"x".repeat(MAX_PASSPHRASE_BYTES + 1)),
            Err(WalletError::PassphraseTooLong)
        );
    }

    #[test]
    fn tampered_ciphertext_is_rejected() {
        let wallet = UnlockedWallet::generate().unwrap();
        let mut encrypted = wallet.encrypt(PASSWORD).unwrap();
        encrypted.ciphertext[0] ^= 1;
        assert!(matches!(
            encrypted.unlock(PASSWORD),
            Err(WalletError::DecryptionFailed)
        ));
    }

    #[test]
    fn signing_is_bound_to_wallet_and_chain() {
        let wallet = UnlockedWallet::generate().unwrap();
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: wallet.address(),
            to: format!("fly1{}", "a".repeat(FLY_ADDRESS_HEX_BYTES)),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        let signed = wallet.sign_transaction(tx, "fly-test-1").unwrap();
        assert_eq!(signed.verify("fly-test-1"), Ok(()));
    }

    #[test]
    fn invalid_recipient_is_rejected_before_signing() {
        let wallet = UnlockedWallet::generate().unwrap();
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: wallet.address(),
            to: "fly1recipient".into(),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        assert_eq!(
            wallet.sign_transaction(tx, "fly-test-1"),
            Err(WalletError::InvalidRecipient)
        );
    }

    #[test]
    fn zero_value_transfer_is_rejected_before_signing() {
        let wallet = UnlockedWallet::generate().unwrap();
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: wallet.address(),
            to: format!("fly1{}", "a".repeat(FLY_ADDRESS_HEX_BYTES)),
            nonce: 0,
            amount: 0,
            fee: 1,
        };
        assert_eq!(
            wallet.sign_transaction(tx, "fly-test-1"),
            Err(WalletError::ZeroAmount)
        );
    }

    #[test]
    fn malformed_chain_id_is_rejected_before_signing() {
        let wallet = UnlockedWallet::generate().unwrap();
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: wallet.address(),
            to: format!("fly1{}", "a".repeat(FLY_ADDRESS_HEX_BYTES)),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        assert_eq!(
            wallet.sign_transaction(tx, &"x".repeat(MAX_CHAIN_ID_BYTES + 1)),
            Err(WalletError::InvalidChainId)
        );
    }

    #[test]
    fn wrong_chain_cannot_be_signed() {
        let wallet = UnlockedWallet::generate().unwrap();
        let tx = Transaction {
            chain_id: "other-chain".into(),
            from: wallet.address(),
            to: format!("fly1{}", "a".repeat(FLY_ADDRESS_HEX_BYTES)),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        assert_eq!(
            wallet.sign_transaction(tx, "fly-test-1"),
            Err(WalletError::InvalidChainId)
        );
    }

    #[test]
    fn wrong_sender_cannot_be_signed() {
        let wallet = UnlockedWallet::generate().unwrap();
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: "fly1".to_owned() + &"b".repeat(FLY_ADDRESS_HEX_BYTES),
            to: format!("fly1{}", "a".repeat(FLY_ADDRESS_HEX_BYTES)),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        assert_eq!(
            wallet.sign_transaction(tx, "fly-test-1"),
            Err(WalletError::WrongChainOrSender)
        );
    }

    #[test]
    fn malformed_keystore_is_rejected() {
        assert_eq!(
            EncryptedKeystore::from_bytes(b"bad"),
            Err(WalletError::InvalidKeystore)
        );
        assert_eq!(
            EncryptedKeystore::from_bytes(&vec![0u8; 5000]),
            Err(WalletError::InvalidKeystore)
        );
    }

    #[test]
    fn keystore_with_trailing_bytes_is_rejected() {
        let wallet = UnlockedWallet::generate().unwrap();
        let encrypted = wallet.encrypt(PASSWORD).unwrap();
        let mut bytes = encrypted.to_bytes().unwrap();
        bytes.extend_from_slice(b"unexpected-data");
        assert_eq!(
            EncryptedKeystore::from_bytes(&bytes),
            Err(WalletError::InvalidKeystore)
        );
    }

    #[test]
    fn unsupported_keystore_version_is_rejected_during_decode() {
        let wallet = UnlockedWallet::generate().unwrap();
        let mut encrypted = wallet.encrypt(PASSWORD).unwrap();
        encrypted.version = KEYSTORE_VERSION + 1;
        let bytes = encrypted.to_bytes().unwrap();
        assert_eq!(
            EncryptedKeystore::from_bytes(&bytes),
            Err(WalletError::UnsupportedKeystoreVersion)
        );
    }

    #[test]
    fn invalid_ciphertext_length_is_rejected_during_decode() {
        let wallet = UnlockedWallet::generate().unwrap();
        let mut encrypted = wallet.encrypt(PASSWORD).unwrap();
        encrypted.ciphertext.pop();
        let bytes = encrypted.to_bytes().unwrap();
        assert_eq!(
            EncryptedKeystore::from_bytes(&bytes),
            Err(WalletError::InvalidKeystore)
        );
    }
}
