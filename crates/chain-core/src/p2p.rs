//! Versioned, bounded P2P wire messages for FLY CHAIN.
//!
//! This module defines serialization and framing only. It does not open sockets,
//! authenticate peer identities, encrypt transport, or implement gossip/sync.

use serde::{Deserialize, Serialize};

use crate::{CertifiedBlock, SignedTransaction};

pub const P2P_PROTOCOL_VERSION: u16 = 2;
pub const MAX_FRAME_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_BLOCKS_PER_RESPONSE: usize = 128;
pub const MAX_CHAIN_ID_BYTES: usize = 64;

const FRAME_MAGIC: &[u8; 4] = b"FLYP";
const FRAME_HEADER_BYTES: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PeerMessage {
    Hello {
        protocol_version: u16,
        chain_id: String,
        best_height: u64,
        tip_hash: [u8; 32],
    },
    Ping {
        nonce: u64,
    },
    Pong {
        nonce: u64,
    },
    Transaction(SignedTransaction),
    CertifiedBlock(CertifiedBlock),
    GetBlocks {
        from_height: u64,
        limit: u16,
    },
    Blocks(Vec<CertifiedBlock>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum P2pError {
    FrameTooLarge,
    InvalidMagic,
    UnsupportedVersion(u16),
    LengthMismatch,
    Encoding,
    InvalidMessage,
}

impl PeerMessage {
    /// Encode a message as magic + version + payload length + bounded payload.
    pub fn encode_frame(&self) -> Result<Vec<u8>, P2pError> {
        self.validate()?;
        let payload = postcard::to_allocvec(self).map_err(|_| P2pError::Encoding)?;
        if payload.len() > MAX_FRAME_BYTES {
            return Err(P2pError::FrameTooLarge);
        }

        let mut frame = Vec::with_capacity(FRAME_HEADER_BYTES + payload.len());
        frame.extend_from_slice(FRAME_MAGIC);
        frame.extend_from_slice(&P2P_PROTOCOL_VERSION.to_le_bytes());
        frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        frame.extend_from_slice(&payload);
        Ok(frame)
    }

    /// Decode one complete frame. The caller must read exactly the announced
    /// frame bytes from the transport before calling this function.
    pub fn decode_frame(frame: &[u8]) -> Result<Self, P2pError> {
        if frame.len() < FRAME_HEADER_BYTES {
            return Err(P2pError::LengthMismatch);
        }
        if &frame[..4] != FRAME_MAGIC {
            return Err(P2pError::InvalidMagic);
        }
        let version = u16::from_le_bytes([frame[4], frame[5]]);
        if version != P2P_PROTOCOL_VERSION {
            return Err(P2pError::UnsupportedVersion(version));
        }
        let payload_len = u32::from_le_bytes([frame[6], frame[7], frame[8], frame[9]]) as usize;
        if payload_len > MAX_FRAME_BYTES {
            return Err(P2pError::FrameTooLarge);
        }
        if frame.len() != FRAME_HEADER_BYTES + payload_len {
            return Err(P2pError::LengthMismatch);
        }

        let message: Self =
            postcard::from_bytes(&frame[FRAME_HEADER_BYTES..]).map_err(|_| P2pError::Encoding)?;
        message.validate()?;
        Ok(message)
    }

    fn validate(&self) -> Result<(), P2pError> {
        match self {
            Self::Hello {
                protocol_version,
                chain_id,
                ..
            } => {
                if *protocol_version != P2P_PROTOCOL_VERSION {
                    return Err(P2pError::UnsupportedVersion(*protocol_version));
                }
                if chain_id.is_empty() || chain_id.len() > MAX_CHAIN_ID_BYTES {
                    return Err(P2pError::InvalidMessage);
                }
            }
            Self::GetBlocks { limit, .. } => {
                if *limit == 0 || *limit as usize > MAX_BLOCKS_PER_RESPONSE {
                    return Err(P2pError::InvalidMessage);
                }
            }
            Self::Blocks(blocks) => {
                if blocks.len() > MAX_BLOCKS_PER_RESPONSE {
                    return Err(P2pError::InvalidMessage);
                }
            }
            Self::Ping { .. }
            | Self::Pong { .. }
            | Self::Transaction(_)
            | Self::CertifiedBlock(_) => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello() -> PeerMessage {
        PeerMessage::Hello {
            protocol_version: P2P_PROTOCOL_VERSION,
            chain_id: "fly-testnet".into(),
            best_height: 42,
            tip_hash: [9; 32],
        }
    }

    #[test]
    fn hello_round_trips() {
        let frame = hello().encode_frame().unwrap();
        assert_eq!(PeerMessage::decode_frame(&frame).unwrap(), hello());
    }

    #[test]
    fn ping_round_trips() {
        let message = PeerMessage::Ping { nonce: 987 };
        assert_eq!(
            PeerMessage::decode_frame(&message.encode_frame().unwrap()).unwrap(),
            message
        );
    }

    #[test]
    fn rejects_bad_magic() {
        let mut frame = hello().encode_frame().unwrap();
        frame[0] = b'X';
        assert_eq!(
            PeerMessage::decode_frame(&frame),
            Err(P2pError::InvalidMagic)
        );
    }

    #[test]
    fn rejects_unsupported_frame_version() {
        let mut frame = hello().encode_frame().unwrap();
        frame[4] = 3;
        assert_eq!(
            PeerMessage::decode_frame(&frame),
            Err(P2pError::UnsupportedVersion(3))
        );
    }

    #[test]
    fn rejects_truncated_and_trailing_frames() {
        let frame = hello().encode_frame().unwrap();
        assert_eq!(
            PeerMessage::decode_frame(&frame[..frame.len() - 1]),
            Err(P2pError::LengthMismatch)
        );
        let mut extended = frame;
        extended.push(0);
        assert_eq!(
            PeerMessage::decode_frame(&extended),
            Err(P2pError::LengthMismatch)
        );
    }

    #[test]
    fn rejects_invalid_sync_limits() {
        assert_eq!(
            PeerMessage::GetBlocks {
                from_height: 1,
                limit: 0
            }
            .encode_frame(),
            Err(P2pError::InvalidMessage)
        );
        assert_eq!(
            PeerMessage::GetBlocks {
                from_height: 1,
                limit: 129
            }
            .encode_frame(),
            Err(P2pError::InvalidMessage)
        );
    }

    #[test]
    fn rejects_oversized_chain_id() {
        let message = PeerMessage::Hello {
            protocol_version: P2P_PROTOCOL_VERSION,
            chain_id: "x".repeat(MAX_CHAIN_ID_BYTES + 1),
            best_height: 0,
            tip_hash: [0; 32],
        };
        assert_eq!(message.encode_frame(), Err(P2pError::InvalidMessage));
    }

    #[test]
    fn rejects_oversized_announced_frame_before_payload_decode() {
        let mut frame = Vec::with_capacity(FRAME_HEADER_BYTES);
        frame.extend_from_slice(FRAME_MAGIC);
        frame.extend_from_slice(&P2P_PROTOCOL_VERSION.to_le_bytes());
        frame.extend_from_slice(&((MAX_FRAME_BYTES as u32) + 1).to_le_bytes());
        assert_eq!(
            PeerMessage::decode_frame(&frame),
            Err(P2pError::FrameTooLarge)
        );
    }

    #[test]
    fn rejects_announced_in_bounds_payload_when_bytes_are_missing() {
        let mut frame = Vec::with_capacity(FRAME_HEADER_BYTES);
        frame.extend_from_slice(FRAME_MAGIC);
        frame.extend_from_slice(&P2P_PROTOCOL_VERSION.to_le_bytes());
        frame.extend_from_slice(&1_u32.to_le_bytes());
        assert_eq!(
            PeerMessage::decode_frame(&frame),
            Err(P2pError::LengthMismatch)
        );
    }

    #[test]
    fn rejects_every_truncated_prefix_of_a_valid_frame() {
        let frame = hello().encode_frame().unwrap();
        for end in 0..frame.len() {
            assert_eq!(
                PeerMessage::decode_frame(&frame[..end]),
                Err(P2pError::LengthMismatch),
                "truncated frame accepted at prefix length {end}"
            );
        }
    }

    #[test]
    fn rejects_mismatched_announced_lengths_at_frame_boundaries() {
        let valid = hello().encode_frame().unwrap();
        let payload_len = valid.len() - FRAME_HEADER_BYTES;
        for announced in [0usize, 1, payload_len - 1, payload_len + 1, MAX_FRAME_BYTES] {
            let mut frame = valid.clone();
            frame[6..10].copy_from_slice(&(announced as u32).to_le_bytes());
            assert_eq!(
                PeerMessage::decode_frame(&frame),
                Err(P2pError::LengthMismatch),
                "mismatched announced length {announced} was accepted"
            );
        }
    }
}
