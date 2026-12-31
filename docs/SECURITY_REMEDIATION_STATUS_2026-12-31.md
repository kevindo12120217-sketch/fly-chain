## Latest CI and remediation (2026-12-31)

Run `52989164616`: formatting **passed**, workspace tests **passed**, Clippy **failed**, dependency audit **skipped**. Clippy identified deprecated rustls Ring provider calls (post-quantum support warning) and one remaining cloned-ref-to-slice test. The code now selects rustls AWS-LC provider and feature, and fixes the test clone. A new exact-head CI run must confirm API compatibility, compilation, TLS tests, Clippy, and dependency audit. No clean audit is claimed yet.

## Follow-up CI result — formatting gate (2026-12-31)

Run `52989033228` failed at `cargo fmt --all -- --check` on merge commit `9bd509555d856f7911870952be5f2a758a07bbdf`. The runner identified only formatting diffs in storage imports, sync helper spacing, and the rustls verifier builder chain; all later checks were skipped. The three formatting corrections were committed as `f7bc1146123c7efefd9a78eaeee878a44f261c88`, `4d513cd5095fa163e8031b61f6fe4ff126477b9b`, and `f970fb825c005ab97bd43cb05fcd6c3af21b6d47`. A fresh CI run on the latest exact head is still required; no test, Clippy, or dependency audit pass is claimed.

# FLY CHAIN — Security remediation status (2026-12-31)

Repository: `kevindo12120217-sketch/fly-chain`
Branch: `security/production-readiness-roadmap`
Review basis: source inspection of the branch at the time of this update. This is an engineering status note, not an independent audit or release approval.

## Executive decision

**NO-GO** for mainnet, real-value deposits, production validator signing, custody, or FLYUSD issuance. The branch contains meaningful source-level mitigations, but it does not implement a complete BFT consensus network, rollback-resistant remote signer, native hardware-backed mobile custody, independently evidenced reserves, or independent penetration testing.

## Prior audit finding status

| Finding | Current source observation | Status |
|---|---|---|
| FLY-001 — uncertified block append | `append_block` and `append_signed_block` are private helpers; public state advancement is through `append_certified_block`. | Mitigated at public crate API boundary; verify all internal callers and consensus integration before production. |
| FLY-002 — validator anti-double-sign rollback | The local journal has an exclusive OS lock, private file permissions, monotonic vote ordering and signature validation. Local disk snapshots/clones can still roll it back. | Open; production blocker. |
| FLY-003 — trusted recovery mutations | Workflow mutation methods are crate-private; council certificate paths exist. Internal callers still require a complete authenticated authorization boundary. | Partially mitigated; not production authority. |
| FLY-004 — snapshot integrity | Snapshot state root is checked; `open_verified` additionally checks externally supplied height and app hash. | Partially mitigated; production callers must exclusively supply authenticated consensus commitments and handle rollback. |
| FLY-005 — TLS handshake timeout | Client and server helpers set read/write handshake timeouts. | Source-level mitigation present; runtime DoS testing remains required. |
| FLY-006 — mTLS validator identity | Validator-specific TLS helpers compare the peer leaf SHA-256 fingerprint with an expected trusted pin. | Partially mitigated; pin lifecycle, revocation, rotation and binding to active validator-set versions need operational proof. |
| FLY-007 — CI supply chain | Checkout action is pinned to an immutable commit SHA and workflow permissions are read-only. `rust-toolchain.toml` pins Rust 1.101.0 and requests rustfmt/Clippy components. | Improved reproducibility; continue reviewing action/tool dependencies and update the pin only with tested changes. |
| FLY-008 — complete BFT consensus | Static quorum-certificate verification exists, but no complete proposal/vote rounds, locking, view changes, validator-set transitions or production consensus integration. | Open; mainnet blocker. |
| FLY-009 — production mobile wallet | Rust encrypted keystore exists; Android Keystore / iOS Keychain / Secure Enclave native custody and recovery/signing UX are not implemented. | Open; real-funds blocker. |
| FLY-010 — FLYUSD reserve proof | Prototype arithmetic/attestation state exists, but no authenticated bank/custodian evidence or independent assurance. | Open; issuance must remain disabled. |

