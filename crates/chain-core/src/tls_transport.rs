//! Mutual-TLS configuration helpers for encrypted, certificate-authenticated
//! FLY CHAIN peer channels.
//!
//! Operators must provision certificates out of band and distribute trusted
//! CA certificates securely. This module does not generate certificates or
//! provide a certificate-authority service.

use std::{net::TcpStream, sync::Arc, time::Duration};

/// Maximum time allowed for a TLS handshake before the connection is failed closed.
pub const TLS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

use sha2::{Digest, Sha256};

use rustls::{
    pki_types::{CertificateDer, PrivateKeyDer, ServerName},
    ClientConfig, RootCertStore, ServerConfig,
};

/// Build a TLS client that validates the server chain against explicit roots
/// and presents its own certificate for mutual authentication.
pub fn mutual_tls_client_config(
    trusted_roots: Vec<CertificateDer<'static>>,
    client_chain: Vec<CertificateDer<'static>>,
    client_key: PrivateKeyDer<'static>,
) -> Result<ClientConfig, String> {
    if trusted_roots.is_empty() || client_chain.is_empty() {
        return Err("trusted roots and client certificate chain must not be empty".into());
    }
    let mut roots = RootCertStore::empty();
    for cert in trusted_roots {
        roots
            .add(cert)
            .map_err(|error| format!("invalid trust anchor: {error}"))?;
    }
    ClientConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|error| format!("invalid TLS protocol configuration: {error}"))?
        .with_root_certificates(roots)
        .with_client_auth_cert(client_chain, client_key)
        .map_err(|error| format!("invalid client identity: {error}"))
}

/// Build a TLS server that requires and validates a client certificate against
/// the supplied trust roots, then presents the server certificate chain.
pub fn mutual_tls_server_config(
    trusted_client_roots: Vec<CertificateDer<'static>>,
    server_chain: Vec<CertificateDer<'static>>,
    server_key: PrivateKeyDer<'static>,
) -> Result<ServerConfig, String> {
    if trusted_client_roots.is_empty() || server_chain.is_empty() {
        return Err("trusted client roots and server certificate chain must not be empty".into());
    }
    let mut roots = RootCertStore::empty();
    for cert in trusted_client_roots {
        roots
            .add(cert)
            .map_err(|error| format!("invalid client trust anchor: {error}"))?;
    }
    let verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(
        Arc::new(roots),
        Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
    )
    .build()
    .map_err(|error| format!("invalid client verifier: {error}"))?;
    ServerConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|error| format!("invalid TLS protocol configuration: {error}"))?
        .with_client_cert_verifier(verifier)
        .with_single_cert(server_chain, server_key)
        .map_err(|error| format!("invalid server identity: {error}"))
}

/// Establish a TLS client session on an already-connected TCP socket.
/// The TLS handshake completes before this function returns.
pub fn connect_tls(
    mut socket: std::net::TcpStream,
    config: Arc<ClientConfig>,
    name: ServerName<'static>,
) -> Result<rustls::StreamOwned<rustls::ClientConnection, std::net::TcpStream>, String> {
    socket
        .set_read_timeout(Some(TLS_HANDSHAKE_TIMEOUT))
        .map_err(|error| format!("TLS read timeout setup failed: {error}"))?;
    socket
        .set_write_timeout(Some(TLS_HANDSHAKE_TIMEOUT))
        .map_err(|error| format!("TLS write timeout setup failed: {error}"))?;
    let mut connection = rustls::ClientConnection::new(config, name)
        .map_err(|error| format!("TLS client setup failed: {error}"))?;
    while connection.is_handshaking() {
        connection
            .complete_io(&mut socket)
            .map_err(|error| format!("TLS client handshake failed: {error}"))?;
    }
    Ok(rustls::StreamOwned::new(connection, socket))
}

/// Accept a mutual-TLS session on an accepted TCP socket.
/// The server rejects clients without a certificate trusted by its config.
pub fn accept_tls(
    mut socket: std::net::TcpStream,
    config: Arc<ServerConfig>,
) -> Result<rustls::StreamOwned<rustls::ServerConnection, std::net::TcpStream>, String> {
    socket
        .set_read_timeout(Some(TLS_HANDSHAKE_TIMEOUT))
        .map_err(|error| format!("TLS read timeout setup failed: {error}"))?;
    socket
        .set_write_timeout(Some(TLS_HANDSHAKE_TIMEOUT))
        .map_err(|error| format!("TLS write timeout setup failed: {error}"))?;
    let mut connection = rustls::ServerConnection::new(config)
        .map_err(|error| format!("TLS server setup failed: {error}"))?;
    while connection.is_handshaking() {
        connection
            .complete_io(&mut socket)
            .map_err(|error| format!("TLS server handshake failed: {error}"))?;
    }
    Ok(rustls::StreamOwned::new(connection, socket))
}

