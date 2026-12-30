# FLY CHAIN — Source-Level Security Audit Report

Date: 2026-12-30
Repository: kevindo12120217-sketch/fly-chain
Branch reviewed: main
Review type: manual source/configuration review of the GitHub repository.
Assurance: preliminary engineering audit only. This is not an independent third-party audit, penetration test, formal verification, or proof of exploitability. No production deployment is approved.

## Executive summary

The repository contains useful defensive prototypes (Ed25519 transaction authentication, bounded P2P frames, certified-block replay, Argon2id/XChaCha20-Poly1305 keystore encryption, and atomic snapshot replacement). However, the project is **not safe for mainnet, real funds, stablecoin issuance, or production validator operation**.

The most important blockers are:
1. Public chain APIs still permit state execution without a validator certificate.
2. Validator anti-double-sign protection is a local file and can be bypassed by rollback/cloning or concurrent writers.
3. Recovery workflow mutation APIs rely on trusted callers and are not consensus-authorized.
4. The application snapshot loader trusts persisted state without replaying transactions or checking a committed state hash.
5. TLS handshakes have no timeout configured by the TLS helper, creating a slow-peer resource-exhaustion risk unless callers set socket timeouts.
6. Consensus, wallet, P2P identity, FLYUSD reserve verification, and release engineering remain incomplete.

## Findings

### FLY-001 — HIGH: Unauthenticated block-append API is publicly callable
**Location:** `crates/chain-core/src/block.rs` — `Chain::append_block`, `Chain::append_signed_block`.
**Evidence:** `append_block` validates header linkage and state transitions but does not authenticate transactions or a validator certificate. `append_signed_block` authenticates transactions but does not require a validator quorum certificate or block-producer authorization. Both methods are public.
**Impact:** Any node/application integration that exposes or accidentally calls these methods as its commit path can advance state without the certified-block security gate.
**Recommendation:** Make the unauthenticated method private or test-only; clearly separate local execution from consensus commit. Production state advancement must accept only a block finalized by the selected, fully specified consensus engine and validate the certificate, validator-set version, and state transition in one mandatory path.
**Status:** Open; no code change made in this audit.

### FLY-002 — HIGH: Validator anti-double-sign journal is rollback- and clone-sensitive
**Location:** `crates/chain-core/src/validator_safety.rs` — `ValidatorSafetyStore::open`, `sign_vote`, `persist`.
**Evidence:** The implementation explicitly documents that the local file cannot prevent rollback, disk cloning, or concurrent writers. A copied older journal can forget a later vote; two processes can race on the same predictable temporary-file path.
**Impact:** A validator operator can unknowingly sign conflicting votes after restoring/cloning a stale data directory, undermining consensus safety.
**Recommendation:** Do not use this as the production anti-double-sign mechanism. Integrate a reviewed BFT engine with a monotonic/remote signing guard or hardware-backed anti-rollback state, exclusive process locking, and tested backup/restore procedures. Fail closed when safety state is unavailable or uncertain.
**Status:** Open; architecture/release blocker.

### FLY-003 — HIGH: Recovery registry exposes caller-trusted state mutations
**Location:** `crates/chain-core/src/recovery.rs` — `open_incident`, `record_containment`, `record_verification`, `record_recovery_approval`, and `PersistentRecoveryRegistry` wrappers.
**Evidence:** Several public methods change recovery workflow state without verifying a signature or role internally. Other council-backed methods do verify a 4-of-7 signature set. The module comments say state-changing methods require trusted caller authorization, but that authorization is not enforced by these methods.
**Impact:** If an API, node, or operator tool exposes these methods to untrusted callers, an attacker may create or advance incident records and pollute the recovery audit trail. These methods do not themselves freeze or move assets, but their records may be relied on by later operations.
**Recommendation:** Make trusted-only methods private or require authenticated role/capability tokens. Ensure every externally reachable state transition is authorized and consensus-committed; distinguish evidence submission from approval. Never use this registry as the source of actual asset freeze/recovery authority until integrated and audited.
**Status:** Open; no code change made in this audit.

### FLY-004 — MEDIUM: Application snapshot accepts persisted state without replay or state-hash verification
**Location:** `crates/chain-core/src/application.rs` — `DeterministicApplication::open`.
**Evidence:** On reopen, the loader checks file size, magic, format version, and genesis-state hash, then assigns `snapshot.state` and `snapshot.height` directly. It does not replay committed transactions or compare the loaded state against a separately trusted committed app hash.
**Impact:** Local modification/corruption of the snapshot can change balances/nonces while retaining the expected genesis field. Consensus may detect divergence later if it independently checks the app hash, but this loader itself does not establish state integrity.
**Recommendation:** Reconstruct state from authenticated committed blocks, or require and verify a trusted state commitment/checkpoint supplied by consensus. Add tamper tests that alter balances, nonce, fee pool, and height while preserving the genesis field.
**Status:** Open.

### FLY-005 — MEDIUM: TLS handshake helpers do not enforce handshake timeouts
**Location:** `crates/chain-core/src/tls_transport.rs` — `connect_tls`, `accept_tls`.
**Evidence:** Both helpers loop on `complete_io` without setting or requiring socket read/write timeouts. The plaintext TCP handshake helper does set timeouts, but the TLS helper does not.
**Impact:** A slow or stalled peer can hold a connection/task indefinitely if the caller has not independently configured timeouts, enabling connection-slot and thread exhaustion.
**Recommendation:** Require a handshake timeout in the API and set read/write timeouts before completing TLS; add tests for a peer that accepts but never completes TLS. Also configure connection limits and cancellation at the listener layer.
**Status:** Open.

