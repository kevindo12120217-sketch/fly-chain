# CometBFT integration boundary and release plan

## Decision

FLY CHAIN will use CometBFT as the consensus engine rather than implement a
new BFT protocol in this repository. CometBFT provides deterministic
state-machine replication and an ABCI application boundary. Its ABCI 2.0
interface changes the old BeginBlock/DeliverTx/EndBlock flow into
FinalizeBlock and exposes the application hash from FinalizeBlock. These
semantics must be implemented as a coordinated protocol integration, not by
adding a dependency and continuing to use the current quorum certificate type.

The initial compatibility target for an engineering spike is the maintained
CometBFT v0.38 line (ABCI 2.0). Pin an exact patched release and verify current
security support before merging a production deployment. Do not use an
unreleased main branch or silently upgrade across minor protocol versions.

## Required application adapter

The repository currently has no executable node binary and no ABCI server.
The Rust chain core is a deterministic library, not an ABCI application.
Before a real testnet can be started, implement and test an ABCI 2.0 adapter
with these rules:

1. `Info` reports the exact chain ID, application version, committed height,
   and committed application hash.
2. `InitChain` validates a canonical FLY genesis document and derives the
   exact genesis State Root on every validator.
3. `CheckTx` performs bounded decoding, chain-ID checks, signature
   authentication, nonce/balance checks against the committed state, and
   returns deterministic error codes.
4. `PrepareProposal` constructs a deterministic, size-bounded proposal. It
   must not use local time, randomness, network state, or machine-specific
   ordering.
5. `ProcessProposal` validates the proposed transaction sequence and rejects
   invalid or non-canonical proposals deterministically.
6. `FinalizeBlock` executes the accepted transactions against a working copy,
   computes the post-state root, and returns that exact hash as the ABCI
   application hash. It must not publish partially executed state.
7. `Commit` durably commits the finalized state before acknowledging success.
   Crash recovery must replay or restore a state whose height and hash match
   CometBFT's committed height and app hash.
8. `Query` serves only committed state and reports its height/hash.
9. Snapshot export/import must validate chain ID, height, format version,
   payload bounds, and state root before activation.

The adapter must use the canonical FLY transaction encoding and execution
functions. It must not duplicate transaction semantics in a second language
or create a second, incompatible state-root algorithm.

## Validator key and safety

CometBFT owns consensus proposal/vote signing. The current FLY
`ValidatorSafetyStore` signs its own domain-specific vote payload and is not
a replacement for CometBFT's private-validator signer or anti-double-sign
state. Do not connect the two by translating signatures or by signing the
same consensus vote twice.

For production, use CometBFT's supported private-validator / remote-signer
mechanism, protect validator keys with exclusive access, and test restart,
backup rollback, process cloning, and signer failover. The local FLY journal
remains a separate prototype safety utility until a reviewed integration
design proves how it participates without conflicting with CometBFT.

## Four-validator local testnet

CometBFT's upstream Docker Compose guide documents a four-node local network.
That network alone is not a FLY testnet: each CometBFT node must connect to
its own FLY ABCI application instance. Do not point nodes at the built-in
CometBFT kvstore example and call it FLY.

After the ABCI adapter exists, add a reproducible four-validator compose
environment with:
- four CometBFT processes and four independent FLY ABCI processes;
- unique validator keys and persistent data volumes;
- fixed genesis and chain ID;
- authenticated/controlled RPC exposure (RPC must not be public by default);
- health checks and metrics;
- a test runner that submits signed FLY transactions and compares height,
  app hash, and FLY State Root from all four nodes.

The release test must kill/restart a validator, partition and reconnect peers,
submit malformed and replayed transactions, attempt conflicting proposals,
corrupt a local snapshot, and verify that all honest nodes converge to the
same committed height and application hash.

## Current implementation status

Implemented in the repository:
- deterministic FLY State Root;
- State Root commitment in block headers and block hashes;
- validation of post-execution State Root before block acceptance;
- static quorum certificate verification (not a BFT protocol);
- local persistent anti-double-sign journal (not CometBFT signer state);
- a four-replica deterministic execution test, expanded to sixteen certified
  heights.

Not implemented yet:
- ABCI 2.0 server/application;
- CometBFT node binary/configuration and genesis integration;
- CometBFT private-validator / remote signer integration;
- four independent CometBFT + FLY app processes;
- crash/partition/recovery network tests;
- production monitoring, key custody, or deployment automation.

Therefore the repository is not yet a multi-node FLY testnet, and no
production or mainnet readiness is claimed.
