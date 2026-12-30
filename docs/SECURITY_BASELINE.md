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


## 9. Multi-layer authentication and transaction authorization

Authentication is defense in depth, not a single password or one-time code. The wallet must separate account access, device unlock, spending authorization, and recovery.

### Layer A — Account and session access
- Prefer phishing-resistant passkeys (FIDO2/WebAuthn) for account authentication where an account service exists.
- Do not use SMS OTP as the sole or primary protection for high-risk access; SIM-swap and phishing risks must be documented.
- Require rate limits, credential-stuffing detection, session expiry, device/session management, and alerts for new-device sign-ins.
- Provide a secure way to revoke lost or compromised sessions without exposing wallet recovery secrets.

### Layer B — Device-bound wallet unlock
- Gate access to local wallet functions using the platform's secure authentication APIs.
- Bind sensitive key use to hardware-backed key storage and user-presence checks where supported.
- Biometrics should unlock a device-protected key locally; biometric templates must never be collected by FLY servers.
- Provide a strong device passcode fallback and safe handling for devices without secure hardware.

### Layer C — Separate transaction confirmation
- Login must never automatically authorize spending.
- For every outgoing transfer, show the verified network, recipient, asset, amount, fee, and any warning before signing.
- Require a fresh user-presence check for signing; display high-risk changes prominently.
- The signer must validate the transaction data it is about to sign. A compromised interface must not be able to substitute destination or fee silently.

### Layer D — Step-up protection for risky actions
- Require stronger confirmation for adding a device, changing recovery settings, exporting viewing capabilities, changing security settings, or initiating unusually large/high-risk transfers.
- Support configurable spending limits, cooldowns, and notifications. These controls must not create an easy denial-of-service path for attackers.
- Where appropriate, require an independent second device or a multi-signature / threshold authorization policy for treasury and high-value custody. Do not make ordinary users depend on a centralized FLY operator to approve routine self-custody transfers.

### Layer E — Recovery and account-change protection
- Recovery must not be weaker than normal authentication. Do not allow password reset or email access alone to replace a wallet spending key.
- Separate wallet recovery from account-login recovery. Make the recovery model explicit before users deposit funds.
- Provide recovery delay and alerts for sensitive recovery changes, with a carefully designed emergency path.
- Never ask users to send seed phrases, private keys, or one-time codes to support staff or chat.

### Layer F — Anti-phishing and hostile-app defenses
- Verify app authenticity and signed updates; warn about unofficial apps and suspicious deep links.
- Never sign a transaction from an opaque push notification, QR code, clipboard value, or external link without showing and validating its full intent.
- Protect against overlay/tapjacking and screen-capture risks where platform controls permit, while explaining that compromised devices can still defeat protections.
- Use clear anti-phishing education and a trusted address/recipient confirmation flow.

### Layer G — Monitoring and response
- Alert users about new devices, failed sign-in bursts, security-setting changes, recovery attempts, and unusual transaction requests.
- Apply risk-based rate limits and abuse detection without collecting unnecessary personal data.
- Maintain incident response, key-compromise, device-loss, and emergency update procedures.
- Log security events without recording secrets, seed phrases, private keys, or plaintext shielded transaction details.

### Authentication design rules
- Avoid treating more prompts as automatically more secure. Use risk-based step-up checks while keeping normal self-custody usable.
- No single FLY server, support agent, email inbox, or SMS number may be able to reset or extract a user's spending key.
- Do not claim biometric authentication prevents malware or a compromised operating system from misusing an unlocked app.
- Test authentication bypass, session fixation, phishing, replay, device cloning, recovery abuse, rate-limit bypass, and transaction substitution.

These are requirements only. They are not implemented in the current prototype.

## 10. Bitcoin-inspired independent verification principles

These principles are design requirements for FLY, not a claim that Bitcoin's exact transaction model or Proof of Work will be copied:

- Every fully validating FLY node must independently verify every block and state transition against the same published consensus rules. A producer's signature or a hosted RPC response is never sufficient proof that a block is valid.
- Use cryptographic hash-linking for block history and authenticated state commitments so unauthorized history or state changes are detectable.
- Define canonical transaction encoding, strict parsing, signature/domain separation, replay protection, and explicit chain/network identifiers before transactions are signed.
- Prevent double-spends at the protocol level. For shielded notes, verify nullifier uniqueness and proof validity across forks and reorganization handling.
- Enforce value conservation and issuance limits on every node; no block producer or validator may create value outside the published rules.
- Publish test vectors and reference validation behavior so independent implementations can check the same rules.
- Keep consensus and execution deterministic: honest nodes processing the same valid history must derive the same state.
- Treat consensus changes as security-critical protocol upgrades with public review, compatibility tests, and explicit activation rules.

FLY will adapt these verification principles to its own shielded-by-default design. It will not copy Bitcoin's Proof of Work or UTXO model automatically; consensus and transaction architecture must be selected through threat modeling, simulation, and independent review.

## Current status

This is a target baseline, not an implementation report. The repository remains an early research scaffold. No production shielded protocol, audited consensus, secure mobile wallet, hardware signer, or deployed FLY network exists yet.
