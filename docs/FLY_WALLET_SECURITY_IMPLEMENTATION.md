# FLY Wallet security and integration status

## Implemented in the Rust prototype

The `fly-wallet-core` crate currently provides:

- OS-backed random 32-byte Ed25519 wallet seed generation.
- A provisional FLY address derived using the current chain-core address function.
- Local encrypted keystore serialization using Argon2id (64 MiB, 3 iterations, 1 lane) and XChaCha20-Poly1305.
- Random per-keystore salt and nonce, authenticated encryption, versioned format, bounded decoding, and rejection of malformed/tampered keystores.
- Passphrase minimum length of 12 bytes.
- Explicit unlock to an in-memory wallet object; seed buffers are zeroized on drop and decrypted temporary buffers are zeroized after use.
- Chain-ID and sender-address checks before Ed25519 transaction signing.
- Unit tests for create/encrypt/unlock, wrong passphrase, tampering, serialization, malformed input, and chain/sender binding.

## Mobile security design (not yet integrated)

The mobile app must keep the encrypted keystore in platform-protected storage and must not place plaintext seed material in cloud sync, analytics, crash reports, logs, clipboard, or ordinary preferences.

- Android: use Android Keystore to protect a wrapping key; require device authentication where supported. Do not assume the current Rust prototype itself uses Android Keystore.
- iOS: use Keychain with appropriate accessibility and device-only protection; use Secure Enclave-backed key operations only after confirming Ed25519 support and selecting a reviewed compatible signing design. Do not claim the current Rust prototype uses Secure Enclave.
- PIN/biometric: use as a local unlock gate for the platform-protected key; biometrics are not a replacement for recovery material.
- Cold wallet: support an offline signer workflow. The online phone prepares an unsigned transaction; the offline signer displays and verifies chain, recipient, amount, fee, and nonce before signing. Transfer signed payloads through a reviewed QR/air-gapped format.
- Recovery: a reviewed mnemonic format, checksum, derivation path, restore tests, and clear user backup ceremony must be specified before real users hold funds. This crate currently accepts raw 32-byte secret material only and does not implement a seed phrase.
- Privacy: wallet balance/history privacy requires the shielded transaction protocol, private scanning, and metadata protections. This crate currently signs transparent prototype transactions only.

## Release blockers

This is a cryptographic core prototype, not a ready-to-publish Android/iOS wallet and not safe for real funds. Before release:

1. Finalize and version the FLY address and key-derivation standards.
2. Review Argon2id parameters against supported low-end devices and add calibrated limits without weakening defaults.
3. Integrate native Android/iOS secure storage and authentication.
4. Implement audited mnemonic backup/recovery and migration.
5. Implement offline transaction review/signing with anti-substitution protections.
6. Add secure memory, clipboard, screenshot, backup, logging, and app-switcher protections appropriate to each OS.
7. Implement shielded transaction signing and private note scanning.
8. Add fuzzing, dependency audits, mobile threat-model testing, and independent cryptographic/security review.
9. Verify that the wallet only signs transactions for the intended network and clearly warns about testnet/mainnet.
10. Publish reproducible builds and complete store release/security review.

Never ask users to send a seed phrase or private key to support staff. Never embed a production recovery phrase or key in source control.
