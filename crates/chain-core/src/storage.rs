//! Crash-conscious local persistence for certified FLY CHAIN blocks.
//!
//! The store replays and re-verifies every transaction signature and validator
//! certificate on open. The validator set is supplied by the caller and must
//! match the set used when the chain was written. This is a single-process
//! snapshot store, not a distributed database or a complete node implementation.

use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use crate::{BlockError, CertifiedBlock, Chain, LedgerState, ValidatorSet};

const MAGIC: &[u8; 9] = b"FLYSTORE3";
const MAX_STORE_BYTES: u64 = 64 * 1024 * 1024;
static STORE_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct PersistedSnapshot {
    format_version: u32,
    genesis_state: LedgerState,
    certified_blocks: Vec<CertifiedBlock>,
}

#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    InvalidMagic,
    UnsupportedVersion(u32),
    StoreTooLarge,
    Encoding(String),
    GenesisMismatch,
    InvalidBlock(BlockError),
    UnsafePath,
    PersistenceUncertain,
}

impl From<std::io::Error> for StorageError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

pub struct PersistentChain {
    path: PathBuf,
    // Keep an exclusive OS-level lock for the lifetime of this store. This
    // prevents two node processes from independently mutating one snapshot.
    _lock_file: File,
    genesis_state: LedgerState,
    chain: Chain,
    certified_blocks: Vec<CertifiedBlock>,
    // A directory-sync failure after rename leaves durability uncertain.
    // Refuse subsequent appends until the store is reopened and reconciled.
    poisoned: bool,
}

