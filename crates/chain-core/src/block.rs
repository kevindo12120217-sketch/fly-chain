//! Hash-linked block execution and certified-block verification.
//!
//! Blocks commit to deterministic post-execution state and transaction
//! signatures are checked before execution. Persistent storage and authenticated
//! TLS P2P serving/syncing are implemented in separate modules. This crate does
//! not provide a live BFT consensus engine or block producer; hash linking and
//! static quorum-certificate verification alone do not establish production
//! consensus security. Do not use this prototype for real assets.

use sha2::{Digest, Sha256};

use crate::{
    AuthenticationError, BlockHeight, CertifiedBlock, ConsensusError, LedgerState, SignedBlock,
    Transaction, TransactionError, ValidatorSet,
};

pub type BlockHash = [u8; 32];

/// Upper bound applied before transaction authentication or state execution.
pub const MAX_TRANSACTIONS_PER_BLOCK: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlockHeader {
    pub chain_id: String,
    pub height: BlockHeight,
    pub parent_hash: BlockHash,
    pub timestamp_unix_ms: u64,
    /// SHA-256 commitment to the post-execution ledger state.
    pub state_root: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
}

impl Block {
    pub fn genesis(chain_id: impl Into<String>) -> Self {
        Self {
            header: BlockHeader {
                chain_id: chain_id.into(),
                height: 0,
                parent_hash: [0; 32],
                timestamp_unix_ms: 0,
                state_root: [0; 32],
            },
            transactions: Vec::new(),
        }
    }

    pub fn new(
        chain_id: impl Into<String>,
        height: BlockHeight,
        parent_hash: BlockHash,
        timestamp_unix_ms: u64,
        transactions: Vec<Transaction>,
    ) -> Self {
        Self::new_with_state_root(
            chain_id,
            height,
            parent_hash,
            timestamp_unix_ms,
            transactions,
            [0; 32],
        )
    }

    pub fn new_with_state_root(
        chain_id: impl Into<String>,
        height: BlockHeight,
        parent_hash: BlockHash,
        timestamp_unix_ms: u64,
        transactions: Vec<Transaction>,
        state_root: [u8; 32],
    ) -> Self {
        Self {
            header: BlockHeader {
                chain_id: chain_id.into(),
                height,
                parent_hash,
                timestamp_unix_ms,
                state_root,
            },
            transactions,
        }
    }

    /// Hashes an explicit, versioned, length-prefixed encoding.
    /// This avoids relying on platform-dependent debug or map formatting.
    pub fn hash(&self) -> BlockHash {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"FLY_BLOCK_V2");
        put_bytes(&mut bytes, self.header.chain_id.as_bytes());
        bytes.extend_from_slice(&self.header.height.to_le_bytes());
        bytes.extend_from_slice(&self.header.parent_hash);
        bytes.extend_from_slice(&self.header.timestamp_unix_ms.to_le_bytes());
        bytes.extend_from_slice(&self.header.state_root);
        bytes.extend_from_slice(&(self.transactions.len() as u64).to_le_bytes());

        for tx in &self.transactions {
            put_bytes(&mut bytes, tx.chain_id.as_bytes());
            put_bytes(&mut bytes, tx.from.as_bytes());
            put_bytes(&mut bytes, tx.to.as_bytes());
            bytes.extend_from_slice(&tx.nonce.to_le_bytes());
            bytes.extend_from_slice(&tx.amount.to_le_bytes());
            bytes.extend_from_slice(&tx.fee.to_le_bytes());
        }

        let digest = Sha256::digest(&bytes);
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&digest);
        hash
    }
}