## S-01A — genesis configuration input bound (2026-12-31)

**Finding:** the serving-node CLI previously read the entire operator-supplied genesis JSON file with an unbounded `fs::read` before deserialization. This is a local startup/configuration resource-exhaustion hardening issue; it is not a claim of remote unauthenticated exploitability.

**Change committed:** `98de9bbcfef675415196f416a98eee0c1aba4558`
- Reads at most 16 MiB + 1 byte using `Read::take`, then rejects input above 16 MiB before JSON parsing.
- Adds regression test `rejects_oversized_genesis_file_before_json_parsing`.

**Audit disposition:** IMPLEMENTED — NOT VERIFIED. Source diff inspected. No exact-commit Rust test, formatting, Clippy, or cargo-audit result has been obtained. GitHub Actions lookup returned no workflow runs for the implementation commit. Do not mark this finding closed until those checks pass and the diff is independently reviewed.

## CI verification evidence — PR #3 (2026-12-31)

Workflow run: `52988002057`; job: `164063257065`; tested PR merge commit: `ba648e28f63a83ea9e771b1a96584c4bbcec8f0e`; PR head at that run: `a980ed918635a54af3abedc80716c6ff92734a24`.

- `cargo fmt --all -- --check`: PASS.
- `cargo test --workspace --all-targets`: PASS. The log includes the new oversized-genesis regression test passing (fly-node: 5/5), and workspace tests passed, including the two-process sync integration test.
- `cargo clippy --workspace --all-targets -- -D warnings`: FAIL at `crates/merchant-payments/src/lib.rs:64`, lint `clippy::too_many_arguments` on `PaymentInvoice::new` (8 arguments).
- `cargo audit --deny warnings`: SKIPPED because the job stopped after Clippy failed. No dependency-audit result is available from this run.

**Follow-up fix:** commit `0339d9c17f3020cd38e7cc9c4149a60cb8b1aad3` adds a local documented Clippy allowance to this existing public constructor, preserving its current call signature. This is a lint/API-compatibility adjustment, not a security vulnerability fix. A fresh CI run on this exact head is required to verify Clippy and execute cargo-audit. S-01A remains NOT VERIFIED until that run succeeds and the required security review evidence is recorded.

## Latest P2P framing changes

The P2P framing and TCP transport modules now include regression tests that assert:
- an announced payload larger than the 2 MiB frame limit is rejected before payload decoding;
- an in-limit announced payload with missing bytes is rejected as a length mismatch;
- every truncated prefix of a valid frame is rejected;
- mismatched announced lengths at frame boundaries are rejected;
- the TCP transport rejects an oversized frame after reading only its fixed header, without attempting to read payload bytes.

These are source-level tests only until the workflow reports a successful run against the exact commit. They do not establish complete P2P security; peer authentication, resource controls, malformed-message fuzzing, and adversarial network tests remain necessary.

## Required verification before B1 sign-off

1. Run `cargo fmt --all -- --check`, `cargo test --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo audit` on the exact candidate commit using the pinned Rust toolchain; retain CI logs and dependency/audit outputs.
2. Add parser and protocol fuzzing for P2P frames, block/certificate decoding, snapshot import, keystore files and recovery proposals.
3. Run multi-process TLS/P2P adversarial tests: stalled handshakes, invalid pins, revoked/rotated certificates, oversized frames, peer churn, disconnect/reconnect and resource exhaustion.
4. Verify that all externally reachable state-changing APIs require authenticated authorization and that snapshots are opened only against independently authenticated consensus commitments.
5. Keep the local vote journal explicitly non-production until a reviewed rollback-resistant remote signer is integrated.
6. Obtain external review of the full threat model and remediation evidence. Do not self-label source review as an independent audit.

## Release boundary

B1 can only be signed off for its explicitly scoped serving-node prototype after reproducible tests and operational checks pass. B1 sign-off must not be represented as mainnet readiness, a complete BFT network, production wallet security, or FLYUSD backing.


## Exact-head CI verification update — 2026-12-31

Latest PR #3 head tested: `95c9c19d2f30c6bf44fdf0c50fc48d5cacb512c9`.
GitHub Actions workflow run: `52989937280`; job: `164069696820`.
Result: **SUCCESS**.

