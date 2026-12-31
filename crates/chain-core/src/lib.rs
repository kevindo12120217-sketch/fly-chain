//! FLY CHAIN research prototype: deterministic ledger, signed transactions,
//! certified-block verification, persistent replay, and authenticated TLS P2P.
//!
//! The node runtime currently supports serving and syncing certified blocks
//! between configured peers. It does not implement live BFT block production,
//! transaction submission over P2P, production key custody, privacy proofs, or
//! rollback-resistant storage. Do not use this prototype for real assets.

pub mod application;
pub mod auth;
pub mod block;
pub mod consensus;
pub mod mempool;
pub mod node_runtime;
pub mod p2p;
pub mod peer_manager;
pub mod recovery;
pub mod stablecoin;
pub mod storage;
pub mod sync;
pub mod tcp_transport;
pub mod tls_transport;
pub mod token;
pub mod validator_safety;

pub use application::{
    AppError, DeterministicApplication, TxExecutionResult, MAX_PROPOSAL_TRANSACTIONS,
};
pub use auth::{address_from_public_key, AuthenticationError, SignedBlock, SignedTransaction};
pub use block::{Block, BlockError, BlockHash, BlockHeader, Chain};
pub use consensus::{CertifiedBlock, ConsensusError, ValidatorSet, ValidatorSignature};
pub use mempool::{Mempool, MempoolError};
pub use node_runtime::{
    open_shared_store, run_tls_p2p_listener, run_tls_p2p_listener_until, spawn_background_sync,
    sync_once_from_tls_peer, BackgroundSyncConfig, BackgroundSyncHandle, NodeRuntimeError,
    SharedStore,
};
pub use p2p::{P2pError, PeerMessage};
pub use peer_manager::{PeerManager, PeerManagerError, PeerRecord, DEFAULT_MAX_PEERS};
pub use recovery::{
    ContainmentProposal, Incident, IncidentStatus, PersistentRecoveryRegistry, RecoveryCouncil,
    RecoveryCouncilSignature, RecoveryError, RecoveryEvent, RecoveryEventKind, RecoveryProposal,
    RecoveryRegistry, RecoveryStorageError,
};
pub use storage::{PersistentChain, StorageError};
pub use sync::{sync_once, SyncError};
pub use tcp_transport::{
    handshake as tcp_handshake, read_message as read_tcp_message,
    write_message as write_tcp_message, TcpTransportError,
};
pub use tls_transport::{
    accept_tls, accept_tls_for_validator, connect_tls, connect_tls_for_validator,
    exchange_tls_hello, mutual_tls_client_config, mutual_tls_server_config, server_name,
};
pub use validator_safety::{
    vote_signing_bytes, PersistedVote, ValidatorSafetyError, ValidatorSafetyStore, VoteStep,
};

use std::collections::BTreeMap;

