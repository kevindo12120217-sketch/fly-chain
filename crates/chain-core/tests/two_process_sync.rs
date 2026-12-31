#![cfg(unix)]

use std::{
    fs,
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use ed25519_dalek::{Signer, SigningKey};
use fly_chain_core::{
    address_from_public_key, consensus::block_certificate_signing_bytes, AccountState,
    CertifiedBlock, LedgerState, PersistentChain, SignedBlock, SignedTransaction, Transaction,
    ValidatorSet, ValidatorSignature,
};
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, ExtendedKeyUsagePurpose, IsCa, KeyPair,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const CHAIN_ID: &str = "fly-process-sync-test";

fn temp_dir() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let path =
        std::env::temp_dir().join(format!("fly-process-sync-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&path).expect("create fixture directory");
    path
}

fn free_address() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("reserve ephemeral port");
    listener
        .local_addr()
        .expect("read ephemeral address")
        .to_string()
}

fn wait_until_listening(child: &mut Child, address: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = child.try_wait().expect("poll node process") {
            panic!("node exited before listening: {status}");
        }
        if TcpStream::connect(address).is_ok() {
            return;
        }
        assert!(Instant::now() < deadline, "node did not bind {address}");
        thread::sleep(Duration::from_millis(50));
    }
}

fn write_identity(
    directory: &Path,
    prefix: &str,
    ca: &Certificate,
    ca_key: &KeyPair,
    usage: ExtendedKeyUsagePurpose,
) -> ([u8; 32], String, String) {
    let key = KeyPair::generate().expect("generate identity key");
    let mut params =
        CertificateParams::new(vec!["localhost".to_owned()]).expect("certificate params");
    params.extended_key_usages = vec![usage];
    let certificate = params.signed_by(&key, ca, ca_key).expect("sign identity");
    let cert_path = directory.join(format!("{prefix}.pem"));
    let key_path = directory.join(format!("{prefix}.key"));
    fs::write(&cert_path, certificate.pem()).expect("write certificate PEM");
    fs::write(&key_path, key.serialize_pem()).expect("write private key PEM");
    let pin: [u8; 32] = Sha256::digest(certificate.der().as_ref()).into();
    (
        pin,
        cert_path
            .to_str()
            .expect("UTF-8 certificate path")
            .to_owned(),
        key_path.to_str().expect("UTF-8 key path").to_owned(),
    )
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn stop_node(child: &mut Child) {
    if child.try_wait().expect("poll child").is_some() {
        return;
    }
    let status = Command::new("kill")
        .arg("-INT")
        .arg(child.id().to_string())
        .status()
        .expect("send graceful interrupt");
    assert!(status.success(), "failed to signal node process");
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if child.try_wait().expect("poll shutdown").is_some() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "node did not shut down gracefully"
        );
        thread::sleep(Duration::from_millis(50));
    }
}

fn validator_fixture() -> (Vec<SigningKey>, ValidatorSet, LedgerState, SigningKey) {
    let validators: Vec<SigningKey> = (1u8..=4)
        .map(|n| SigningKey::from_bytes(&[n; 32]))
        .collect();
    let set = ValidatorSet::new(
        CHAIN_ID,
        validators.iter().map(|key| key.verifying_key().to_bytes()),
    )
    .expect("validator set");
    let sender_key = SigningKey::from_bytes(&[99u8; 32]);
    let sender = address_from_public_key(&sender_key.verifying_key().to_bytes());
    let mut genesis = LedgerState::new(CHAIN_ID);
    genesis.accounts = BTreeMap::from([(
        sender,
        AccountState {
            balance: 100,
            nonce: 0,
        },
    )]);
    (validators, set, genesis, sender_key)
}

fn seed_one_certified_block(
    store_path: &Path,
    genesis: LedgerState,
    validators: &[SigningKey],
    validator_set: &ValidatorSet,
    sender_key: &SigningKey,
) {
    let mut store =
        PersistentChain::open(store_path, genesis, validator_set).expect("open seed store");
    let sender = address_from_public_key(&sender_key.verifying_key().to_bytes());
    let transaction = Transaction {
        chain_id: CHAIN_ID.into(),
        from: sender,
        to: "fly1processrecipient".into(),
        nonce: 0,
        amount: 10,
        fee: 1,
    };
    let signed_transaction = SignedTransaction {
        transaction: transaction.clone(),
        public_key: sender_key.verifying_key().to_bytes(),
        signature: sender_key
            .sign(&fly_chain_core::auth::signing_bytes(&transaction))
            .to_bytes(),
    };
    let block = store
        .chain()
        .build_block(1_000, vec![transaction])
        .expect("build deterministic block");
    let certificate_message = block_certificate_signing_bytes(CHAIN_ID, &block.hash());
    let certificates = validators
        .iter()
        .take(3)
        .map(|key| ValidatorSignature {
            validator_address: address_from_public_key(&key.verifying_key().to_bytes()),
            signature: key.sign(&certificate_message).to_bytes(),
        })
        .collect();
    store
        .append_certified_block(
            CertifiedBlock {
                signed_block: SignedBlock {
                    block,
                    signed_transactions: vec![signed_transaction],
                },
                certificates,
            },
            validator_set,
        )
        .expect("persist certified seed block");
}

