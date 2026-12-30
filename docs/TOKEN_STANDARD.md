# FLY CHAIN Custom Token Standard — Draft

## Purpose

FLY CHAIN is intended to support multiple independently issued tokens alongside the native FLY coin. This is a future protocol capability, not yet a deployed standard.

## Initial token fields

- Unique token identifier scoped to the FLY CHAIN network.
- Human-readable name and ticker symbol.
- Decimal precision (prototype currently limits this to 0–18).
- Issuer/owner authority.
- Maximum supply and current total supply.
- Per-account balances.

## Prototype operations

The current Rust prototype sketches token creation, owner-authorized minting, transfers, and holder-initiated burning. Minting is capped by a maximum supply. These operations are in-memory test code and are not yet connected to signed transactions, blocks, persistent state, fees, or consensus.

## Security requirements before production

1. Issuer permissions must be derived from cryptographically verified transaction signers, never from an untrusted caller string.
2. Define whether mint authority can be revoked or transferred, and whether a token can be frozen. Defaults must be explicit and visible to wallet users.
3. Enforce checked arithmetic, supply caps, replay protection, deterministic execution, and atomic state changes.
4. Reserve token identifiers and prevent confusing duplicate symbols; symbols alone must never identify an asset.
5. Wallets and explorers must show the network, full token ID, issuer, decimals, supply policy, and verified metadata status.
6. Add fuzzing, property tests, migration tests, independent review, and testnet trials.
7. Never describe a token as a stablecoin or asset-backed unless reserves, redemption rights, custody, disclosures, and legal requirements are independently established.

## Cross-chain use

Tokens native to FLY CHAIN are distinct from representations deployed on TRON, Solana, BNB Smart Chain, or Ethereum. Cross-chain representations require a separately designed and audited bridge or interoperability mechanism. A matching name or ticker does not prove that two tokens are the same asset.

## Current status

Prototype only. No production token contract, wallet integration, explorer integration, or bridge is deployed. Do not use real funds.