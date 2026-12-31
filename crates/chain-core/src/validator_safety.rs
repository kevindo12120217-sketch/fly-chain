//! Persistent validator anti-double-signing guard for the FLY CHAIN prototype.
//!
//! This module durably records a validator's signed vote before returning it.
//! It is a safety primitive, not a BFT consensus implementation. The local file
//! is single-process and cannot prevent rollback, disk cloning, or concurrent
//! writers. Production validators need a reviewed consensus engine and
//! hardware/remote monotonic anti-rollback protection.

use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use ed25519_dalek::{Signature, Signer, SigningKey};
use fs2::FileExt as Fs2FileExt;
use serde::{Deserialize, Serialize};

use crate::address_from_public_key;

#[cfg(unix)]
fn restrict_file_permissions(file: &File) -> Result<(), ValidatorSafetyError> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|error| ValidatorSafetyError::Io(error.to_string()))
}

#[cfg(not(unix))]
fn restrict_file_permissions(_file: &File) -> Result<(), ValidatorSafetyError> {
    // Platform ACLs must be provisioned and audited by the deployment environment.
    Ok(())
}

fn open_private_file(path: &Path, truncate: bool) -> Result<File, ValidatorSafetyError> {
    let mut options = OpenOptions::new();
    options
        .create(!truncate)
        .create_new(truncate)
        .read(true)
        .write(true)
        .truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let file = options
        .open(path)
        .map_err(|error| ValidatorSafetyError::Io(error.to_string()))?;
    if !file
        .metadata()
        .map_err(|error| ValidatorSafetyError::Io(error.to_string()))?
        .is_file()
    {
        return Err(ValidatorSafetyError::InvalidFile);
    }
    restrict_file_permissions(&file)?;
    Ok(file)
}

static TEMP_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn unique_temporary_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    let sequence = TEMP_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    name.push(format!(
        ".{{}}.{{}}.{{}}.safetmp",
        std::process::id(),
        timestamp,
        sequence
    ));
    path.with_file_name(name)
}

