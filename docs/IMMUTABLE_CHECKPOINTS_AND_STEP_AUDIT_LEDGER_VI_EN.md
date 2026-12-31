# FLY CHAIN — Immutable checkpoints and step-by-step audit ledger
# Nhật ký checkpoint bất biến và kiểm toán theo từng bước

**Repository:** `kevindo12120217-sketch/fly-chain`  
**Working branch:** `security/production-readiness-roadmap`  
**Baseline commit before this ledger:** `9527be46eaaf03df61cb48afdd39dfc4e5da2a8c`  
**Date:** 2026-12-31  
**Purpose:** Preserve known-good source states, record evidence, and prevent progression to a new engineering step until the current step has been audited.

## 1. Non-negotiable workflow

For every engineering step:

1. Record the starting commit SHA and relevant file paths.
2. Create an immutable checkpoint commit before changing implementation.
3. Make one logically bounded change only.
4. Add or update regression tests for the change.
5. Run formatting, unit/integration tests, lint, dependency audit, and applicable security checks against the exact resulting commit.
6. Inspect every CI job and retain its run/job identifiers and result. A missing workflow run is **NOT RUN**, never PASS.
7. Review the diff and threat impact; record findings, severity, remediation, and residual risk.
8. Create a completion checkpoint only after evidence passes.
9. If any required check fails or cannot be run, mark the step **BLOCKED / NOT VERIFIED** and do not start the next implementation step.
10. Keep PR #3 Draft until all release criteria are satisfied. Do not enable Mainnet or real-value features.

## 2. Restore procedure

- Restore the exact pre-change source: `git checkout --detach <checkpoint_sha>`.
- Restore the working branch to a checkpoint only after reviewing the branch history and obtaining explicit confirmation for any destructive ref movement.
- Preferred recovery is a new recovery branch from the checkpoint: `git switch -c recovery/<step-name> <checkpoint_sha>`.
- Never force-push or rewrite history as a routine rollback.
- A Git commit is the immutable source snapshot; a Markdown note is only its index. Preserve both the SHA and the CI evidence references.
- Do not treat a source checkpoint as a backup of secrets, deployed databases, validator keys, or external infrastructure. Those require separately encrypted and tested operational backups.

## 3. Existing source checkpoints

| Checkpoint | Commit | Preserved content | Evidence state |
|---|---|---|---|
| C-001 | `fa7cef39af8f33f3b118d5c633753bbef4a44b7b` | Earlier B1/P2P remediation baseline | Historical CI run 52953170664 was pending at the time of the prior note; current result must be re-fetched |
| C-002 | `9445567d5b4aa078308857337900e5fc162a485b` | Testnet readiness specification | Source snapshot preserved; CI not established |
| C-003 | `1413eebb28932b3025f27484b00c290f89b08725` | Flysmart Global wallet integration blueprint | Source snapshot preserved; CI not established |
| C-004 | `77a9db4da9cff85fb91aca649b2ae10625bfa8f2` | Dual-network customer launch plan | Source snapshot preserved; CI not established |
| C-005 | `9527be46eaaf03df61cb48afdd39dfc4e5da2a8c` | Multilingual wallet, custody options, KYC and 12-phase roadmap | Source snapshot preserved; push workflow query returned no runs |
| C-006 | `9a42ed1014b1d609154da28add52c782ca857990` | S-01A pre-change source checkpoint | Preserved before genesis input-bound change |
| C-007 | `98de9bbcfef675415196f416a98eee0c1aba4558` | S-01A implementation: bounded genesis file read + regression test | Included in exact-head CI run `52989937280` on descendant `95c9c19`; four Rust gates PASS |

These commits are historical checkpoints, not claims that their contents passed tests.

## 4. Current audit gate — B1 / node security

**Current gate:** AUDIT IN PROGRESS — NOT SIGNED OFF.

The existing remediation status is recorded in:
`docs/SECURITY_REMEDIATION_STATUS_2026-12-31.md`.

Open or partially mitigated findings at the baseline include:

