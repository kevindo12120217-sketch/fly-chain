# FLY Wallet — Privacy Requirements
## Product direction

FLY Wallet is the planned official self-custody wallet for FLY CHAIN. Android and iPhone are target platforms. This document defines requirements only; no working wallet exists yet.

## Core requirements

- Generate and manage keys on the user's device.
- Never upload seed phrases, spending keys, or viewing keys to FLY servers.
- Display recovery instructions clearly and require the user to confirm a safe backup.
- Support shielded receive addresses and locally generated transaction proofs according to the selected protocol.
- Scan and decrypt wallet notes locally wherever feasible.
- Show transaction amount and recipient only to the wallet owner and authorized viewers.
- Allow deliberate, scoped payment disclosure/export without revealing the entire wallet history.
- Warn users before any transparent conversion or operation that leaks transaction information.
- No advertising trackers; telemetry off by default.
- Protect against clipboard replacement, address substitution, phishing, malicious QR codes, and fake network configuration.
- Provide clear warnings that privacy is not absolute and that endpoint or network metadata may leak.

## Node connectivity

- Prefer user-controlled local nodes for advanced privacy.
- If remote nodes are offered, explain the metadata trade-offs and do not send viewing keys or private scan queries.
- Evaluate proxy support such as Tor/I2P without promising complete network anonymity.

## Trust Wallet compatibility

Do not claim that FLY CHAIN can be added to Trust Wallet merely as a custom EVM network. The privacy protocol will require wallet support for its address format, key derivation, shielded transaction construction, proof generation, scanning, and recovery. A later integration must be explicitly engineered and tested. FLY Wallet remains the reference wallet.

## Not implemented

This is a product requirements document, not an app or security certification. No wallet, key management, proof generation, or mainnet connection is currently available.


## Customer history and privacy UX

- The wallet shows the customer's own balance and transaction history after local decryption.
- The app must not publish a public profile page or public wallet-history link by default.
- Never send a customer's viewing key, spending key, seed phrase, or plaintext transaction history to analytics or crash-reporting services.
- Do not build a feature that lets other customers search a wallet address and inspect its shielded balance or transaction history.
- Explain separately what the blockchain hides and what a remote node, internet provider, merchant, or compromised device may still observe.
