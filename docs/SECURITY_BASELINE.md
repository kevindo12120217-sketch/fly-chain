# FLY CHAIN security baseline

Status: target requirements for research and implementation. Nothing in this document means the controls are already implemented, tested, or certified.

## Security objective

Build FLY with defense in depth across protocol, cryptography, consensus, nodes, wallets, devices, key custody, networking, software supply chain, and operations. Do not claim FLY is more secure than every existing chain without independent comparative evidence.

## 1. Protocol and cryptography

- Select mature, publicly specified cryptographic constructions with independent academic and engineering review.
- Use shielded transactions with zero-knowledge proofs only after reviewing soundness, completeness, circuit constraints, setup assumptions (if any), implementation maturity, and performance.
- Independently verify value conservation, fee accounting, issuance limits, authorization, and nullifier uniqueness.
- Use domain separation, canonical serialization, strict parsing, replay protection, and explicit protocol versioning.
- Never invent production cryptographic primitives, home-grown encryption, or unaudited proof systems.
- Maintain cryptographic agility. Evaluate NIST-standardized post-quantum algorithms and hybrid migration paths; do not claim quantum resistance unless every relevant protocol, wallet, validator, and key lifecycle has been reviewed and tested.

## 2. Wallet and device security

- Android: use Android Keystore with hardware-backed key protection where available; evaluate StrongBox and verify hardware-backed status where supported.
- iOS: use Keychain and Secure Enclave capabilities where supported, with access-control policies bound to user presence/biometrics as appropriate.
- Restrict key use by purpose, device state, authentication requirement, and operation. Hardware storage alone does not prevent an authorized app process from misusing a key.
- Keep spending keys separate from viewing/scanning keys and network/session keys.
- Never place seed phrases, private keys, API tokens, or recovery secrets in source code, logs, analytics, crash reports, clipboard, or ordinary app preferences.
- Encrypt local wallet data and backups; make recovery and restore flows explicit and testable.
- Require transaction confirmation that displays verified recipient, amount, fee, network, and transaction intent before signing.
- Apply secure update, anti-tamper, dependency review, and vulnerability disclosure practices.
- Use OWASP MASVS and MASTG as mobile verification baselines.

## 3. Cold custody and high-value operations

- Support an offline signer that never exposes its spending key to the online coordinator.
- The offline signer must independently parse and validate the complete transaction intent; never blindly sign an opaque QR or binary payload.
- Use a reviewed, versioned, authenticated signing-package format with replay protection and strict bounds.
- For organizational treasury and validator-critical keys, use multi-party authorization and HSM-backed controls where appropriate.
- Separate daily-use funds from long-term cold storage.
- Test backup, recovery, signer replacement, lost-device response, and emergency key rotation.

## 4. Consensus and node security

- Specify validator admission, staking/slashing (if used), finality, fork choice, network upgrades, and emergency procedures before implementation.
- Test Byzantine behavior, network partitions, equivocation, denial of service, malformed messages, resource exhaustion, and chain reorganization.
- Use authenticated, encrypted node communications and robust peer discovery/rate limiting.
- Reproducible builds, signed releases, dependency pinning, software-bill-of-materials generation, and independent build verification are release requirements.
- Protect validator signing keys separately from ordinary node filesystems and operator accounts.

## 5. Network and metadata privacy

- Encrypt transport and authenticate endpoints.
- Minimize RPC data collection, logs, telemetry, IP retention, and third-party analytics.
- Document what full nodes, light clients, RPC providers, peers, and network observers can infer.
- Evaluate privacy-preserving network access, local scanning, and relay options without promising perfect anonymity.
- Do not let an optional privacy relay become a trusted custodian of spending keys.

## 6. Testing and assurance

Before any real-value launch:
- unit, integration, property-based, differential, fuzz, and adversarial tests;
- independent review of cryptographic code and proof circuits;
- rigorous verification of supply and value conservation;
- consensus and network fault-injection testing;
- mobile penetration testing against OWASP MASVS/MASTG;
- external audits by qualified independent teams;
- public bug bounty or responsible disclosure process;
- incident response, patch, upgrade, and key-compromise playbooks;
- staged testnet and public test vectors.

Passing internal tests is not equivalent to an independent audit. An audit is not a guarantee that vulnerabilities do not exist.

## 7. Privacy and exchange boundary

Shielded chain data can protect customer-level details from public observers, but it cannot erase exchange records, identity checks, endpoint compromise, voluntary disclosures, or network metadata. See `docs/PRIVACY_AND_EXCHANGE_BOUNDARIES.md`.

## 8. Release gates

No mainnet, real-value custody, or exchange integration until protocol selection, independent cryptographic review, mobile security testing, consensus testing, external audit, recovery drills, and legal/operational review are complete.

## References

- OWASP MASVS: https://mas.owasp.org/MASVS/
- OWASP MASTG cryptographic key storage: https://mas.owasp.org/MASTG/knowledge/android/MASVS-STORAGE/MASTG-KNOW-0047/
- OWASP mobile application security cheat sheet: https://cheatsheetseries.owasp.org/cheatsheets/Mobile_Application_Security_Cheat_Sheet.html
- Blockchain Security Standards Council key management: https://specs.blockchainssc.org/kms/
- NIST post-quantum transition report: https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf

## Current status

This is a target baseline, not an implementation report. The repository remains an early research scaffold. No production shielded protocol, audited consensus, secure mobile wallet, hardware signer, or deployed FLY network exists yet.
