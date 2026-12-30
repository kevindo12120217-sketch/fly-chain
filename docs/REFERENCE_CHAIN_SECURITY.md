# Bitcoin and Ethereum security patterns for FLY

Status: architecture study and requirements only. This is not an implementation, protocol selection, audit, or claim of equivalence to Bitcoin or Ethereum.

## Goal

Adopt proven security principles from Bitcoin and Ethereum where they fit an independent privacy-first chain. Preserve shielded transaction confidentiality without weakening consensus, asset accounting, or independent verification.

## Bitcoin-inspired requirements

### Independent validation
- Every validating node must independently verify every consensus-critical rule; do not trust block producers, RPC providers, explorers, or a majority API response.
- Publish a deterministic state-transition specification and test vectors so independent implementations can reproduce validation.
- Reject invalid blocks even if they are proposed or signed by an otherwise authorized producer.

### Tamper-evident history
- Use cryptographic block-header linking and a Merkle-style authenticated commitment to block contents.
- Define canonical block encoding, hash domains, versioning, and fork handling.
- Historical modification must be detectable and require defeating the chain's consensus security, not merely changing a database or explorer.

### Double-spend prevention and transaction authorization
- Bitcoin's UTXO model ensures a particular output can be spent only once and signatures authorize spending.
- For FLY's shielded-note model, use unique nullifiers and consensus-enforced nullifier-set membership/non-membership checks to prevent the same note being spent twice.
- Use transaction authorization proofs and signatures bound to the exact network, protocol version, transaction intent, and relevant fee fields.
- Validate value conservation and supply rules for every accepted state transition.

### Full-node security
- Provide a full validating node that independently checks blocks from genesis or a verifiably trusted checkpoint.
- A light wallet must clearly document what it verifies locally and what it trusts from remote nodes. Prefer multi-source checks and cryptographic proofs; do not present SPV-style inclusion evidence as full transaction-validity verification.

### Important non-copy decision
Bitcoin's Proof of Work is a complete economic and network security design, not a plug-in feature. FLY must not claim Bitcoin-level security by copying hash linking or proof-of-work code. Any PoW choice requires its own analysis of hash power distribution, mining economics, difficulty adjustment, energy costs, and attack incentives.

## Ethereum-inspired requirements

### Separate consensus and transaction execution responsibilities
- Study Ethereum's modular split between execution clients and consensus clients.
- Define strict interfaces between FLY's block execution/state-transition engine and its consensus/finality engine.
- A consensus client must not be able to make invalid state transitions valid; an execution engine must not unilaterally finalize blocks.
- Require authenticated local interfaces and robust validation at every boundary.

### Validator security
- If FLY selects Proof of Stake, specify validator admission, stake accounting, proposer selection, attestations/votes, fork choice, finality, slashing/equivocation handling, withdrawal rules, and recovery procedures before implementation.
- Model validator concentration, correlated client bugs, cloud/provider concentration, censorship, bribery, long-range attacks, weak-subjectivity assumptions, and network partitions.
- Protect validator keys with dedicated signing infrastructure, remote signers or hardware-backed controls where appropriate; separate consensus keys from withdrawal/recovery keys.
- Make validator penalties deterministic, bounded by explicit protocol rules, and test them against accidental as well as malicious faults.

### Client diversity and upgrades
- Encourage independent implementations of consensus-critical clients to reduce correlated implementation failures.
- Require reproducible builds, signed releases, public upgrade specifications, staged activation, and rollback/emergency procedures.
- Never let a single administrator, foundation key, or hosted service silently rewrite consensus rules.

## FLY privacy-specific adaptation

- Use shielded notes, commitments, nullifiers, encrypted note data, and zero-knowledge proofs only after independent cryptographic review.
- Validators must verify proof validity, nullifier uniqueness, fee rules, and conservation of value without learning individual shielded payment amounts or customer identities.
- Public commitments and nullifiers must not expose plaintext balances or a public customer transfer graph under the selected protocol's security assumptions.
- Wallets must scan and decrypt their own incoming notes locally using the user's keys.
- Keep transparent deposits/withdrawals and cross-chain bridges out of the initial privacy core unless their privacy leakage and accounting are explicitly specified and tested.

## Decisions required before implementation

1. Select a consensus family (PoW, PoS, or another reviewed design) based on a threat model and realistic validator/miner economics. Do not combine Bitcoin PoW and Ethereum PoS mechanically.
2. Specify finality and reorganization behavior, including what wallet confirmations mean.
3. Specify state-transition rules, authenticated data structures, nullifier storage, and supply invariants.
4. Define node roles, client interfaces, peer-to-peer protocol, RPC trust assumptions, and light-wallet proof model.
5. Complete attack simulations, adversarial tests, independent review, and testnet exercises.

## Acceptance tests

- Invalid block rejected even when proposed by an authorized producer.
- Historical block alteration detected by header and authenticated-state checks.
- Same shielded note cannot be spent twice, including in competing blocks or reorg scenarios.
- Invalid proof, malformed encoding, wrong network domain, replayed transaction, fee manipulation, and supply overflow are rejected.
- Independent full nodes given the same valid history derive identical state.
- Network partitions, validator equivocation, client disagreement, denial of service, and recovery scenarios are tested.
- Light-wallet UI accurately distinguishes inclusion proofs from full validation.

## References

- Bitcoin developer guide, block chain and proof of work: https://developer.bitcoin.org/devguide/block_chain.html
- Bitcoin developer guide, operating modes and full-node validation: https://developer.bitcoin.org/devguide/operating_modes.html
- Bitcoin developer guide, transactions and signatures: https://developer.bitcoin.org/devguide/transactions.html
- Ethereum node and client architecture: https://ethereum.org/developers/docs/nodes-and-clients/
- Ethereum node architecture: https://ethereum.org/developers/docs/nodes-and-clients/node-architecture/
- Ethereum consensus mechanisms: https://ethereum.org/developers/docs/consensus-mechanisms/

## Current status

This document records design requirements and reference patterns only. The FLY repository does not yet implement Bitcoin-style full validation, an Ethereum-style consensus/execution client split, a production consensus protocol, a shielded transaction verifier, or a live network.
