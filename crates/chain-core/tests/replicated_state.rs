use ed25519_dalek::{Signer, SigningKey};
use fly_chain_core::{
    address_from_public_key, consensus::block_certificate_signing_bytes, AccountState,
    CertifiedBlock, Chain, LedgerState, SignedBlock, SignedTransaction, Transaction, ValidatorSet,
    ValidatorSignature,
};
use std::collections::BTreeMap;

#[test]
fn independent_replicas_reach_same_state_root_across_many_heights() {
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
                balance: 10_000,
                nonce: 0,
            },
        )]),
        fee_pool: 0,
    };

    let mut proposer = Chain::from_genesis_state(genesis.clone());
    let mut replicas = vec![
        Chain::from_genesis_state(genesis.clone()),
        Chain::from_genesis_state(genesis.clone()),
        Chain::from_genesis_state(genesis.clone()),
        Chain::from_genesis_state(genesis),
    ];

    for height in 1..=16u64 {
        let transaction = Transaction {
            chain_id: "fly-replica-test".into(),
            from: sender.clone(),
            to: "fly1recipient".into(),
            nonce: height - 1,
            amount: 1,
            fee: 1,
        };
        let signed_transaction = SignedTransaction {
            transaction: transaction.clone(),
            public_key: sender_public_key,
            signature: sender_key
                .sign(&fly_chain_core::auth::signing_bytes(&transaction))
                .to_bytes(),
        };
        let block = proposer
            .build_block(height * 1_000, vec![transaction])
            .unwrap();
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

        proposer
            .append_certified_block(certified.clone(), &validators)
            .unwrap();
        for replica in &mut replicas {
            replica
                .append_certified_block(certified.clone(), &validators)
                .unwrap();
        }

        let expected_root = proposer.state().state_root();
        let expected_tip = proposer.tip_hash();
        assert_eq!(proposer.height(), height);
        for replica in &replicas {
            assert_eq!(replica.height(), height);
            assert_eq!(replica.state().state_root(), expected_root);
            assert_eq!(replica.tip_hash(), expected_tip);
        }
    }
}
