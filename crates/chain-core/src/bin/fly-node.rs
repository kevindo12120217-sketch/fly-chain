//! FLY CHAIN authenticated TLS node entry point.
//!
//! Starts a serving-only P2P node. It verifies/replays the local certified
//! chain store before listening. It does not run block production or BFT rounds.

use std::{
    env, fs,
    io::Read,
    net::TcpListener,
    process,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

use rustls::pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer};

const MAX_GENESIS_FILE_BYTES: u64 = 16 * 1024 * 1024;

use fly_chain_core::{
    mutual_tls_client_config, mutual_tls_server_config, open_shared_store,
    run_tls_p2p_listener_until, spawn_background_sync, BackgroundSyncConfig, LedgerState,
    ValidatorSet,
};

fn usage() {
    eprintln!(
        "Usage: fly-node --chain-id ID --node-id ID --store PATH --genesis FILE \\\n\
         --validators PUBKEY[,PUBKEY...] --listen HOST:PORT \\\n\
         --tls-cert FILE --tls-key FILE --client-ca FILE --peer-pins SHA256[,SHA256...] \\\n\
         [--sync-peer HOST:PORT --peer-server-name DNS --peer-ca FILE \\\n\
         --client-cert FILE --client-key FILE --peer-pin SHA256]"
    );
}