### FLY-006 — MEDIUM: mTLS trust is not bound to validator identity
**Location:** `crates/chain-core/src/tls_transport.rs`, `crates/chain-core/src/peer_manager.rs`.
**Evidence:** The TLS helpers validate certificate chains against configured roots and require a client certificate, but this layer does not map the authenticated certificate identity/public key to a specific authorized validator or peer ID. Peer registration receives a caller-supplied `peer_id`.
**Impact:** Trusting a broad CA without an explicit certificate-to-validator allowlist can admit a certificate-holder that is trusted by the CA but is not an authorized validator.
**Recommendation:** Bind certificate SAN/public-key fingerprints to validator identities and the active validator-set version; reject unknown/revoked identities and test certificate rotation/revocation.
**Status:** Open.

### FLY-007 — MEDIUM: CI actions and toolchain are not pinned immutably
**Location:** `.github/workflows/rust.yml`.
**Evidence:** Workflow references mutable tags/channels (`actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `taiki-e/install-action@cargo-audit`) rather than immutable action commit SHAs and an explicitly pinned Rust toolchain.
**Impact:** A compromised or unexpectedly changed upstream action/toolchain could alter CI behavior or execute code in the repository workflow.
**Recommendation:** Pin third-party actions to full commit SHAs, pin the Rust toolchain, enable dependency review and secret scanning, generate an SBOM, and use least-privilege workflow permissions. Keep `Cargo.lock` committed and verify locked builds.
**Status:** Open.

### FLY-008 — HIGH: No complete BFT consensus protocol
**Location:** `crates/chain-core/src/consensus.rs`, `docs/CONSENSUS.md`.
**Evidence:** The current implementation verifies a static >2/3 quorum certificate. It does not implement proposal/vote rounds, locking, view changes, fork choice, validator-set transitions, or distributed state sync.
**Impact:** A quorum verifier by itself does not establish network safety or liveness and cannot prevent conflicting finalization by a complete validator network.
**Recommendation:** Integrate a reviewed consensus implementation (the project documentation already identifies CometBFT/ABCI as a direction), formally specify validator-set transitions, and conduct multi-process/multi-host Byzantine fault, partition, restart, and equivocation tests before any testnet/mainnet security claim.
**Status:** Open; mainnet blocker.

### FLY-009 — HIGH: Wallet is not a production mobile wallet
**Location:** `crates/fly-wallet-core/src/lib.rs`, `docs/FLY_WALLET_PRELIMINARY_SECURITY_REVIEW.md`.
**Evidence:** The crate implements an encrypted software keystore and FLY-chain Ed25519 signing, but has no Android Keystore/iOS Keychain/Secure Enclave integration, reviewed mnemonic recovery, secure backup, offline signer, anti-substitution transaction review, or shielded transaction support.
**Impact:** Users would lack platform-backed key protection and a safe recovery/signing workflow; a source-level Rust keystore test suite does not establish mobile wallet security.
**Recommendation:** Keep wallet features experimental. Complete native secure-storage integrations, recovery UX, transaction display/signing review, platform testing, fuzzing, and an independent wallet audit before handling assets.
**Status:** Open; release blocker.

### FLY-010 — HIGH: FLYUSD reserve attestation is not an external proof of reserves
**Location:** `crates/chain-core/src/stablecoin.rs`.
**Evidence:** `ReserveAttestation::from_verified_report` is an internal constructor and explicitly does not verify a bank, custodian, account balance, or legal claim. The caller identity for issuer/guardian methods is a string supplied by the caller and must be authenticated by a future consensus execution boundary.
**Impact:** The state machine's arithmetic ceiling does not prove that USD reserves exist or are redeemable. Integrating it without authenticated, fresh, independently verified reserve reports could permit unbacked issuance.
**Recommendation:** Do not issue or market FLYUSD as backed or redeemable. Require signed custodian/bank reports, independent attestation, freshness and scope checks, multi-party governance, redemption controls, and consensus-authenticated caller identities.
**Status:** Open; no real-value issuance.

## Positive controls observed

- Transaction signatures use Ed25519, chain binding, domain separation, and sender/public-key binding.
- Certified-block verification checks transaction signatures and unique validator signatures against a static configured set.
- Persistent certified-chain replay re-verifies certified blocks against the supplied validator set.
- P2P frames have a 2 MiB cap, fixed header, version check, bounded block batches, and chain-ID length validation.
- Wallet keystore uses Argon2id and XChaCha20-Poly1305 with random salt/nonce, authenticated additional data, bounded decoding, and zeroizing wrappers.
- State transition arithmetic uses checked operations for amount/fee/balance/nonce updates.
- The Rust CI workflow runs formatting, workspace tests, and cargo-audit.

## Required next verification work

1. Fix FLY-001 through FLY-007 and add regression tests before exposing a node or wallet to external users.
2. Adopt and integrate a reviewed BFT engine; run independent validator nodes under fault injection.
3. Add fuzzing/property tests for all untrusted parsers, keystore, block/snapshot decoders, P2P framing, recovery proposals, and stablecoin transitions.
4. Run cargo test, cargo fmt, cargo audit, clippy, and reproducible locked builds on the exact audited commit; preserve CI logs/artifacts.
5. Conduct independent cryptography, consensus, wallet/mobile, infrastructure, and operational audits.
6. Complete incident response, key ceremonies, certificate rotation/revocation, backups, monitoring, and upgrade/rollback procedures.

## Test execution note

This report records a manual review of repository source and configuration. It does not claim that tests or fuzzers were executed during this review. The prior repository audit notes recorded a 141-test pass and a clean RustSec dependency scan after removal of the flagged transitive dependencies; those results must be re-run and tied to the exact commit before being used as release evidence.

## Release decision

**NO-GO for mainnet, real funds, production custody, public stablecoin issuance, or production validator operation.** The repository remains a research prototype until all critical/high findings and release gates are independently verified as remediated.
