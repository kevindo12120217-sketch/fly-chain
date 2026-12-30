# FLY CHAIN Protocol — Initial Draft

## Goals

FLY CHAIN is intended to be an independent blockchain with its own native asset and deterministic state machine. This document is a planning draft, not a finalized protocol specification.

## Core concepts

- **Chain ID:** a unique, immutable identifier to be chosen before any public testnet.
- **Block:** ordered transactions plus parent reference, height, timestamp, and authenticated state commitment.
- **Account:** an address with a nonce and balance in the smallest FLY unit.
- **Transaction:** a signed request containing chain ID, sender, recipient or operation, amount, fee, and nonce.
- **State transition:** deterministic validation and application of a transaction.

## Required rules before implementation

1. Select address and signature formats using established cryptographic libraries.
2. Define transaction serialization canonically to prevent ambiguous signatures.
3. Specify fee calculation, nonce handling, replay protection, and overflow behavior.
4. Define block limits, timestamp rules, and state commitment format.
5. Specify upgrade and emergency procedures.

No custom cryptographic primitive should be invented. All consensus-critical behavior must be deterministic and covered by tests.
