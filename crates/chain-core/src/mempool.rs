//! Bounded in-memory transaction pool for the FLY CHAIN prototype.
//!
//! Admission verifies Ed25519 signatures and executes against a private overlay
//! state, so duplicate/replayed nonces and overspending are rejected before a
//! transaction is advertised. This is a single-node mempool; it does not
//! implement gossip, fee markets, replacement-by-fee, persistence, or DoS policy.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::{LedgerState, SignedTransaction, TransactionError};

pub const DEFAULT_MAX_PENDING_TRANSACTIONS: usize = 10_000;
pub const MAX_ADDRESS_BYTES: usize = 128;
pub const MAX_CHAIN_ID_BYTES: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MempoolError {
    WrongChain,
    InvalidSignature,
    InvalidTransaction(TransactionError),
    DuplicateTransaction,
    PoolFull,
    OversizedField,
}

#[derive(Clone, Debug)]
pub struct Mempool {
    base_state: LedgerState,
    overlay_state: LedgerState,
    pending: BTreeMap<[u8; 32], SignedTransaction>,
    max_pending: usize,
}

impl Mempool {
    pub fn new(base_state: LedgerState) -> Self {
        Self::with_capacity(base_state, DEFAULT_MAX_PENDING_TRANSACTIONS)
    }

    pub fn with_capacity(base_state: LedgerState, max_pending: usize) -> Self {
        Self {
            overlay_state: base_state.clone(),
            base_state,
            pending: BTreeMap::new(),
            max_pending,
        }
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub fn base_state(&self) -> &LedgerState {
        &self.base_state
    }

    pub fn pending_state(&self) -> &LedgerState {
        &self.overlay_state
    }

    /// Stable transaction identifier commits to the signed payload.
    pub fn transaction_id(signed: &SignedTransaction) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(b"FLY_MEMPOOL_TXID_V1");
        hasher.update(crate::auth::signing_bytes(&signed.transaction));
        hasher.update(signed.public_key);
        hasher.update(signed.signature);
        hasher.finalize().into()
    }

    /// Verify and stage a transaction against all earlier pending transactions.
    /// The pool changes only if every check succeeds.
    pub fn submit(&mut self, signed: SignedTransaction) -> Result<[u8; 32], MempoolError> {
        let tx = &signed.transaction;
        if tx.chain_id != self.base_state.chain_id {
            return Err(MempoolError::WrongChain);
        }
        if tx.chain_id.len() > MAX_CHAIN_ID_BYTES
            || tx.from.len() > MAX_ADDRESS_BYTES
            || tx.to.len() > MAX_ADDRESS_BYTES
        {
            return Err(MempoolError::OversizedField);
        }
        signed
            .verify(&self.base_state.chain_id)
            .map_err(|_| MempoolError::InvalidSignature)?;

        let id = Self::transaction_id(&signed);
        if self.pending.contains_key(&id) {
            return Err(MempoolError::DuplicateTransaction);
        }
        if self.pending.len() >= self.max_pending {
            return Err(MempoolError::PoolFull);
        }

        let mut next_overlay = self.overlay_state.clone();
        next_overlay
            .apply_transaction(tx)
            .map_err(MempoolError::InvalidTransaction)?;

        self.pending.insert(id, signed);
        self.overlay_state = next_overlay;
        Ok(id)
    }

    /// Transactions are returned in deterministic sender/nonce/id order.
    /// This makes sequential nonces from one sender execute in order.
    pub fn ordered_transactions(&self) -> Vec<SignedTransaction> {
        let mut values: Vec<_> = self.pending.iter().collect();
        values.sort_by(|(id_a, a), (id_b, b)| {
            a.transaction
                .from
                .cmp(&b.transaction.from)
                .then(a.transaction.nonce.cmp(&b.transaction.nonce))
                .then(id_a.cmp(id_b))
        });
        values.into_iter().map(|(_, tx)| tx.clone()).collect()
    }

    /// Replace the base state after a block is committed and remove transactions
    /// included in that block. Remaining entries are replayed and invalid ones
    /// are evicted, including stale nonces and transactions no longer affordable.
    pub fn update_committed_state(
        &mut self,
        new_base_state: LedgerState,
        included_ids: &[[u8; 32]],
    ) {
        for id in included_ids {
            self.pending.remove(id);
        }
        self.base_state = new_base_state;
        self.rebuild_overlay();
    }

    /// Reconcile pending transactions after a reorg or state update.
    pub fn reset_base_state(&mut self, new_base_state: LedgerState) {
        self.base_state = new_base_state;
        self.rebuild_overlay();
    }

