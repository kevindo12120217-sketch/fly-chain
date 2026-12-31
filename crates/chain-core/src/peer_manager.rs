//! Bounded peer registry and conservative block-sync planning.
//! Peer-advertised heights are hints only; all received blocks still require
//! normal certificate, signature, linkage, and state-transition validation.

use std::collections::BTreeMap;

use crate::p2p::{PeerMessage, MAX_CHAIN_ID_BYTES, P2P_PROTOCOL_VERSION};

pub const DEFAULT_MAX_PEERS: usize = 64;
pub const MAX_PEER_ID_BYTES: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerRecord {
    pub peer_id: String,
    pub chain_id: String,
    pub protocol_version: u16,
    pub best_height: u64,
    pub tip_hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerManagerError {
    InvalidPeerId,
    InvalidChainId,
    InvalidCapacity,
    WrongChain,
    UnsupportedVersion,
    CapacityReached,
    UnknownPeer,
    InvalidSyncLimit,
}

#[derive(Clone, Debug)]
pub struct PeerManager {
    chain_id: String,
    max_peers: usize,
    peers: BTreeMap<String, PeerRecord>,
}

impl PeerManager {
    pub fn new(chain_id: impl Into<String>, max_peers: usize) -> Result<Self, PeerManagerError> {
        let chain_id = chain_id.into();
        if chain_id.is_empty() || chain_id.len() > MAX_CHAIN_ID_BYTES {
            return Err(PeerManagerError::InvalidChainId);
        }
        if max_peers == 0 {
            return Err(PeerManagerError::InvalidCapacity);
        }
        Ok(Self {
            chain_id,
            max_peers,
            peers: BTreeMap::new(),
        })
    }

    pub fn with_default_capacity(chain_id: impl Into<String>) -> Result<Self, PeerManagerError> {
        Self::new(chain_id, DEFAULT_MAX_PEERS)
    }

    /// Register or refresh a peer only after a successful transport handshake.
    pub fn register_handshaken_peer(
        &mut self,
        peer_id: impl Into<String>,
        hello: &PeerMessage,
    ) -> Result<(), PeerManagerError> {
        let peer_id = peer_id.into();
        if peer_id.is_empty() || peer_id.len() > MAX_PEER_ID_BYTES {
            return Err(PeerManagerError::InvalidPeerId);
        }
        let (version, chain_id, height, tip_hash) = match hello {
            PeerMessage::Hello {
                protocol_version,
                chain_id,
                best_height,
                tip_hash,
            } => (*protocol_version, chain_id, *best_height, *tip_hash),
            _ => return Err(PeerManagerError::UnsupportedVersion),
        };
        if version != P2P_PROTOCOL_VERSION {
            return Err(PeerManagerError::UnsupportedVersion);
        }
        if chain_id != &self.chain_id {
            return Err(PeerManagerError::WrongChain);
        }
        if !self.peers.contains_key(&peer_id) && self.peers.len() >= self.max_peers {
            return Err(PeerManagerError::CapacityReached);
        }
        self.peers.insert(
            peer_id.clone(),
            PeerRecord {
                peer_id,
                chain_id: chain_id.clone(),
                protocol_version: version,
                best_height: height,
                tip_hash,
            },
        );
        Ok(())
    }

    pub fn remove_peer(&mut self, peer_id: &str) -> bool {
        self.peers.remove(peer_id).is_some()
    }

    pub fn peer(&self, peer_id: &str) -> Option<&PeerRecord> {
        self.peers.get(peer_id)
    }

    pub fn peers(&self) -> impl Iterator<Item = &PeerRecord> {
        self.peers.values()
    }

    pub fn len(&self) -> usize {
        self.peers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.peers.is_empty()
    }

    /// Return a bounded request for the next range. A remote height is never
    /// accepted as proof that its chain is valid.
    pub fn next_block_request(
        &self,
        peer_id: &str,
        local_next_height: u64,
        limit: u16,
    ) -> Result<Option<PeerMessage>, PeerManagerError> {
        if limit == 0 || limit > 128 {
            return Err(PeerManagerError::InvalidSyncLimit);
        }
        let peer = self
            .peers
            .get(peer_id)
            .ok_or(PeerManagerError::UnknownPeer)?;
        if peer.best_height < local_next_height {
            return Ok(None);
        }
        Ok(Some(PeerMessage::GetBlocks {
            from_height: local_next_height,
            limit,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(chain: &str, height: u64) -> PeerMessage {
        PeerMessage::Hello {
            protocol_version: P2P_PROTOCOL_VERSION,
            chain_id: chain.into(),
            best_height: height,
            tip_hash: [height as u8; 32],
        }
    }

    #[test]
    fn rejects_invalid_chain_id_and_zero_capacity() {
        assert!(matches!(
            PeerManager::new("", 1),
            Err(PeerManagerError::InvalidChainId)
        ));
        assert!(matches!(
            PeerManager::new("x".repeat(MAX_CHAIN_ID_BYTES + 1), 1),
            Err(PeerManagerError::InvalidChainId)
        ));
        assert!(matches!(
            PeerManager::new("fly-test", 0),
            Err(PeerManagerError::InvalidCapacity)
        ));
    }

    #[test]
    fn registers_peer_only_for_matching_chain_and_version() {
        let mut book = PeerManager::new("fly-test", 2).unwrap();
        assert_eq!(
            book.register_handshaken_peer("node-a", &hello("other", 9)),
            Err(PeerManagerError::WrongChain)
        );
        assert_eq!(book.len(), 0);
        book.register_handshaken_peer("node-a", &hello("fly-test", 9))
            .unwrap();
        assert_eq!(book.peer("node-a").unwrap().best_height, 9);
    }

    #[test]
    fn enforces_capacity_but_allows_refresh() {
        let mut book = PeerManager::new("fly-test", 1).unwrap();
        book.register_handshaken_peer("node-a", &hello("fly-test", 1))
            .unwrap();
        book.register_handshaken_peer("node-a", &hello("fly-test", 3))
            .unwrap();
        assert_eq!(
            book.register_handshaken_peer("node-b", &hello("fly-test", 4)),
            Err(PeerManagerError::CapacityReached)
        );
        assert_eq!(book.peer("node-a").unwrap().best_height, 3);
    }

    #[test]
    fn sync_requests_are_bounded_and_respect_advertised_height() {
        let mut book = PeerManager::new("fly-test", 2).unwrap();
        book.register_handshaken_peer("node-a", &hello("fly-test", 10))
            .unwrap();
        assert_eq!(
            book.next_block_request("node-a", 8, 32).unwrap(),
            Some(PeerMessage::GetBlocks {
                from_height: 8,
                limit: 32
            })
        );
        assert_eq!(book.next_block_request("node-a", 11, 32).unwrap(), None);
        assert_eq!(
            book.next_block_request("node-a", 1, 129),
            Err(PeerManagerError::InvalidSyncLimit)
        );
    }

    #[test]
    fn removes_peer() {
        let mut book = PeerManager::new("fly-test", 2).unwrap();
        book.register_handshaken_peer("node-a", &hello("fly-test", 1))
            .unwrap();
        assert!(book.remove_peer("node-a"));
        assert!(!book.remove_peer("node-a"));
        assert!(book.is_empty());
    }
}
