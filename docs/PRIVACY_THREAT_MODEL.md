# FLY CHAIN Privacy Threat Model
## Status

Initial threat-model draft. It must be reviewed by cryptography, protocol, wallet, and operations specialists before implementation.

## Assets to protect

- Spending keys, recovery seeds, and wallet secrets.
- Recipient identities and payment addresses.
- Transaction amounts and payment relationships.
- Wallet note data and viewing capabilities.
- Network metadata that may associate a wallet with a peer or transaction.
- Integrity of total FLY supply and validity of all spends.

## Adversaries

- Public blockchain observers analyzing transaction data.
- Malicious or curious RPC providers and remote nodes.
- Network peers attempting traffic correlation.
- Malware or phishing operators targeting wallet users.
- Attackers attempting double-spends, counterfeit notes, invalid proofs, or consensus disruption.
- Compromised validators or infrastructure operators.
- Users or counterparties who voluntarily disclose information outside the protocol.

## Security and privacy properties

The protocol should aim to provide:
1. Confidentiality of shielded payment amounts and recipient data.
2. Spend authorization without revealing the spending key.
3. Double-spend prevention through unique nullifiers.
4. Value conservation and supply integrity through publicly verifiable proofs and consensus rules.
5. Wallet recovery without server custody of user secrets.
6. Explicit, user-controlled disclosure for legitimate recordkeeping.
7. Clear separation between on-chain privacy and network-layer metadata privacy.

## Important limitations

- No protocol can guarantee anonymity against endpoint compromise, seed disclosure, phishing, coercive disclosure, or all network-level correlation.
- Timing, transaction size, fee patterns, exchange records, merchant records, and user behavior can leak information.
- A remote node may observe IP addresses, connection timing, and submitted transactions even if it cannot decrypt notes.
- Moving funds between private and public systems can reveal amounts or create linkable timing patterns.
- Small anonymity sets and low network usage can reduce practical privacy.

## Required mitigations

- Use audited upstream cryptographic implementations; no custom primitives.
- Keep private keys and note decryption local to the wallet.
- Use strict memory handling and platform secure storage where available.
- Avoid address-specific queries to untrusted RPC servers.
- Provide privacy-preserving scanning and optional Tor/I2P connectivity.
- Minimize logs and telemetry.
- Apply transaction and proof-size limits, rate limits, and resource accounting.
- Fuzz parsers, proof inputs, note handling, and consensus transitions.
- Conduct independent audits and adversarial testnet exercises.

## Release blockers

Do not launch a public testnet with real value until proof verification, supply integrity, nullifier handling, consensus integration, wallet recovery, and network metadata risks have been reviewed. Do not launch mainnet until independent audits and operational/legal readiness gates are complete.


## Customer privacy acceptance criteria

A release candidate must demonstrate that an ordinary public observer using the blockchain data and public explorer cannot retrieve an individual customer's shielded balance, transaction list, sender/recipient graph, or transfer amounts. Test cases must cover fresh wallets, repeated payments, change notes, wallet restoration, and low-activity periods.

The customer's own wallet must be able to recover and display only the notes it is authorized to decrypt. Remote nodes must not receive spending keys, viewing keys, or address-specific scan queries that reveal the customer's wallet activity.

These criteria do not promise protection against a compromised phone, disclosed recovery phrase, malicious wallet, merchant records, exchange records, traffic analysis, or voluntary disclosure. Those limitations must be explained plainly to customers.
