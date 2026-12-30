# FLY CHAIN Source Security Review

Review date: 2026-12-30
Repository: kevindo12120217-sketch/fly-chain
Branch reviewed: main
Review type: manual source review plus GitHub Actions checks
Assurance: preliminary internal review only; NOT an independent audit, penetration test, formal verification, or mainnet approval.

## Executive result

**Release decision: NO-GO for mainnet, real funds, custody, or public validator deployment.**

The configured CI run at commit `f189582ce42a2465c1d9a7c9786d2e914b7a7b64` completed successfully. The previous workspace test run reported 141 passing tests. RustSec dependency scanning after disabling unused Postcard default features found no remaining advisories in the resolved 77-crate dependency graph. A strict `cargo audit --deny warnings` gate is now configured.

These results do not establish application security. The source review identified the following material issues and release blockers.

## Findings

### FLY-001 — High: plaintext, unauthenticated TCP transport is unsafe on untrusted networks

**Affected:** `crates/chain-core/src/tcp_transport.rs` (module-level warning and `read_message`, `write_message`, `handshake`).

The TCP transport sends protocol frames without encryption or peer authentication. Its Hello exchange only checks protocol version and chain ID; those values are not proof of peer identity. An attacker on the network can observe or modify traffic, impersonate peers, and disrupt synchronization. The separate rustls mTLS helpers do not by themselves fix this: the application must actually require TLS and bind validated certificate identities to authorized validator/peer identities.

**Required fix:** disable plaintext transport outside local test mode; require mTLS; validate certificate-to-validator mapping and revocation/rotation policy; add authenticated peer authorization and integration tests for unknown/revoked identities.

### FLY-002 — High: untrusted inbound stream reads can block indefinitely unless callers configure timeouts

**Affected:** `crates/chain-core/src/tcp_transport.rs` (`read_message_io`, `read_message`); `crates/chain-core/src/tls_transport.rs` (`connect_tls`, `accept_tls`).

The generic frame reader uses `read_exact` and has no deadline of its own. The plain TCP handshake configures socket read/write timeouts, but callers can invoke the public read function directly without them. The TLS handshake helpers also do not establish deadlines. If used with public peers, a slow or stalled client can hold a connection/task for an unbounded time.

**Required fix:** enforce connection, TLS-handshake, header, payload, and idle deadlines at the transport boundary; cap concurrent unauthenticated connections; test slowloris and partial-frame behavior.

### FLY-003 — High: local anti-double-sign protection is vulnerable to rollback of its journal

**Affected:** `crates/chain-core/src/validator_safety.rs`.

The safety store prevents a conflicting vote only relative to the local persisted journal. Restoring an older filesystem snapshot, cloning a validator disk, or running two copies with the same signing key can bypass this local history and permit equivocation. The code and project notes already acknowledge the lack of rollback/clone defense.

**Required fix:** do not run validators with this journal as the only safety mechanism. Integrate consensus-native signing safety with protected monotonic state or a remote signer/HSM that enforces height/round/step monotonicity across replicas. Add restore/clone/failover tests.

### FLY-004 — High: static quorum certificates are not a Byzantine Fault Tolerant consensus protocol

**Affected:** `crates/chain-core/src/consensus.rs`, `crates/chain-core/src/block.rs`.

The code verifies a >2/3 certificate from a caller-supplied static validator set. It does not implement proposal rounds, locking, prevote/precommit transitions, view changes, fork choice, validator-set updates, slashing, or network consensus. A valid certificate check alone cannot guarantee that independent nodes agree on one canonical chain or safely recover from partitions and equivocation.

**Required fix:** integrate a maintained consensus engine (the project plan proposes CometBFT/ABCI), bind application state transitions to consensus commit semantics, and test independent processes across partitions, crashes, restarts, Byzantine behavior, and state divergence. Do not market the current quorum verifier as production BFT.

### FLY-005 — Medium/High: predictable temporary snapshot filenames can create local filesystem race/symlink hazards

**Affected:** persistent writers in `crates/chain-core/src/storage.rs`, `application.rs`, `validator_safety.rs`, and `recovery.rs`.

The snapshot writers use predictable temporary paths derived from the destination and open them with create/truncate semantics before writing and renaming. If an attacker can write in the storage directory, a pre-created path or symlink can cause unintended file truncation/overwrite, and concurrent writers can collide. This is a local privilege-boundary issue; its exploitability depends on directory ownership and deployment permissions.

**Required fix:** use securely created unique temporary files with exclusive creation (and no-follow semantics where supported), enforce restrictive directory/file permissions, lock against concurrent writers, and clean up safely. Refuse unsafe shared writable storage directories.

