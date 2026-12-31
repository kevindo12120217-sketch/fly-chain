//! Deterministic application execution layer for a future CometBFT ABCI adapter.
//!
//! This module models the application-side lifecycle (check, prepare, process,
//! finalize, commit). It is NOT an ABCI network server and does not implement
//! consensus or validator signing. FinalizeBlock stages state; Commit persists it.

use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(unix)]
use std::os::unix::{fs::OpenOptionsExt, fs::PermissionsExt};

use crate::{auth::SignedTransaction, AuthenticationError, LedgerState, TransactionError};
use serde::{Deserialize, Serialize};

const MAGIC: &[u8; 8] = b"FLYAPP01";
const FORMAT_VERSION: u32 = 1;
const MAX_STATE_BYTES: u64 = 64 * 1024 * 1024;
static STATE_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Create a new owner-only temporary state file without following symlinks.
/// Non-Unix deployments must enforce equivalent filesystem ACLs externally.
fn open_private_state_file(path: &Path) -> Result<File, AppError> {
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    options.mode(0o600);
    let file = options
        .open(path)
        .map_err(|e| AppError::Io(e.to_string()))?;
    #[cfg(unix)]
    file.set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|e| AppError::Io(e.to_string()))?;
    Ok(file)
}
pub const MAX_PROPOSAL_TRANSACTIONS: usize = 4096;
pub const MAX_SIGNED_TRANSACTION_BYTES: usize = 4096;
pub const MAX_APPLICATION_CHAIN_ID_BYTES: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppError {
    Io(String),
    Encoding(String),
    InvalidStore,
    UnsupportedVersion(u32),
    WrongChain,
    InvalidChainId,
    InvalidTransaction(AuthenticationError),
    Execution(TransactionError),
    NoPendingFinalize,
    HeightMismatch,
    ProposalTooLarge,
    TransactionTooLarge,
    CommitmentMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TxExecutionResult {
    /// 0 means applied; nonzero means rejected without changing state.
    pub code: u32,
    pub log: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct AppSnapshot {
    version: u32,
    height: u64,
    genesis_state: LedgerState,
    state: LedgerState,
    state_root: [u8; 32],
}

pub struct DeterministicApplication {
    path: PathBuf,
    height: u64,
    genesis_state: LedgerState,
    state: LedgerState,
    pending: Option<(u64, LedgerState, Vec<TxExecutionResult>)>,
}

impl DeterministicApplication {
    /// Open a persisted application state, or initialize it from genesis.
    pub(crate) fn open(path: impl AsRef<Path>, genesis: LedgerState) -> Result<Self, AppError> {
        let path = path.as_ref().to_path_buf();
        if genesis.chain_id.is_empty() || genesis.chain_id.len() > MAX_APPLICATION_CHAIN_ID_BYTES {
            return Err(AppError::InvalidChainId);
        }
        if !path.exists() {
            let app = Self {
                path,
                height: 0,
                genesis_state: genesis.clone(),
                state: genesis,
                pending: None,
            };
            app.persist(0, &app.state)?;
            return Ok(app);
        }
        let metadata = fs::metadata(&path).map_err(|e| AppError::Io(e.to_string()))?;
        if metadata.len() > MAX_STATE_BYTES {
            return Err(AppError::ProposalTooLarge);
        }
        let bytes = fs::read(&path).map_err(|e| AppError::Io(e.to_string()))?;
        if bytes.len() < MAGIC.len() || &bytes[..MAGIC.len()] != MAGIC {
            return Err(AppError::InvalidStore);
        }
        let snapshot: AppSnapshot = postcard::from_bytes(&bytes[MAGIC.len()..])
            .map_err(|e| AppError::Encoding(e.to_string()))?;
        if snapshot.version != FORMAT_VERSION {
            return Err(AppError::UnsupportedVersion(snapshot.version));
        }
        if snapshot.state.chain_id.is_empty()
            || snapshot.state.chain_id.len() > MAX_APPLICATION_CHAIN_ID_BYTES
            || snapshot.genesis_state.chain_id.is_empty()
            || snapshot.genesis_state.chain_id.len() > MAX_APPLICATION_CHAIN_ID_BYTES
        {
            return Err(AppError::InvalidChainId);
        }
        if snapshot.genesis_state.state_root() != genesis.state_root() {
            return Err(AppError::WrongChain);
        }
        if snapshot.state.state_root() != snapshot.state_root {
            return Err(AppError::CommitmentMismatch);
        }
        Ok(Self {
            path,
            height: snapshot.height,
            genesis_state: snapshot.genesis_state,
            state: snapshot.state,
            pending: None,
        })
    }

    /// Open a snapshot only when it matches the height and app hash committed
    /// by the consensus layer or another independently trusted checkpoint.
    /// This prevents accepting a modified or rolled-back snapshot when the
    /// caller supplies an authenticated external commitment.
    pub fn open_verified(
        path: impl AsRef<Path>,
        genesis: LedgerState,
        expected_height: u64,
        expected_app_hash: [u8; 32],
    ) -> Result<Self, AppError> {
        let app = Self::open(path, genesis)?;
        if app.height != expected_height || app.app_hash() != expected_app_hash {
            return Err(AppError::CommitmentMismatch);
        }
        Ok(app)
    }

    pub fn height(&self) -> u64 {
        self.height
    }

    pub fn state(&self) -> &LedgerState {
        &self.state
    }

    pub fn app_hash(&self) -> [u8; 32] {
        self.state.state_root()
    }

    /// ABCI CheckTx equivalent: authenticate and simulate against committed state.
    pub fn check_tx(&self, raw: &[u8]) -> Result<(), AppError> {
        if raw.len() > MAX_SIGNED_TRANSACTION_BYTES {
            return Err(AppError::TransactionTooLarge);
        }
        let signed: SignedTransaction =
            postcard::from_bytes(raw).map_err(|e| AppError::Encoding(e.to_string()))?;
        signed
            .verify(&self.state.chain_id)
            .map_err(AppError::InvalidTransaction)?;
        let mut candidate = self.state.clone();
        candidate
            .apply_transaction(&signed.transaction)
            .map_err(AppError::Execution)
    }

    /// Deterministically retain valid transactions in input order and within limits.
    /// Invalid or oversized candidates are skipped; no state is changed.
    pub fn prepare_proposal(
        &self,
        candidates: &[Vec<u8>],
        max_bytes: usize,
    ) -> Result<Vec<Vec<u8>>, AppError> {
        let mut selected = Vec::new();
        let mut used = 0usize;
        let mut working = self.state.clone();
        for raw in candidates {
            if selected.len() >= MAX_PROPOSAL_TRANSACTIONS {
                break;
            }
            if raw.len() > MAX_SIGNED_TRANSACTION_BYTES {
                continue;
            }
            let Some(next) = used.checked_add(raw.len()) else {
                break;
            };
            if next > max_bytes {
                continue;
            }
            let Ok(signed) = postcard::from_bytes::<SignedTransaction>(raw) else {
                continue;
            };
            if signed.verify(&working.chain_id).is_err() {
                continue;
            }
            let mut candidate = working.clone();
            if candidate.apply_transaction(&signed.transaction).is_err() {
                continue;
            }
            working = candidate;
            selected.push(raw.clone());
            used = next;
        }
        Ok(selected)
    }

    /// Deterministic proposal validation against the committed state.
    pub fn process_proposal(&self, transactions: &[Vec<u8>], max_bytes: usize) -> bool {
        if transactions.len() > MAX_PROPOSAL_TRANSACTIONS {
            return false;
        }
        let mut used = 0usize;
        let mut working = self.state.clone();
        for raw in transactions {
            if raw.len() > MAX_SIGNED_TRANSACTION_BYTES {
                return false;
            }
            let Some(next) = used.checked_add(raw.len()) else {
                return false;
            };
            if next > max_bytes {
                return false;
            }
            let Ok(signed) = postcard::from_bytes::<SignedTransaction>(raw) else {
                return false;
            };
            if signed.verify(&working.chain_id).is_err() {
                return false;
            }
            if working.apply_transaction(&signed.transaction).is_err() {
                return false;
            }
            used = next;
        }
        true
    }

    /// Stage a decided block's transactions. Invalid transactions receive a
    /// deterministic nonzero result and do not mutate the staged state.
    /// State is not made durable or visible until commit().
    pub fn finalize_block(
        &mut self,
        height: u64,
        transactions: &[Vec<u8>],
        max_bytes: usize,
    ) -> Result<([u8; 32], Vec<TxExecutionResult>), AppError> {
        if self.pending.is_some() {
            return Err(AppError::NoPendingFinalize);
        }
        if height != self.height.checked_add(1).ok_or(AppError::HeightMismatch)? {
            return Err(AppError::HeightMismatch);
        }
        if transactions.len() > MAX_PROPOSAL_TRANSACTIONS {
            return Err(AppError::ProposalTooLarge);
        }
        let mut used = 0usize;
        let mut working = self.state.clone();
        let mut results = Vec::with_capacity(transactions.len());
        for raw in transactions {
            let Some(next) = used.checked_add(raw.len()) else {
                return Err(AppError::ProposalTooLarge);
            };
            if next > max_bytes {
                return Err(AppError::ProposalTooLarge);
            }
            used = next;
            if raw.len() > MAX_SIGNED_TRANSACTION_BYTES {
                results.push(TxExecutionResult {
                    code: 1,
                    log: "transaction too large".into(),
                });
                continue;
            }
            let result = match postcard::from_bytes::<SignedTransaction>(raw) {
                Err(_) => TxExecutionResult {
                    code: 1,
                    log: "invalid encoding".into(),
                },
                Ok(signed) => match signed.verify(&working.chain_id) {
                    Err(_) => TxExecutionResult {
                        code: 2,
                        log: "invalid signature or chain".into(),
                    },
                    Ok(()) => match working.apply_transaction(&signed.transaction) {
                        Ok(()) => TxExecutionResult {
                            code: 0,
                            log: "applied".into(),
                        },
                        Err(_) => TxExecutionResult {
                            code: 3,
                            log: "state transition rejected".into(),
                        },
                    },
                },
            };
            results.push(result);
        }
        let hash = working.state_root();
        self.pending = Some((height, working, results.clone()));
        Ok((hash, results))
    }

    /// Persist staged state atomically, then publish it as committed state.
    pub fn commit(&mut self) -> Result<[u8; 32], AppError> {
        let (height, next_state, results) =
            self.pending.take().ok_or(AppError::NoPendingFinalize)?;
        if let Err(error) = self.persist(height, &next_state) {
            self.pending = Some((height, next_state, results));
            return Err(error);
        }
        self.height = height;
        self.state = next_state;
        Ok(self.app_hash())
    }

    fn persist(&self, height: u64, state: &LedgerState) -> Result<(), AppError> {
        let snapshot = AppSnapshot {
            version: FORMAT_VERSION,
            height,
            genesis_state: self.genesis_state.clone(),
            state: state.clone(),
            state_root: state.state_root(),
        };
        let payload =
            postcard::to_allocvec(&snapshot).map_err(|e| AppError::Encoding(e.to_string()))?;
        if payload.len() as u64 + MAGIC.len() as u64 > MAX_STATE_BYTES {
            return Err(AppError::ProposalTooLarge);
        }
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| AppError::Io(e.to_string()))?;
            }
        }
        let temp_id = STATE_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp = self
            .path
            .with_extension(format!("app-tmp-{}-{temp_id}", std::process::id()));
        let mut file: File = open_private_state_file(&temp)?;
        file.write_all(MAGIC)
            .and_then(|_| file.write_all(&payload))
            .and_then(|_| file.sync_all())
            .map_err(|e| {
                let _ = fs::remove_file(&temp);
                AppError::Io(e.to_string())
            })?;
        fs::rename(&temp, &self.path).map_err(|e| {
            let _ = fs::remove_file(&temp);
            AppError::Io(e.to_string())
        })?;
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                if let Ok(dir) = File::open(parent) {
                    let _ = dir.sync_all();
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{address_from_public_key, auth::signing_bytes, AccountState, Transaction};
    use ed25519_dalek::{Signer, SigningKey};
    use std::{
        collections::BTreeMap,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn path() -> PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("fly-app-{}-{n}.bin", std::process::id()))
    }

    fn setup() -> (LedgerState, SigningKey, Vec<u8>) {
        let key = SigningKey::from_bytes(&[77; 32]);
        let public = key.verifying_key().to_bytes();
        let address = address_from_public_key(&public);
        let genesis = LedgerState {
            chain_id: "fly-app-test".into(),
            accounts: BTreeMap::from([(
                address.clone(),
                AccountState {
                    balance: 500,
                    nonce: 0,
                },
            )]),
            fee_pool: 0,
        };
        let tx = Transaction {
            chain_id: "fly-app-test".into(),
            from: address,
            to: "fly1receiver".into(),
            nonce: 0,
            amount: 20,
            fee: 1,
        };
        let signed = SignedTransaction {
            transaction: tx.clone(),
            public_key: public,
            signature: key.sign(&signing_bytes(&tx)).to_bytes(),
        };
        (genesis, key, postcard::to_allocvec(&signed).unwrap())
    }

    #[test]
    fn application_rejects_empty_or_oversized_genesis_chain_ids() {
        let path = path();
        let mut empty = LedgerState::new("");
        assert_eq!(
            DeterministicApplication::open(&path, empty.clone()).err(),
            Some(AppError::InvalidChainId)
        );
        empty.chain_id = "x".repeat(MAX_APPLICATION_CHAIN_ID_BYTES + 1);
        assert_eq!(
            DeterministicApplication::open(&path, empty).err(),
            Some(AppError::InvalidChainId)
        );
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn persisted_application_snapshot_is_private() {
        let path = path();
        let (genesis, _, _) = setup();
        let _app = DeterministicApplication::open(&path, genesis).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn staged_finalize_does_not_publish_until_commit_and_survives_restart() {
        let path = path();
        let (genesis, _, raw) = setup();
        let mut app = DeterministicApplication::open(&path, genesis.clone()).unwrap();
        let (root, results) = app.finalize_block(1, &[raw], 1_000_000).unwrap();
        assert_eq!(results[0].code, 0);
        assert_eq!(app.height(), 0);
        assert_eq!(app.state().state_root(), genesis.state_root());
        assert_eq!(app.commit().unwrap(), root);
        assert_eq!(app.height(), 1);
        let reopened =
            DeterministicApplication::open_verified(&path, genesis.clone(), 1, root).unwrap();
        assert_eq!(reopened.height(), 1);
        assert_eq!(reopened.app_hash(), root);
        assert!(matches!(
            DeterministicApplication::open_verified(&path, genesis, 0, root),
            Err(AppError::CommitmentMismatch)
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn proposal_filtering_and_validation_are_deterministic() {
        let path = path();
        let (genesis, _, raw) = setup();
        let app = DeterministicApplication::open(&path, genesis).unwrap();
        let selected = app
            .prepare_proposal(&[vec![0, 1, 2], raw.clone()], 1_000_000)
            .unwrap();
        assert_eq!(selected, vec![raw.clone()]);
        assert!(app.process_proposal(&selected, 1_000_000));
        assert!(!app.process_proposal(&[vec![0, 1, 2]], 1_000_000));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn oversized_transaction_is_rejected_before_decoding() {
        let path = path();
        let (genesis, _, _) = setup();
        let app = DeterministicApplication::open(&path, genesis.clone()).unwrap();
        let oversized = vec![0u8; MAX_SIGNED_TRANSACTION_BYTES + 1];
        assert_eq!(app.check_tx(&oversized), Err(AppError::TransactionTooLarge));
        assert!(app
            .prepare_proposal(std::slice::from_ref(&oversized), usize::MAX)
            .unwrap()
            .is_empty());
        assert!(!app.process_proposal(std::slice::from_ref(&oversized), usize::MAX));
        let mut app = app;
        let (_, results) = app.finalize_block(1, &[oversized], usize::MAX).unwrap();
        assert_eq!(results[0].code, 1);
        assert_eq!(results[0].log, "transaction too large");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn failed_transactions_have_stable_results_and_do_not_change_state() {
        let path = path();
        let (genesis, _, mut raw) = setup();
        raw[0] ^= 0xff;
        let mut app = DeterministicApplication::open(&path, genesis.clone()).unwrap();
        let before = app.app_hash();
        let (_, results) = app.finalize_block(1, &[raw], 1_000_000).unwrap();
        assert_ne!(results[0].code, 0);
        assert_eq!(app.commit().unwrap(), before);
        let _ = fs::remove_file(path);
    }
}