const MAGIC: &[u8; 8] = b"FLYSAFE1";
const FORMAT_VERSION: u32 = 1;
const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_CHAIN_ID_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum VoteStep {
    Propose,
    Prevote,
    Precommit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedVote {
    pub height: u64,
    pub round: u32,
    pub step: VoteStep,
    pub block_hash: [u8; 32],
    #[serde(with = "serde_big_array::BigArray")]
    pub signature: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct SafetySnapshot {
    version: u32,
    chain_id: String,
    validator_address: String,
    votes: Vec<PersistedVote>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidatorSafetyError {
    Io(String),
    InvalidFile,
    UnsupportedVersion(u32),
    WrongChain,
    WrongValidator,
    InvalidStoredSignature,
    ConflictingVote,
    StaleVote,
    FileTooLarge,
    InvalidChainId,
    AlreadyLocked,
    Encoding(String),
    PersistenceUncertain,
}

#[allow(dead_code)] // Safety journal is not yet wired into a complete BFT signing path.
pub struct ValidatorSafetyStore {
    path: PathBuf,
    chain_id: String,
    validator_address: String,
    votes: Vec<PersistedVote>,
    poisoned: bool,
    // Holding this descriptor keeps the advisory exclusive lock for the store lifetime.
    _lock_file: File,
}

#[allow(dead_code)] // Kept as a standalone prototype until consensus integration is reviewed.
impl ValidatorSafetyStore {
    /// Open or initialize the durable safety journal for one validator key.
    pub(crate) fn open(
        path: impl AsRef<Path>,
        chain_id: impl Into<String>,
        signing_key: &SigningKey,
    ) -> Result<Self, ValidatorSafetyError> {
        let path = path.as_ref().to_path_buf();
        let chain_id = chain_id.into();
        let lock_path = path.with_extension("safelock");
        let lock_file = open_private_file(&lock_path, false)?;
        lock_file.try_lock_exclusive().map_err(|error| {
            if error.kind() == std::io::ErrorKind::WouldBlock {
                ValidatorSafetyError::AlreadyLocked
            } else {
                ValidatorSafetyError::Io(error.to_string())
            }
        })?;
        if chain_id.is_empty() || chain_id.len() > MAX_CHAIN_ID_BYTES {
            return Err(ValidatorSafetyError::InvalidChainId);
        }
        let public_key = signing_key.verifying_key().to_bytes();
        let validator_address = address_from_public_key(&public_key);

        let mut snapshot_options = OpenOptions::new();
        snapshot_options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            snapshot_options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
        }
        let snapshot_file = match snapshot_options.open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let store = Self {
                    path,
                    chain_id,
                    validator_address,
                    votes: Vec::new(),
                    poisoned: false,
                    _lock_file: lock_file,
                };
                store.persist(&store.votes)?;
                return Ok(store);
            }
            Err(error) => return Err(ValidatorSafetyError::Io(error.to_string())),
        };
        let metadata = snapshot_file
            .metadata()
            .map_err(|error| ValidatorSafetyError::Io(error.to_string()))?;
        if !metadata.is_file() {
            return Err(ValidatorSafetyError::InvalidFile);
        }
        if metadata.len() > MAX_FILE_BYTES {
            return Err(ValidatorSafetyError::FileTooLarge);
        }
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        snapshot_file
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| ValidatorSafetyError::Io(error.to_string()))?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(ValidatorSafetyError::FileTooLarge);
        }
        {
            if bytes.len() < MAGIC.len() || &bytes[..MAGIC.len()] != MAGIC {
                return Err(ValidatorSafetyError::InvalidFile);
            }
            let snapshot: SafetySnapshot = postcard::from_bytes(&bytes[MAGIC.len()..])
                .map_err(|error| ValidatorSafetyError::Encoding(error.to_string()))?;
            if snapshot.version != FORMAT_VERSION {
                return Err(ValidatorSafetyError::UnsupportedVersion(snapshot.version));
            }
            if snapshot.chain_id != chain_id {
                return Err(ValidatorSafetyError::WrongChain);
            }
            if snapshot.validator_address != validator_address {
                return Err(ValidatorSafetyError::WrongValidator);
            }
            let verifying_key = signing_key.verifying_key();
            let mut seen = std::collections::BTreeSet::new();
            let mut previous = None;
            for vote in &snapshot.votes {
                let key = (vote.height, vote.round, vote.step);
                if !seen.insert(key) || previous.is_some_and(|last| key <= last) {
                    return Err(ValidatorSafetyError::InvalidFile);
                }
                previous = Some(key);
                verifying_key
                    .verify_strict(
                        &vote_signing_bytes(
                            &chain_id,
                            vote.height,
                            vote.round,
                            vote.step,
                            &vote.block_hash,
                        ),
                        &Signature::from_bytes(&vote.signature),
                    )
                    .map_err(|_| ValidatorSafetyError::InvalidStoredSignature)?;
            }
            Ok(Self {
                path,
                chain_id,
                validator_address,
                votes: snapshot.votes,
                poisoned: false,
                _lock_file: lock_file,
            })
        }
    }

    /// Sign and durably record one vote. A conflicting vote for the same
    /// height/round/step is rejected, including after process restart.
    /// Repeating the exact same vote returns its existing signature.
    pub(crate) fn sign_vote(
        &mut self,
        height: u64,
        round: u32,
        step: VoteStep,
        block_hash: [u8; 32],
        signing_key: &SigningKey,
    ) -> Result<[u8; 64], ValidatorSafetyError> {
        if self.poisoned {
            return Err(ValidatorSafetyError::PersistenceUncertain);
        }
        if address_from_public_key(&signing_key.verifying_key().to_bytes())
            != self.validator_address
        {
            return Err(ValidatorSafetyError::WrongValidator);
        }

        if let Some(existing) = self
            .votes
            .iter()
            .find(|vote| vote.height == height && vote.round == round && vote.step == step)
        {
            if existing.block_hash != block_hash {
                return Err(ValidatorSafetyError::ConflictingVote);
            }
            return Ok(existing.signature);
        }

        if let Some(last) = self.votes.last() {
            let last_key = (last.height, last.round, last.step);
            let next_key = (height, round, step);
            if next_key <= last_key {
                return Err(ValidatorSafetyError::StaleVote);
            }
        }

        let signature = signing_key
            .sign(&vote_signing_bytes(
                &self.chain_id,
                height,
                round,
                step,
                &block_hash,
            ))
            .to_bytes();
        let mut next_votes = self.votes.clone();
        next_votes.push(PersistedVote {
            height,
            round,
            step,
            block_hash,
            signature,
        });
        if self.persist(&next_votes).is_err() {
            self.poisoned = true;
            return Err(ValidatorSafetyError::PersistenceUncertain);
        }
        self.votes = next_votes;
        Ok(signature)
    }

    pub fn recorded_votes(&self) -> &[PersistedVote] {
        &self.votes
    }

    pub fn validator_address(&self) -> &str {
        &self.validator_address
    }

    fn persist(&self, votes: &[PersistedVote]) -> Result<(), ValidatorSafetyError> {
        let snapshot = SafetySnapshot {
            version: FORMAT_VERSION,
            chain_id: self.chain_id.clone(),
            validator_address: self.validator_address.clone(),
            votes: votes.to_vec(),
        };
        let payload = postcard::to_allocvec(&snapshot)
            .map_err(|error| ValidatorSafetyError::Encoding(error.to_string()))?;
        if payload.len() as u64 + MAGIC.len() as u64 > MAX_FILE_BYTES {
            return Err(ValidatorSafetyError::FileTooLarge);
        }
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|error| ValidatorSafetyError::Io(error.to_string()))?;
            }
        }
        let temp_path = unique_temporary_path(&self.path);
        let mut file = open_private_file(&temp_path, true)?;
        file.write_all(MAGIC)
            .and_then(|_| file.write_all(&payload))
            .and_then(|_| file.sync_all())
            .map_err(|error| {
                let _ = fs::remove_file(&temp_path);
                ValidatorSafetyError::Io(error.to_string())
            })?;
        fs::rename(&temp_path, &self.path).map_err(|error| {
            let _ = fs::remove_file(&temp_path);
            ValidatorSafetyError::Io(error.to_string())
        })?;
        let parent = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        File::open(parent)
            .and_then(|directory| directory.sync_all())
            .map_err(|error| ValidatorSafetyError::Io(error.to_string()))?;
        Ok(())
    }
}