### FLY-006 — Medium: P2P message validation is not a substitute for application-level resource limits

**Affected:** `crates/chain-core/src/p2p.rs`, `tcp_transport.rs`, block/transaction decoding paths.

Frames are bounded, which is good, but the protocol contains complex certified-block payloads. The source review has not established end-to-end limits for every nested vector/string, per-peer memory/CPU budget, certificate count, transaction field length, or aggregate batch work before cryptographic verification and state replay. A 2 MiB frame cap alone does not provide comprehensive DoS protection.

**Required fix:** define strict limits for all nested collections and string fields; reject oversized certificates/blocks before expensive verification; apply per-peer rate, queue, concurrency, and CPU budgets; fuzz all decoders.

### FLY-007 — Medium: wallet has no online unlock throttling or platform-backed key isolation

**Affected:** `crates/fly-wallet-core/src/lib.rs`.

The keystore uses Argon2id and XChaCha20-Poly1305 with bounded encoded size and secret zeroization, which are useful controls. However, this crate does not implement retry throttling/lockout, Android Keystore or Apple Keychain/Secure Enclave integration, biometric gating, a verified recovery phrase flow, or a hardened mobile signing boundary. An attacker with repeated access to an encrypted keystore can make offline passphrase guesses; Argon2 raises their cost but does not prevent guessing.

**Required fix:** integrate platform secure storage and hardware-backed keys where available, add carefully designed retry protections at the application layer, provide independently reviewed backup/recovery UX, and audit mobile memory/logging/clipboard/screenshot behavior.

### FLY-008 — Medium: recovery and freeze controls are not enforced as consensus-level asset controls

**Affected:** `crates/chain-core/src/recovery.rs`, `token.rs`, and payment/asset execution paths.

The recovery council and containment registry provide authorization/audit records, but containment recording is not itself an enforced freeze of every asset and transfer path. The token freeze prototype is not yet integrated into canonical consensus state and all FLY/FLYUSD/payment/adapter paths. A recorded emergency action must not be represented as having actually frozen funds unless all execution paths enforce it deterministically.

**Required fix:** make emergency state part of the consensus application state, define exact asset/contract scope, enforce it in every mint/transfer/burn/payment/bridge path, and test bypass attempts and validator agreement.

### FLY-009 — Medium: transaction/address format is still a prototype and lacks a complete protocol policy

**Affected:** `crates/chain-core/src/auth.rs`, `block.rs`.

The address is currently `fly1` plus lowercase hex SHA-256(public key), explicitly documented as provisional. The signed transaction format binds chain ID, sender, recipient, nonce, amount, and fee, but the protocol still needs a reviewed versioning/upgrade policy, canonical field constraints, address checksum/encoding policy, fee/overflow/economic rules, and limits for all user-controlled fields before production use.

**Required fix:** freeze and version the transaction/address specification; add strict validation and compatibility tests; formally review arithmetic, fee, nonce, and upgrade behavior.

## Positive controls observed

- Ed25519 signatures use strict verification and bind transactions to a chain ID and sender public key.
- Block hashes commit to the state root and transaction contents.
- Block append validates execution and state root before publishing state.
- Persistent chain replay re-verifies certified blocks and checks the supplied genesis state.
- Wallet keystore uses Argon2id, XChaCha20-Poly1305 authenticated encryption, bounded decode, and zeroization of selected secret buffers.
- CI checks formatting and workspace tests, and now runs strict RustSec dependency auditing.

## Audit coverage and limitations

Reviewed selected source modules for authentication, block execution, quorum certificate verification, persistence, P2P/TCP/TLS, validator safety, application snapshots, wallet keystore, and recovery. This was not an exhaustive line-by-line review of every module or dependency. No dynamic penetration test, fuzz campaign, formal verification, independent cryptographic review, mobile binary assessment, or multi-host testnet was performed.

## Mandatory release gates

1. Resolve FLY-001 through FLY-009 or formally document risk acceptance for non-production test environments only.
2. Integrate a complete, maintained BFT consensus engine and run multi-process validator tests.
3. Add fuzzing and property tests for postcard decoding, network framing, transaction/block validation, snapshots, and recovery state machines.
4. Perform external audit and penetration test covering node, consensus, wallet, mobile clients, and operational key management.
5. Add reproducible builds, pinned toolchain/actions, SBOM, secret scanning, signed artifacts, and release provenance.
6. Test backup/restore, disk rollback, key rotation, certificate revocation, upgrades, incident response, and disaster recovery.

**Final status: NOT AUDIT-CERTIFIED. NOT SAFE FOR MAINNET OR REAL FUNDS.**
