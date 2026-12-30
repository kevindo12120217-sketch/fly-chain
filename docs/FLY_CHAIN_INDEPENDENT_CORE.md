# FLY CHAIN — Independent blockchain core

Status: architecture direction only. No production blockchain, consensus, shielded protocol, validator network, or native transferable coin is implemented.

## Core decision

FLY CHAIN is an independent Layer-1 blockchain with its own native FLY asset, consensus rules, validator/node software, transaction format, state machine, network protocol, and official wallets.

Bitcoin and Ethereum are security and architecture references. FLY is not an ERC-20 token, BEP-20 token, TRC-20 token, Solana token, Bitcoin sidechain, Ethereum rollup, or a token whose operation depends on those networks.

Flysmartglobal is a future application ecosystem that may accept native FLY as payment after the chain and payment integration are independently tested. It is not the consensus operator and must not control users' spending keys.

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