impl PersistentChain {
    /// Opens an existing store and fully replays it, or creates a new genesis store.
    pub fn open(
        path: impl AsRef<Path>,
        genesis_state: LedgerState,
        validators: &ValidatorSet,
    ) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();
        let lock_path = path.with_extension("flychain.lock");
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
            lock_options
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
        }
        let lock_file = lock_options.open(&lock_path).map_err(|error| {
            #[cfg(unix)]
            if error.raw_os_error() == Some(libc::ELOOP) {
                return StorageError::UnsafePath;
            }
            StorageError::Io(error)
        })?;
        if !lock_file.metadata()?.is_file() {
            return Err(StorageError::UnsafePath);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            lock_file.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        fs2::FileExt::try_lock_exclusive(&lock_file).map_err(|error| {
            if error.kind() == std::io::ErrorKind::WouldBlock {
                std::io::Error::new(
                    std::io::ErrorKind::WouldBlock,
                    "chain store is already open by another process",
                )
            } else {
                error
            }
        })?;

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
                let chain = Chain::from_genesis_state(genesis_state.clone());
                let mut store = Self {
                    path,
                    _lock_file: lock_file,
                    genesis_state,
                    chain,
                    certified_blocks: Vec::new(),
                    poisoned: false,
                };
                let empty = store.certified_blocks.clone();
                store.persist(&empty)?;
                return Ok(store);
            }
            Err(error) => {
                #[cfg(unix)]
                if error.raw_os_error() == Some(libc::ELOOP) {
                    return Err(StorageError::UnsafePath);
                }
                return Err(StorageError::Io(error));
            }
        };

        // Inspect and read the same opened descriptor to avoid path-based
        // metadata/read races and reject non-regular files without blocking.
        let metadata = snapshot_file.metadata()?;
        if !metadata.is_file() {
            return Err(StorageError::UnsafePath);
        }
        if metadata.len() > MAX_STORE_BYTES {
            return Err(StorageError::StoreTooLarge);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            snapshot_file.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        snapshot_file
            .take(MAX_STORE_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_STORE_BYTES {
            return Err(StorageError::StoreTooLarge);
        }
        if bytes.len() < MAGIC.len() || &bytes[..MAGIC.len()] != MAGIC {
            return Err(StorageError::InvalidMagic);
        }

        let snapshot: PersistedSnapshot = postcard::from_bytes(&bytes[MAGIC.len()..])
            .map_err(|error| StorageError::Encoding(error.to_string()))?;

        if snapshot.format_version != 3 {
            return Err(StorageError::UnsupportedVersion(snapshot.format_version));
        }
        if snapshot.genesis_state != genesis_state {
            return Err(StorageError::GenesisMismatch);
        }

        let mut chain = Chain::from_genesis_state(genesis_state.clone());
        for certified in &snapshot.certified_blocks {
            chain
                .append_certified_block(certified.clone(), validators)
                .map_err(StorageError::InvalidBlock)?;
        }

        Ok(Self {
            path,
            _lock_file: lock_file,
            genesis_state,
            chain,
            certified_blocks: snapshot.certified_blocks,
            poisoned: false,
        })
    }

    pub fn chain(&self) -> &Chain {
        &self.chain
    }

    pub fn height(&self) -> u64 {
        self.chain.height()
    }

    pub fn tip_hash(&self) -> crate::BlockHash {
        self.chain.tip_hash()
    }

    /// Returns a bounded-by-store snapshot of certified blocks in chain order.
    /// Callers must still verify certificates before trusting or applying them.
    pub fn certified_blocks_from(&self, from_height: u64, limit: usize) -> Vec<CertifiedBlock> {
        if limit == 0 || from_height == 0 {
            return Vec::new();
        }
        let start = match usize::try_from(from_height - 1) {
            Ok(index) => index,
            Err(_) => return Vec::new(),
        };
        self.certified_blocks
            .iter()
            .skip(start)
            .take(limit.min(crate::p2p::MAX_BLOCKS_PER_RESPONSE))
            .cloned()
            .collect()
    }

    /// Applies a certified block to a clone, writes and syncs the new snapshot,
    /// then publishes it in memory. Failed validation or disk writes leave the
    /// currently visible in-memory chain unchanged.
    pub fn append_certified_block(
        &mut self,
        certified: CertifiedBlock,
        validators: &ValidatorSet,
    ) -> Result<crate::BlockHash, StorageError> {
        if self.poisoned {
            return Err(StorageError::PersistenceUncertain);
        }
        let mut next_chain = self.chain.clone();
        let hash = next_chain
            .append_certified_block(certified.clone(), validators)
            .map_err(StorageError::InvalidBlock)?;

        let mut next_blocks = self.certified_blocks.clone();
        next_blocks.push(certified);
        self.persist(&next_blocks)?;

        self.chain = next_chain;
        self.certified_blocks = next_blocks;
        Ok(hash)
    }

    /// Validates an entire contiguous batch against a cloned chain, persists one
    /// snapshot, and only then publishes the new chain. A bad block rejects the
    /// whole batch without changing the current in-memory or on-disk state.
    pub fn append_certified_blocks(
        &mut self,
        certified: Vec<CertifiedBlock>,
        validators: &ValidatorSet,
    ) -> Result<Vec<crate::BlockHash>, StorageError> {
        if self.poisoned {
            return Err(StorageError::PersistenceUncertain);
        }
        if certified.is_empty() {
            return Ok(Vec::new());
        }

        let mut next_chain = self.chain.clone();
        let mut hashes = Vec::with_capacity(certified.len());
        for block in &certified {
            let hash = next_chain
                .append_certified_block(block.clone(), validators)
                .map_err(StorageError::InvalidBlock)?;
            hashes.push(hash);
        }

        let mut next_blocks = self.certified_blocks.clone();
        next_blocks.extend(certified);
        self.persist(&next_blocks)?;

        self.chain = next_chain;
        self.certified_blocks = next_blocks;
        Ok(hashes)
    }

    fn persist(&mut self, certified_blocks: &[CertifiedBlock]) -> Result<(), StorageError> {
        let snapshot = PersistedSnapshot {
            format_version: 3,
            genesis_state: self.genesis_state.clone(),
            certified_blocks: certified_blocks.to_vec(),
        };
        let payload = postcard::to_allocvec(&snapshot)
            .map_err(|error| StorageError::Encoding(error.to_string()))?;

        if payload.len() as u64 + MAGIC.len() as u64 > MAX_STORE_BYTES {
            return Err(StorageError::StoreTooLarge);
        }

        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let temp_id = STORE_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = self
            .path
            .with_extension(format!("flytmp-{}-{temp_id}", std::process::id()));
        let mut options = OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file: File = options.open(&temp_path)?;
        let write_result = file
            .write_all(MAGIC)
            .and_then(|_| file.write_all(&payload))
            .and_then(|_| file.sync_all());
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temp_path);
            return Err(StorageError::Io(error));
        }
        drop(file);

        if let Err(error) = fs::rename(&temp_path, &self.path) {
            let _ = fs::remove_file(&temp_path);
            return Err(StorageError::Io(error));
        }

        let parent = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        #[cfg(unix)]
        if File::open(parent)
            .and_then(|directory| directory.sync_all())
            .is_err()
        {
            // Rename may already have committed. Refuse further writes until
            // the operator reopens and reconciles the durable snapshot.
            self.poisoned = true;
            return Err(StorageError::PersistenceUncertain);
        }
        #[cfg(not(unix))]
        let _ = parent;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use std::{
        collections::BTreeMap,
        time::{SystemTime, UNIX_EPOCH},
    };

    use crate::{
        address_from_public_key, auth::signing_bytes, AccountState, SignedBlock, SignedTransaction,
        Transaction, ValidatorSet,
    };

    fn temp_path(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "fly-chain-{label}-{}-{stamp}.bin",
            std::process::id()
        ))
    }

    fn setup() -> (LedgerState, Vec<SigningKey>, ValidatorSet, SigningKey) {
        let validators: Vec<SigningKey> = (1u8..=4)
            .map(|n| SigningKey::from_bytes(&[n; 32]))
            .collect();
        let set = ValidatorSet::new(
            "fly-store-test",
            validators.iter().map(|k| k.verifying_key().to_bytes()),
        )
        .unwrap();
        let sender_key = SigningKey::from_bytes(&[99u8; 32]);
        let sender = address_from_public_key(&sender_key.verifying_key().to_bytes());
        let mut state = LedgerState::new("fly-store-test");
        state.accounts = BTreeMap::from([(
            sender,
            AccountState {
                balance: 100,
                nonce: 0,
            },
        )]);
        (state, validators, set, sender_key)
    }

    fn certified(
        chain: &Chain,
        validators: &[SigningKey],
        sender_key: &SigningKey,
        nonce: u64,
    ) -> CertifiedBlock {
        let sender = address_from_public_key(&sender_key.verifying_key().to_bytes());
        let tx = Transaction {
            chain_id: "fly-store-test".into(),
            from: sender,
            to: "fly1recipient".into(),
            nonce,
            amount: 10,
            fee: 1,
        };
        let signed_tx = SignedTransaction {
            transaction: tx.clone(),
            public_key: sender_key.verifying_key().to_bytes(),
            signature: sender_key.sign(&signing_bytes(&tx)).to_bytes(),
        };
        let block = chain.build_block(1_000 + nonce, vec![tx]).unwrap();
        let message =
            crate::consensus::block_certificate_signing_bytes("fly-store-test", &block.hash());
        let certificates = validators
            .iter()
            .take(3)
            .map(|key| crate::ValidatorSignature {
                validator_address: address_from_public_key(&key.verifying_key().to_bytes()),
                signature: key.sign(&message).to_bytes(),
            })
            .collect();
        CertifiedBlock {
            signed_block: SignedBlock {
                block,
                signed_transactions: vec![signed_tx],
            },
            certificates,
        }
    }

    #[cfg(unix)]
    #[test]
    fn persistent_chain_rejects_symlink_lock_path() {
        use std::os::unix::fs::symlink;

        let path = temp_path("symlink-lock");
        let lock_path = path.with_extension("flychain.lock");
        let target = temp_path("lock-target");
        fs::write(&target, b"do-not-touch").unwrap();
        symlink(&target, &lock_path).unwrap();
        let (genesis, _, validators, _) = setup();

        assert!(matches!(
            PersistentChain::open(&path, genesis, &validators),
            Err(StorageError::UnsafePath)
        ));
        assert_eq!(fs::read(&target).unwrap(), b"do-not-touch");

        let _ = fs::remove_file(lock_path);
        let _ = fs::remove_file(target);
    }

    #[cfg(unix)]
    #[test]
    fn persistent_chain_rejects_symlink_snapshot_path() {
        use std::os::unix::fs::symlink;

        let path = temp_path("symlink-snapshot");
        let target = temp_path("snapshot-target");
        fs::write(&target, b"do-not-touch").unwrap();
        symlink(&target, &path).unwrap();
        let (genesis, _, validators, _) = setup();

        assert!(matches!(
            PersistentChain::open(&path, genesis, &validators),
            Err(StorageError::UnsafePath)
        ));
        assert_eq!(fs::read(&target).unwrap(), b"do-not-touch");

        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("flychain.lock"));
        let _ = fs::remove_file(target);
    }

    #[cfg(unix)]
    #[test]
    fn persistent_chain_rejects_fifo_snapshot_without_blocking() {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};

        let path = temp_path("fifo-snapshot");
        let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
        let result = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
        assert_eq!(
            result,
            0,
            "mkfifo failed: {}",
            std::io::Error::last_os_error()
        );
        let (genesis, _, validators, _) = setup();

        assert!(matches!(
            PersistentChain::open(&path, genesis, &validators),
            Err(StorageError::UnsafePath)
        ));

        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("flychain.lock"));
    }

    #[cfg(unix)]
    #[test]
    fn persistent_chain_files_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let path = temp_path("private-mode");
        let (genesis, _, validators, _) = setup();
        let _store = PersistentChain::open(&path, genesis, &validators).unwrap();
        let snapshot_mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let lock_mode = fs::metadata(path.with_extension("flychain.lock"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(snapshot_mode, 0o600);
        assert_eq!(lock_mode, 0o600);

        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("flychain.lock"));
    }

    #[test]
    fn poisoned_store_refuses_follow_up_appends() {
        let path = temp_path("poisoned");
        let (genesis, keys, validators, sender_key) = setup();
        let mut store = PersistentChain::open(&path, genesis, &validators).unwrap();
        store.poisoned = true;
        let block = certified(store.chain(), &keys, &sender_key, 0);

        assert!(matches!(
            store.append_certified_block(block, &validators),
            Err(StorageError::PersistenceUncertain)
        ));

        drop(store);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("flychain.lock"));
    }

    #[test]
    fn certified_blocks_survive_restart_and_replay() {
        let path = temp_path("restart");
        let (genesis, keys, set, sender_key) = setup();
        {
            let mut store = PersistentChain::open(&path, genesis.clone(), &set).unwrap();
            let block = certified(store.chain(), &keys, &sender_key, 0);
            store.append_certified_block(block, &set).unwrap();
            assert_eq!(store.height(), 1);
        }
        let reopened = PersistentChain::open(&path, genesis, &set).unwrap();
        assert_eq!(reopened.height(), 1);
        let sender = address_from_public_key(&sender_key.verifying_key().to_bytes());
        assert_eq!(reopened.chain().state().accounts[&sender].balance, 89);
        assert_eq!(
            reopened.chain().state().accounts["fly1recipient"].balance,
            10
        );
        let _ = fs::remove_file(path);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_second_writer_for_same_store_path() {
        let path = match std::env::var_os("FLY_CHAIN_LOCK_PROBE_PATH") {
            Some(path) => {
                let (genesis, _, set, _) = setup();
                let result = PersistentChain::open(path, genesis, &set);
                assert!(
                    matches!(
                        result,
                        Err(StorageError::Io(ref error))
                            if error.kind() == std::io::ErrorKind::WouldBlock
                    ),
                    "a separate process must not acquire an already-held store lock"
                );
                return;
            }
            None => temp_path("exclusive-lock-process"),
        };

        let (genesis, _, set, _) = setup();
        let first = PersistentChain::open(&path, genesis.clone(), &set).unwrap();
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("storage::tests::refuses_second_writer_for_same_store_path")
            .arg("--nocapture")
            .env("FLY_CHAIN_LOCK_PROBE_PATH", &path)
            .status()
            .expect("spawn independent lock probe process");
        assert!(
            child.success(),
            "second process must be denied the store lock"
        );

        drop(first);
        let reopened = PersistentChain::open(&path, genesis, &set);
        assert!(reopened.is_ok(), "lock should be released when store drops");
        drop(reopened);
        let _ = fs::remove_file(path.with_extension("flychain.lock"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn persisted_chain_snapshot_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let path = temp_path("private-mode");
        let (genesis, _, set, _) = setup();
        let _store = PersistentChain::open(&path, genesis, &set).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn state_root_mismatch_is_rejected_without_changing_memory_or_disk() {
        let path = temp_path("state-root-mismatch");
        let (genesis, keys, set, sender_key) = setup();
        let mut store = PersistentChain::open(&path, genesis, &set).unwrap();
        let before = fs::read(&path).unwrap();
        let mut bad = certified(store.chain(), &keys, &sender_key, 0);
        bad.signed_block.block.header.state_root[0] ^= 1;
        let message = crate::consensus::block_certificate_signing_bytes(
            "fly-store-test",
            &bad.signed_block.block.hash(),
        );
        bad.certificates = keys
            .iter()
            .take(3)
            .map(|key| crate::ValidatorSignature {
                validator_address: address_from_public_key(&key.verifying_key().to_bytes()),
                signature: key.sign(&message).to_bytes(),
            })
            .collect();

        assert!(matches!(
            store.append_certified_block(bad, &set),
            Err(StorageError::InvalidBlock(BlockError::StateRootMismatch))
        ));
        assert_eq!(store.height(), 0);
        assert_eq!(fs::read(&path).unwrap(), before);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn invalid_certificate_does_not_change_memory_or_disk() {
        let path = temp_path("atomic");
        let (genesis, keys, set, sender_key) = setup();
        let mut store = PersistentChain::open(&path, genesis.clone(), &set).unwrap();
        let before = fs::read(&path).unwrap();
        let mut bad = certified(store.chain(), &keys, &sender_key, 0);
        bad.certificates.truncate(2);
        assert!(store.append_certified_block(bad, &set).is_err());
        assert_eq!(store.height(), 0);
        assert_eq!(fs::read(&path).unwrap(), before);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn legacy_v2_store_header_is_rejected_without_migration() {
        let path = temp_path("legacy-v2");
        let (genesis, _, set, _) = setup();
        fs::write(&path, b"FLYSTORE2legacy-postcard-data").unwrap();
        assert!(matches!(
            PersistentChain::open(&path, genesis, &set),
            Err(StorageError::InvalidMagic)
        ));
        assert_eq!(fs::read(&path).unwrap(), b"FLYSTORE2legacy-postcard-data");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn corrupted_store_header_is_rejected() {
        let path = temp_path("corrupt");
        let (genesis, _, set, _) = setup();
        let store = PersistentChain::open(&path, genesis.clone(), &set).unwrap();
        drop(store);
        fs::write(&path, b"not a FLY store").unwrap();
        assert!(matches!(
            PersistentChain::open(&path, genesis, &set),
            Err(StorageError::InvalidMagic)
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn oversized_store_is_rejected_before_decoding() {
        let path = temp_path("oversized");
        let (genesis, _, set, _) = setup();
        let file = File::create(&path).unwrap();
        file.set_len(MAX_STORE_BYTES + 1).unwrap();
        assert!(matches!(
            PersistentChain::open(&path, genesis, &set),
            Err(StorageError::StoreTooLarge)
        ));
        let metadata = fs::metadata(&path).unwrap();
        assert_eq!(metadata.len(), MAX_STORE_BYTES + 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn failed_disk_replace_keeps_memory_state_unchanged_and_cleans_temp_file() {
        let path = temp_path("replace-failure");
        let (genesis, keys, set, sender_key) = setup();
        let mut store = PersistentChain::open(&path, genesis, &set).unwrap();
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();

        let block = certified(store.chain(), &keys, &sender_key, 0);
        assert!(matches!(
            store.append_certified_block(block, &set),
            Err(StorageError::Io(_))
        ));
        assert_eq!(store.height(), 0);
        let prefix = format!("{}.flytmp-", path.file_stem().unwrap().to_string_lossy());
        let leftovers = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().starts_with(&prefix));
        assert!(!leftovers);

        let _ = fs::remove_dir(&path);
    }

    #[test]
    fn invalid_later_block_rejects_entire_batch_without_changing_memory_or_disk() {
        let path = temp_path("atomic-batch");
        let (genesis, keys, set, sender_key) = setup();
        let mut store = PersistentChain::open(&path, genesis.clone(), &set).unwrap();
        let before = fs::read(&path).unwrap();

        let first = certified(store.chain(), &keys, &sender_key, 0);
        let mut next_chain = store.chain().clone();
        next_chain
            .append_certified_block(first.clone(), &set)
            .unwrap();
        let mut second = certified(&next_chain, &keys, &sender_key, 1);
        second.certificates.truncate(2);

        assert!(matches!(
            store.append_certified_blocks(vec![first, second], &set),
            Err(StorageError::InvalidBlock(BlockError::InvalidConsensus(
                crate::ConsensusError::InsufficientQuorum
            )))
        ));
        assert_eq!(store.height(), 0);
        assert_eq!(fs::read(&path).unwrap(), before);

        drop(store);
        let reopened = PersistentChain::open(&path, genesis, &set).unwrap();
        assert_eq!(reopened.height(), 0);
        drop(reopened);
        let _ = fs::remove_file(path.with_extension("flychain.lock"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn poisoned_store_refuses_follow_up_appends() {
        let path = temp_path("poisoned");
        let (genesis, keys, set, sender_key) = setup();
        let mut store = PersistentChain::open(&path, genesis, &set).unwrap();
        store.poisoned = true;
        let block = certified(store.chain(), &keys, &sender_key, 0);

        assert!(matches!(
            store.append_certified_block(block, &set),
            Err(StorageError::PersistenceUncertain)
        ));
        assert_eq!(store.height(), 0);

        drop(store);
        let _ = fs::remove_file(path.with_extension("flychain.lock"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn a_different_genesis_is_rejected() {
        let path = temp_path("genesis");
        let (genesis, _, set, _) = setup();
        let store = PersistentChain::open(&path, genesis.clone(), &set).unwrap();
        drop(store);
        let wrong = LedgerState::new("another-chain");
        assert!(matches!(
            PersistentChain::open(&path, wrong, &set),
            Err(StorageError::GenesisMismatch)
        ));
        let _ = fs::remove_file(path);
    }
}
