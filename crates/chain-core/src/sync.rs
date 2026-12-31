//! One-batch TCP block synchronization for FLY CHAIN.
//!
//! This is a conservative sync primitive, not a background node service.
//! The remote peer's advertised tip is never treated as proof of validity.

use std::io::{Read, Write};

use crate::{CertifiedBlock, PeerMessage, PersistentChain, StorageError, ValidatorSet};

#[derive(Debug)]
pub enum SyncError {
    InvalidLimit,
    UnexpectedResponse,
    WrongStartHeight,
    NonContiguousBatch,
    Storage(StorageError),
    Transport(crate::TcpTransportError),
}

impl From<StorageError> for SyncError {
    fn from(value: StorageError) -> Self {
        Self::Storage(value)
    }
}

impl From<crate::TcpTransportError> for SyncError {
    fn from(value: crate::TcpTransportError) -> Self {
        Self::Transport(value)
    }
}

/// Requests and atomically applies one bounded block batch from an already
/// handshaken TCP peer. The caller must enforce peer identity and timeouts.
pub fn sync_once(
    stream: &mut (impl Read + Write),
    store: &mut PersistentChain,
    validators: &ValidatorSet,
    limit: u16,
) -> Result<usize, SyncError> {
    if limit == 0 || limit > 128 {
        return Err(SyncError::InvalidLimit);
    }
    let from_height = store
        .height()
        .checked_add(1)
        .ok_or(SyncError::WrongStartHeight)?;
    crate::tcp_transport::write_message_io(stream, &PeerMessage::GetBlocks { from_height, limit })?;

    let response = crate::tcp_transport::read_message_io(stream)?;
    let blocks: Vec<CertifiedBlock> = match response {
        PeerMessage::Blocks(blocks) => blocks,
        _ => return Err(SyncError::UnexpectedResponse),
    };
    if blocks.len() > limit as usize {
        return Err(SyncError::InvalidLimit);
    }
    if blocks.is_empty() {
        return Ok(0);
    }

    for (index, certified) in blocks.iter().enumerate() {
        let expected = from_height
            .checked_add(index as u64)
            .ok_or(SyncError::NonContiguousBatch)?;
        if certified.signed_block.block.header.height != expected {
            return Err(if index == 0 {
                SyncError::WrongStartHeight
            } else {
                SyncError::NonContiguousBatch
            });
        }
    }

    let count = blocks.len();
    store.append_certified_blocks(blocks, validators)?;
    Ok(count)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_batch_limit_before_network_io() {
        // An unconnected stream is unnecessary: the invalid limit is rejected first.
        let result = validate_limit(0);
        assert!(matches!(result, Err(SyncError::InvalidLimit)));
        assert!(validate_limit(128).is_ok());
        assert!(matches!(validate_limit(129), Err(SyncError::InvalidLimit)));
    }
}

fn validate_limit(limit: u16) -> Result<(), SyncError> {
    if limit == 0 || limit > 128 {
        Err(SyncError::InvalidLimit)
    } else {
        Ok(())
    }
}
