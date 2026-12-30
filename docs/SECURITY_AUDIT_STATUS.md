# FLY CHAIN Security Audit Status

Last updated: 2026-12-30

## Purpose and assurance level

This document tracks repository-level security checks for the FLY CHAIN research prototype. It is **not** an independent security audit, certification, penetration test, or approval for mainnet or custody of real assets.

## Automated checks

The GitHub Actions workflow `.github/workflows/rust.yml` currently runs:

1. `cargo fmt --all -- --check` — formatting gate.
2. `cargo test --workspace --all-targets` — workspace tests.
3. `cargo audit` — RustSec advisory database check for dependencies represented in the resolved dependency graph.

A green workflow means only that these configured checks passed for that commit. It does not prove absence of vulnerabilities.

## Current review scope

- Chain transaction authentication and deterministic state transitions.
- Block state-root commitment and persistent storage validation.
- Validator vote anti-double-sign journal.
- Wallet keystore encryption and secret zeroization.
- Recovery council authorization and persistent recovery registry.
- Token freeze prototype and containment audit trail.
- Application execution lifecycle and snapshot persistence.
- P2P framing, TLS configuration, and chain adapter boundaries.

## Known limitations / release blockers

- No independent third-party audit, formal verification, fuzz campaign, or penetration test has been completed.
- The current validator/quorum implementation is not a production BFT consensus engine. CometBFT/ABCI integration and multi-process validator tests remain outstanding.
- The local validator safety journal is not consensus-integrated and does not prevent rollback through filesystem snapshot/backup cloning.
- P2P transport and peer identity provisioning require production-grade authentication, certificate lifecycle, rate limits, and operational controls.
- Wallet core does not yet provide a production mobile secure-key integration, verified mnemonic backup/recovery flow, hardware-backed keys, or a complete transaction review/signing pipeline.
- Cross-chain adapters are not live bridge implementations; do not use them to move assets.
- Recovery and token-freeze prototypes are not yet fully integrated into consensus state and all asset/payment execution paths.
- No mainnet, real-money, or production custody use is approved by this document.

## Required pre-mainnet gates

- Independent review of consensus, cryptography, state transition rules, storage, networking, wallet, and recovery flows.
- Fuzzing/property testing for all untrusted decoders, transaction parsing, block/snapshot loading, and network framing.
- Multi-process and multi-host Byzantine/fault testing, including partitions, restarts, equivocation, replay, and state divergence.
- Reproducible builds, pinned toolchains/actions, dependency policy, SBOM, secret scanning, and signed release artifacts.
- Mobile platform security review and secure recovery UX review.
- Documented incident response, key rotation, backup/restore, monitoring, and upgrade procedures.

## How to report a finding

Record severity, affected commit, file/line, preconditions, reproducible steps, impact, and a proposed mitigation. Do not publish exploit details for an unpatched critical issue.