- `cargo fmt --all -- --check`: PASS.
- `cargo test --workspace --all-targets`: PASS.
- `cargo clippy --workspace --all-targets -- -D warnings`: PASS.
- RustSec tool installation: PASS.
- `cargo audit`: PASS (workflow step completed successfully; no audit finding caused failure).

This exact-head run includes the bounded genesis-file input change at `98de9bbcfef675415196f416a98eee0c1aba4558`, so S-01A's listed automated Rust gates are now verified at this descendant commit. This is not an independent security audit. Fuzzing, adversarial TLS/P2P testing, authenticated snapshot/authorization review and external review remain outstanding. S-01 overall remains IN PROGRESS / NOT SIGNED OFF.


## Validator journal regression-test update — 2026-12-31

Added two focused regression tests in commit `6691862fc0a07866767ced2f7b249feae30fa77e`:
- Mutating a persisted vote signature must cause journal reopen to return `InvalidStoredSignature`.
- Truncating a persisted journal must cause reopen to fail closed.

A formatting-only correction followed in `de53d07ed06553cf5e8beafd0af2eda4acd1876f`. Exact-head CI run `52990704366`, job `164072296919`, tested `de53d07ed06553cf5e8beafd0af2eda4acd1876f` and completed SUCCESS: formatting PASS, workspace tests PASS (including both new regression tests), Clippy PASS, and `cargo audit --deny warnings` PASS.

These tests verify corruption detection and fail-closed parsing for the local journal. They do **not** mitigate disk snapshot/clone rollback, do not establish a monotonic trusted counter, and do not wire the journal into a complete BFT signing path. FLY-002 remains OPEN / production blocker.

## FLY-002 rollback reproduction — 2026-12-31

Added regression/reproduction test in commit `a0300aa1847432e53678231b715ae62d8c3a9015`:
`local_journal_accepts_rollback_to_an_older_valid_snapshot`.

The test writes two valid signed votes, restores the earlier correctly signed journal bytes, and confirms that reopening accepts the older one-vote state. This is an intentional, passing vulnerability-reproduction test: it demonstrates that the local journal cannot distinguish a legitimate older snapshot from current state. It is not a mitigation and must not be counted as a security pass for FLY-002.

**Disposition:** FLY-002 remains OPEN / production blocker. Do not connect this local journal to a production validator signer. A remediation must use a separately trusted monotonic anchor (for example, a properly provisioned remote witness or hardware-backed monotonic service) with authenticated validator/chain identity, atomic compare-and-advance semantics, fail-closed crash recovery, availability/DoS analysis, and adversarial tests. A mock witness or local file counter alone is not sufficient evidence.

### CI correction for FLY-002 rollback reproduction

- First workflow for the reproduction commit failed at `cargo fmt --all -- --check` only: one extra blank line before the module closing brace in `validator_safety.rs`.
- Corrected in source commit `64b2274b2212647aec6777cbb666a476ee4807f9`.
- The workspace tests, Clippy, and cargo-audit steps were skipped in that failed run; they must not be reported as passed for the reproduction commit.
- Awaiting exact-head CI for the formatting-corrected source commit. FLY-002 remains OPEN / production blocker.



## Exact-head CI verification — FLY-002 rollback reproduction (2026-12-31)

Corrected source head tested: `64b2274b2212647aec6777cbb666a476ee4807f9`.
GitHub Actions run: `52991639675`, attempt 2; job: `164077335848`.
Result: **SUCCESS**.

- Rust toolchain installation: PASS.
- `cargo fmt --all -- --check`: PASS.
- `cargo test --workspace --all-targets`: PASS.
- `cargo clippy --workspace --all-targets -- -D warnings`: PASS.
- RustSec tool installation: PASS.
- `cargo audit --deny warnings`: PASS.

This verifies the corrected source head's automated gates, including the rollback-reproduction test. It does not remediate rollback, establish trusted monotonic freshness, integrate the journal into BFT signing, or constitute an independent security audit. FLY-002 remains OPEN / production blocker.


## FLY-002 integration-boundary audit (2026-12-31)

