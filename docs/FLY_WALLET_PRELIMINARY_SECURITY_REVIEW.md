# FLY Wallet preliminary security review

Date: 2026-12-30
Scope: source-level review of `crates/fly-wallet-core` and its current integration boundary. This is not a penetration test, cryptographic audit, mobile assessment, or certification.

## Positive controls observed

- Ed25519 seed generation uses the operating-system randomness API.
- Keystore encryption uses Argon2id and XChaCha20-Poly1305 with random salt and nonce and authenticated additional data.
- Keystore decoding has a 4 KiB input bound, a fixed format version, and rejects trailing bytes.
- Transaction signing checks the expected FLY chain ID, sender address, provisional canonical FLY recipient syntax, non-zero amount, and a bounded chain-ID length before producing a signature.
- Ed25519 signing keys are configured with the crate's `zeroize` feature; this reduces key-material lifetime in supported Rust-managed drop paths but is not a guarantee of physical memory erasure.
- Decrypted secret and derived encryption key buffers use zeroizing wrappers to clear on normal Rust drop paths.
- Unit tests cover encryption/decryption, wrong password, ciphertext tampering, malformed files, and chain/sender binding.

## Follow-up source review (2026-12-30)

The wallet signing boundary was tightened after the initial review: malformed recipient strings, zero-value transfers, and empty/oversized or mismatched chain IDs are rejected before signing. Regression tests cover these cases. The address syntax check follows the repository's current provisional `fly1` + 64 lowercase hexadecimal format; it is not a finalized address standard and must be versioned before production.

The chain application also rejects signed transaction payloads larger than 4 KiB at CheckTx/proposal processing, and the local validator journal now rejects empty or over-64-byte chain IDs. These are bounded-input controls, not a replacement for a remote signer or consensus implementation.

These are local input-validation controls only. They do not prove recipient ownership, check the account's current on-chain nonce or balance, prevent a compromised UI from displaying substituted transaction details, or provide hardware-backed key custody.

## Findings and residual risks

### High — Not production-ready / no independent audit
The crate is a prototype and has not undergone independent cryptographic review, fuzzing, mobile threat-model assessment, or penetration testing. Do not store real funds in it.

### High — No mobile hardware-backed key protection
The current crate does not call Android Keystore, iOS Keychain, or Secure Enclave. The encrypted keystore is not a substitute for OS-backed key wrapping, biometric/device authentication, secure backup controls, and platform lifecycle protections.

### High — Incomplete recovery and signing model
There is no reviewed mnemonic/recovery standard, derivation path, recovery ceremony, offline transaction approval, anti-substitution display, or cold signer. The current raw 32-byte seed interface is a developer primitive, not a user recovery experience.

### High — External-chain signing is not supported
The current wallet signs only FLY chain Ed25519 transactions. Bitcoin and EVM-family networks require different transaction codecs and signing/address standards; TRON, Solana, Sui, and Aptos also have network-specific formats. Do not reuse the FLY key/address format across them.

### High — No privacy protocol integration
The wallet signs transparent prototype transactions. It does not implement shielded notes, ZK proofs, private scanning, or metadata-resistant network access.

### Medium — Secret memory is not guaranteed to be physically erased
Zeroization reduces residual secret data in Rust-managed buffers but cannot guarantee removal of compiler-created copies, registers, swap, crash dumps, or platform snapshots. Mobile OS hardening and native secure key APIs are required.

### Medium — Passphrase policy is a prototype default
A 12-byte minimum is enforced, but there is no user-facing strength estimator, throttling, secure retry policy, device-bound unlock policy, or calibrated performance review across low-end phones.

### Medium — No anti-rollback or keystore migration framework
The keystore has a format version but no authenticated migration policy, secure monotonic version storage, or recovery from interrupted migration.

### Medium — No wallet-specific fuzzing or supply-chain policy
Fuzz targets, dependency vulnerability automation, reproducible release signing, SBOM review, and a documented response process are still required.

## Immediate engineering actions

- Keep the wallet feature behind an experimental flag; never label it production-ready.
- Run the complete workspace CI after every security change.
- Add fuzzing for keystore parsing and transaction payload boundaries.
- Add native Android/iOS secure-storage wrappers and integration tests before exposing key creation in a consumer app.
- Build chain-specific signing modules separately; require explicit chain/network confirmation in the approval screen.
- Obtain an independent audit before mainnet funds are accepted.

## Ten-chain status

See `docs/TEN_CHAIN_INTEROPERABILITY_SECURITY.md`. Ten networks are registered as future integration targets, but no live adapter or cross-chain bridge route is implemented. Never display a route as available until its endpoint adapters, finality verifier, bridge protocol, and recovery controls are implemented and audited.