#[test]
fn two_independent_fly_nodes_sync_a_certified_block_over_pinned_mutual_tls() {
    let directory = temp_dir();
    let (validator_keys, validators, genesis, sender_key) = validator_fixture();
    let genesis_path = directory.join("genesis.json");
    fs::write(
        &genesis_path,
        serde_json::to_vec(&genesis).expect("serialize genesis"),
    )
    .expect("write genesis");
    let validator_arg = validator_keys
        .iter()
        .map(|key| hex(&key.verifying_key().to_bytes()))
        .collect::<Vec<_>>()
        .join(",");

    let ca_key = KeyPair::generate().expect("generate CA key");
    let mut ca_params = CertificateParams::default();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca = ca_params.self_signed(&ca_key).expect("self-sign CA");
    let ca_path = directory.join("ca.pem");
    fs::write(&ca_path, ca.pem()).expect("write CA certificate");
    let ca_path = ca_path.to_str().expect("UTF-8 CA path").to_owned();

    let (a_server_pin, a_server_cert, a_server_key) = write_identity(
        &directory,
        "a-server",
        &ca,
        &ca_key,
        ExtendedKeyUsagePurpose::ServerAuth,
    );
    let (a_client_pin, _a_client_cert, _a_client_key) = write_identity(
        &directory,
        "a-client",
        &ca,
        &ca_key,
        ExtendedKeyUsagePurpose::ClientAuth,
    );
    let (_b_server_pin, b_server_cert, b_server_key) = write_identity(
        &directory,
        "b-server",
        &ca,
        &ca_key,
        ExtendedKeyUsagePurpose::ServerAuth,
    );
    let (b_client_pin, b_client_cert, b_client_key) = write_identity(
        &directory,
        "b-client",
        &ca,
        &ca_key,
        ExtendedKeyUsagePurpose::ClientAuth,
    );

    let a_store = directory.join("node-a.store");
    let b_store = directory.join("node-b.store");
    seed_one_certified_block(
        &a_store,
        genesis.clone(),
        &validator_keys,
        &validators,
        &sender_key,
    );
    let b_empty = PersistentChain::open(&b_store, genesis.clone(), &validators)
        .expect("create empty destination store");
    drop(b_empty);
    let b_genesis_bytes = fs::read(&b_store).expect("read empty destination snapshot");

    let a_address = free_address();
    let b_address = free_address();
    let binary = env!("CARGO_BIN_EXE_fly-node");
    let mut node_b = Command::new(binary)
        .args([
            "--chain-id",
            CHAIN_ID,
            "--node-id",
            "process-node-b",
            "--store",
            b_store.to_str().unwrap(),
            "--genesis",
            genesis_path.to_str().unwrap(),
            "--validators",
            &validator_arg,
            "--listen",
            &b_address,
            "--tls-cert",
            &b_server_cert,
            "--tls-key",
            &b_server_key,
            "--client-ca",
            &ca_path,
            "--peer-pins",
            &hex(&a_client_pin),
            "--sync-peers",
            &a_address,
            "--peer-server-name",
            "localhost",
            "--peer-ca",
            &ca_path,
            "--client-cert",
            &b_client_cert,
            "--client-key",
            &b_client_key,
            "--peer-pin",
            &hex(&a_server_pin),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start node B");
    wait_until_listening(&mut node_b, &b_address);

    // Start the seed only after B is listening. B must recover from failed
    // initial dials and reconnect once the trusted seed becomes available.

    let mut node_a = Command::new(binary)
        .args([
            "--chain-id",
            CHAIN_ID,
            "--node-id",
            "process-node-a",
            "--store",
            a_store.to_str().unwrap(),
            "--genesis",
            genesis_path.to_str().unwrap(),
            "--validators",
            &validator_arg,
            "--listen",
            &a_address,
            "--tls-cert",
            &a_server_cert,
            "--tls-key",
            &a_server_key,
            "--client-ca",
            &ca_path,
            "--peer-pins",
            &hex(&b_client_pin),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start node A");
    wait_until_listening(&mut node_a, &a_address);

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut synced = false;
    while Instant::now() < deadline {
        if node_b.try_wait().expect("poll node B").is_some() {
            break;
        }
        if fs::read(&b_store)
            .map(|bytes| bytes != b_genesis_bytes)
            .unwrap_or(false)
        {
            synced = true;
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }

    stop_node(&mut node_b);
    stop_node(&mut node_a);
    assert!(
        synced,
        "node B did not persist the certified block from node A"
    );

    let reopened = PersistentChain::open(&b_store, genesis, &validators)
        .expect("reopen synchronized destination store");
    assert_eq!(reopened.height(), 1, "destination must replay synced block");
    let recipient = reopened
        .chain()
        .state()
        .accounts
        .get("fly1processrecipient")
        .expect("synced transfer recipient");
    assert_eq!(recipient.balance, 10);

    fs::remove_dir_all(directory).expect("remove process test fixtures");
}
