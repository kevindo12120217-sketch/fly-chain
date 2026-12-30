# FLY CHAIN — Independent blockchain core

Status: architecture direction only. No production blockchain, consensus, shielded protocol, validator network, or native transferable coin is implemented.

## Core decision

FLY CHAIN is an independent Layer-1 blockchain with its own native FLY asset, consensus rules, validator/node software, transaction format, state machine, network protocol, and official wallets.

Bitcoin and Ethereum are security and architecture references. FLY is not an ERC-20 token, BEP-20 token, TRC-20 token, Solana token, Bitcoin sidechain, Ethereum rollup, or a token whose operation depends on those networks.

Flysmartglobal is a future application ecosystem that may accept native FLY as payment after the chain and payment integration are independently tested. It is not the consensus operator and must not control users' spending keys.

## Product quality goals — secure, private, fast, and low-cost

FLY CHAIN aims to compete with leading Layer-1 networks on independently measured security, privacy, usability, performance, and predictable fees. "Top one" is an ambition, not a claim or guarantee. It must be earned through open specifications, reproducible benchmarks, independent audits, diverse operators, and years of safe operation.

### Priority order

1. **Security and correctness:** no shortcuts in consensus validation, cryptography, supply accounting, or key custody.
2. **Privacy by default:** ordinary native FLY payments are shielded by protocol design. Public nodes and explorers must not expose customer balances, payment histories, sender-recipient links, or amounts.
3. **Fast finality and low fees:** optimize transaction propagation, proof verification, execution, storage, and consensus; keep fees predictable and anti-spam protections intact.
4. **Smart contracts and developer experience:** provide a contract platform without weakening or bypassing the shielded native-payment core.
5. **Decentralization and resilience:** support independent node operators, client diversity where feasible, transparent upgrades, and recovery under faults.

### Smart-contract privacy boundary

Native FLY transfers remain shielded by default. General-purpose EVM-compatible contracts are transparent by default and may reveal calldata, storage, events, and token balances. Therefore, EVM compatibility must not be allowed to silently turn ordinary FLY payments into public account transactions.

The contract execution architecture must be reviewed as a separate capability:
- First, protect the shielded native-asset state machine and consensus invariants.
- Then evaluate a deterministic smart-contract environment and its resource isolation.
- Any transparent contract/token functionality must clearly disclose its public data model.
- Confidential contracts may only be claimed after a reviewed design, formal security analysis, implementation, and independent audit. Do not invent private-contract cryptography.
- Contract calls must not bypass shielded transfer rules, supply conservation, fee accounting, or validator verification.

### Performance and fee measurement

Performance goals must be measured on public testnet under realistic validator distribution and adversarial load. Publish p50/p95/p99 inclusion and finality latency, sustained throughput, failure rate, hardware requirements, and fee distribution. Fast block intervals alone do not prove fast finality.

Fee rules must be deterministic and visible before signing. Maintain a small anti-spam floor, charge contract execution by bounded resource use, and test congestion behavior. Never promise zero fees, unlimited throughput, or a fixed fiat fee.

### Evidence required for a "leading blockchain" claim

- Independent protocol, consensus, cryptography, wallet, and contract audits with findings remediated.
- Public test vectors, reproducible builds, open-source node software, and independent validators.
- Published benchmark methodology and repeatable results.
- Tested incident response, upgrades, recovery, and responsible vulnerability disclosure.
- Clear privacy analysis including network metadata and third-party service limitations.

## What to learn from Bitcoin

- Independent full-node validation: each full node checks consensus rules and state transitions itself.
- Hash-linked block headers and authenticated commitments to make history tampering detectable.
- Deterministic transaction serialization, signature verification, replay/domain separation, and strict validation.
- Explicit prevention of double-spends.
- Publicly documented rules, test vectors, and reproducible independent verification.

