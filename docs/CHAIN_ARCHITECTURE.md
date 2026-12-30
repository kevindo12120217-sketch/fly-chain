# FLY CHAIN — EVM-Compatible Network Architecture

## Status

This document records the intended architecture and implementation gates. It is not evidence that an EVM chain, validator network, wallet, bridge, or mainnet currently exists.

## Product goal

Build an independent, EVM-compatible Layer-1 blockchain with a native FLY gas asset and support for Solidity smart contracts. The developer experience should be familiar to Ethereum and BNB Smart Chain users: EVM execution, JSON-RPC, chain ID, standard transaction formats, Solidity tooling, token contracts, and block explorers.

## Compatibility targets

- EVM bytecode execution with documented fork/version compatibility.
- Ethereum JSON-RPC methods needed by wallets, dApps, deployment tools, and explorers.
- Solidity and standard development tools such as Foundry, Hardhat, and Remix.
- ERC-20, ERC-721, and ERC-1155 interfaces through ordinary smart contracts.
- Wallet connection using a unique FLY CHAIN chain ID and native FLY gas currency.
- Event logs, receipts, transaction traces, contract verification, and archive/indexing support.

Compatibility must be tested method-by-method and opcode/precompile-by-precompile. Do not claim full BSC compatibility merely because a wallet can connect.

## Execution client strategy

Do not write a new EVM interpreter or cryptographic stack from scratch. Evaluate and pin a mature, maintained EVM execution client (for example, a suitable upstream Go Ethereum or Reth-based stack) and keep a documented patch set. The selected client must support the required JSON-RPC surface, state database, tracing, snapshots, and security updates.

The existing Rust `chain-core` and custom-token module are educational prototypes only. They are not an EVM execution engine and must not be treated as the source of truth for a production EVM chain. Before implementation, decide whether to retire them, retain them as test fixtures, or redesign them around the selected execution client.

## Consensus and validator model

Evaluate established consensus implementations rather than inventing consensus. A BSC-like delegated Proof of Staked Authority model is one possible direction, but it introduces validator concentration, governance, slashing, liveness, and key-custody risks. Compare it against a mature BFT design.

Before choosing a model, publish:
- validator admission, exit, rotation, and emergency removal rules;
- validator count, voting/staking power, quorum and finality assumptions;
- block time, timeout, fork-choice/finality behavior and reorg policy;
- reward, fee, slashing and governance rules;
- independent operator requirements and geographic/provider diversity;
- recovery, state sync, snapshot and upgrade procedures.

No single operator or development team should control all production validator keys.

## Native asset and token model

- FLY is the native gas and staking/reward asset, subject to final tokenomics.
- Proposed maximum supply of 1,000,000,000 FLY is a planning target only, not a finalized genesis allocation.
- EVM custom tokens should normally be deployed as audited Solidity contracts using standard interfaces (ERC-20/721/1155).
- A native precompile or privileged token factory is not required for initial compatibility and would add consensus-critical code; prefer ordinary contracts first.
- Define decimals, genesis allocations, issuance, fee handling, staking, vesting, governance, and upgrade policy before genesis.

## Network and infrastructure

Required components:
- bootnodes/peer discovery and P2P networking;
- multiple independently operated validators;
- public and authenticated RPC endpoints with rate limits;
- chain ID, genesis file, network configuration and seed nodes;
- transaction pool, block production, state database and snapshots;
- indexer and explorer database;
- metrics, logs, alerts, dashboards, backups and disaster recovery;
- reproducible builds, signed releases, dependency monitoring and incident response.

Separate public RPC nodes from validator nodes. Never expose validator signing keys to public RPC infrastructure.

## Wallet, explorer and developer platform

1. Wallet: create/import accounts locally, hardware-wallet support where feasible, clear network selection, token metadata warnings, transaction simulation and phishing protections.
2. Explorer: blocks, transactions, addresses, validators, contract source verification, token pages, logs and API.
3. Developer portal: RPC documentation, chain configuration, faucets for testnet only, Solidity examples, SDKs and deployment guides.
4. DApp ecosystem: publish standards and security guidance; do not imply that third-party dApps are endorsed or audited.

## Cross-chain roadmap

TRON, Solana, BNB Smart Chain and Ethereum integrations are separate projects. A bridge must have an explicit trust model, independent audits, caps, monitoring, emergency pause and tested recovery. Start with read-only indexing; then testnet transfers with strict limits. Never treat matching tickers as proof of the same asset.

## Delivery phases and acceptance gates

### Phase 0 — specification
- Decide execution client, consensus model, chain ID strategy, tokenomics and governance.
- Publish threat model, validator economics and RPC compatibility matrix.
- No real assets or public token sale.

### Phase 1 — local development network
- Run reproducible local multi-node network.
- Deploy Solidity contracts and exercise wallet/RPC flows.
- Automated unit, integration, fuzz, differential and regression tests.

### Phase 2 — public testnet
- Multiple independent validator operators.
- Public RPC, explorer, faucet, monitoring and incident drills.
- External security review and documented bug bounty process.

### Phase 3 — mainnet readiness
- Independent audits of client changes, consensus, genesis, contracts and operations.
- Validator diversity, key ceremonies, backups, recovery and upgrade drills.
- Legal/compliance review and public launch documentation.
- Explicit go/no-go approval; no automatic mainnet launch.

### Phase 4 — ecosystem and interoperability
- Wallet, explorer, developer portal and production RPC.
- Add cross-chain connections one network at a time after separate audits.

## Non-negotiable security principles

- Do not invent cryptography or consensus.
- Keep signing keys offline or in appropriate hardware-backed custody; never commit keys or seed phrases.
- Require multi-party controls for genesis, upgrades, bridge administration and emergency actions.
- Pin dependencies, monitor upstream security advisories, produce reproducible builds and publish release hashes.
- Use staged rollouts, rate limits, circuit breakers and tested rollback/recovery procedures.
- Do not handle real user funds until independent reviews and operational gates are complete.

## Current repository reality

The repository currently contains early Rust state/token prototypes and planning documents. It does not yet contain a functioning EVM client, consensus implementation, P2P node, validator set, JSON-RPC server, explorer, wallet, bridge, or deployed network.