After the exact-head CI pass above, source inspection of `crates/chain-core/src/lib.rs`, `crates/chain-core/src/validator_safety.rs`, `crates/chain-core/src/consensus.rs`, `crates/chain-core/src/node_runtime.rs`, and `crates/chain-core/Cargo.toml` confirmed the following:

- `validator_safety` is exported as a module and its store/types are re-exported, but `ValidatorSafetyStore::open` and `sign_vote` are `pub(crate)`; the store is not called by the node runtime or consensus module.
- The module itself documents that the local journal cannot prevent rollback, disk cloning, or concurrent writers and is not a BFT implementation.
- The chain-core dependency manifest has no remote witness client/provider dependency or hardware-backed monotonic service integration.
- The consensus module explicitly disclaims production consensus; therefore a local journal unit test cannot establish production validator signing safety.

**Disposition:** no production anti-rollback integration was attempted. Introducing a fake/local witness would create false assurance; introducing a network protocol without an operator-selected, independently provisioned trust service would also be unsafe. Before implementation, the design must specify the witness trust root and deployment owner, validator/chain namespace, authenticated atomic compare-and-advance protocol, idempotency and crash-recovery semantics, timeout/availability policy, key rotation and recovery, and adversarial test environment. Production signing must remain disabled until an actual provider is provisioned and independently reviewed. FLY-002 remains OPEN.


## FLY-002 witness protocol design checkpoint — 2026-12-31

Created design document: `docs/FLY-002_TRUSTED_MONOTONIC_WITNESS_PROTOCOL_V1_VI.md` (commit `b68d1ae961c7dad5b2049ec4a6a9161562931896`). It specifies the trust boundary, chain/validator/validator-set namespace, authenticated atomic compare-and-advance, reserve-before-sign, signed receipts, idempotent retry, fail-closed behavior, crash recovery, witness HA/anti-rollback requirements, and adversarial acceptance tests.

This is **DESIGN ONLY**. No witness provider, trust root, deployment topology, SLA, HSM/remote signer, or staging endpoint is provisioned or selected in the repository. No production adapter or signer integration was added. The design itself has not received independent protocol review or implementation testing. FLY-002 remains OPEN / production blocker; validator signing remains disabled for production use.


## Validator journal durability hardening checkpoint — 2026-12-31

Source commit: `669daa2cc6d4c085ca29b1bfa689f5bc7d6e2b1b`.

Changes in `crates/chain-core/src/validator_safety.rs`:
- Replaced stored-vote signature verification with Ed25519 `verify_strict` during journal load; the corresponding signature test now uses strict verification.
- Directory metadata is now synced after the atomic rename, and errors are propagated instead of silently ignored. Relative journal paths sync the current directory.
- If any journal persistence attempt fails, the in-memory store is poisoned and refuses subsequent signing with `PersistenceUncertain`; operator must stop and reopen/reconcile from disk rather than continue from potentially stale in-memory state.
- Added a unit test for the poisoned-store signing refusal.

Scope limitation: this improves local journal verification and crash-durability handling only. It does not prevent full-disk snapshot rollback, disk cloning, malicious filesystem rollback, or concurrent clones on separate hosts. The rollback reproduction test remains intentionally present. FLY-002 remains OPEN / production blocker until a real independent monotonic witness is provisioned, integrated into the signing path, and adversarially tested.

Exact-head CI for this source commit: run `52993708747` was pending at the time of this documentation update; no test or lint result is claimed here.


## FLY-003 recovery authorization boundary — source hardening checkpoint (2026-12-31)

**Finding confirmed by source inspection:** `PersistentRecoveryRegistry` exposed public state-changing methods `open_incident`, `record_containment`, `record_verification`, `close_incident`, and `reject_incident`. These methods changed the durable incident workflow without verifying a council certificate. In particular, the unauthenticated `record_containment` path could advance an incident without the 4-of-7 `record_council_containment` authorization path. `record_verification` and terminal transitions were likewise not tied to an authenticated evidence/authority object. This is an API authorization-boundary defect, not evidence of a remote exploit in the serving-only runtime.

