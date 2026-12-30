# FLY CHAIN Privacy and Wallet Security Architecture

Status: design requirements; not a claim that shielded transactions are implemented or audited.

## Security goals

1. Protect wallet secrets at rest and in memory.
2. Keep transaction amounts and counterparties confidential on-chain when using a future shielded pool.
3. Prevent double-spends and preserve deterministic consensus validation.
4. Reduce network metadata exposure without promising anonymity against every observer.
5. Make privacy opt-in only where the user clearly understands transparent versus shielded transaction behavior; the intended production default is shielded.

## Wallet key custody

- Keep the existing Argon2id + XChaCha20-Poly1305 encrypted keystore as a software fallback, pending independent review.
- On Android, integrate Android Keystore-backed key encryption/signing where supported; on iOS, use Keychain with Secure Enclave-backed keys where supported.
- Never send seed phrases, private keys, passphrases, or decrypted keystore material to an application backend, analytics, crash reports, or telemetry.
- Use explicit user confirmation for export/recovery; never log secrets.
- Add biometric/device-auth gating as an unlock factor, not as a replacement for recovery material.
- Apply retry throttling and safe recovery flows at the mobile application layer.
- Require independent mobile security review, fuzzing, and platform-specific tests before production.

## Shielded transaction protocol: required design

Do not implement a home-grown zero-knowledge proof system. Select a mature, independently reviewed protocol and cryptographic library after a threat-model and compatibility review.

The protocol must define:
- commitments to notes/outputs;
- nullifiers to prevent double-spending without revealing the spent note;
- authenticated encryption of recipient note data;
- viewing-key separation and user-controlled selective disclosure;
- proof verification rules enforced by every validating node;
- deterministic fee handling and anti-spam policy that do not reveal private amounts;
- parameter ceremony/provenance, circuit versioning, upgrade rules, and emergency response;
- wallet backup, scanning, recovery, and safe key rotation.

A shielded transfer must be rejected unless its proof is valid, all nullifiers are unused, and state transitions are deterministic. No privacy feature may bypass consensus or supply accounting.

## Metadata and network privacy

- Use encrypted authenticated transport for node and wallet API connections.
- Avoid third-party analytics and never place addresses or transaction details in URLs, logs, push payloads, or crash telemetry.
- Evaluate Tor or privacy relays for RPC access; document that timing, network-level observation, endpoint compromise, and exchange KYC can still correlate activity.
- Use rate limits and abuse controls that do not expose wallet identities unnecessarily.

## Explicit non-goals and limitations

- No system can promise that transactions are impossible to trace in all circumstances.
- A transparent transaction remains publicly inspectable.
- Shielded transactions do not hide IP addresses, compromised devices, exchange records, or voluntarily disclosed viewing keys.
- The current FLY CHAIN prototype does not yet implement shielded notes, nullifiers, zero-knowledge proofs, mobile hardware-backed signing, or a production anonymity network.

## Release gates

1. Protocol specification and public threat model reviewed.
2. Cryptographic library and circuit independently reviewed; no custom cryptography.
3. Consensus integration tests for valid/invalid proofs, duplicate nullifiers, reorgs, replay, and malformed proofs.
4. Property tests, fuzzing, adversarial testnet, and performance/load tests.
5. Independent audits of protocol, wallet apps, node software, and operational infrastructure.
6. Public bug bounty and documented incident/upgrade procedures.
7. Mainnet launch only after all release gates pass and the community receives the audit reports.

## Current implementation note

The repository currently has a software encrypted keystore and ordinary Ed25519-signed transparent transactions. The recent postcard migration changes serialization formats only; it does not provide transaction privacy or anonymity. Do not advertise the wallet or chain as shielded until the protocol and audited implementation exist.
