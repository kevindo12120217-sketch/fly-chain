//! FLY CHAIN authenticated TLS node entry point.
//!
//! Starts a serving-only P2P node. It verifies/replays the local certified
//! chain store before listening. It does not run block production or BFT rounds.

use std::{
    env,
    fs::File,
    io::BufReader,
    net::TcpListener,
    process,
    sync::Arc,
    time::Duration,
};

use fly_chain_core::{
    mutual_tls_client_config, mutual_tls_server_config, open_shared_store,
    run_tls_p2p_listener, server_name, spawn_background_sync, BackgroundSyncConfig, LedgerState,
    ValidatorSet,
};

fn usage() {
    eprintln!(
        "Usage: fly-node --chain-id ID --node-id ID --store PATH \\\n\
         --validators PUBKEY[,PUBKEY...] --listen HOST:PORT \\\n\
         --tls-cert FILE --tls-key FILE --client-ca FILE --peer-pins SHA256[,SHA256...] \\\n\
         [--sync-peer HOST:PORT --peer-server-name DNS --peer-ca FILE \\\n\
         --client-cert FILE --client-key FILE --peer-pin SHA256]"
    );
}

fn parse_hex32(value: &str, label: &str) -> Result<[u8; 32], String> {
    if value.len() != 64 {
        return Err(format!(
            "{label} must contain exactly 64 hexadecimal characters"
        ));
    }
    let mut bytes = [0u8; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16)
            .map_err(|_| format!("{label} contains non-hexadecimal characters"))?;
    }
    Ok(bytes)
}

fn read_certificates(
    path: &str,
) -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, String> {
    let file = File::open(path)
        .map_err(|error| format!("cannot open certificate file {path}: {error}"))?;
    rustls_pemfile::certs(&mut BufReader::new(file))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot parse certificates in {path}: {error}"))
}

fn required<'a>(
    values: &'a std::collections::BTreeMap<String, String>,
    key: &str,
) -> Result<&'a str, String> {
    values
        .get(key)
        .map(String::as_str)
        .ok_or_else(|| format!("missing --{key}"))
}

fn run() -> Result<(), String> {
    let mut values = std::collections::BTreeMap::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            usage();
            return Ok(());
        }
        let key = arg
            .strip_prefix("--")
            .ok_or_else(|| format!("unexpected argument: {arg}"))?;
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for --{key}"))?;
        if values.insert(key.to_owned(), value).is_some() {
            return Err(format!("duplicate argument --{key}"));
        }
    }

    let chain_id = required(&values, "chain-id")?.to_owned();
    if chain_id.is_empty() || chain_id.len() > 64 {
        return Err("--chain-id must contain 1..=64 bytes".into());
    }
    let node_id = required(&values, "node-id")?.to_owned();
    let store_path = required(&values, "store")?;
    let listen = required(&values, "listen")?;
    let validator_keys = required(&values, "validators")?
        .split(',')
        .map(|key| parse_hex32(key, "validator public key"))
        .collect::<Result<Vec<_>, _>>()?;
    let validators = ValidatorSet::new(chain_id.clone(), validator_keys)
        .map_err(|error| format!("invalid validator set: {error:?}"))?;

    let server_chain = read_certificates(required(&values, "tls-cert")?)?;
    let trusted_client_roots = read_certificates(required(&values, "client-ca")?)?;
    let key_file = File::open(required(&values, "tls-key")?)
        .map_err(|error| format!("cannot open TLS private key: {error}"))?;
    let server_key = rustls_pemfile::private_key(&mut BufReader::new(key_file))
        .map_err(|error| format!("cannot parse TLS private key: {error}"))?
        .ok_or_else(|| "TLS private key file contains no supported private key".to_string())?;
    let tls_config = Arc::new(
        mutual_tls_server_config(trusted_client_roots, server_chain, server_key)
            .map_err(|error| format!("invalid TLS server configuration: {error}"))?,
    );

    let pins = required(&values, "peer-pins")?
        .split(',')
        .map(|pin| parse_hex32(pin, "peer certificate SHA-256 pin"))
        .collect::<Result<Vec<_>, _>>()?;
    if pins.is_empty() {
        return Err("at least one --peer-pins entry is required".into());
    }

    let genesis = LedgerState::new(chain_id.clone());
    let store = open_shared_store(store_path, genesis, &validators)
        .map_err(|error| format!("chain store recovery failed: {error:?}"))?;
    let recovered = {
        let guard = store
            .lock()
            .map_err(|_| "chain store lock poisoned".to_string())?;
        (guard.height(), guard.tip_hash())
    };
    let listener = TcpListener::bind(listen)
        .map_err(|error| format!("cannot bind P2P listener at {listen}: {error}"))?;

    let _sync_worker = if let Some(peer_address) = values.get("sync-peer") {
        let peer_name = required(&values, "peer-server-name")?;
        let peer_ca = read_certificates(required(&values, "peer-ca")?)?;
        let client_chain = read_certificates(required(&values, "client-cert")?)?;
        let client_key_file = File::open(required(&values, "client-key")?)
            .map_err(|error| format!("cannot open outbound TLS client key: {error}"))?;
        let client_key = rustls_pemfile::private_key(&mut BufReader::new(client_key_file))
            .map_err(|error| format!("cannot parse outbound TLS client key: {error}"))?
            .ok_or_else(|| "outbound TLS client key file contains no supported key".to_string())?;
        let client_tls = Arc::new(
            mutual_tls_client_config(peer_ca, client_chain, client_key)
                .map_err(|error| format!("invalid outbound TLS client configuration: {error}"))?,
        );
        let peer_pin = parse_hex32(required(&values, "peer-pin")?, "peer certificate SHA-256 pin")?;
        let name = server_name(peer_name).map_err(|error| format!("invalid peer server name: {error}"))?;
        Some(
            spawn_background_sync(BackgroundSyncConfig {
                address: peer_address.clone(),
                server_name: peer_name.to_owned(),
                expected_peer_leaf_sha256: peer_pin,
                tls_config: client_tls,
                chain_id: chain_id.clone(),
                store: Arc::clone(&store),
                validators: validators.clone(),
                batch_limit: 64,
                retry_interval: Duration::from_secs(5),
            })
            .map_err(|error| format!("cannot start background sync worker: {error:?}"))?,
        )
    } else {
        None
    };

    println!("FLY CHAIN serving node started");
    println!("node_id={node_id}");
    println!("chain_id={chain_id}");
    println!(
        "listen={}",
        listener.local_addr().map_err(|e| e.to_string())?
    );
    println!("recovered_height={}", recovered.0);
    println!("trusted_validator_certificates={}", pins.len());
    println!(
        "mode=authenticated-tls-serving{}; consensus=disabled",
        if _sync_worker.is_some() { "+background-sync" } else { "" }
    );

    run_tls_p2p_listener(listener, tls_config, chain_id, node_id, pins, store)
        .map_err(|error| format!("node listener stopped: {error:?}"))
}

fn main() {
    if let Err(error) = run() {
        eprintln!("fly-node: {error}");
        usage();
        process::exit(2);
    }
}