- FLY-001: verify all internal block-append callers and complete consensus integration.
- FLY-002: local anti-double-sign journal remains vulnerable to disk snapshot/clone rollback; production blocker until a reviewed rollback-resistant signer/witness is integrated.
- FLY-003: complete authenticated authorization boundary for recovery/state mutations.
- FLY-004: ensure snapshot commitments come only from authenticated consensus sources and prevent rollback.
- FLY-005: adversarial runtime testing for stalled TLS handshakes and resource exhaustion.
- FLY-006: prove validator certificate pin lifecycle, revocation, rotation and validator-set binding.
- FLY-007: continue dependency/action/toolchain supply-chain review.
- FLY-008: complete BFT proposal/vote/locking/view-change/validator-set integration; separate from the narrowly scoped B1 serving-node acceptance.
- FLY-009: native Android/iOS key custody and recovery remain unimplemented.
- FLY-010: authenticated independent reserve evidence is absent; FLYUSD issuance remains disabled.

### Required exact-commit evidence

| Check | Required command / evidence | Status at ledger creation |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | NOT VERIFIED |
| Workspace tests | `cargo test --workspace --all-targets` | NOT VERIFIED |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | NOT VERIFIED |
| Dependency audit | `cargo audit` | NOT VERIFIED |
| Fuzzing | P2P frame, certificate/block decode, snapshot import, keystore and recovery inputs | NOT VERIFIED |
| Adversarial transport | TLS stalls, invalid/revoked/rotated pins, oversized frames, peer churn and exhaustion | NOT VERIFIED |
| Authorization/snapshot review | External state mutation authorization and authenticated snapshot commitments | NOT VERIFIED |
| Independent review | External security review with findings and retest evidence | NOT VERIFIED |

No result may be changed to PASS without a linked exact-commit log or report.

## 5. Step register

| Step | Scope | Status | Exit condition |
|---|---|---|---|
| S-00 | Establish baseline and immutable restore ledger | RECORDED; this document | Commit SHA and restore procedure available |
| S-01 | Re-audit B1 source and reconcile every finding with current code | IN PROGRESS | Source trace, exact-commit CI, test/fuzz/adversarial evidence, findings disposition |
| S-01A | Bound local genesis configuration input before JSON parsing | IMPLEMENTED; AUTOMATED GATES VERIFIED | 16 MiB hard cap and regression test; exact-head descendant CI `52989937280` PASS; independent review and broader B1 security gates remain open |
| S-02 | Remediate the highest-priority B1 blocker | NOT STARTED | S-01 audit identifies a bounded fix; regression tests and audit pass |
| S-03+ | Continue one bounded remediation at a time | BLOCKED until prior step passes | Each step independently tested, audited and checkpointed |

## 6. S-01A pre-change checkpoint

- **Checkpoint C-006 / S-01A starting source:** `9a42ed1014b1d609154da28add52c782ca857990`.
- **Target:** `crates/chain-core/src/bin/fly-node.rs`.
- **Finding under review:** `load_genesis` currently reads the entire operator-supplied genesis file with `fs::read` before parsing. This has no explicit application-level input bound and can allocate in proportion to an unexpectedly large local configuration file.
- **Planned bounded remediation:** read at most 16 MiB + 1 byte and reject larger input before JSON deserialization; add a regression test for oversized input. This is a local startup/configuration hardening measure, not a remote-network vulnerability claim.
- **Implementation commit:** `98de9bbcfef675415196f416a98eee0c1aba4558`.
- **Change:** `load_genesis` now reads at most 16 MiB + 1 byte and rejects oversized files before JSON parsing; a regression test checks the oversized-file rejection.
- **Validation:** NOT RUN in a Rust toolchain in this session. GitHub Actions workflow/status lookup returned no runs for the checkpoint commit; no test, Clippy, or cargo-audit PASS is claimed.
- **Gate:** S-01A remains AUDIT PENDING. Do not start S-01B or any subsequent implementation step until exact-commit checks and code review evidence are recorded.

## 7. Scope and release safety

- B1 sign-off is limited to its explicit serving-node milestone. It is not a claim of complete BFT consensus or Mainnet readiness.
- Keep Mainnet disabled. Do not accept real-value deposits, provide production custody, or enable FLYUSD mint/redeem.
- Testnet tokens must remain valueless and network-separated.
- KYC identity data must remain off-chain and separate from wallet signing keys.
- Do not claim an independent audit based on internal source inspection or passing CI alone.

