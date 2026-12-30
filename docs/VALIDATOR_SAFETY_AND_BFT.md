# Validator safety journal and BFT integration boundary

## Implemented in this repository

The chain core includes `ValidatorSafetyStore` in
`crates/chain-core/src/validator_safety.rs`.

- Records a validator vote for a chain, height, round, and step.
- Domain-separates the signed vote payload and binds the block hash.
- Persists the signature journal before returning a signature.
- Returns the existing signature for an identical repeat request.
- Rejects a conflicting block hash for the same height/round/step.
- Checks the journal's chain ID and validator identity on reopen.
- Verifies all stored signatures when reopening the journal.
- Uses a bounded postcard snapshot, temporary file, fsync, and atomic rename.

This is a local anti-double-signing safety primitive, not a consensus engine.

## Important limitations

The journal is single-process. It does not coordinate two processes using the
same validator key. It cannot detect restoration of an older backup, disk
snapshot rollback, or cloning the same key and journal onto another machine.
File permissions and encrypted disks are operational requirements, not
implemented key custody. A production validator needs a hardware-backed or
remote monotonic anti-rollback mechanism, exclusive key ownership, monitored
backups, and a reviewed consensus implementation.

The current `ValidatorSet` and >2/3 certificate verifier remain static
verification primitives. They do not implement proposal/vote networking,
locking rules, timeout/view changes, validator-set transitions, fork choice,
or liveness. A certificate threshold alone is not BFT consensus.

## BFT adoption decision

Do not turn the existing certificate verifier into a home-grown BFT protocol.
The next production engineering step is to integrate a mature, version-pinned
and independently reviewed BFT engine (for example, a CometBFT-based stack)
through a narrow application interface. Before selecting a release, verify
the upstream version's maintenance status, security advisories, licensing,
state-machine interface, validator-key integration, and compatibility with
the FLY execution/state-root rules.

The integration must bind the committed application state root to the
finalized block, persist consensus safety state before signing, and replay
finalized blocks deterministically. The application must reject any finalized
block whose computed post-state root differs from the header commitment.

## Multi-node testnet release gates

A testnet is not complete until all of the following exist and pass:

1. A reproducible node binary and versioned configuration.
2. At least four independently operated validator processes with separate keys.
3. Authenticated, encrypted peer transport and explicit peer identity mapping.
4. Consensus proposal, vote, commit, timeout, and restart behavior driven by
   the selected BFT engine rather than an ad-hoc TCP message exchange.
5. State-root agreement across all nodes after every committed height.
6. Tests for validator crash/restart, network partitions, delayed/reordered
   messages, equivocation, disk-full errors, corrupted state, and recovery.
7. Monitoring, safe key provisioning, and documented operator procedures.

Until those gates pass, this repository is not a public or production testnet.
