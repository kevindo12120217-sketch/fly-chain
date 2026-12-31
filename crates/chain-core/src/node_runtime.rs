//! Long-running authenticated TLS P2P listener for a FLY CHAIN node.
//!
//! This runtime serves peer liveness and bounded certified-block reads.
//! It deliberately does not produce blocks, run BFT rounds, accept transactions,
//! or trust peer-advertised heights. Certificate roots and leaf fingerprints
//! must be provisioned out of band by the operator.

use std::{
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

use rustls::{pki_types::ServerName, ClientConfig, ServerConfig};
use sha2::{Digest, Sha256};

use crate::{
    exchange_tls_hello, tls_transport::accept_tls, CertifiedBlock, LedgerState, PeerMessage,
    PersistentChain, ValidatorSet,
};

#[derive(Debug)]
pub enum NodeRuntimeError {
    Io(String),
    Tls(String),
    Sync(String),
    Protocol(String),
    StorePoisoned,
}

impl From<std::io::Error> for NodeRuntimeError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value.to_string())
    }
}

pub type SharedStore = Arc<Mutex<PersistentChain>>;

const MAX_CONCURRENT_PEERS: usize = 64;
static ACTIVE_PEERS: AtomicUsize = AtomicUsize::new(0);

struct PeerConnectionGuard;

