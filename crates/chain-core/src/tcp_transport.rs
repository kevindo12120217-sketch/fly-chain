//! Minimal bounded TCP transport for the FLY CHAIN P2P wire protocol.
//! This transport is plaintext and unauthenticated; deploy only in trusted test environments.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::p2p::{PeerMessage, MAX_FRAME_BYTES, P2P_PROTOCOL_VERSION};

const HEADER_BYTES: usize = 10;
const MAGIC: &[u8; 4] = b"FLYP";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TcpTransportError {
    Io(String),
    FrameTooLarge,
    InvalidFrame,
    HandshakeRejected,
}

pub fn write_message(
    stream: &mut TcpStream,
    message: &PeerMessage,
) -> Result<(), TcpTransportError> {
    write_message_io(stream, message)
}

/// Write a bounded protocol frame to any stream, including a rustls TLS stream.
pub fn write_message_io<W: Write>(
    stream: &mut W,
    message: &PeerMessage,
) -> Result<(), TcpTransportError> {
    let frame = message
        .encode_frame()
        .map_err(|_| TcpTransportError::InvalidFrame)?;
    stream
        .write_all(&frame)
        .map_err(|e| TcpTransportError::Io(e.to_string()))
}

pub fn read_message(stream: &mut TcpStream) -> Result<PeerMessage, TcpTransportError> {
    read_message_io(stream)
}

/// Read a bounded protocol frame from any stream, including a rustls TLS stream.
pub fn read_message_io<R: Read>(stream: &mut R) -> Result<PeerMessage, TcpTransportError> {
    let mut header = [0u8; HEADER_BYTES];
    stream
        .read_exact(&mut header)
        .map_err(|e| TcpTransportError::Io(e.to_string()))?;
    if &header[..4] != MAGIC {
        return Err(TcpTransportError::InvalidFrame);
    }
    let version = u16::from_le_bytes([header[4], header[5]]);
    if version != P2P_PROTOCOL_VERSION {
        return Err(TcpTransportError::InvalidFrame);
    }
    let len = u32::from_le_bytes([header[6], header[7], header[8], header[9]]) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(TcpTransportError::FrameTooLarge);
    }
    let mut frame = Vec::with_capacity(HEADER_BYTES + len);
    frame.extend_from_slice(&header);
    frame.resize(HEADER_BYTES + len, 0);
    stream
        .read_exact(&mut frame[HEADER_BYTES..])
        .map_err(|e| TcpTransportError::Io(e.to_string()))?;
    PeerMessage::decode_frame(&frame).map_err(|_| TcpTransportError::InvalidFrame)
}

/// Symmetric Hello exchange. The peer's height and tip are hints, never trusted state.
pub fn handshake(
    stream: &mut TcpStream,
    chain_id: &str,
    local_height: u64,
    local_tip: [u8; 32],
    timeout: Duration,
) -> Result<PeerMessage, TcpTransportError> {
    if chain_id.is_empty() || chain_id.len() > 64 {
        return Err(TcpTransportError::HandshakeRejected);
    }
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| TcpTransportError::Io(e.to_string()))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|e| TcpTransportError::Io(e.to_string()))?;
    write_message(
        stream,
        &PeerMessage::Hello {
            protocol_version: P2P_PROTOCOL_VERSION,
            chain_id: chain_id.to_owned(),
            best_height: local_height,
            tip_hash: local_tip,
        },
    )?;
    let remote = read_message(stream)?;
    match &remote {
        PeerMessage::Hello {
            protocol_version,
            chain_id: remote_chain,
            ..
        } if *protocol_version == P2P_PROTOCOL_VERSION && remote_chain == chain_id => Ok(remote),
        _ => Err(TcpTransportError::HandshakeRejected),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn tcp_hello_handshake_checks_chain_id() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            handshake(&mut stream, "fly-test", 2, [2; 32], Duration::from_secs(2))
        });
        let mut client = TcpStream::connect(addr).unwrap();
        let remote =
            handshake(&mut client, "fly-test", 1, [1; 32], Duration::from_secs(2)).unwrap();
        assert!(matches!(remote, PeerMessage::Hello { best_height: 2, .. }));
        assert!(server.join().unwrap().is_ok());
    }

    #[test]
    fn rejects_wrong_chain_handshake() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            handshake(&mut stream, "fly-other", 0, [0; 32], Duration::from_secs(2))
        });
        let mut client = TcpStream::connect(addr).unwrap();
        assert_eq!(
            handshake(&mut client, "fly-test", 0, [0; 32], Duration::from_secs(2)),
            Err(TcpTransportError::HandshakeRejected)
        );
        assert_eq!(
            server.join().unwrap(),
            Err(TcpTransportError::HandshakeRejected)
        );
    }

    struct HeaderOnlyReader {
        header: [u8; HEADER_BYTES],
        position: usize,
    }

    impl Read for HeaderOnlyReader {
        fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
            if self.position == self.header.len() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "payload must not be read",
                ));
            }
            let count = output.len().min(self.header.len() - self.position);
            output[..count].copy_from_slice(&self.header[self.position..self.position + count]);
            self.position += count;
            Ok(count)
        }
    }

    #[test]
    fn rejects_oversized_transport_frame_before_reading_payload() {
        let mut header = [0u8; HEADER_BYTES];
        header[..4].copy_from_slice(MAGIC);
        header[4..6].copy_from_slice(&P2P_PROTOCOL_VERSION.to_le_bytes());
        header[6..10].copy_from_slice(&((MAX_FRAME_BYTES as u32) + 1).to_le_bytes());
        let mut reader = HeaderOnlyReader {
            header,
            position: 0,
        };

        assert_eq!(
            read_message_io(&mut reader),
            Err(TcpTransportError::FrameTooLarge)
        );
        assert_eq!(reader.position, HEADER_BYTES);
    }
}