fn parse_hex32(value: &str, label: &str) -> Result<[u8; 32], String> {
    let input = value.as_bytes();
    if input.len() != 64 {
        return Err(format!(
            "{label} must contain exactly 64 hexadecimal characters"
        ));
    }

    fn nibble(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    let mut output = [0u8; 32];
    for (index, byte) in output.iter_mut().enumerate() {
        let high = nibble(input[index * 2]);
        let low = nibble(input[index * 2 + 1]);
        *byte = match (high, low) {
            (Some(high), Some(low)) => (high << 4) | low,
            _ => return Err(format!("{label} contains non-hexadecimal characters")),
        };
    }
    Ok(output)
}

fn read_certificates(path: &str) -> Result<Vec<CertificateDer<'static>>, String> {
    CertificateDer::pem_file_iter(path)
        .map_err(|error| format!("cannot open certificate file {path}: {error}"))?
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

fn load_genesis(path: &str, expected_chain_id: &str) -> Result<LedgerState, String> {
    // Bound local configuration input before allocating/parsing it. The extra
    // byte distinguishes an exactly-at-limit file from an oversized one, and
    // reading through take() avoids a metadata/read time-of-check race.
    let file = fs::File::open(path)
        .map_err(|error| format!("cannot open genesis file {path}: {error}"))?;
    let mut bytes = Vec::new();
    file.take(MAX_GENESIS_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read genesis file {path}: {error}"))?;
    if bytes.len() as u64 > MAX_GENESIS_FILE_BYTES {
        return Err(format!(
            "genesis file {path} exceeds the {} MiB limit",
            MAX_GENESIS_FILE_BYTES / (1024 * 1024)
        ));
    }
    let genesis: LedgerState = serde_json::from_slice(&bytes)
        .map_err(|error| format!("cannot parse genesis JSON {path}: {error}"))?;
    if genesis.chain_id != expected_chain_id {
        return Err("genesis chain_id does not match --chain-id".into());
    }
    if genesis
        .accounts
        .keys()
        .any(|address| address.trim().is_empty())
    {
        return Err("genesis contains an empty account address".into());
    }
    Ok(genesis)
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

    const ALLOWED: &[&str] = &[
        "chain-id",
        "node-id",
        "store",
        "genesis",
        "validators",
        "listen",
        "tls-cert",
        "tls-key",
        "client-ca",
        "peer-pins",
        "sync-peers",
        "sync-peer",
        "peer-server-name",
        "peer-ca",
        "client-cert",
        "client-key",
        "peer-pin",
    ];
    if let Some(unknown) = values.keys().find(|key| !ALLOWED.contains(&key.as_str())) {
        return Err(format!("unknown argument --{unknown}"));
    }
    if values.contains_key("sync-peers") && values.contains_key("sync-peer") {
        return Err("use only one of --sync-peers or --sync-peer".into());
    }

    let chain_id = required(&values, "chain-id")?.to_owned();
    if chain_id.is_empty() || chain_id.len() > 64 {
        return Err("--chain-id must contain 1..=64 bytes".into());
    }
    let node_id = required(&values, "node-id")?.to_owned();
    if node_id.trim().is_empty() {
        return Err("--node-id must not be empty".into());
    }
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
    let server_key = PrivateKeyDer::from_pem_file(required(&values, "tls-key")?)
        .map_err(|error| format!("cannot parse TLS private key: {error}"))?;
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

    let genesis = load_genesis(required(&values, "genesis")?, &chain_id)?;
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

    let _sync_worker = if let Some(peer_addresses) =
        values.get("sync-peers").or_else(|| values.get("sync-peer"))
    {
        let peer_name = required(&values, "peer-server-name")?;
        let peer_ca = read_certificates(required(&values, "peer-ca")?)?;
        let client_chain = read_certificates(required(&values, "client-cert")?)?;
        let client_key = PrivateKeyDer::from_pem_file(required(&values, "client-key")?)
            .map_err(|error| format!("cannot parse outbound TLS client key: {error}"))?;
        let client_tls = Arc::new(
            mutual_tls_client_config(peer_ca, client_chain, client_key)
                .map_err(|error| format!("invalid outbound TLS client configuration: {error}"))?,
        );
        let peer_pin = parse_hex32(
            required(&values, "peer-pin")?,
            "peer certificate SHA-256 pin",
        )?;
        Some(
            spawn_background_sync(BackgroundSyncConfig {
                addresses: peer_addresses
                    .split(',')
                    .map(str::trim)
                    .map(str::to_owned)
                    .collect(),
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
        if _sync_worker.is_some() {
            "+background-sync"
        } else {
            ""
        }
    );

    let stop = Arc::new(AtomicBool::new(false));
    let signal_stop = Arc::clone(&stop);
    ctrlc::set_handler(move || signal_stop.store(true, Ordering::Release))
        .map_err(|error| format!("cannot install shutdown signal handler: {error}"))?;

    let listener_result = run_tls_p2p_listener_until(
        listener,
        tls_config,
        chain_id,
        node_id,
        pins,
        store,
        Arc::clone(&stop),
    )
    .map_err(|error| format!("node listener stopped: {error:?}"));

    // Always stop and join the outbound worker, even if the listener exits
    // with an error. The worker's socket timeouts bound shutdown latency.
    let sync_result = if let Some(worker) = _sync_worker {
        worker
            .shutdown()
            .map_err(|error| format!("background sync shutdown failed: {error:?}"))
    } else {
        Ok(())
    };
    listener_result.and(sync_result)
}

fn main() {
    if let Err(error) = run() {
        eprintln!("fly-node: {error}");
        usage();
        process::exit(2);
    }
}

#[cfg(test)]
mod genesis_config_tests {
    use super::*;

    fn temp_genesis_path() -> std::path::PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        std::env::temp_dir().join(format!("fly-node-genesis-{}-{nonce}.json", process::id()))
    }

    #[test]
    fn rejects_oversized_genesis_file_before_json_parsing() {
        let path = temp_genesis_path();
        let oversized = vec![b' '; (MAX_GENESIS_FILE_BYTES + 1) as usize];
        fs::write(&path, oversized).expect("write oversized genesis fixture");

        let error = load_genesis(path.to_str().expect("UTF-8 temp path"), "fly-testnet")
            .expect_err("oversized genesis must be rejected");
        assert!(error.contains("exceeds the 16 MiB limit"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn parses_hex32_case_insensitively() {
        let parsed =
            parse_hex32("0123456789abcdef".repeat(4).as_str(), "test value").expect("valid hex");
        assert_eq!(parsed[0], 0x01);
        assert_eq!(parsed[1], 0x23);
        assert_eq!(parsed[31], 0xef);
    }

    #[test]
    fn rejects_non_ascii_hex_without_panicking() {
        let invalid = "é".repeat(32);
        assert!(parse_hex32(&invalid, "test value").is_err());
    }

    #[test]
    fn loads_genesis_and_checks_chain_identity() {
        let path = temp_genesis_path();
        fs::write(
            &path,
            r#"{
                "chain_id": "fly-testnet",
                "accounts": {
                    "fly1example": { "balance": 12345, "nonce": 2 }
                },
                "fee_pool": 7
            }"#,
        )
        .expect("write genesis fixture");

        let genesis = load_genesis(path.to_str().expect("UTF-8 temp path"), "fly-testnet")
            .expect("valid genesis");
        assert_eq!(genesis.chain_id, "fly-testnet");
        assert_eq!(genesis.accounts["fly1example"].balance, 12345);
        assert_eq!(genesis.accounts["fly1example"].nonce, 2);
        assert_eq!(genesis.fee_pool, 7);
        assert!(load_genesis(path.to_str().expect("UTF-8 temp path"), "wrong-chain").is_err());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_genesis_with_empty_account_address() {
        let path = temp_genesis_path();
        fs::write(
            &path,
            r#"{
                "chain_id": "fly-testnet",
                "accounts": { " ": { "balance": 1, "nonce": 0 } },
                "fee_pool": 0
            }"#,
        )
        .expect("write invalid genesis fixture");
        assert!(load_genesis(path.to_str().expect("UTF-8 temp path"), "fly-testnet").is_err());
        let _ = fs::remove_file(path);
    }
}
