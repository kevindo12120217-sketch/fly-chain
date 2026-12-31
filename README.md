# FLY CHAIN

Independent privacy-first blockchain research and development project for the Flysmartglobal ecosystem.

> **Status: research prototype with an authenticated serving/syncing node (B1 work in progress). Not a live network.**
> This repository does not contain production-ready privacy, BFT consensus, a deployed mainnet, or a transferable FLY coin.

## Project direction

- Network: independent privacy-first Layer-1; privacy is designed into the protocol.
- Research candidate: shielded-note transactions with zero-knowledge proofs, inspired by modern Orchard-style designs. This is a research direction, not a finalized cryptographic selection.
- Native asset: FLY.
- Proposed maximum supply: 1,000,000,000 FLY (not finalized; supply integrity must be proven by protocol rules).
- Wallet: official self-custody FLY Wallet for Android and iPhone.
- Trust Wallet: not assumed compatible. EVM custom-network support does not provide shielded transaction support.
- Interoperability: deferred until the privacy core is implemented and independently reviewed.

## Repository layout

- `docs/PRIVACY_ARCHITECTURE.md` — privacy-first protocol direction and phases.
- `docs/PRIVACY_THREAT_MODEL.md` — assets, adversaries, limitations, and mitigations.
- `docs/PRIVACY_AND_EXCHANGE_BOUNDARIES.md` — public-chain privacy goals and what exchanges can still observe.
- `docs/COLD_WALLET_DESIGN.md` — offline signer and cold-custody design.
- `docs/FLY_WALLET_SECURITY_IMPLEMENTATION.md` — wallet key protection, mobile integration requirements, offline signing, and release gates.
- `docs/FORMAT_VERSIONING_AND_MIGRATION.md` — current prototype format versions, breaking bincode-to-postcard change, and migration release requirements.
- `docs/FLY_WALLET_REQUIREMENTS.md` — requirements for the official mobile wallet.
- `docs/PROTOCOL.md` — initial protocol notes.
- `docs/CONSENSUS.md` — validator certificate prototype, BFT requirements, and consensus roadmap.
- `docs/TOKENOMICS.md` — decisions required before defining FLY issuance.
- `docs/SECURITY.md` — security and release gates.
- `docs/CROSS_CHAIN_SECURITY.md` — deferred cross-chain security requirements.
- `docs/MULTICHAIN_CORE_AND_ADOPTION.md` — ten external network adapters and adoption context.\n- `docs/INVESTOR_AND_ECOSYSTEM_STRATEGY.md` — investor readiness, ecosystem adoption, funding stages, governance, tokenomics transparency, and measurable release gates.
- `docs/SMART_CONTRACTS_AND_TOKEN_LIFECYCLE.md` — EVM-compatible smart-contract direction, native FLY vs user-created tokens, testnet/mainnet release gates, and privacy boundaries.
- `docs/FLY_TRAVEL_PAYMENT_ARCHITECTURE.md` — traveler checkout, merchant settlement, refunds, and multi-chain FLY design.
- `docs/FLYUSD_STABLECOIN_DESIGN.md` — proposed 1 USD target, reserve/redemption requirements, dedicated mint/burn controls, and release gates.
- `docs/FLYSMARTGLOBAL_CHECKOUT_INTEGRATION.md` — future checkout API contract and payment verification requirements.
- `crates/merchant-payments` — deterministic Rust invoice/payment state-machine prototype; no live chain verification or deployed API.
- `crates/fly-wallet-core` — encrypted local keystore and Ed25519 signing prototype; not yet a mobile app or audited wallet.

## Flysmartglobal website

- Intended future domain: `https://flysmartglobalword.com` (purchased through Namecheap by the project owner).
- Website status: still under development; not yet complete or deployed.
- FLY checkout is not enabled. Integration will happen only after the website, wallet, chain verification, security, and legal release gates are met.
- `crates/chain-core` — early Rust execution/authentication prototype plus a reserve-gated FLYUSD issuance state-machine prototype; neither is production code or connected to verified bank/custodian reserves.
- `crates/chain-adapters` — initial typed network registry and read-only adapter interface for BTC, ETH, BNB, TRON, Solana, Base, Arbitrum, Polygon, Sui, and Aptos; no live RPC adapters yet.
- `config/genesis.example.json` — non-production example only.

## Development stages

1. Research and specify the shielded protocol, threat model, key model, supply integrity, and consensus.
2. Build an isolated cryptographic prototype using reviewed upstream components.
3. Integrate proof verification into a local multi-node test network.
4. Build and test FLY Wallet, scanning, recovery, and privacy-preserving node access.
5. Run a public testnet and obtain independent security reviews.
6. Only then consider mainnet, legal review, and public distribution.

## B1 node runtime — current implementation status

The current B1 branch adds a serving-only `fly-node` executable in
`crates/chain-core/src/bin/fly-node.rs`. It opens and replays a certified
chain store, serves bounded P2P messages over mutual TLS, validates pinned
peer certificates, and can continuously synchronize certified block batches
from configured seed endpoints. It supports graceful signal shutdown and
bounded peer-handler lifecycle management.