## 8. Change log

- 2026-12-31: Initial checkpoint ledger created. Baseline commit C-005 recorded. B1 remains NOT SIGNED OFF; all evidence fields start as NOT VERIFIED.

- 2026-12-31: S-01A pre-change checkpoint C-006 recorded at `9a42ed1014b1d609154da28add52c782ca857990`; identified unbounded local genesis-file read for bounded remediation.

- 2026-12-31: S-01A implementation committed as `98de9bbcfef675415196f416a98eee0c1aba4558`; verification remains pending.

- 2026-12-31: C-007 records the S-01A implementation commit `98de9bbcfef675415196f416a98eee0c1aba4558`. The subsequent documentation-only commit `e85921c6094436fb6637ea586a5d20613a494007` records the pending audit gate. No CI run was returned for the implementation commit.


- 2026-12-31: Retrieved PR #3 workflow run `52988002057` (job `164063257065`) for PR head `a980ed918635a54af3abedc80716c6ff92734a24` / merge commit `ba648e28f63a83ea9e771b1a96584c4bbcec8f0e`. Formatting PASS; `cargo test --workspace --all-targets` PASS (including fly-node 5/5 and full workspace suites); Clippy FAIL in pre-existing `crates/merchant-payments/src/lib.rs:64` because `PaymentInvoice::new` has 8 arguments; cargo-audit was skipped after the Clippy failure. This run does not establish S-01A completion because required checks were not all successful.

- 2026-12-31: Remediated the Clippy blocker without changing the public constructor signature: added a narrowly scoped, documented `#[allow(clippy::too_many_arguments)]` to `PaymentInvoice::new` to preserve source compatibility. Commit: `0339d9c17f3020cd38e7cc9c4149a60cb8b1aad3`. Awaiting a fresh exact-commit PR CI run; no PASS is claimed yet.

- 2026-12-31: CI run `52989033228` on PR merge commit `9bd509555d856f7911870952be5f2a758a07bbdf` failed at `cargo fmt --all -- --check`; workspace tests, Clippy and cargo-audit were skipped. The log identified formatting-only diffs in `storage.rs`, `sync.rs` and `tls_transport.rs`. Applied the corresponding rustfmt-equivalent edits in commits `f7bc1146123c7efefd9a78eaeee878a44f261c88`, `4d513cd5095fa163e8031b61f6fe4ff126477b9b`, and `f970fb825c005ab97bd43cb05fcd6c3af21b6d47`. These are source formatting fixes only; no new test result is claimed. Fresh exact-head CI remains required.

- 2026-12-31: Exact-head CI run `52989164616` passed formatting and all workspace tests, then failed Clippy. New diagnostics: rustls `ring::default_provider()` is deprecated because it lacks post-quantum algorithms (3 sites), and one remaining `oversized.clone()` in `application.rs` test. Remediation committed: switch rustls feature/provider to AWS-LC (`fbb20db0235f79725b318ad2f86ad948935fb212`, `da2595fe5664708eac53a0ce52aa5a20369485aa`) and use `std::slice::from_ref` in the remaining test (`6841a804f253be108d065b9bed0d9a6d93c39b05`). This changes the selected TLS crypto provider and requires fresh compilation plus TLS tests; it is not yet validated.


- 2026-12-31: Exact-head PR CI run `52989937280`, job `164069696820`, tested head `95c9c19d2f30c6bf44fdf0c50fc48d5cacb512c9` and completed SUCCESS. Formatting, full workspace tests, Clippy with warnings denied, RustSec tool installation and cargo-audit all completed successfully. This descendant includes S-01A. S-01A automated Rust gates are VERIFIED; this does not close the broader S-01/B1 audit. Fuzzing, adversarial TLS/P2P tests, authenticated authorization/snapshot review, rollback-resistant validator signing and independent external review remain outstanding.