/// Canonical, domain-separated validator vote payload.
pub fn vote_signing_bytes(
    chain_id: &str,
    height: u64,
    round: u32,
    step: VoteStep,
    block_hash: &[u8; 32],
) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(64 + chain_id.len());
    bytes.extend_from_slice(b"FLY_BFT_VOTE_V1");
    bytes.extend_from_slice(&(chain_id.len() as u64).to_le_bytes());
    bytes.extend_from_slice(chain_id.as_bytes());
    bytes.extend_from_slice(&height.to_le_bytes());
    bytes.extend_from_slice(&round.to_le_bytes());
    bytes.push(match step {
        VoteStep::Propose => 1,
        VoteStep::Prevote => 2,
        VoteStep::Precommit => 3,
    });
    bytes.extend_from_slice(block_hash);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn path() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("fly-safety-{}-{stamp}.bin", std::process::id()))
    }

    #[cfg(unix)]
    #[test]
    fn journal_rejects_symlink_lock_path() {
        use std::os::unix::fs::symlink;
        let path = path();
        let lock_path = path.with_extension("safelock");
        let target = path.with_extension("lock-target");
        fs::write(&target, b"target").unwrap();
        symlink(&target, &lock_path).unwrap();
        let key = SigningKey::from_bytes(&[52; 32]);
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "fly-test", &key),
            Err(ValidatorSafetyError::Io(_))
        ));
        let _ = fs::remove_file(lock_path);
        let _ = fs::remove_file(target);
    }

    #[cfg(unix)]
    #[test]
    fn journal_rejects_fifo_lock_path_without_blocking() {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        let path = path();
        let lock_path = path.with_extension("safelock");
        let c_path = CString::new(lock_path.as_os_str().as_bytes()).unwrap();
        let result = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
        assert_eq!(
            result,
            0,
            "mkfifo failed: {}",
            std::io::Error::last_os_error()
        );
        let key = SigningKey::from_bytes(&[53; 32]);
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "fly-test", &key),
            Err(ValidatorSafetyError::InvalidFile)
        ));
        let _ = fs::remove_file(lock_path);
    }

    #[cfg(unix)]
    #[test]
    fn journal_rejects_symlink_snapshot_path() {
        use std::os::unix::fs::symlink;
        let path = path();
        let target = path.with_extension("snapshot-target");
        fs::write(&target, b"not-a-journal").unwrap();
        symlink(&target, &path).unwrap();
        let key = SigningKey::from_bytes(&[54; 32]);
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "fly-test", &key),
            Err(ValidatorSafetyError::Io(_))
        ));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("safelock"));
        let _ = fs::remove_file(target);
    }

    #[cfg(unix)]
    #[test]
    fn journal_rejects_fifo_snapshot_path_without_blocking() {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        let path = path();
        let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
        let result = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
        assert_eq!(
            result,
            0,
            "mkfifo failed: {}",
            std::io::Error::last_os_error()
        );
        let key = SigningKey::from_bytes(&[55; 32]);
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "fly-test", &key),
            Err(ValidatorSafetyError::InvalidFile)
        ));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("safelock"));
    }

    #[cfg(unix)]
    #[test]
    fn journal_lock_and_snapshot_files_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let path = path();
        let lock_path = path.with_extension("safelock");
        let key = SigningKey::from_bytes(&[51; 32]);
        let store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        let journal_mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let lock_mode = fs::metadata(&lock_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(journal_mode, 0o600);
        assert_eq!(lock_mode, 0o600);
        drop(store);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(lock_path);
    }

    #[test]
    fn stale_temporary_file_does_not_block_journal_reopen() {
        let path = path();
        let stale_temp_path = path.with_extension("safetmp");
        fs::write(&stale_temp_path, b"preserve-me").unwrap();
        let key = SigningKey::from_bytes(&[56; 32]);
        let store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        assert_eq!(fs::read(&stale_temp_path).unwrap(), b"preserve-me");
        drop(store);
        let _ = fs::remove_file(stale_temp_path);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("safelock"));
    }

    #[cfg(unix)]
    #[test]
    fn symlink_temporary_file_does_not_block_or_overwrite_target() {
        use std::os::unix::fs::symlink;
        let path = path();
        let stale_temp_path = path.with_extension("safetmp");
        let target = path.with_extension("temp-target");
        fs::write(&target, b"preserve-target").unwrap();
        symlink(&target, &stale_temp_path).unwrap();
        let key = SigningKey::from_bytes(&[57; 32]);
        let store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"preserve-target");
        drop(store);
        let _ = fs::remove_file(stale_temp_path);
        let _ = fs::remove_file(target);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("safelock"));
    }

    #[test]
    fn only_one_store_can_hold_a_journal_lock() {
        let path = path();
        let lock_path = path.with_extension("safelock");
        let key = SigningKey::from_bytes(&[50; 32]);
        let first = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "fly-test", &key),
            Err(ValidatorSafetyError::AlreadyLocked)
        ));
        drop(first);
        let second = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        drop(second);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(lock_path);
    }

    #[test]
    fn conflicting_vote_is_rejected_after_restart() {
        let path = path();
        let key = SigningKey::from_bytes(&[42; 32]);
        let first_hash = [1; 32];
        {
            let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
            store
                .sign_vote(10, 0, VoteStep::Prevote, first_hash, &key)
                .unwrap();
        }
        {
            let mut reopened = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
            assert_eq!(
                reopened.sign_vote(10, 0, VoteStep::Prevote, [2; 32], &key),
                Err(ValidatorSafetyError::ConflictingVote)
            );
        }
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn identical_vote_is_idempotent() {
        let path = path();
        let key = SigningKey::from_bytes(&[43; 32]);
        let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        let first = store
            .sign_vote(2, 1, VoteStep::Precommit, [7; 32], &key)
            .unwrap();
        let second = store
            .sign_vote(2, 1, VoteStep::Precommit, [7; 32], &key)
            .unwrap();
        assert_eq!(first, second);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn stale_height_round_and_step_are_rejected() {
        let path = path();
        let key = SigningKey::from_bytes(&[47; 32]);
        let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        store
            .sign_vote(10, 2, VoteStep::Precommit, [1; 32], &key)
            .unwrap();

        assert_eq!(
            store.sign_vote(9, 9, VoteStep::Precommit, [2; 32], &key),
            Err(ValidatorSafetyError::StaleVote)
        );
        assert_eq!(
            store.sign_vote(10, 1, VoteStep::Precommit, [3; 32], &key),
            Err(ValidatorSafetyError::StaleVote)
        );
        assert_eq!(
            store.sign_vote(10, 2, VoteStep::Prevote, [4; 32], &key),
            Err(ValidatorSafetyError::StaleVote)
        );
        store
            .sign_vote(11, 0, VoteStep::Propose, [5; 32], &key)
            .unwrap();
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn empty_or_oversized_chain_id_is_rejected() {
        let path = path();
        let key = SigningKey::from_bytes(&[49; 32]);
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "", &key),
            Err(ValidatorSafetyError::InvalidChainId)
        ));
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "x".repeat(MAX_CHAIN_ID_BYTES + 1), &key),
            Err(ValidatorSafetyError::InvalidChainId)
        ));
        assert!(!path.exists());
    }

    #[test]
    fn journal_is_bound_to_chain_and_validator() {
        let path = path();
        let key = SigningKey::from_bytes(&[44; 32]);
        ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "other-chain", &key),
            Err(ValidatorSafetyError::WrongChain)
        ));
        let other_key = SigningKey::from_bytes(&[45; 32]);
        assert!(matches!(
            ValidatorSafetyStore::open(&path, "fly-test", &other_key),
            Err(ValidatorSafetyError::WrongValidator)
        ));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn stored_vote_signature_verifies() {
        let path = path();
        let key = SigningKey::from_bytes(&[46; 32]);
        let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        let hash = Sha256::digest(b"test-block").into();
        let signature = store
            .sign_vote(1, 0, VoteStep::Precommit, hash, &key)
            .unwrap();
        key.verifying_key()
            .verify_strict(
                &vote_signing_bytes("fly-test", 1, 0, VoteStep::Precommit, &hash),
                &Signature::from_bytes(&signature),
            )
            .unwrap();
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn tampered_vote_signature_is_rejected_when_reopening_journal() {
        let path = path();
        let lock_path = path.with_extension("safelock");
        let key = SigningKey::from_bytes(&[52; 32]);
        {
            let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
            store
                .sign_vote(7, 0, VoteStep::Precommit, [9; 32], &key)
                .unwrap();
        }

        let mut bytes = fs::read(&path).unwrap();
        *bytes.last_mut().expect("serialized journal is non-empty") ^= 1;
        fs::write(&path, bytes).unwrap();

        assert!(matches!(
            ValidatorSafetyStore::open(&path, "fly-test", &key),
            Err(ValidatorSafetyError::InvalidStoredSignature)
        ));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(lock_path);
    }

    #[test]
    fn truncated_journal_is_rejected_when_reopening() {
        let path = path();
        let lock_path = path.with_extension("safelock");
        let key = SigningKey::from_bytes(&[53; 32]);
        {
            let _store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        }

        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() - 1]).unwrap();
        assert!(ValidatorSafetyStore::open(&path, "fly-test", &key).is_err());

        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(lock_path);
    }
    #[test]
    fn journal_rejects_further_signing_after_persistence_uncertainty() {
        let path = path();
        let key = SigningKey::from_bytes(&[55; 32]);
        let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        store.poisoned = true;
        assert_eq!(
            store.sign_vote(1, 0, VoteStep::Prevote, [1; 32], &key),
            Err(ValidatorSafetyError::PersistenceUncertain)
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn local_journal_accepts_rollback_to_an_older_valid_snapshot() {
        // This is an executable demonstration of FLY-002, not a security guarantee.
        // A full-disk snapshot restore can replace the journal with an older,
        // correctly signed state. Local signature validation cannot detect that.
        let path = path();
        let lock_path = path.with_extension("safelock");
        let key = SigningKey::from_bytes(&[54; 32]);
        let older_snapshot = {
            let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
            store
                .sign_vote(20, 0, VoteStep::Prevote, [1; 32], &key)
                .unwrap();
            fs::read(&path).unwrap()
        };

        {
            let mut store = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
            store
                .sign_vote(20, 0, VoteStep::Precommit, [2; 32], &key)
                .unwrap();
            assert_eq!(store.recorded_votes().len(), 2);
        }

        // Simulate restoring a valid older disk snapshot.
        fs::write(&path, older_snapshot).unwrap();
        let reopened = ValidatorSafetyStore::open(&path, "fly-test", &key).unwrap();
        assert_eq!(reopened.recorded_votes().len(), 1);

        drop(reopened);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(lock_path);
    }
}