impl Drop for PeerConnectionGuard {
    fn drop(&mut self) {
        ACTIVE_PEERS.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Runs a blocking listener. Each accepted connection is handled on a bounded
/// OS thread; callers should firewall the listening address and cap inbound
/// connections at the deployment layer until a managed async runtime is added.
pub fn run_tls_p2p_listener(
    listener: TcpListener,
    tls_config: Arc<ServerConfig>,
    chain_id: String,
    local_node_id: String,
    trusted_peer_leaf_sha256: Vec<[u8; 32]>,
    store: SharedStore,
) -> Result<(), NodeRuntimeError> {
    run_tls_p2p_listener_until(
        listener,
        tls_config,
        chain_id,
        local_node_id,
        trusted_peer_leaf_sha256,
        store,
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    )
}

/// Runs the TLS listener until the supplied stop flag is set. Accepted peer
/// sockets have bounded I/O timeouts; the accept loop polls for shutdown.
pub fn run_tls_p2p_listener_until(
    listener: TcpListener,
    tls_config: Arc<ServerConfig>,
    chain_id: String,
    local_node_id: String,
    trusted_peer_leaf_sha256: Vec<[u8; 32]>,
    store: SharedStore,
    stop: Arc<std::sync::atomic::AtomicBool>,
) -> Result<(), NodeRuntimeError> {
    listener.set_nonblocking(true)?;
    if chain_id.is_empty() || chain_id.len() > crate::p2p::MAX_CHAIN_ID_BYTES {
        return Err(NodeRuntimeError::Protocol("invalid chain ID".into()));
    }
    if local_node_id.is_empty() || trusted_peer_leaf_sha256.is_empty() {
        return Err(NodeRuntimeError::Protocol(
            "node identity and trusted peer certificate pins are required".into(),
        ));
    }

    let mut peer_threads: Vec<thread::JoinHandle<()>> = Vec::new();
    let mut terminal_error = None;
    loop {
        if stop.load(Ordering::Acquire) {
            break;
        }

        // Reap completed handlers continuously. Without this, a long-lived
        // listener would retain one JoinHandle per historical connection.
        let mut index = 0;
        while index < peer_threads.len() {
            if peer_threads[index].is_finished() {
                let handle = peer_threads.swap_remove(index);
                if handle.join().is_err() && terminal_error.is_none() {
                    terminal_error =
                        Some(NodeRuntimeError::Io("peer handler thread panicked".into()));
                }
            } else {
                index += 1;
            }
        }

        match listener.accept() {
            Ok((socket, _peer_address)) => {
                if ACTIVE_PEERS
                    .try_update(Ordering::AcqRel, Ordering::Acquire, |active| {
                        (active < MAX_CONCURRENT_PEERS).then_some(active + 1)
                    })
                    .is_err()
                {
                    drop(socket);
                    continue;
                }
                if configure_peer_socket(&socket, Duration::from_secs(30)).is_err() {
                    drop(socket);
                    ACTIVE_PEERS.fetch_sub(1, Ordering::AcqRel);
                    continue;
                }
                let config = Arc::clone(&tls_config);
                let chain = chain_id.clone();
                let pins = trusted_peer_leaf_sha256.clone();
                let shared = Arc::clone(&store);
                let spawn_result =
                    thread::Builder::new()
                        .name("fly-p2p-peer".into())
                        .spawn(move || {
                            let _guard = PeerConnectionGuard;
                            let _ = serve_peer(socket, config, &chain, &pins, shared);
                        });
                match spawn_result {
                    Ok(handle) => peer_threads.push(handle),
                    Err(error) => {
                        ACTIVE_PEERS.fetch_sub(1, Ordering::AcqRel);
                        terminal_error = Some(NodeRuntimeError::Io(error.to_string()));
                        break;
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50));
            }
            Err(error) => {
                terminal_error = Some(NodeRuntimeError::Io(error.to_string()));
                break;
            }
        }
    }

    // Stop accepting first, then wait for every admitted peer handler to exit.
    // Each handler has bounded socket I/O timeouts, so this drain is bounded.
    for handle in peer_threads {
        if handle.join().is_err() && terminal_error.is_none() {
            terminal_error = Some(NodeRuntimeError::Io("peer handler thread panicked".into()));
        }
    }
    match terminal_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

fn serve_peer(
    socket: TcpStream,
    tls_config: Arc<ServerConfig>,
    chain_id: &str,
    trusted_peer_leaf_sha256: &[[u8; 32]],
    store: SharedStore,
) -> Result<(), NodeRuntimeError> {
    let mut stream = accept_tls(socket, tls_config).map_err(NodeRuntimeError::Tls)?;
    let certificates = stream
        .conn
        .peer_certificates()
        .ok_or_else(|| NodeRuntimeError::Tls("peer certificate missing".into()))?;
    let leaf = certificates
        .first()
        .ok_or_else(|| NodeRuntimeError::Tls("peer certificate chain empty".into()))?;
    let fingerprint: [u8; 32] = Sha256::digest(leaf.as_ref()).into();
    if !trusted_peer_leaf_sha256.contains(&fingerprint) {
        return Err(NodeRuntimeError::Tls(
            "peer certificate is not in the trusted validator pin set".into(),
        ));
    }

    let (height, tip_hash) = {
        let guard = store.lock().map_err(|_| NodeRuntimeError::StorePoisoned)?;
        (guard.height(), guard.tip_hash())
    };
    let local_hello = PeerMessage::Hello {
        protocol_version: crate::p2p::P2P_PROTOCOL_VERSION,
        chain_id: chain_id.to_owned(),
        best_height: height,
        tip_hash,
    };
    let _remote = exchange_tls_hello(&mut stream, &local_hello, chain_id)
        .map_err(NodeRuntimeError::Protocol)?;
    // A successful TLS pin + chain-bound Hello is the admission condition.

    loop {
        let request = crate::tcp_transport::read_message_io(&mut stream)
            .map_err(|error| NodeRuntimeError::Io(format!("peer read failed: {error:?}")))?;
        match request {
            PeerMessage::Ping { nonce } => {
                crate::tcp_transport::write_message_io(
                    &mut stream,
                    &PeerMessage::Pong { nonce },
                )
                .map_err(|error| NodeRuntimeError::Io(format!("peer write failed: {error:?}")))?;
            }
            PeerMessage::GetBlocks { from_height, limit } => {
                if limit == 0 || limit > crate::p2p::MAX_BLOCKS_PER_RESPONSE as u16 {
                    return Err(NodeRuntimeError::Protocol(
                        "requested block range exceeds protocol limits".into(),
                    ));
                }
                let blocks: Vec<CertifiedBlock> = {
                    let guard = store.lock().map_err(|_| NodeRuntimeError::StorePoisoned)?;
                    guard.certified_blocks_from(from_height, limit as usize)
                };
                crate::tcp_transport::write_message_io(&mut stream, &PeerMessage::Blocks(blocks))
                    .map_err(|error| {
                    NodeRuntimeError::Io(format!("block response failed: {error:?}"))
                })?;
            }
            // Do not accept remote state mutations or unauthenticated transaction
            // relays in this initial serving-only node runtime.
            _ => {
                return Err(NodeRuntimeError::Protocol(
                    "unsupported peer request for serving-only node".into(),
                ));
            }
        }
    }
}

/// Opens a local persistent store and returns it for sharing with the listener.
pub fn open_shared_store(
    path: impl AsRef<std::path::Path>,
    genesis: LedgerState,
    validators: &ValidatorSet,
) -> Result<SharedStore, NodeRuntimeError> {
    let store = PersistentChain::open(path, genesis, validators)
        .map_err(|error| NodeRuntimeError::Protocol(format!("store recovery failed: {error:?}")))?;
    Ok(Arc::new(Mutex::new(store)))
}

/// Convenience helper for configuring socket read/write timeouts before TLS.
pub fn configure_peer_socket(
    socket: &TcpStream,
    timeout: Duration,
) -> Result<(), NodeRuntimeError> {
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    Ok(())
}

/// Connects to a configured validator over pinned mutual TLS and applies one
/// verified block batch. The peer's advertised height/tip are hints only;
/// every received block is certificate-checked by the persistent store.
#[allow(clippy::too_many_arguments)] // Preserve the explicit transport/security inputs in this prototype API.
pub fn sync_once_from_tls_peer(
    socket: TcpStream,
    tls_config: Arc<ClientConfig>,
    server_name: ServerName<'static>,
    expected_peer_leaf_sha256: [u8; 32],
    chain_id: &str,
    store: SharedStore,
    validators: &ValidatorSet,
    limit: u16,
) -> Result<usize, NodeRuntimeError> {
    configure_peer_socket(&socket, Duration::from_secs(15))?;
    let mut stream = crate::tls_transport::connect_tls_for_validator(
        socket,
        tls_config,
        server_name,
        expected_peer_leaf_sha256,
    )
    .map_err(NodeRuntimeError::Tls)?;

    if limit == 0 || limit > crate::p2p::MAX_BLOCKS_PER_RESPONSE as u16 {
        return Err(NodeRuntimeError::Sync("invalid block batch limit".into()));
    }
    let (local_height, local_tip) = {
        let guard = store.lock().map_err(|_| NodeRuntimeError::StorePoisoned)?;
        (guard.height(), guard.tip_hash())
    };
    let local_hello = PeerMessage::Hello {
        protocol_version: crate::p2p::P2P_PROTOCOL_VERSION,
        chain_id: chain_id.to_owned(),
        best_height: local_height,
        tip_hash: local_tip,
    };
    let remote = exchange_tls_hello(&mut stream, &local_hello, chain_id)
        .map_err(NodeRuntimeError::Protocol)?;
    let remote_height = match remote {
        PeerMessage::Hello { best_height, .. } => best_height,
        _ => return Err(NodeRuntimeError::Protocol("expected peer Hello".into())),
    };
    if remote_height <= local_height {
        return Ok(0);
    }

    let from_height = local_height
        .checked_add(1)
        .ok_or_else(|| NodeRuntimeError::Sync("chain height overflow".into()))?;
    crate::tcp_transport::write_message_io(
        &mut stream,
        &PeerMessage::GetBlocks { from_height, limit },
    )
    .map_err(|error| NodeRuntimeError::Io(format!("sync request failed: {error:?}")))?;
    let response = crate::tcp_transport::read_message_io(&mut stream)
        .map_err(|error| NodeRuntimeError::Io(format!("sync response failed: {error:?}")))?;
    let blocks = match response {
        PeerMessage::Blocks(blocks) => blocks,
        _ => {
            return Err(NodeRuntimeError::Sync(
                "peer returned unexpected response".into(),
            ))
        }
    };
    if blocks.len() > limit as usize {
        return Err(NodeRuntimeError::Sync(
            "peer exceeded requested block limit".into(),
        ));
    }
    for (index, block) in blocks.iter().enumerate() {
        let expected = from_height
            .checked_add(index as u64)
            .ok_or_else(|| NodeRuntimeError::Sync("block height overflow".into()))?;
        if block.signed_block.block.header.height != expected {
            return Err(NodeRuntimeError::Sync(
                "peer returned non-contiguous blocks".into(),
            ));
        }
    }
    let count = blocks.len();
    if count == 0 {
        return Ok(0);
    }
    let mut guard = store.lock().map_err(|_| NodeRuntimeError::StorePoisoned)?;
    if guard.height() != local_height || guard.tip_hash() != local_tip {
        return Err(NodeRuntimeError::Sync(
            "local chain changed during synchronization; retry required".into(),
        ));
    }
    guard
        .append_certified_blocks(blocks, validators)
        .map_err(|error| NodeRuntimeError::Sync(format!("{error:?}")))?;
    Ok(count)
}

/// Configuration for a trusted outbound synchronization seed.
#[derive(Clone)]
pub struct BackgroundSyncConfig {
    /// Ordered seed endpoints. The worker tries each endpoint on every retry.
    pub addresses: Vec<String>,
    pub server_name: String,
    pub expected_peer_leaf_sha256: [u8; 32],
    pub tls_config: Arc<ClientConfig>,
    pub chain_id: String,
    pub store: SharedStore,
    pub validators: ValidatorSet,
    pub batch_limit: u16,
    pub retry_interval: Duration,
}

/// Starts a reconnecting sync worker. The worker fails closed on invalid TLS,
/// chain ID, malformed batches, or invalid block certificates, then retries
/// after the configured interval. It never treats a peer height as proof.
pub struct BackgroundSyncHandle {
    stop: Arc<std::sync::atomic::AtomicBool>,
    join: Option<thread::JoinHandle<()>>,
}

impl BackgroundSyncHandle {
    /// Requests shutdown and waits for the worker to finish its current bounded
    /// network operation. Socket timeouts bound how long shutdown can take.
    pub fn shutdown(mut self) -> Result<(), NodeRuntimeError> {
        self.stop.store(true, Ordering::Release);
        if let Some(join) = self.join.take() {
            join.join()
                .map_err(|_| NodeRuntimeError::Sync("background sync worker panicked".into()))?;
        }
        Ok(())
    }
}

impl Drop for BackgroundSyncHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

fn validate_background_sync_settings(
    addresses: &[String],
    chain_id: &str,
    batch_limit: u16,
    retry_interval: Duration,
) -> Result<(), NodeRuntimeError> {
    if addresses.is_empty()
        || addresses.iter().any(|address| address.trim().is_empty())
        || chain_id.is_empty()
        || batch_limit == 0
        || batch_limit > crate::p2p::MAX_BLOCKS_PER_RESPONSE as u16
        || retry_interval.is_zero()
    {
        return Err(NodeRuntimeError::Sync(
            "invalid background sync configuration".into(),
        ));
    }
    Ok(())
}

pub fn spawn_background_sync(
    config: BackgroundSyncConfig,
) -> Result<BackgroundSyncHandle, NodeRuntimeError> {
    validate_background_sync_settings(
        &config.addresses,
        &config.chain_id,
        config.batch_limit,
        config.retry_interval,
    )?;
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let worker_stop = Arc::clone(&stop);
    let join = thread::Builder::new()
        .name("fly-background-sync".into())
        .spawn(move || {
            while !worker_stop.load(Ordering::Acquire) {
                let mut made_progress = false;
                for address in &config.addresses {
                    if worker_stop.load(Ordering::Acquire) {
                        break;
                    }
                    let Ok(socket) = connect_with_timeout(address, Duration::from_secs(5)) else {
                        continue;
                    };
                    let Ok(name) = crate::server_name(&config.server_name) else {
                        break;
                    };
                    if let Ok(count) = sync_once_from_tls_peer(
                        socket,
                        Arc::clone(&config.tls_config),
                        name,
                        config.expected_peer_leaf_sha256,
                        &config.chain_id,
                        Arc::clone(&config.store),
                        &config.validators,
                        config.batch_limit,
                    ) {
                        if count > 0 {
                            made_progress = true;
                            break;
                        }
                    }
                }
                if made_progress {
                    continue;
                }
                let mut remaining = config.retry_interval;
                while !remaining.is_zero() && !worker_stop.load(Ordering::Acquire) {
                    let slice = remaining.min(Duration::from_millis(100));
                    thread::sleep(slice);
                    remaining = remaining.saturating_sub(slice);
                }
            }
        })
        .map_err(|error| NodeRuntimeError::Io(error.to_string()))?;
    Ok(BackgroundSyncHandle {
        stop,
        join: Some(join),
    })
}

fn connect_with_timeout(address: &str, timeout: Duration) -> Result<TcpStream, NodeRuntimeError> {
    use std::net::ToSocketAddrs;
    let addresses = address
        .to_socket_addrs()
        .map_err(NodeRuntimeError::from)?
        .collect::<Vec<_>>();
    if addresses.is_empty() {
        return Err(NodeRuntimeError::Sync(
            "peer address resolved to no endpoints".into(),
        ));
    }
    let mut last_error = None;
    for address in addresses {
        match TcpStream::connect_timeout(&address, timeout) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = Some(error),
        }
    }
    Err(NodeRuntimeError::Io(
        last_error
            .map(|error| error.to_string())
            .unwrap_or_else(|| "peer connection failed".into()),
    ))
}
#[cfg(test)]
mod background_sync_tests {
    use super::*;

    #[test]
    fn accepts_multiple_nonempty_seed_addresses() {
        let addresses = vec!["127.0.0.1:7443".into(), "127.0.0.2:7443".into()];
        assert!(validate_background_sync_settings(
            &addresses,
            "fly-test",
            64,
            Duration::from_secs(5),
        )
        .is_ok());
    }

    #[test]
    fn rejects_empty_seed_list_and_empty_entries() {
        assert!(
            validate_background_sync_settings(&[], "fly-test", 64, Duration::from_secs(5),)
                .is_err()
        );
        assert!(validate_background_sync_settings(
            &["127.0.0.1:7443".into(), " ".into()],
            "fly-test",
            64,
            Duration::from_secs(5),
        )
        .is_err());
    }

    #[test]
    fn rejects_invalid_sync_bounds() {
        let addresses = vec!["127.0.0.1:7443".into()];
        assert!(
            validate_background_sync_settings(&addresses, "", 64, Duration::from_secs(5),).is_err()
        );
        assert!(validate_background_sync_settings(
            &addresses,
            "fly-test",
            0,
            Duration::from_secs(5),
        )
        .is_err());
        assert!(validate_background_sync_settings(
            &addresses,
            "fly-test",
            crate::p2p::MAX_BLOCKS_PER_RESPONSE as u16 + 1,
            Duration::from_secs(5),
        )
        .is_err());
        assert!(
            validate_background_sync_settings(&addresses, "fly-test", 64, Duration::ZERO,).is_err()
        );
    }
}

#[cfg(test)]
mod tls_node_integration_tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use rcgen::{BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, KeyPair};
    use sha2::{Digest, Sha256};
    use std::{net::TcpListener, sync::atomic::AtomicBool, time::Instant};

    fn test_tls_configs() -> (Arc<ServerConfig>, Arc<ClientConfig>, [u8; 32], [u8; 32]) {
        let ca_key = KeyPair::generate().expect("generate test CA key");
        let mut ca_params = CertificateParams::default();
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let ca_cert = ca_params.self_signed(&ca_key).expect("self-sign test CA");

        let server_key = KeyPair::generate().expect("generate server key");
        let mut server_params =
            CertificateParams::new(vec!["localhost".to_owned()]).expect("server cert params");
        server_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        let server_cert = server_params
            .signed_by(&server_key, &ca_cert, &ca_key)
            .expect("sign server certificate");

        let client_key = KeyPair::generate().expect("generate client key");
        let mut client_params =
            CertificateParams::new(vec!["node-client".to_owned()]).expect("client cert params");
        client_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
        let client_cert = client_params
            .signed_by(&client_key, &ca_cert, &ca_key)
            .expect("sign client certificate");

        let root = ca_cert.der().clone();
        let server_pin: [u8; 32] = Sha256::digest(server_cert.der().as_ref()).into();
        let client_pin: [u8; 32] = Sha256::digest(client_cert.der().as_ref()).into();
        let server_config = crate::mutual_tls_server_config(
            vec![root.clone()],
            vec![server_cert.der().clone()],
            rustls::pki_types::PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(
                server_key.serialize_der(),
            )),
        )
        .expect("server mTLS config");
        let client_config = crate::mutual_tls_client_config(
            vec![root],
            vec![client_cert.der().clone()],
            rustls::pki_types::PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(
                client_key.serialize_der(),
            )),
        )
        .expect("client mTLS config");
        (
            Arc::new(server_config),
            Arc::new(client_config),
            server_pin,
            client_pin,
        )
    }

    #[test]
    fn two_nodes_complete_pinned_mutual_tls_hello_and_ping() {
        let (server_tls, client_tls, server_pin, client_pin) = test_tls_configs();
        let validator_keys: Vec<SigningKey> = (1u8..=4)
            .map(|n| SigningKey::from_bytes(&[n; 32]))
            .collect();
        let validators = ValidatorSet::new(
            "fly-integration",
            validator_keys
                .iter()
                .map(|key| key.verifying_key().to_bytes()),
        )
        .expect("validator set");
        let store = open_shared_store(
            std::env::temp_dir().join(format!(
                "fly-node-tls-integration-{}.store",
                std::process::id()
            )),
            LedgerState::new("fly-integration"),
            &validators,
        )
        .expect("open test store");

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let address = listener.local_addr().expect("listener address");
        let stop = Arc::new(AtomicBool::new(false));
        let server_stop = Arc::clone(&stop);
        let server_store = Arc::clone(&store);
        let server = thread::spawn(move || {
            run_tls_p2p_listener_until(
                listener,
                server_tls,
                "fly-integration".into(),
                "node-server".into(),
                vec![client_pin],
                server_store,
                server_stop,
            )
        });

        let socket = TcpStream::connect_timeout(&address, Duration::from_secs(2))
            .expect("connect to test node");
        let mut client = crate::tls_transport::connect_tls_for_validator(
            socket,
            client_tls,
            crate::server_name("localhost").expect("valid server name"),
            server_pin,
        )
        .expect("pinned mutual TLS handshake");
        let hello = PeerMessage::Hello {
            protocol_version: crate::p2p::P2P_PROTOCOL_VERSION,
            chain_id: "fly-integration".into(),
            best_height: 0,
            tip_hash: [0; 32],
        };
        let remote = exchange_tls_hello(&mut client, &hello, "fly-integration")
            .expect("chain-bound peer hello");
        assert!(matches!(
            remote,
            PeerMessage::Hello { ref chain_id, .. } if chain_id == "fly-integration"
        ));

        crate::tcp_transport::write_message_io(&mut client, &PeerMessage::Ping { nonce: 77 })
            .expect("write ping");
        let response = crate::tcp_transport::read_message_io(&mut client).expect("read pong");
        assert!(matches!(response, PeerMessage::Pong { nonce: 77 }));

        drop(client);
        stop.store(true, Ordering::Release);
        let deadline = Instant::now() + Duration::from_secs(3);
        while !server.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        assert!(
            server.is_finished(),
            "listener did not stop within deadline"
        );
        server
            .join()
            .expect("listener thread")
            .expect("clean listener shutdown");
    }

    #[test]
    fn client_rejects_valid_ca_certificate_with_wrong_validator_pin() {
        let (server_tls, client_tls, server_pin, _client_pin) = test_tls_configs();
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let address = listener.local_addr().expect("listener address");
        let server = thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept client");
            accept_tls(socket, server_tls).expect("complete mutual TLS handshake");
        });

        let socket = TcpStream::connect_timeout(&address, Duration::from_secs(2))
            .expect("connect to test TLS endpoint");
        let wrong_pin = [0xA5; 32];
        assert_ne!(wrong_pin, server_pin);
        let result = crate::tls_transport::connect_tls_for_validator(
            socket,
            client_tls,
            crate::server_name("localhost").expect("valid server name"),
            wrong_pin,
        );
        assert!(
            result.is_err(),
            "a CA-valid but unpinned leaf must be rejected"
        );
        server.join().expect("TLS server thread");
    }
}
