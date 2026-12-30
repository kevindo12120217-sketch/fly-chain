//! FLY CHAIN node bootstrap and persistent-store verification command.
//!
//! This executable opens the configured certified-chain store, replays and
//! verifies its contents, then prints the recovered chain status. It is a
//! bootstrap/inspection entry point, not yet a long-running consensus or P2P
//! node service. Validator public keys are configuration, never private keys.

use std::{env, process};

use fly_chain_core::{LedgerState, PersistentChain, ValidatorSet};

fn usage() {
    eprintln!(
        "Usage: fly-node --chain-id ID --store PATH --validators PUBKEY[,PUBKEY...]\n\
         Each validator public key must be 64 hexadecimal characters (32 bytes).\n\
         The command creates an empty genesis store if absent, or verifies and recovers it."
    );
}

fn parse_key(value: &str) -> Result<[u8; 32], String> {
    if value.len() != 64 {
        return Err("each validator public key must contain exactly 64 hex characters".into());
    }
    let mut key = [0u8; 32];
    for (index, byte) in key.iter_mut().enumerate() {
        let start = index * 2;
        *byte = u8::from_str_radix(&value[start..start + 2], 16)
            .map_err(|_| "validator public key contains non-hexadecimal characters".to_string())?;
    }
    Ok(key)
}

fn run() -> Result<(), String> {
    let mut chain_id = None;
    let mut store_path = None;
    let mut validators = None;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        let value = match arg.as_str() {
            "--chain-id" | "--store" | "--validators" => args
                .next()
                .ok_or_else(|| format!("missing value for {arg}"))?,
            "--help" | "-h" => {
                usage();
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}")),
        };
        match arg.as_str() {
            "--chain-id" => chain_id = Some(value),
            "--store" => store_path = Some(value),
            "--validators" => validators = Some(value),
            _ => unreachable!(),
        }
    }

    let chain_id = chain_id.ok_or_else(|| "missing --chain-id".to_string())?;
    if chain_id.is_empty() || chain_id.len() > 64 {
        return Err("--chain-id must contain between 1 and 64 UTF-8 bytes".into());
    }
    let store_path = store_path.ok_or_else(|| "missing --store".to_string())?;
    let validator_keys = validators
        .ok_or_else(|| "missing --validators".to_string())?
        .split(',')
        .map(parse_key)
        .collect::<Result<Vec<_>, _>>()?;

    let validator_set = ValidatorSet::new(chain_id.clone(), validator_keys)
        .map_err(|error| format!("invalid validator set: {error:?}"))?;
    let genesis = LedgerState::new(chain_id.clone());
    let chain = PersistentChain::open(&store_path, genesis, &validator_set)
        .map_err(|error| format!("chain store recovery failed: {error:?}"))?;

    let tip = chain
        .tip_hash()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    println!("FLY CHAIN store verified");
    println!("chain_id={chain_id}");
    println!("height={}", chain.height());
    println!("tip_hash={tip}");
    println!("validators={}", validator_set.len());
    println!("quorum_required={}", validator_set.quorum_size());
    println!("store={store_path}");
    println!("mode=bootstrap-and-recovery-check");
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("fly-node: {error}");
        usage();
        process::exit(2);
    }
}