The persistent store holds an exclusive OS-level lock for its lifetime. The
test suite includes a separate-process lock probe to verify that a second
process cannot open the same store concurrently. CI runs formatting, all
workspace targets, and RustSec dependency auditing.

**B1 is not yet declared complete.** Remaining acceptance work includes
multi-node/multi-process network synchronization and recovery tests, adversarial
TLS/P2P and resource-exhaustion testing, and a completed dependency audit.
This runtime does not implement block production, transaction submission,
mempool integration, fork choice, or live BFT consensus. It must not be
described as a production blockchain or used to custody real funds.

Operational configuration and exact limitations are documented in
`docs/B1_NODE_OPERATIONS.md`; security-critical follow-up work is tracked in
`docs/PRODUCTION_SECURITY_IMPLEMENTATION_PLAN.md`.

## Current executable prototype

The Rust core now includes an early hash-linked block/execution prototype in `crates/chain-core/src/block.rs`:

- versioned, length-prefixed block encoding hashed with SHA-256;
- sequential block-height, parent-hash, chain-ID, and nondecreasing-timestamp checks;
- atomic application of all transactions in a block (the whole block is rejected if one transaction fails);
- unit tests for deterministic hashes, transaction tampering, parent/height/chain checks, timestamp regression, and atomic rejection.

Run locally with:

```sh
cargo test --workspace --all-targets
```

**Important limitations:** this is not a complete BFT consensus system. The current B1 branch adds an authenticated TLS serving/syncing node and persistent certified-chain storage, but no proposal/vote rounds, view changes, validator governance, production genesis/supply rules, or shielded transactions. SHA-256 block linking and quorum-certificate verification alone do not make a secure chain. Do not use this prototype for real funds.

## FLYUSD issuance prototype\n\nThe core now includes an experimental `stablecoin` state machine with a distinct `FLYUSD` asset ID, six-decimal integer accounting, issuer-only minting, holder burns, a separate reserve-guardian role, monotonically increasing reserve-report sequence numbers, a reserve ceiling, and an emergency pause. Unit tests cover the state transitions and rejection cases.\n\n**Critical limitation:** reserve attestations are only an internal trust-boundary placeholder. No bank/custodian integration, signed reserve reports, legal issuer, real USD reserves, redemption service, independent attestation, or production governance exists. Passing code tests does not prove USD backing or a 1:1 market peg. The module must not be used to issue real-value tokens.\n\n## P2P wire protocol prototype

The core now defines versioned peer messages in `crates/chain-core/src/p2p.rs`: handshake metadata, ping/pong, signed transactions, certified blocks, and bounded block-sync requests/responses. Frames include a magic prefix, protocol version, payload length, and a 2 MiB payload cap. Sync responses are limited to 128 blocks and chain identifiers are length-checked.

**Limitations:** this is a serialization/framing layer only. No TCP/QUIC listener, peer discovery, authenticated/encrypted transport, peer scoring, rate limiting, transaction gossip, or block synchronization loop is implemented. A node must not trust a peer's advertised height or tip until the certified chain data has been independently verified.

## Transaction mempool prototype

The core includes a bounded in-memory `Mempool` in `crates/chain-core/src/mempool.rs`. It verifies chain-bound Ed25519 signatures, caps pending transaction count and address/chain-id field sizes, rejects duplicate transaction IDs, and validates each transaction against an overlay state that includes earlier pending transactions. It returns transactions in deterministic sender/nonce order and can reconcile pending entries after committed blocks or state changes.

**Limitations:** this is a local in-memory pool only. It does not provide P2P transaction gossip, persistence, fee prioritization, replacement-by-fee, rate limiting by peer/IP, per-account quotas, or production anti-DoS protections. It is not yet connected to a live node or block proposer.

## Certified-chain persistence prototype

The core now includes `PersistentChain` in `crates/chain-core/src/storage.rs`. It stores a versioned binary snapshot containing the genesis ledger state and certified blocks, writes through a temporary file followed by sync and rename, and reconstructs state by replaying every block on open. Replay rechecks transaction signatures, validator signatures, quorum, block linkage, and state transitions against the validator set supplied by the caller. Tests cover restart/replay, invalid-certificate atomicity, corrupted store headers, and genesis mismatch.

**Limitations:** this is a local single-process snapshot store with a 64 MiB file limit, not a production database, pruning/indexing system, distributed state sync, or crash-recovery proof. The current B1 branch adds an OS-level exclusive process lock; see the B1 section above. The validator set is external/static and must match the chain's configured set. The chain still lacks a complete BFT protocol, P2P networking, wallet, shielded transaction circuits, and production genesis/monetary rules.

## Transaction authentication prototype

The core now also includes an Ed25519 authentication path:

- transactions are signed over a versioned, domain-separated, length-prefixed payload;
- the signature is bound to the expected chain ID;
- the sender address must match the public key under the current prototype address derivation;
- authenticated block execution checks every signature and verifies that the signed transactions exactly match the block payload before applying state;
- tests cover valid signatures, cross-chain replay attempts, payload tampering, sender/key mismatch, and authenticated block rejection.