**Source change:** commit `93f3ff6b1dd9d593a1009fde4d789670b91a30f7` changes those five persistent-wrapper methods from public to crate-private. The public wrapper retains the council-certificate methods `record_council_containment` and `approve_recovery_proposal`. This removes the unauthenticated methods from downstream crate consumers' public API; it does not prove that internal crate callers are authorized. Internal call sites still require review, and no production recovery executor exists.

**Verification status:** exact-head GitHub Actions lookup for commit `93f3ff6b1dd9d593a1009fde4d789670b91a30f7` returned no run for either `push` or `pull_request` at the time of this update. Therefore compilation, workspace tests, Clippy, formatting and dependency audit are **NOT VERIFIED** for this change. Do not close FLY-003 or claim B1 sign-off. Next required checks: exact-head CI; audit all in-crate call sites; add external-crate API regression coverage proving bypass methods are inaccessible; add authenticated evidence/authority for incident opening and verification; and harden persistent-store locking, file permissions, snapshot integrity and rollback protection before any production use.

**Disposition:** partially mitigated at the public API boundary; FLY-003 remains OPEN / NOT SIGNED OFF.


## FLY-003 follow-up: persistent recovery store concurrency and file-write hardening — 2026-12-31

After restricting the public wrapper mutators, the persistent wrapper was audited for process races and snapshot-write behavior. The previous implementation did not hold a process-wide lock, used a predictable temporary path with create/truncate semantics, and ignored parent-directory sync errors. These behaviors could permit concurrent process writers to race and weakened crash-durability/error reporting.

Source changes on the security branch:
- `54d24b4dfafc39498829ada33a8a5e28d058c50a`: acquire and retain an exclusive `fs2` lock file for the lifetime of `PersistentRecoveryRegistry`, serializing opens and mutations across cooperating processes.
- `b672b335fd1032ad326dc491c77b817bb69b351f`: remove a stale temporary entry while holding the lock, create the replacement temporary file with create-new semantics and Unix mode 0600, and propagate Unix parent-directory sync failures rather than silently ignoring them. Adds a test that a second open fails while the first store holds the lock and succeeds after release.
- `0f75637448e33d111fec36a50dcd14e093b8c630`: fixes a duplicate `std::fs` import found during manual diff review.

A call-site review of `lib.rs`, `bin/fly-node.rs`, `node_runtime.rs`, `application.rs`, `tests/replicated_state.rs`, and `tests/two_process_sync.rs` found no references to the five restricted persistent recovery mutators. This is a targeted review, not an exhaustive proof over every Rust source file; GitHub code-search results for the branch were unavailable/incomplete and were not treated as evidence of absence.

**Verification:** no pull_request workflow run was returned for the latest source head `0f75637448e33d111fec36a50dcd14e093b8c630`. The Rust workflow is configured for pull requests targeting `main`, and PR #3 targets `main`, but no exact-head run is currently available. Formatting, compilation, tests, Clippy and cargo-audit are therefore **NOT VERIFIED** for these changes. The manual review caught and corrected a duplicate import before this status update; only CI can establish compilation and test results.

**Residual risks / limitations:** the lock is advisory and only coordinates cooperating processes; it does not protect against hostile filesystem replacement, privileged attackers, copied snapshots, disk rollback, or a compromised host. No trusted monotonic witness or authenticated evidence provenance is present. The registry still has internal crate-private mutation methods for incident opening, containment, verification and terminal transitions; those paths need an explicit authorization model and complete call-site review. FLY-003 remains OPEN / NOT SIGNED OFF; FLY-002 remains OPEN / production blocker.


### Additional path-hardening checkpoint

Commit `06384cbf3d8a6c444cfe95ce44c79ad2b10177c3` adds an explicit `UnsafePath` storage error, rejects a detected symlink or non-regular recovery snapshot path, and enforces Unix 0600 permissions on the lock and existing snapshot file. This is defense-in-depth only: path checks are not an `O_NOFOLLOW` open and do not eliminate every filesystem time-of-check/time-of-use race; lock-file path substitution and privileged filesystem tampering remain in the threat model. Exact-head PR workflow lookup for this commit returned no run. These changes remain NOT CI-VERIFIED. Do not treat this as proof of secure production storage or anti-rollback.


### Follow-up audit: lock acquisition semantics and symlink regression test