fn put_bytes(output: &mut Vec<u8>, value: &[u8]) {
    output.extend_from_slice(&(value.len() as u64).to_le_bytes());
    output.extend_from_slice(value);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockError {
    WrongChain,
    InvalidHeight,
    TooManyTransactions,
    InvalidParentHash,
    TimestampRegression,
    StateRootMismatch,
    InvalidTransaction(TransactionError),
    InvalidAuthentication(AuthenticationError),
    InvalidConsensus(ConsensusError),
}

#[derive(Clone, Debug)]
pub struct Chain {
    state: LedgerState,
    blocks: Vec<Block>,
}

impl Chain {
    pub fn new(chain_id: impl Into<String>) -> Self {
        Self::from_genesis_state(LedgerState::new(chain_id))
    }

    /// Creates a deterministic local chain from an explicitly supplied
    /// genesis state. Production genesis allocation rules are not defined here.
    pub fn from_genesis_state(state: LedgerState) -> Self {
        let mut genesis = Block::genesis(state.chain_id.clone());
        genesis.header.state_root = state.state_root();
        Self {
            state,
            blocks: vec![genesis],
        }
    }

    pub fn state(&self) -> &LedgerState {
        &self.state
    }

    pub fn height(&self) -> BlockHeight {
        self.blocks
            .last()
            .map(|block| block.header.height)
            .unwrap_or(0)
    }

    pub fn tip_hash(&self) -> BlockHash {
        self.blocks.last().map(Block::hash).unwrap_or([0; 32])
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Builds a block with the deterministic post-execution state commitment.
    pub fn build_block(
        &self,
        timestamp_unix_ms: u64,
        transactions: Vec<Transaction>,
    ) -> Result<Block, BlockError> {
        if transactions.len() > MAX_TRANSACTIONS_PER_BLOCK {
            return Err(BlockError::TooManyTransactions);
        }
        let mut next_state = self.state.clone();
        for tx in &transactions {
            next_state
                .apply_transaction(tx)
                .map_err(BlockError::InvalidTransaction)?;
        }
        Ok(Block::new_with_state_root(
            self.state.chain_id.clone(),
            self.height()
                .checked_add(1)
                .ok_or(BlockError::InvalidHeight)?,
            self.tip_hash(),
            timestamp_unix_ms,
            transactions,
            next_state.state_root(),
        ))
    }

    /// Internal execution helper for already authenticated transactions.
    /// Not exposed as a public commit API; production callers must use the
    /// certified-block path below.
    fn append_signed_block(&mut self, signed_block: SignedBlock) -> Result<BlockHash, BlockError> {
        if signed_block.block.transactions.len() > MAX_TRANSACTIONS_PER_BLOCK {
            return Err(BlockError::TooManyTransactions);
        }
        signed_block
            .verify(&self.state.chain_id)
            .map_err(BlockError::InvalidAuthentication)?;
        self.append_block(signed_block.block)
    }

    /// Verifies a >2/3 validator certificate and all transaction signatures
    /// before applying a block. The validator set is static and supplied by the
    /// caller; this method does not implement networking or a full BFT protocol.
    pub fn append_certified_block(
        &mut self,
        certified: CertifiedBlock,
        validators: &ValidatorSet,
    ) -> Result<BlockHash, BlockError> {
        if certified.signed_block.block.transactions.len() > MAX_TRANSACTIONS_PER_BLOCK {
            return Err(BlockError::TooManyTransactions);
        }
        certified
            .verify(&self.state.chain_id, validators)
            .map_err(BlockError::InvalidConsensus)?;
        self.append_signed_block(certified.signed_block)
    }

    /// Internal deterministic state-transition helper. It deliberately is not
    /// public: callers outside this crate must not advance a chain without a
    /// validator certificate. Use append_certified_block for certified commits.
    fn append_block(&mut self, block: Block) -> Result<BlockHash, BlockError> {
        if block.transactions.len() > MAX_TRANSACTIONS_PER_BLOCK {
            return Err(BlockError::TooManyTransactions);
        }
        let tip = self.blocks.last().expect("chain always has genesis");
        if block.header.chain_id != self.state.chain_id {
            return Err(BlockError::WrongChain);
        }
        if block.header.height
            != tip
                .header
                .height
                .checked_add(1)
                .ok_or(BlockError::InvalidHeight)?
        {
            return Err(BlockError::InvalidHeight);
        }
        if block.header.parent_hash != tip.hash() {
            return Err(BlockError::InvalidParentHash);
        }
        if block.header.timestamp_unix_ms < tip.header.timestamp_unix_ms {
            return Err(BlockError::TimestampRegression);
        }

        let mut next_state = self.state.clone();
        for tx in &block.transactions {
            next_state
                .apply_transaction(tx)
                .map_err(BlockError::InvalidTransaction)?;
        }

        if block.header.state_root != next_state.state_root() {
            return Err(BlockError::StateRootMismatch);
        }

        let hash = block.hash();
        self.state = next_state;
        self.blocks.push(block);
        Ok(hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AccountState, Amount};

    fn funded_chain() -> Chain {
        let mut state = LedgerState::new("fly-test-1");
        state.accounts.insert(
            "alice".into(),
            AccountState {
                balance: 100,
                nonce: 0,
            },
        );
        Chain::from_genesis_state(state)
    }

    fn payment(nonce: u64) -> Transaction {
        Transaction {
            chain_id: "fly-test-1".into(),
            from: "alice".into(),
            to: "bob".into(),
            nonce,
            amount: 25,
            fee: 1,
        }
    }

    fn next_block(chain: &Chain, txs: Vec<Transaction>) -> Block {
        chain.build_block(1_000, txs).unwrap()
    }

    #[test]
    fn block_hash_is_deterministic() {
        let chain = funded_chain();
        let block = next_block(&chain, vec![payment(0)]);
        assert_eq!(block.hash(), block.clone().hash());
    }

    #[test]
    fn block_hash_commits_to_state_root() {
        let chain = funded_chain();
        let first = next_block(&chain, vec![payment(0)]);
        let mut second = first.clone();
        second.header.state_root[0] ^= 1;
        assert_ne!(first.hash(), second.hash());
    }

    #[test]
    fn block_hash_commits_to_transaction_contents() {
        let chain = funded_chain();
        let first = next_block(&chain, vec![payment(0)]);
        let mut changed_tx = payment(0);
        changed_tx.amount = 26 as Amount;
        let second = next_block(&chain, vec![changed_tx]);
        assert_ne!(first.hash(), second.hash());
    }

    #[test]
    fn valid_block_applies_and_links_to_parent() {
        let mut chain = funded_chain();
        let block = next_block(&chain, vec![payment(0)]);
        let expected_hash = block.hash();
        assert_eq!(chain.append_block(block), Ok(expected_hash));
        assert_eq!(chain.height(), 1);
        assert_eq!(chain.tip_hash(), expected_hash);
        assert_eq!(chain.state().accounts["alice"].balance, 74);
        assert_eq!(chain.state().accounts["bob"].balance, 25);
    }

    #[test]
    fn block_commits_to_post_execution_state_root() {
        let mut chain = funded_chain();
        let block = next_block(&chain, vec![payment(0)]);
        let expected_root = {
            let mut state = chain.state().clone();
            state.apply_transaction(&payment(0)).unwrap();
            state.state_root()
        };
        assert_eq!(block.header.state_root, expected_root);
        chain.append_block(block).unwrap();
        assert_eq!(
            chain.blocks().last().unwrap().header.state_root,
            chain.state().state_root()
        );
    }

    #[test]
    fn incorrect_state_root_rejects_block_atomically() {
        let mut chain = funded_chain();
        let before = chain.state().clone();
        let mut block = next_block(&chain, vec![payment(0)]);
        block.header.state_root[0] ^= 1;
        assert_eq!(
            chain.append_block(block),
            Err(BlockError::StateRootMismatch)
        );
        assert_eq!(*chain.state(), before);
        assert_eq!(chain.height(), 0);
    }

    #[test]
    fn invalid_transaction_rejects_entire_block_atomically() {
        let mut chain = funded_chain();
        let before_state = chain.state().clone();
        let before_hash = chain.tip_hash();
        let mut invalid = payment(4);
        invalid.nonce = 9;
        let block = Block::new(
            "fly-test-1",
            1,
            chain.tip_hash(),
            1_000,
            vec![payment(0), invalid],
        );
        assert!(matches!(
            chain.append_block(block),
            Err(BlockError::InvalidTransaction(_))
        ));
        assert_eq!(*chain.state(), before_state);
        assert_eq!(chain.tip_hash(), before_hash);
        assert_eq!(chain.height(), 0);
    }

    #[test]
    fn wrong_parent_is_rejected() {
        let mut chain = funded_chain();
        let mut block = next_block(&chain, vec![payment(0)]);
        block.header.parent_hash = [7; 32];
        assert_eq!(
            chain.append_block(block),
            Err(BlockError::InvalidParentHash)
        );
        assert_eq!(chain.height(), 0);
    }

    #[test]
    fn wrong_height_is_rejected() {
        let mut chain = funded_chain();
        let mut block = next_block(&chain, vec![payment(0)]);
        block.header.height = 2;
        assert_eq!(chain.append_block(block), Err(BlockError::InvalidHeight));
    }

    #[test]
    fn wrong_chain_is_rejected() {
        let mut chain = funded_chain();
        let mut block = next_block(&chain, vec![payment(0)]);
        block.header.chain_id = "other-chain".into();
        assert_eq!(chain.append_block(block), Err(BlockError::WrongChain));
    }

    #[test]
    fn authenticated_block_requires_valid_sender_signature() {
        use crate::{address_from_public_key, SignedTransaction};
        use ed25519_dalek::{Signer, SigningKey};

        let key = SigningKey::from_bytes(&[9u8; 32]);
        let public_key = key.verifying_key().to_bytes();
        let sender = address_from_public_key(&public_key);
        let mut state = LedgerState::new("fly-test-1");
        state.accounts.insert(
            sender.clone(),
            AccountState {
                balance: 50,
                nonce: 0,
            },
        );
        let mut chain = Chain::from_genesis_state(state);
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: sender,
            to: "fly1receiver".into(),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        let signature = key.sign(&crate::auth::signing_bytes(&tx)).to_bytes();
        let signed_tx = SignedTransaction {
            transaction: tx.clone(),
            public_key,
            signature,
        };
        let block = chain.build_block(1_000, vec![tx]).unwrap();
        let signed_block = SignedBlock {
            block,
            signed_transactions: vec![signed_tx],
        };

        assert!(chain.append_signed_block(signed_block).is_ok());
        assert_eq!(chain.height(), 1);
    }

    #[test]
    fn tampered_authenticated_block_is_rejected_atomically() {
        use crate::{address_from_public_key, SignedTransaction};
        use ed25519_dalek::{Signer, SigningKey};

        let key = SigningKey::from_bytes(&[11u8; 32]);
        let public_key = key.verifying_key().to_bytes();
        let sender = address_from_public_key(&public_key);
        let mut state = LedgerState::new("fly-test-1");
        state.accounts.insert(
            sender.clone(),
            AccountState {
                balance: 50,
                nonce: 0,
            },
        );
        let mut chain = Chain::from_genesis_state(state);
        let tx = Transaction {
            chain_id: "fly-test-1".into(),
            from: sender,
            to: "fly1receiver".into(),
            nonce: 0,
            amount: 10,
            fee: 1,
        };
        let signature = key.sign(&crate::auth::signing_bytes(&tx)).to_bytes();
        let signed_tx = SignedTransaction {
            transaction: tx.clone(),
            public_key,
            signature,
        };
        let mut altered_tx = tx;
        altered_tx.amount = 12;
        let block = chain.build_block(1_000, vec![altered_tx]).unwrap();
        let signed_block = SignedBlock {
            block,
            signed_transactions: vec![signed_tx],
        };
        let before = chain.state().clone();

        assert!(matches!(
            chain.append_signed_block(signed_block),
            Err(BlockError::InvalidAuthentication(_))
        ));
        assert_eq!(*chain.state(), before);
        assert_eq!(chain.height(), 0);
    }

    #[test]
    fn oversized_block_is_rejected_before_execution() {
        let mut chain = funded_chain();
        let before_state = chain.state().clone();
        let transactions = vec![payment(0); MAX_TRANSACTIONS_PER_BLOCK + 1];
        let block = Block::new("fly-test-1", 1, chain.tip_hash(), 1_000, transactions);
        assert_eq!(
            chain.append_block(block),
            Err(BlockError::TooManyTransactions)
        );
        assert_eq!(*chain.state(), before_state);
        assert_eq!(chain.height(), 0);
    }

    #[test]
    fn timestamp_cannot_move_backwards() {
        let mut chain = funded_chain();
        let first = next_block(&chain, vec![payment(0)]);
        chain.append_block(first).unwrap();
        let second = chain.build_block(999, vec![payment(1)]).unwrap();
        assert_eq!(
            chain.append_block(second),
            Err(BlockError::TimestampRegression)
        );
    }
}