pub type BlockHeight = u64;
pub type Amount = u128;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AccountState {
    pub balance: Amount,
    pub nonce: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Transaction {
    pub chain_id: String,
    pub from: String,
    pub to: String,
    pub nonce: u64,
    pub amount: Amount,
    pub fee: Amount,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LedgerState {
    pub chain_id: String,
    pub accounts: BTreeMap<String, AccountState>,
    pub fee_pool: Amount,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionError {
    WrongChain,
    EmptyAddress,
    ZeroAmount,
    UnknownSender,
    IncorrectNonce,
    InsufficientFunds,
    ArithmeticOverflow,
}

impl LedgerState {
    pub fn new(chain_id: impl Into<String>) -> Self {
        Self {
            chain_id: chain_id.into(),
            accounts: BTreeMap::new(),
            fee_pool: 0,
        }
    }

    /// Applies basic state rules atomically. This does not authenticate the transaction.
    pub fn apply_transaction(&mut self, tx: &Transaction) -> Result<(), TransactionError> {
        if tx.chain_id != self.chain_id {
            return Err(TransactionError::WrongChain);
        }
        if tx.from.is_empty() || tx.to.is_empty() {
            return Err(TransactionError::EmptyAddress);
        }
        if tx.amount == 0 {
            return Err(TransactionError::ZeroAmount);
        }
        let sender = self
            .accounts
            .get(&tx.from)
            .ok_or(TransactionError::UnknownSender)?;
        if sender.nonce != tx.nonce {
            return Err(TransactionError::IncorrectNonce);
        }
        // A self-transfer does not credit another account or consume the
        // transfer amount; only its fee reduces the sender's balance.
        let total_cost = if tx.from == tx.to {
            tx.fee
        } else {
            tx.amount
                .checked_add(tx.fee)
                .ok_or(TransactionError::ArithmeticOverflow)?
        };
        if sender.balance < total_cost {
            return Err(TransactionError::InsufficientFunds);
        }
        let next_nonce = sender
            .nonce
            .checked_add(1)
            .ok_or(TransactionError::ArithmeticOverflow)?;
        let next_fee_pool = self
            .fee_pool
            .checked_add(tx.fee)
            .ok_or(TransactionError::ArithmeticOverflow)?;
        let mut next = self.clone();
        next.fee_pool = next_fee_pool;
        if tx.from == tx.to {
            let account = next
                .accounts
                .get_mut(&tx.from)
                .ok_or(TransactionError::UnknownSender)?;
            account.balance = account
                .balance
                .checked_sub(tx.fee)
                .ok_or(TransactionError::ArithmeticOverflow)?;
            account.nonce = next_nonce;
        } else {
            let new_sender_balance = sender.balance - total_cost;
            let receiver_balance = next.accounts.get(&tx.to).map(|a| a.balance).unwrap_or(0);
            let new_receiver_balance = receiver_balance
                .checked_add(tx.amount)
                .ok_or(TransactionError::ArithmeticOverflow)?;
            let receiver_nonce = next.accounts.get(&tx.to).map(|a| a.nonce).unwrap_or(0);
            next.accounts.insert(
                tx.from.clone(),
                AccountState {
                    balance: new_sender_balance,
                    nonce: next_nonce,
                },
            );
            next.accounts.insert(
                tx.to.clone(),
                AccountState {
                    balance: new_receiver_balance,
                    nonce: receiver_nonce,
                },
            );
        }
        *self = next;
        Ok(())
    }
    /// Computes a deterministic commitment to this ledger snapshot.
    ///
    /// This is a state fingerprint for tooling and future block state-root
    /// integration. Block headers commit to this value and block hashes cover it.
    pub fn state_root(&self) -> [u8; 32] {
        use sha2::{Digest, Sha256};

        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"FLY_LEDGER_STATE_V1");
        bytes.extend_from_slice(&(self.chain_id.len() as u64).to_le_bytes());
        bytes.extend_from_slice(self.chain_id.as_bytes());
        bytes.extend_from_slice(&self.fee_pool.to_le_bytes());
        bytes.extend_from_slice(&(self.accounts.len() as u64).to_le_bytes());

        for (address, account) in &self.accounts {
            bytes.extend_from_slice(&(address.len() as u64).to_le_bytes());
            bytes.extend_from_slice(address.as_bytes());
            bytes.extend_from_slice(&account.balance.to_le_bytes());
            bytes.extend_from_slice(&account.nonce.to_le_bytes());
        }

        Sha256::digest(&bytes).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn funded() -> LedgerState {
        let mut s = LedgerState::new("fly-test-1");
        s.accounts.insert(
            "alice".into(),
            AccountState {
                balance: 100,
                nonce: 0,
            },
        );
        s
    }
    fn tx(from: &str, to: &str, amount: Amount, fee: Amount, nonce: u64) -> Transaction {
        Transaction {
            chain_id: "fly-test-1".into(),
            from: from.into(),
            to: to.into(),
            nonce,
            amount,
            fee,
        }
    }

    #[test]
    fn ledger_state_root_is_deterministic_and_order_independent() {
        let mut first = LedgerState::new("fly-test-1");
        first.accounts.insert(
            "bob".into(),
            AccountState {
                balance: 20,
                nonce: 3,
            },
        );
        first.accounts.insert(
            "alice".into(),
            AccountState {
                balance: 10,
                nonce: 2,
            },
        );

        let mut second = LedgerState::new("fly-test-1");
        second.accounts.insert(
            "alice".into(),
            AccountState {
                balance: 10,
                nonce: 2,
            },
        );
        second.accounts.insert(
            "bob".into(),
            AccountState {
                balance: 20,
                nonce: 3,
            },
        );

        assert_eq!(first.state_root(), second.state_root());
        assert_eq!(first.state_root(), first.state_root());
    }

    #[test]
    fn ledger_state_root_changes_when_any_committed_field_changes() {
        let original = funded();
        let root = original.state_root();

        let mut changed_balance = original.clone();
        changed_balance.accounts.get_mut("alice").unwrap().balance += 1;
        assert_ne!(root, changed_balance.state_root());

        let mut changed_nonce = original.clone();
        changed_nonce.accounts.get_mut("alice").unwrap().nonce += 1;
        assert_ne!(root, changed_nonce.state_root());

        let mut changed_fee_pool = original.clone();
        changed_fee_pool.fee_pool += 1;
        assert_ne!(root, changed_fee_pool.state_root());

        let mut changed_chain = original;
        changed_chain.chain_id = "another-chain".into();
        assert_ne!(root, changed_chain.state_root());
    }

    #[test]
    fn transfer_and_fee() {
        let mut s = funded();
        s.apply_transaction(&tx("alice", "bob", 30, 2, 0)).unwrap();
        assert_eq!(s.accounts["alice"].balance, 68);
        assert_eq!(s.accounts["bob"].balance, 30);
        assert_eq!(s.fee_pool, 2);
    }
    #[test]
    fn wrong_chain_is_atomic() {
        let mut s = funded();
        let before = s.clone();
        let mut t = tx("alice", "bob", 10, 1, 0);
        t.chain_id = "wrong".into();
        assert_eq!(s.apply_transaction(&t), Err(TransactionError::WrongChain));
        assert_eq!(s, before);
    }
    #[test]
    fn replayed_nonce_rejected() {
        let mut s = funded();
        s.apply_transaction(&tx("alice", "bob", 10, 1, 0)).unwrap();
        let before = s.clone();
        assert_eq!(
            s.apply_transaction(&tx("alice", "bob", 10, 1, 0)),
            Err(TransactionError::IncorrectNonce)
        );
        assert_eq!(s, before);
    }
    #[test]
    fn insufficient_funds_is_atomic() {
        let mut s = funded();
        let before = s.clone();
        assert_eq!(
            s.apply_transaction(&tx("alice", "bob", 100, 1, 0)),
            Err(TransactionError::InsufficientFunds)
        );
        assert_eq!(s, before);
    }
    #[test]
    fn receiver_overflow_is_atomic() {
        let mut s = funded();
        s.accounts.insert(
            "bob".into(),
            AccountState {
                balance: Amount::MAX,
                nonce: 0,
            },
        );
        let before = s.clone();
        assert_eq!(
            s.apply_transaction(&tx("alice", "bob", 1, 0, 0)),
            Err(TransactionError::ArithmeticOverflow)
        );
        assert_eq!(s, before);
    }
    #[test]
    fn self_transfer_deducts_fee_only() {
        let mut s = funded();
        s.apply_transaction(&tx("alice", "alice", 20, 3, 0))
            .unwrap();
        assert_eq!(s.accounts["alice"].balance, 97);
        assert_eq!(s.accounts["alice"].nonce, 1);
    }
    #[test]
    fn self_transfer_only_requires_fee_balance() {
        let mut s = LedgerState::new("fly-test-1");
        s.accounts.insert(
            "alice".into(),
            AccountState {
                balance: 3,
                nonce: 0,
            },
        );
        s.apply_transaction(&tx("alice", "alice", 100, 3, 0))
            .unwrap();
        assert_eq!(s.accounts["alice"].balance, 0);
        assert_eq!(s.accounts["alice"].nonce, 1);
        assert_eq!(s.fee_pool, 3);
    }

    #[test]
    fn zero_amount_rejected() {
        let mut s = funded();
        assert_eq!(
            s.apply_transaction(&tx("alice", "bob", 0, 0, 0)),
            Err(TransactionError::ZeroAmount)
        );
    }
}
