# Consensus — Design Requirements

## Current status

No consensus algorithm is implemented in this repository. The project will evaluate an established Byzantine Fault Tolerant (BFT) design rather than inventing a new one.

## Requirements

- Safety: honest validators must not finalize conflicting blocks under the documented fault assumptions.
- Liveness: the network should make progress when network and validator assumptions are satisfied.
- Validator identity, admission, removal, and key rotation must be specified.
- Voting power, quorum calculation, timeouts, view changes, and evidence of equivocation must be formally defined.
- Restart, state sync, snapshots, and network partitions must be tested.

## Release gate

Consensus must undergo adversarial testing, independent review, and multi-operator testnet operation before any mainnet consideration. A single developer-controlled node is not a decentralized validator network.