Bitcoin's UTXO model is a design reference, not a requirement to expose FLY customer transactions. For shielded FLY notes, unique nullifiers and proof verification can serve the anti-double-spend role while protecting note details, subject to the selected protocol's security assumptions.

Bitcoin's Proof of Work is not copied by default. It requires a complete security/economic design and a reasoned decision.

## What to learn from Ethereum

- Clear separation of consensus/finality and transaction execution/state transition.
- Validator security, explicit fork-choice/finality rules, and penalties for objectively defined malicious behavior if Proof of Stake is selected.
- Multiple independent node/client implementations where feasible.
- Strict interfaces, protocol upgrade discipline, signed releases, and public specifications.
- Independent verification: neither a block producer nor a hosted RPC can declare an invalid state transition valid.

Ethereum's Proof of Stake is not copied by default. FLY must choose one coherent consensus design after threat modeling and simulation; do not mechanically combine Bitcoin mining and Ethereum staking.

## FLY-specific design

- Shielded-by-default transactions, with no public customer balance or public sender-recipient graph.
- Validators verify transaction authorization, zero-knowledge proofs, nullifier uniqueness, value conservation, fee rules, issuance, and consensus without learning private payment details.
- A privacy-preserving wallet scanning model for Android and iPhone.
- Hardware-backed key protection and a separately designed offline signer.
- Network metadata minimization and clear disclosure of residual risks.
- Public chain observability limited to consensus/network health and non-customer-level aggregate data where safe.

## Architecture boundaries

1. **P2P/network layer:** peer discovery, authenticated transport, message validation, rate limits, DoS protection.
2. **Consensus/finality layer:** block proposal, voting/mining decision, fork choice, finality, validator or miner security.
3. **Execution/state-transition layer:** deterministic verification of transactions, fees, issuance, and state updates.
4. **Privacy/cryptography layer:** shielded note format, proof verification, commitments, nullifiers, wallet scanning.
5. **Storage layer:** authenticated block/state storage and safe recovery/reindexing.
6. **Wallet layer:** keys, signing, recovery, offline signing, transaction intent confirmation.
7. **RPC/API layer:** explicit trust boundaries, minimal metadata collection, abuse controls.
8. **Explorer/observability layer:** public consensus health, not public customer-level shielded history.

## Non-negotiable invariants

- No invalid block may be accepted merely because a producer/validator signed it.
- All honest full nodes given the same valid chain history must derive the same state.
- No note may be spent twice, including across forks and reorganization handling.
- No transaction may create value outside the issuance and conservation rules.
- No proof-verification shortcut may bypass validation.
- A privacy failure must not be silently converted into a transparent customer payment.
- No single administrator may secretly change consensus rules or seize user spending keys.

## Decisions still open

- Select PoW, PoS, or another independently reviewed consensus mechanism; do not claim Bitcoin or Ethereum security by resemblance.
- Define block time, throughput targets, finality, reorganization limits, validator/miner admission, rewards, slashing, and network economics.
- Select an audited shielded protocol implementation only after reviewing its assumptions, licenses, maintenance, mobile feasibility, and audits.
- Define governance and emergency upgrade powers with transparent constraints.
- Define the native FLY issuance schedule, supply cap, fees, and validator/miner security budget.

## Build and verification sequence

1. Formal threat model and consensus decision record.
2. Deterministic state-transition specification and test vectors.
3. Local prototype for block validation and state transition using test assets only.
4. Independent multi-node test network with adversarial, reorg, partition, and DoS tests.
5. Shielded transaction proof integration only after cryptographic review.
6. Android/iOS wallet and offline signing tests.
7. External protocol, cryptography, consensus, and mobile security audits.
8. Public testnet, remediation, and explicit mainnet go/no-go decision.

## Current reality

This document clarifies project direction; it does not implement these features. Existing account-based Rust code is a legacy educational prototype and is not the production core. No live FLY chain, native transferable FLY, production consensus, privacy proof system, or secure wallet exists yet.
