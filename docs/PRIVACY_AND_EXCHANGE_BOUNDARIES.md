# FLY privacy guarantees and exchange boundaries

Status: design specification; not implemented or audited.

## Product objective

FLY should use privacy-by-default shielded transfers for ordinary customer-to-customer payments. A public observer should not be able to read a customer's shielded balance, payment amount, recipient address, sender address, or wallet transaction history from public chain data.

This is a protocol objective, not a claim that the current repository or any deployed network already provides these properties.

## What the chain should reveal

Public consensus data may include:
- block height, block time, validator and network-health information;
- shielded note commitments and the commitment-tree state;
- nullifiers needed to reject double-spends;
- cryptographic proofs and protocol data required for independent validation;
- aggregate supply and fee-accounting data, where these do not expose individual customer activity.

Public consensus data must not include plaintext customer balances, plaintext shielded amounts, customer names, or a public sender-recipient graph.

Nullifiers are public anti-double-spend markers. They must not reveal the spent note or identify its owner under the selected protocol's security assumptions.

## Required cryptographic properties

A reviewed shielded-note design must provide:
- encrypted recipient notes and wallet-side scanning/decryption;
- binding note commitments and an append-only commitment tree;
- unique nullifiers to prevent double spending;
- zero-knowledge proofs for spend authorization and value conservation;
- authenticated transaction signatures and domain separation;
- fee and supply rules that validators can verify without learning individual payment amounts;
- carefully designed viewing-key scopes for user-authorized accounting or disclosure.

The design must be selected from mature, independently reviewed cryptographic work. Do not invent new cryptographic primitives, proof circuits, encryption formats, or signing formats for production.

## Privacy limitations and threat model

No design can promise that every transfer is impossible to correlate in every circumstance. Privacy can be weakened by:
- a sender or recipient voluntarily disclosing an address, receipt, viewing key, or transaction details;
- endpoint compromise, malware, screenshots, backups, or leaked wallet keys;
- IP addresses, network timing, RPC providers, device identifiers, and traffic analysis;
- small anonymity sets, unusual transaction patterns, or user mistakes;
- transparent deposits, withdrawals, bridges, swaps, or other cross-pool conversions;
- exchange records and identity checks maintained outside the blockchain.

The wallet and protocol must document these limitations in plain language. Do not market FLY as perfectly anonymous, untraceable, or immune to lawful investigation.

## Exchange and off-chain boundary

An exchange is an independent service. FLY cannot control what an exchange records about its customers, accounts, deposits, withdrawals, IP addresses, identity checks, or internal ledger.

A shielded on-chain transfer may protect customer-level details from public blockchain observers. It cannot erase information already known to an exchange, conceal a customer's identity from an exchange that has verified them, or guarantee that an exchange will support shielded deposits and withdrawals.

Any exchange integration must be explicit and documented:
- determine whether the exchange supports the FLY shielded address and transaction format;
- explain what deposit/withdrawal information the exchange and network can observe;
- do not silently downgrade a shielded transfer to a transparent transfer;
- do not claim an exchange listing or integration until the exchange has confirmed and tested it;
- comply with applicable exchange, consumer-protection, sanctions, and financial-crime obligations.

The initial FLY release should not provide a public customer-level transaction explorer. It may provide public network status and aggregate statistics. A user's own wallet may show their own balance and history after local scanning with their own keys.

## Privacy-preserving user disclosure

Where legitimate accounting, tax, support, or audit needs arise, prefer scoped, user-controlled viewing or transaction disclosure mechanisms. A viewing capability must not grant spending authority. Users must understand exactly what information they disclose and to whom.

Any disclosure feature must be designed and reviewed so it does not become a hidden universal surveillance key or a backdoor in the protocol.

## Release gates

Do not launch a public testnet with real-value claims, exchange integration, or mainnet until all of the following are complete:
1. Protocol selection and documented security assumptions.
2. Independent cryptographic and protocol review.
3. Formal or otherwise rigorous verification of value conservation, fee accounting, and supply integrity.
4. Public test vectors and adversarial tests for proof verification, nullifier uniqueness, malformed transactions, and consensus edge cases.
5. Wallet scanning, backup, recovery, key isolation, and offline-signing threat reviews.
6. Network-metadata privacy analysis, including RPC and light-client leakage.
7. External security audit and a responsible disclosure process.
8. Legal and operational review of exchange interfaces and user disclosures.

## Research basis and implementation caution

The Zcash shielded-note model is a useful public reference for commitments, nullifiers, encrypted notes, and zero-knowledge proofs. Its published protocol specification explains that fully shielded transfers hide the note's payment details while nullifiers remain public for double-spend prevention; it also warns that transaction metadata and partial/transparent transfers can permit inference.

The upstream Orchard Rust implementation is published under MIT or Apache-2.0 licensing and currently requires Rust 1.88 or newer. License compatibility alone does not establish that it is safe, suitable, audited for FLY's use, or appropriate to fork. Mobile SDKs and dependencies have separate maintenance, audit, and licensing status that must be checked before selection.

References:
- Zcash protocol specification: https://zips.z.cash/protocol/protocol.pdf
- Orchard Rust implementation: https://github.com/zcash/orchard
- Orchard crate documentation: https://zcash.github.io/orchard/
- Zcash shielded address and value-pool documentation: https://zcash.readthedocs.io/en/latest/rtd_pages/addresses.html

## Current implementation status

This document is a design requirement only. The repository does not yet contain a working shielded transaction protocol, proof verifier, production wallet, exchange integration, privacy-preserving explorer, or deployed FLY network. The earlier transparent Rust ledger prototype is not suitable as the foundation for production privacy transfers.
