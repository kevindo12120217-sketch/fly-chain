//! Minimal, deterministic core types for the FLY CHAIN prototype.
//!
//! This crate is intentionally small. It does not implement networking,
//! cryptography, transaction verification, block production, or consensus.

/// A block height in the chain.
pub type BlockHeight = u64;

/// Amounts are represented in the smallest FLY unit.
/// Decimal precision is intentionally not selected yet.
pub type Amount = u128;

/// A minimal account state placeholder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountState {
    /// Balance in the smallest FLY unit.
    pub balance: Amount,
    /// Next transaction nonce expected from this account.
    pub nonce: u64,
}

/// A minimal block header placeholder. Consensus and hashing rules
/// must be specified before this can be used on a network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockHeader {
    pub height: BlockHeight,
    pub parent_hash: [u8; 32],
    pub timestamp_unix_ms: u64,
}