/// Accept a mutual-TLS peer only when its leaf certificate fingerprint is
/// explicitly bound to the expected validator identity by trusted configuration.
/// The expected fingerprint must come from the authenticated validator registry,
/// not from the connecting peer or an unauthenticated network message.
pub fn accept_tls_for_validator(
    socket: TcpStream,
    config: Arc<ServerConfig>,
    expected_leaf_sha256: [u8; 32],
) -> Result<rustls::StreamOwned<rustls::ServerConnection, TcpStream>, String> {
    let stream = accept_tls(socket, config)?;
    let certificates = stream
        .conn
        .peer_certificates()
        .ok_or_else(|| "TLS peer did not present a client certificate".to_string())?;
    let leaf = certificates
        .first()
        .ok_or_else(|| "TLS peer certificate chain is empty".to_string())?;
    let actual: [u8; 32] = Sha256::digest(leaf.as_ref()).into();
    if actual != expected_leaf_sha256 {
        return Err("TLS certificate is not bound to the expected validator".into());
    }
    Ok(stream)
}

/// Establish a TLS client session and pin the server leaf certificate to a
/// validator identity from trusted local configuration.
pub fn connect_tls_for_validator(
    socket: TcpStream,
    config: Arc<ClientConfig>,
    name: ServerName<'static>,
    expected_leaf_sha256: [u8; 32],
) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>, String> {
    let stream = connect_tls(socket, config, name)?;
    let certificates = stream
        .conn
        .peer_certificates()
        .ok_or_else(|| "TLS server did not present a certificate".to_string())?;
    let leaf = certificates
        .first()
        .ok_or_else(|| "TLS server certificate chain is empty".to_string())?;
    let actual: [u8; 32] = Sha256::digest(leaf.as_ref()).into();
    if actual != expected_leaf_sha256 {
        return Err("TLS server certificate is not bound to the expected validator".into());
    }
    Ok(stream)
}

/// Exchange the bounded P2P Hello message only after a TLS handshake has
/// authenticated the transport certificate. Both sides must use the same chain.
pub fn exchange_tls_hello<S: std::io::Read + std::io::Write>(
    stream: &mut S,
    local_hello: &crate::PeerMessage,
    expected_chain_id: &str,
) -> Result<crate::PeerMessage, String> {
    use crate::p2p::{MAX_CHAIN_ID_BYTES, P2P_PROTOCOL_VERSION};
    use crate::PeerMessage;

    if expected_chain_id.is_empty() || expected_chain_id.len() > MAX_CHAIN_ID_BYTES {
        return Err("invalid expected chain ID".into());
    }
    match local_hello {
        PeerMessage::Hello {
            protocol_version,
            chain_id,
            ..
        } if *protocol_version == P2P_PROTOCOL_VERSION && chain_id == expected_chain_id => {}
        _ => return Err("local TLS P2P Hello is invalid".into()),
    }

    crate::tcp_transport::write_message_io(stream, local_hello)
        .map_err(|error| format!("TLS P2P Hello write failed: {error:?}"))?;
    let remote = crate::tcp_transport::read_message_io(stream)
        .map_err(|error| format!("TLS P2P Hello read failed: {error:?}"))?;
    match &remote {
        PeerMessage::Hello {
            protocol_version,
            chain_id,
            ..
        } if *protocol_version == P2P_PROTOCOL_VERSION && chain_id == expected_chain_id => {
            Ok(remote)
        }
        _ => Err("TLS peer Hello has an invalid protocol version or chain ID".into()),
    }
}

/// Parse a DNS server name for use with rustls client connections.
pub fn server_name(name: &str) -> Result<ServerName<'static>, String> {
    ServerName::try_from(name.to_owned()).map_err(|_| "invalid TLS server name".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_client_trust_configuration() {
        let key = PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(vec![1, 2, 3]));
        assert!(mutual_tls_client_config(Vec::new(), Vec::new(), key).is_err());
    }

    #[test]
    fn rejects_empty_server_trust_configuration() {
        let key = PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(vec![1, 2, 3]));
        assert!(mutual_tls_server_config(Vec::new(), Vec::new(), key).is_err());
    }

    #[test]
    fn rejects_invalid_local_tls_hello_before_io() {
        let mut stream = std::io::Cursor::new(Vec::<u8>::new());
        let invalid = crate::PeerMessage::Ping { nonce: 1 };
        assert!(exchange_tls_hello(&mut stream, &invalid, "fly-test").is_err());
        assert!(stream.get_ref().is_empty());
    }

    #[test]
    fn rejects_invalid_expected_chain_id_before_io() {
        let mut stream = std::io::Cursor::new(Vec::<u8>::new());
        let hello = crate::PeerMessage::Hello {
            protocol_version: crate::p2p::P2P_PROTOCOL_VERSION,
            chain_id: "fly-test".into(),
            best_height: 0,
            tip_hash: [0; 32],
        };
        assert!(exchange_tls_hello(&mut stream, &hello, "").is_err());
        assert!(stream.get_ref().is_empty());
    }

    #[test]
    fn validates_server_name_syntax() {
        assert!(server_name("node.flychain.example").is_ok());
        assert!(server_name("").is_err());
    }
}