Run locally:

```sh
cargo test --workspace --all-targets
```

The current `fly1 + SHA-256(public key)` address format is provisional and must not be treated as a finalized wallet/address standard. The prototype does not yet implement secure key generation/storage, wallet signing, transaction mempool, peer networking, consensus, validator identity, persistent state, or shielded transactions. The lower-level unsigned block method remains a prototype execution/testing interface; production nodes must only accept authenticated transactions through a fully specified consensus validation pipeline.

## Important

Privacy is not a promise of perfect anonymity or untraceability. Endpoint security, network metadata, exchanges, counterparties, and user behavior can reveal information. An exchange controls its own customer records and identity checks; FLY cannot erase or override those records. Never send private keys, seed phrases, passwords, or API tokens to contributors. Never use this prototype to custody real funds.


## TCP peer transport prototype

A minimal blocking TCP transport now reads the fixed 10-byte frame header before allocating the bounded payload, enforces the 2 MiB frame cap, applies read/write timeouts during the symmetric Hello handshake, and rejects peers that announce a different chain ID or protocol version. The peer's advertised height and tip are informational hints only and must never be trusted as consensus state. Loopback tests cover matching and mismatched chain handshakes.

**Security and production limitations:** this transport is plaintext and does not authenticate peer identities, encrypt traffic, discover peers, limit connection counts, score peers, or implement transaction gossip/block synchronization. It is suitable only as an early transport prototype in trusted test environments—not as an internet-facing production node.


## Bounded block synchronization prototype

The core now has a one-batch TCP sync primitive in `crates/chain-core/src/sync.rs`. It requests at most 128 blocks, checks the response type, requested starting height, and contiguous block heights, then delegates cryptographic certificate, transaction-signature, parent-link, and state-transition checks to the chain validator.

Persistent storage now supports atomic batch append: the entire batch is validated against a cloned chain, one new snapshot is persisted, and only then is the in-memory chain advanced. If any block fails validation or persistence, the batch is not published as partially committed.

**Limitations:** this is a caller-driven one-batch primitive, not a continuously running sync service. It assumes the TCP peer has already completed the current prototype handshake. The TCP channel remains plaintext and unauthenticated; there is no peer identity authentication, encrypted transport, peer discovery, reconnect loop, fork-choice, state-sync protocol, or complete BFT consensus. The peer's advertised height and tip remain untrusted hints.

## Mutual-TLS peer channel configuration

The core now provides rustls mutual-TLS configuration and connection helpers in `crates/chain-core/src/tls_transport.rs`. A client validates the server certificate chain against explicitly supplied trust roots and presents its own certificate. A server requires a client certificate validated against its configured trust roots. `connect_tls` and `accept_tls` complete the TLS handshake before returning an encrypted stream. The P2P frame reader/writer and one-batch sync primitive accept generic I/O streams, so they can operate over that TLS stream rather than raw TCP.

**Operational requirements:** certificates, private keys, and trust roots must be provisioned and rotated securely out of band. This repository does not create a CA, issue certificates, pin validator identities, or operate a production TLS listener. The older `tcp_transport` functions still operate on raw plaintext TCP and must not be exposed to untrusted networks. The node integration must use `connect_tls`/`accept_tls` and pass the returned TLS stream to the generic P2P/sync functions. The older `tcp_transport::handshake` helper still speaks plaintext and must not be used on untrusted networks; a secure node must perform its FLY protocol Hello exchange inside the established TLS stream.

## FLY Wallet cryptographic core prototype

A new `fly-wallet-core` crate provides OS-random Ed25519 seed generation, a versioned encrypted keystore (Argon2id + XChaCha20-Poly1305), bounded decoding, zeroization of key buffers, and transaction signing bound to the expected chain ID and wallet sender address. Tests cover keystore creation/unlock, wrong passphrases, tampering, malformed input, and signing restrictions.

**Important:** this is not yet an installable Android/iPhone wallet. Android Keystore, iOS Keychain/Secure Enclave integration, biometric/PIN gating, mnemonic recovery, cold-wallet QR workflow, shielded transaction support, mobile app screens, and independent security review are not implemented. Do not use it to hold real funds. See `docs/FLY_WALLET_SECURITY_IMPLEMENTATION.md` for the precise integration and release gates.

## Ten-chain interoperability

The ten future network targets are Bitcoin, Ethereum, BNB Smart Chain, TRON, Solana, Base, Arbitrum One, Polygon PoS, Sui, and Aptos. They are currently registered as network descriptors only; live adapters, cross-chain transfers, swaps, and bridges are not implemented. See `docs/TEN_CHAIN_INTEROPERABILITY_SECURITY.md` before enabling any route.

## Wallet security review

See `docs/FLY_WALLET_PRELIMINARY_SECURITY_REVIEW.md` for a source-level preliminary review and remaining high/medium risks. The wallet is experimental, has no independent audit, and must not be used for real funds.
