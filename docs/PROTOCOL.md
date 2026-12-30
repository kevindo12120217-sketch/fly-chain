# FLY CHAIN Protocol — Privacy-First Draft

## Status

This document supersedes the earlier transparent account-based transaction model. It is a planning draft, not a finalized protocol specification.

## Goals

FLY CHAIN is intended to be an independent Layer-1 with native FLY and privacy-preserving transfers verified by network consensus.

## Candidate model

Research a shielded-note state model:
- Notes represent spendable value for a shielded payment address.
- Note commitments are added to an authenticated commitment tree.
- Nullifiers prevent a note from being spent more than once.
- Encrypted note data allows recipients to discover and decrypt their incoming payments.
- Zero-knowledge proofs demonstrate authorization and value conservation without publishing ordinary payment details.

The exact protocol, proof system, curve, hash functions, serialization, and cryptographic library are not selected. Prefer mature, audited upstream designs. Do not invent cryptography.

## Consensus requirements

Consensus must validate proof correctness, nullifier uniqueness, commitment-tree updates, fee rules, block limits, and total supply invariants deterministically. Proof verification must have strict resource limits and denial-of-service protections.

## FLY supply

The proposed 1,000,000,000 FLY cap is unfinalized. Specify how issuance, rewards, fees, burns, and shielded value conservation work before genesis. No implementation may rely on an unaudited assumption that proofs preserve supply.

## Privacy requirements

- Shielded transfers should be the default.
- Avoid public sender, recipient, and amount fields for ordinary private transfers.
- Wallets must support local note scanning and secure recovery.
- Public nodes must not receive spending keys or wallet secrets.
- Document network metadata leakage and remote-node trade-offs.
- Support user-controlled selective disclosure for legitimate recordkeeping.

## Compatibility

The previous EVM-compatible account-chain target is no longer the default architecture. EVM wallets and custom-network settings do not automatically support shielded transactions. Any future compatibility layer must be designed separately and must not weaken default privacy.

## Safety

This is not a deployed privacy chain. No funds should be sent to addresses or contracts from this repository. No mainnet, token distribution, or privacy guarantee is being offered.
