use ed25519_dalek::{Signer, SigningKey};
use fly_chain_core::{
    address_from_public_key, consensus::block_certificate_signing_bytes, AccountState,
    CertifiedBlock, Chain, LedgerState, SignedBlock, SignedTransaction, Transaction, ValidatorSet,
    ValidatorSignature,
};
use std::collections::BTreeMap;

#[test]
fn independent_replicas_accept_same_certified_block_and_reach_same_state_root() {
    let validator_keys: Vec<SigningKey> = (1u8..=4)
        .map(|n| SigningKey::from_bytes(&[n; 32]))
        .collect();
    let validators = ValidatorSet::new(
        "fly-replica-test",
        validator_keys
            .iter()
            .map(|key| key.verifying_key().to_bytes()),
    )
    .unwrap();

    let sender_key = SigningKey::from_bytes(&[99; 32]);
    let sender_public_key = sender_key.verifying_key().to_bytes();
    let sender = address_from_public_key(&sender_public_key);
    let genesis = LedgerState {
        chain_id: "fly-replica-test".into(),
        accounts: BTreeMap::from([(
            sender.clone(),
            AccountState {
                balance: 1_000,
                nonce: 0,
            },
        )]),
        fee_pool: 0,
    };

    let proposer = Chain::from_genesis_state(genesis.clone());
    let replicas = vec![
        Chain::from_genesis_state(genesis.clone()),
        Chain::from_genesis_state(genesis.clone()),
        Chain::from_genesis_state(genesis.clone()),
        Chain::from_genesis_state(genesis),
    ];

    let transaction = Transaction {
        chain_id: "fly-replica-test".into(),
        from: sender,
        to: "fly1recipient".into(),
        nonce: 0,
        amount: 125,
        fee: 2,
    };
    let signed_transaction = SignedTransaction {
        transaction: transaction.clone(),
        public_key: sender_public_key,
        signature: sender_key
            .sign(&fly_chain_core::auth::signing_bytes(&transaction))
            .to_bytes(),
    };
    let block = proposer.build_block(1_000, vec![transaction]).unwrap();
    let signed_block = SignedBlock {
        block,
        signed_transactions: vec![signed_transaction],
    };

    let certificate_payload =
        block_certificate_signing_bytes("fly-replica-test", &signed_block.block.hash());
    let certificates = validator_keys
        .iter()
        .take(3)
        .map(|key| ValidatorSignature {
            validator_address: address_from_public_key(&key.verifying_key().to_bytes()),
            signature: key.sign(&certificate_payload).to_bytes(),
        })
        .collect();
    let certified = CertifiedBlock {
        signed_block,
        certificates,
    };

    let mut roots = Vec::new();
    let mut tips = Vec::new();
    for mut replica in replicas {
        replica
            .append_certified_block(certified.clone(), &validators)
            .unwrap();
        roots.push(replica.state().state_root());
        tips.push(replica.tip_hash());
        assert_eq!(replica.height(), 1);
    }

    assert!(roots.iter().all(|root| *root == roots[0]));
    assert!(tips.iter().all(|tip| *tip == tips[0]));
}