    fn rebuild_overlay(&mut self) {
        let old = std::mem::take(&mut self.pending);
        self.overlay_state = self.base_state.clone();
        for (_, signed) in old {
            if signed.verify(&self.base_state.chain_id).is_err() {
                continue;
            }
            let mut next = self.overlay_state.clone();
            if next.apply_transaction(&signed.transaction).is_ok() {
                let id = Self::transaction_id(&signed);
                self.pending.insert(id, signed);
                self.overlay_state = next;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{address_from_public_key, AccountState, Transaction};
    use ed25519_dalek::{Signer, SigningKey};

    fn setup(capacity: usize) -> (Mempool, SigningKey) {
        let key = SigningKey::from_bytes(&[17u8; 32]);
        let address = address_from_public_key(&key.verifying_key().to_bytes());
        let mut state = LedgerState::new("fly-mempool-test");
        state.accounts.insert(
            address,
            AccountState {
                balance: 1_000,
                nonce: 0,
            },
        );
        (Mempool::with_capacity(state, capacity), key)
    }

    fn signed(key: &SigningKey, nonce: u64, amount: u128) -> SignedTransaction {
        let tx = Transaction {
            chain_id: "fly-mempool-test".into(),
            from: address_from_public_key(&key.verifying_key().to_bytes()),
            to: "fly1receiver".into(),
            nonce,
            amount,
            fee: 1,
        };
        SignedTransaction {
            transaction: tx.clone(),
            public_key: key.verifying_key().to_bytes(),
            signature: key.sign(&crate::auth::signing_bytes(&tx)).to_bytes(),
        }
    }

    #[test]
    fn accepts_valid_transaction_and_updates_overlay() {
        let (mut pool, key) = setup(10);
        pool.submit(signed(&key, 0, 100)).unwrap();
        assert_eq!(pool.len(), 1);
        assert_eq!(
            pool.pending_state()
                .accounts
                .values()
                .next()
                .unwrap()
                .balance,
            899
        );
    }

    #[test]
    fn rejects_duplicate_submission() {
        let (mut pool, key) = setup(10);
        let tx = signed(&key, 0, 100);
        pool.submit(tx.clone()).unwrap();
        assert_eq!(pool.submit(tx), Err(MempoolError::DuplicateTransaction));
    }

    #[test]
    fn rejects_replayed_or_out_of_order_nonce() {
        let (mut pool, key) = setup(10);
        pool.submit(signed(&key, 0, 100)).unwrap();
        assert!(matches!(
            pool.submit(signed(&key, 0, 50)),
            Err(MempoolError::InvalidTransaction(
                TransactionError::IncorrectNonce
            ))
        ));
        assert!(matches!(
            pool.submit(signed(&key, 2, 50)),
            Err(MempoolError::InvalidTransaction(
                TransactionError::IncorrectNonce
            ))
        ));
    }

    #[test]
    fn rejects_overspending_against_pending_overlay() {
        let (mut pool, key) = setup(10);
        pool.submit(signed(&key, 0, 900)).unwrap();
        assert!(matches!(
            pool.submit(signed(&key, 1, 100)),
            Err(MempoolError::InvalidTransaction(
                TransactionError::InsufficientFunds
            ))
        ));
    }

    #[test]
    fn rejects_bad_signature() {
        let (mut pool, key) = setup(10);
        let mut tx = signed(&key, 0, 100);
        tx.transaction.amount += 1;
        assert_eq!(pool.submit(tx), Err(MempoolError::InvalidSignature));
        assert!(pool.is_empty());
    }

    #[test]
    fn enforces_capacity() {
        let (mut pool, key) = setup(1);
        pool.submit(signed(&key, 0, 10)).unwrap();
        assert_eq!(
            pool.submit(signed(&key, 1, 10)),
            Err(MempoolError::PoolFull)
        );
    }

    #[test]
    fn committed_block_removes_included_and_rebuilds_remaining() {
        let (mut pool, key) = setup(10);
        let first = signed(&key, 0, 10);
        let second = signed(&key, 1, 10);
        let first_id = pool.submit(first).unwrap();
        pool.submit(second).unwrap();
        let mut committed = pool.base_state().clone();
        committed
            .apply_transaction(&signed(&key, 0, 10).transaction)
            .unwrap();
        pool.update_committed_state(committed, &[first_id]);
        assert_eq!(pool.len(), 1);
        assert_eq!(
            pool.pending_state().accounts.values().next().unwrap().nonce,
            2
        );
    }

    #[test]
    fn reset_evicts_transactions_invalidated_by_reorg() {
        let (mut pool, key) = setup(10);
        pool.submit(signed(&key, 0, 10)).unwrap();
        let mut changed = pool.base_state().clone();
        let account = changed.accounts.values_mut().next().unwrap();
        account.nonce = 1;
        pool.reset_base_state(changed);
        assert!(pool.is_empty());
    }
}
