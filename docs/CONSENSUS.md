# Consensus — Design Requirements

## Current status

The repository contains an experimental static validator quorum-certificate verifier in `crates/chain-core/src/consensus.rs`. It verifies transaction signatures and requires a unique set of validator signatures exceeding two-thirds of a configured static validator set before a certified block can be appended through `Chain::append_certified_block`.

This is a verification primitive only, not a complete Byzantine Fault Tolerant consensus protocol. It does not implement peer-to-peer networking, proposal/vote rounds, validator locking, view changes, fork choice, validator admission/removal, key rotation, slashing, or distributed state sync. A local single-process certified-block snapshot/replay store now exists, but it is not a distributed state-sync protocol. The validator set is supplied by the caller and is not dynamically governed. Do not use this prototype to secure real funds or claim a decentralized mainnet.

## Requirements

- Safety: honest validators must not finalize conflicting blocks under the documented fault assumptions.
- Liveness: the network should make progress when network and validator assumptions are satisfied.
- Validator identity, admission, removal, and key rotation must be specified.
- Voting power, quorum calculation, timeouts, view changes, and evidence of equivocation must be formally defined.
- Restart, state sync, snapshots, and network partitions must be tested.
- Validator signing keys must be protected with appropriate operational controls; a software signature check alone does not secure keys.

## Next engineering stages

1. Adopt and formally specify a reviewed BFT protocol rather than inventing a new one.
2. Implement round/height state, proposals, votes, locking, timeout and view-change rules.
3. Add authenticated peer networking and bounded message validation.
4. Persist validator safety state so restarts cannot cause conflicting votes.
5. Add validator-set transitions and chain-committed governance rules.
6. Test adversarial schedules, partitions, equivocation, crashes, and recovery across independently operated nodes.

## Release gate

Consensus must undergo adversarial testing, independent review, and multi-operator testnet operation before any mainnet consideration. A single developer-controlled node is not a decentralized validator network.