- 2026-12-31: Fixed two Clippy failures on the way to the successful exact-head run: commit `d1bc3f86303451fcae696c967a32c9fc0ec2dbd7` uses `str::len()` for byte length, and commit `95c9c19d2f30c6bf44fdf0c50fc48d5cacb512c9` marks two intentionally unused client identity path bindings in the two-process TLS integration test. CI run `52989937280` verifies these changes.


- 2026-12-31: Added fail-closed validator journal regression tests in source commit `6691862fc0a07866767ced2f7b249feae30fa77e`: a mutated stored vote signature is rejected on reopen, and a truncated journal is rejected on reopen. Formatting correction committed as `de53d07ed06553cf5e8beafd0af2eda4acd1876f`. Exact-head CI run `52990704366`, job `164072296919`, tested `de53d07ed06553cf5e8beafd0af2eda4acd1876f` and completed SUCCESS: format, workspace tests, Clippy, and cargo-audit all PASS. FLY-002 remains OPEN because local journal corruption checks do not prevent disk snapshot/clone rollback and the journal is not integrated into a complete BFT signing path.

## FLY-002 rollback reproduction checkpoint — 2026-12-31

- Source commit: `a0300aa1847432e53678231b715ae62d8c3a9015`.
- Regression/reproduction test: `local_journal_accepts_rollback_to_an_older_valid_snapshot`.
- Behavior observed by test: after recording two valid votes, restoring an earlier correctly signed journal snapshot causes local reopen to accept the one-vote state.
- Security meaning: local signature verification detects tampering but does not establish freshness or prevent disk snapshot/clone rollback.
- Status: **FLY-002 OPEN — production blocker; not remediated.**
- Safe boundary: do not wire this journal into production signing. Require an independently trusted monotonic witness or hardware-backed monotonic service, atomic authenticated compare-and-advance, fail-closed crash recovery, and adversarial acceptance tests.
- This commit is an audit regression test demonstrating the known limitation, not a security fix. Record CI result only after an exact-head workflow completes.

## FLY-002 CI formatting correction — 2026-12-31

- Reproduction test commit: `a0300aa1847432e53678231b715ae62d8c3a9015`.
- First CI failed at formatting only due to one extra blank line at end of the test module; later test/lint/audit steps were skipped.
- Corrected source commit: `64b2274b2212647aec6777cbb666a476ee4807f9`.
- Audit note commit: `1043b6cf6688a2c12b6adceb215533b7a6913a43`.
- Do not mark this reproduction commit as fully CI-verified until a workflow on the corrected source head completes successfully.
- Security status unchanged: FLY-002 OPEN / production blocker.



- 2026-12-31: Corrected FLY-002 rollback-reproduction source head `64b2274b2212647aec6777cbb666a476ee4807f9` passed exact-head GitHub Actions run `52991639675` (attempt 2), job `164077335848`: Rust toolchain setup, rustfmt check, full workspace tests, Clippy with warnings denied, RustSec tool installation, and cargo-audit all PASS. The run was retried after its first attempt was cancelled during toolchain installation; the successful second attempt is the evidence recorded here. This is automated-gate evidence only. FLY-002 remains OPEN because the test demonstrates disk rollback acceptance and no trusted monotonic witness is implemented. No next security step is signed off by this CI result.


- 2026-12-31: Follow-up FLY-002 integration-boundary audit inspected `lib.rs`, `validator_safety.rs`, `consensus.rs`, `node_runtime.rs`, and `chain-core/Cargo.toml`. The local journal is not called by node runtime/consensus; its signing/open methods are crate-private; no remote witness or hardware monotonic provider is integrated; consensus explicitly disclaims production status. No mock/local counter was added. FLY-002 remains OPEN and production signing remains blocked pending a specified, provisioned, independently reviewed monotonic trust provider and adversarial acceptance evidence. Detailed evidence is recorded in `SECURITY_REMEDIATION_STATUS_2026-12-31.md`.


- 2026-12-31: Added vendor-neutral FLY-002 witness protocol design `docs/FLY-002_TRUSTED_MONOTONIC_WITNESS_PROTOCOL_V1_VI.md` at source/docs commit `b68d1ae961c7dad5b2049ec4a6a9161562931896`. Design specifies authenticated linearizable atomic compare-and-advance, reserve-before-sign, signed receipts, idempotent retries, fail-closed crash handling, witness HA anti-rollback, and acceptance tests. This is a design checkpoint only: no provider/trust root/topology is provisioned; no production adapter or signer integration exists; no independent protocol review or integration test has occurred. FLY-002 remains OPEN / production blocker.