Manual review of the new lock-exclusion test found a correctness issue: the implementation used blocking `lock_exclusive()` while the test expected a second open to return an error immediately. A second opener could therefore block instead of satisfying the test. Commit `fed42ad89cee2c59d50e44a56114e3cfd90805f6` switches to `try_lock_exclusive()` so lock contention fails closed and promptly. Commit `0839639b970d324c6ae7bf9d8defced7f50481d3` adds a Unix regression test proving that a detected symlink store path is rejected as `UnsafePath`.

The earlier workflow run `52994114474` was started against the pre-fix head `51467da07d39c6632ebdfadd7605dbd80a895ccb`; its test step was still in progress at last observation. It cannot verify these later commits. No exact-head workflow run has yet been returned for `0839639b970d324c6ae7bf9d8defced7f50481d3`. The lock change and new test are therefore NOT CI-VERIFIED. The prior run must be allowed to finish or time out, and a new run must test the latest PR head. FLY-003 remains OPEN / NOT SIGNED OFF.



## Re-audit checkpoint — exact-head CI and remaining storage/supply-chain findings (2026-12-31)

**Exact source head:** `6c60dd153458cdb41b5dab599fbc965893064be2`  
**Workflow:** [GitHub Actions run 52999242766](https://github.com/kevindo12120217-sketch/fly-chain/actions/runs/52999242766)  
**Result:** completed **SUCCESS** on the exact source head. The workflow steps all passed: Rustfmt, `cargo test --workspace --all-targets`, Clippy with warnings denied, RustSec tool installation, and `cargo audit --deny warnings`. This is CI evidence for this exact head only; it is not an independent security audit or proof of B1 completion.

### Additional source review

- Re-reviewed `recovery.rs`, `validator_safety.rs`, and `consensus.rs`, including snapshot validation, durable writes, journal signing checks, council certificate verification, and public/internal mutation boundaries.
- Confirmed the recovery council implementation checks seven configured public keys and at least four distinct valid Ed25519 signatures, binds proposals to chain ID, expiry height, and expected policy version, and uses strict signature verification. This is cryptographic verification of a configured key set only; it does not establish that the seven keys are held by independent organizations or that policy provisioning/rotation is secure.
- Confirmed the local validator journal still accepts restoration of an older valid snapshot; the regression test is an intentional reproduction of FLY-002, not a mitigation.
- Confirmed Unix `O_NOFOLLOW` coverage protects final path components opened by the current helpers, but ancestor directory components are not securely traversed using anchored directory descriptors. Windows reparse-point-specific protection and CI coverage are absent. Do not claim complete cross-platform path hardening.
- Recovery lifecycle opening/verification/terminal transitions still include crate-private paths without a complete authenticated evidence/authority integration. Public API restriction is only a partial boundary mitigation.

### Supply-chain reproducibility finding

The repository tree at this checkpoint contains no committed `Cargo.lock`. The passing CI run executes Cargo tests before `cargo audit`, so Cargo resolves dependencies in the CI workspace and the audit step passes for that run's resolved dependency graph. However, without a committed lockfile, future clean builds may resolve different compatible dependency versions. The current CI success therefore does **not** establish reproducible dependency resolution across builds.

**Required follow-up:** generate and review a workspace `Cargo.lock`, commit it, change CI to use `--locked` for workspace build/test and dependency audit, then verify all checks again on the exact resulting commit. Do not hand-author or guess lockfile contents.

### Disposition

- FLY-002: **OPEN / production blocker** — independent monotonic witness is not implemented or integrated.
- FLY-003: **OPEN / not signed off** — authenticated recovery authority and complete internal caller review remain outstanding.
- Filesystem hardening: **PARTIAL** — Unix final-component protections only; ancestor traversal and Windows-specific controls remain.
- Supply chain: **PARTIAL** — cargo-audit passed on the run's resolved graph; no committed lockfile/reproducible dependency graph.
- B1: **NOT COMPLETE / NOT SIGNED OFF** — exact-head CI success does not replace multi-node adversarial acceptance evidence.
- PR #3 remains Draft and unmerged. No mainnet, real-value custody, production validator signing, or FLYUSD mint/redeem is authorized.
