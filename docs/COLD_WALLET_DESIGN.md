# FLY Wallet Cold Storage Design

## Goal

Provide optional cold custody for long-term FLY savings. Keep this separate from shielded transaction privacy: cold storage protects keys; the privacy protocol protects payment details.

## Proposed architecture

- **Offline signer:** a dedicated offline device or supported hardware wallet stores the spending key and signs only after locally verifying the transaction.
- **Online coordinator:** the phone can prepare a transaction, display watch-only balances where supported, and broadcast a signed transaction. It never receives the cold spending key.
- **Air-gapped transport:** unsigned and signed transaction packages move between devices via a versioned QR or removable-media format. The exact format must be specified and reviewed before implementation.
- **Watch-only access:** viewing-only credentials may allow the online phone to discover incoming payments without spending authority, subject to the selected protocol's key model.
- **Separate daily wallet:** users may keep a small routine-spending balance separate from long-term cold savings.

## Signing flow

1. Online phone prepares an unsigned transaction.
2. User transfers the package to the offline signer.
3. Offline signer parses and validates the network, recipient, amount, fee, expiry/replay protection, and shielded transaction data.
4. Offline signer displays human-verifiable transaction details on its trusted screen.
5. User confirms physically on the offline device.
6. Signer returns only the signed transaction package.
7. Online phone broadcasts it; it cannot alter the signed transaction without invalidating the signature.

For shielded transactions, the final design must define which proof-generation steps can safely happen on the online coordinator and which checks the offline signer must perform. The offline signer must remain the final authority for spending approval.

## Threats and mitigations

- **Malicious coordinator:** offline signer independently parses and validates all critical fields.
- **QR substitution or malformed payload:** authenticated, versioned format; strict parser; size limits; clear error handling.
- **Recipient/fee substitution:** trusted offline display and explicit confirmation.
- **Seed theft:** no secret export to online devices; offline backup and recovery drills.
- **Replay or cross-network signing:** chain/domain separation, nonces/nullifiers, and expiry policy defined by the protocol.
- **Compromised hardware or supply chain:** audited devices, reproducible firmware where possible, provenance checks, and independent review.

## Important limits

A phone that is merely switched off, disconnected, or protected by a PIN is not automatically a cold wallet. Cold storage reduces online key exposure but cannot protect against a malicious signer, compromised recovery backup, coercion, or user error. Shielded transactions do not hide IP addresses or all network metadata.

## Implementation gates

1. Select and audit the underlying shielded protocol.
2. Specify key hierarchy, viewing capabilities, transaction serialization, and signing domains.
3. Design and formally review the air-gap package format.
4. Prototype with test keys only.
5. Test malicious payloads, display integrity, recovery, and device loss.
6. Obtain independent wallet and cryptography audits before any real-value use.

## Current status

Design only. No cold signer, hardware integration, air-gap protocol, or production wallet is implemented.