- 2026-12-31: Source checkpoint `669daa2cc6d4c085ca29b1bfa689f5bc7d6e2b1b` hardens the local validator journal: strict Ed25519 verification for persisted votes, mandatory parent-directory sync after atomic rename (sync errors no longer ignored), and fail-closed poisoning after any persistence failure so the same in-memory instance cannot continue signing. Added a unit test for refusing signing on a poisoned store. Exact-head CI run `52993708747` was pending when recorded; no CI pass is asserted. This does not fix snapshot/clone rollback; FLY-002 remains OPEN pending a real independently provisioned monotonic witness and end-to-end adversarial verification.


- 2026-12-31: FLY-003 source inspection found public `PersistentRecoveryRegistry` mutation methods that bypassed council-certificate verification (`record_containment`, `record_verification`, `close_incident`, `reject_incident`; public `open_incident` also allowed unauthenticated incident injection). Source checkpoint `93f3ff6b1dd9d593a1009fde4d789670b91a30f7` restricts these five methods to `pub(crate)`, leaving council-certificate operations public. This is a public API boundary mitigation only; internal crate callers are not proven authorized, and incident opening/verification still lack a complete authenticated authority model. Exact-head workflow lookup for push and pull_request returned no run at the time of recording, so the change is NOT CI-VERIFIED. FLY-003 remains OPEN / NOT SIGNED OFF; next gates are exact-head CI, internal call-site review, external-crate API regression test, authenticated evidence/authority design, and persistent recovery-store hardening. Details: `SECURITY_REMEDIATION_STATUS_2026-12-31.md`.

- 2026-12-31: FLY-003 persistent recovery-store follow-up hardening checkpoints: `54d24b4dfafc39498829ada33a8a5e28d058c50a` adds a lifetime-held exclusive `fs2` lock; `b672b335fd1032ad326dc491c77b817bb69b351f` uses create-new temporary files with Unix 0600 permissions, propagates Unix parent-directory sync failures, and adds a lock-exclusion test; `0f75637448e33d111fec36a50dcd14e093b8c630` fixes a duplicate import caught by manual diff review. A targeted review of six runtime/library/integration-test files found no references to restricted recovery mutators; it is not exhaustive. Exact-head PR CI lookup for `0f75637448e33d111fec36a50dcd14e093b8c630` returned no run. These changes are NOT CI-VERIFIED. Advisory file locks do not prevent malicious filesystem replacement, privileged tampering, copied-snapshot rollback or compromised-host attacks. FLY-003 remains OPEN; FLY-002 remains OPEN / production blocker. Detailed evidence and residual risks are in `SECURITY_REMEDIATION_STATUS_2026-12-31.md`.

- 2026-12-31: Recovery-store path-hardening checkpoint `06384cbf3d8a6c444cfe95ce44c79ad2b10177c3` rejects detected symlink/non-regular snapshot paths and enforces Unix 0600 modes for lock and existing store files. This does not eliminate TOCTOU races or privileged filesystem tampering; it is NOT a production-storage certification. Latest exact-head PR workflow lookup returned no run, so all recovery changes since the earlier verified source checkpoint remain NOT CI-VERIFIED. See `SECURITY_REMEDIATION_STATUS_2026-12-31.md`.

- 2026-12-31: Further FLY-003 review found blocking `lock_exclusive()` inconsistent with the immediate lock-contention error test. Commit `fed42ad89cee2c59d50e44a56114e3cfd90805f6` changes acquisition to `try_lock_exclusive()`; commit `0839639b970d324c6ae7bf9d8defced7f50481d3` adds a Unix symlink-path rejection regression test. These commits were made after workflow run `52994114474` began on older head `51467da07d39c6632ebdfadd7605dbd80a895ccb`; that run cannot verify the fixes. Latest head remains NOT CI-VERIFIED. See the security remediation status document for details.
