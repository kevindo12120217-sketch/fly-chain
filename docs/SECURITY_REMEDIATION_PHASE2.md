# Security remediation phase 2 — implementation boundaries

Date: 2026-12-30

This document records what has been changed in this branch and what still
requires infrastructure, upstream protocol integration, native mobile code,
or independent financial/legal evidence. It is not a security certification.

## Implemented in this branch

- The deterministic application snapshot now stores its computed state root.
  Loading rejects a snapshot whose serialized state does not match that root.
- `DeterministicApplication::open_verified` additionally requires the caller
  to supply an independently trusted consensus height and application hash.
  A snapshot is rejected unless both match. Production callers must obtain
  this checkpoint from authenticated consensus state or a separately protected
  checkpoint service; a hash stored beside the snapshot is not an independent
  anti-tamper anchor.
- Mutual-TLS server acceptance has a validator-specific entry point that pins
  the SHA-256 fingerprint of the peer leaf certificate. The expected
  fingerprint must be looked up from the authenticated active validator
  registry. Trusting a CA chain alone is not sufficient to identify a validator.
- TLS handshakes are bounded by socket read/write timeouts.

- The validator journal now rejects stale height/round/step signing requests
  and rejects non-monotonic vote ordering when loading its journal. This blocks
  stale signing within one intact local journal, but does not stop a restored
  old disk image, cloned volume, or two independent signer instances.
- Token-registry and FLYUSD prototype mutation methods are crate-private so
  downstream crates cannot directly invoke caller-string authorization APIs.
  They remain internal prototypes; production execution must derive authority
  from verified transaction signatures and authenticated governance state.

## Still required before production

### Validator double-sign and rollback

The local `ValidatorSafetyStore` is a restart-persistent journal with an
advisory exclusive file lock that prevents two cooperating processes from
opening the same journal concurrently on filesystems that honor the lock.
This is defense in depth only, not rollback protection. An attacker who removes
or bypasses the lock file, restores an old disk image, clones a validator
volume, or runs processes against independent copies can bypass a local
journal. Do not claim this is solved by a checksum, file lock, or atomic rename.

Production consensus signing must be delegated to the selected consensus
engine's supported private-validator signer or a remote signer with:
- one exclusive signer identity per validator key;
- durable monotonic signing state protected outside the validator's rollback
  domain (for example, an independently operated remote signer or hardware
  monotonic storage);
- serialized signing requests and fail-closed behavior on unavailable state;
- tested backup restore, VM snapshot rollback, process cloning, failover,
  conflicting vote, and signer-restart scenarios.

Never let both the FLY journal and CometBFT independently sign the same
consensus vote.

### Complete BFT consensus

The current Rust quorum-certificate verifier is not a consensus protocol.
The selected architecture is CometBFT plus a FLY ABCI 2.0 application.
The repository still needs the ABCI server, CometBFT node configuration,
validator key/signer integration, deterministic state execution, genesis and
validator-set lifecycle, and four independent node processes. Until those
components and partition/restart/convergence tests exist, this is not a
multi-validator BFT network.

### Android and iPhone wallet key custody

The Rust wallet core currently implements an encrypted software keystore. It
does not itself call Android Keystore/StrongBox or Apple Keychain/Secure Enclave.
A production mobile client must generate and use keys through native platform
APIs, prevent private-key/seed export where supported, require user presence
for sensitive signing, handle device backup/restore and biometric enrollment
changes, and test rooted/jailbroken devices.

Do not assume platform secure hardware supports the chain's Ed25519 operation.
Confirm algorithm support on target Android/iOS versions; if hardware-backed
signing requires a different signature scheme, that is a protocol/address
compatibility decision and must be reviewed before implementation. Never
silently export a hardware key into the Rust process.

### FLYUSD reserve verification

The existing reserve attestation is an internal prototype trust boundary, not
proof that USD exists. Production issuance remains disabled until a legal
issuer, segregated custodian/bank accounts, authenticated signed reserve
reports, independent assurance, reconciliation, redemption rights, and
governance approvals are in place. A software oracle cannot create evidence of
bank balances. No FLYUSD backing or redemption guarantee is claimed.

## Release rule

Do not enable mainnet validator signing, mobile real-value signing, or FLYUSD
issuance based solely on this branch. Require passing CI, independent code
review, adversarial tests, operational drills, and (for FLYUSD) independent
financial and legal assurance.
