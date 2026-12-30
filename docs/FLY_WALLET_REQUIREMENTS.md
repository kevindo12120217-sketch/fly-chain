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


## Cold-wallet and offline-signing mode

FLY Wallet should support a layered custody model. Cold storage is a key-custody feature and is separate from shielded transaction privacy.

### Required modes

1. **Cold vault (offline signer):** spending keys are generated and stored on a dedicated offline device or supported hardware signer. The signer must never need a network connection to approve a transaction.
2. **Watch-only wallet:** an online phone may display balance and incoming activity using a viewing capability, but it cannot spend funds without the offline signer. Viewing capabilities must be scoped and must not silently grant spending authority.
3. **Air-gapped transaction approval:** the online device prepares an unsigned transaction package; it is transferred to the offline signer using a carefully specified QR or removable-media format; the offline device verifies destination, amount, fee, and network details on its own trusted display; it signs; only the signed package returns to the online device for broadcast.
4. **Daily-use wallet (optional):** a separate wallet with a deliberately limited balance for routine spending. Keep long-term savings in cold storage.

### Security requirements

- Never display seed phrases or private keys to an online web page or send them to a server.
- The offline signer must validate the transaction contents and network/domain before signing, not blindly sign opaque data.
- Use authenticated, versioned transaction packages with replay/domain separation and strict parsing.
- Protect against malicious QR payloads, substituted recipient data, fee manipulation, and downgrade attacks.
- Provide a recovery procedure and encourage an offline backup stored separately from the signer.
- Do not claim a phone is a cold wallet merely because the app is closed or disconnected temporarily. A true cold signer is designed to keep spending keys offline.
- Hardware integration must use reviewed device protocols and independent testing. No proprietary signing protocol should be invented without review.
- Shielded transaction proof generation may require substantial computation. Decide which operations occur on the online coordinator and which are performed on the offline signer only after a threat analysis; the offline signer must retain final approval authority and must verify exactly what it signs.

### Not implemented

No offline signer, watch-only mode, air-gap QR protocol, hardware wallet integration, or cold-storage certification currently exists.
