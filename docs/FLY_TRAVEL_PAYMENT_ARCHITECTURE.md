# FLY travel payment and multi-chain service architecture

Status: product and architecture proposal only. No token, payment gateway, merchant integration, wallet, bridge, or chain deployment described here is currently live.

## Product vision

FLY is intended to become the native asset of an independent Layer-1 network. A separate asset, FLYUSD, is proposed as a USD-referenced payment stablecoin targeting 1 FLYUSD = 1 USD, subject to a real reserve, legally enforceable redemption model, independent assurance, and all release gates. FLYUSD is not currently issued or backed; no peg is guaranteed.

The Flysmartglobal travel ecosystem at the future domain `https://flysmartglobalword.com` (purchased by the project owner through Namecheap; the website is not yet complete or deployed) may eventually accept supported payment assets for flights, hotels, tours, transfers, activities, and other services only where those services are actually offered and integrated.

## Asset model: native coin and stable payment asset

- Native FLY on FLY CHAIN is the canonical network asset, intended for protocol fees and network security/incentives. It is not promised to maintain a fixed USD price.
- FLYUSD is a separate chain-scoped payment asset intended to target 1 USD. Its value depends on the issuer, reserve assets, custody, redemption rights, banking access, and legal framework—not merely the blockchain code.
- Never describe FLYUSD as backed, redeemable, audited, or guaranteed until those arrangements are operational and independently evidenced.
- FLYUSD issuance must use dedicated reserve-reconciled mint/burn controls. The existing generic owner-mintable token prototype is not suitable for production stablecoin issuance.
- Any FLY or FLYUSD representation on Ethereum, BNB Smart Chain, TRON, Solana, or other networks is a separate network-specific asset, not the same ledger entry. Publish exact network and asset identifiers, issuer/bridge model, supply, decimals, and verification details before supporting it.

## Multi-chain architecture

1. **Canonical asset registry:** publish official FLY CHAIN network IDs and asset IDs for FLY and FLYUSD; external representations require separate verified identities.
2. **Wallet network selector:** make the selected network and asset explicit; validate addresses and show the correct network fee asset before approval.
3. **Payment orchestrator:** create a quote/invoice with merchant ID, opaque booking/order reference, fiat amount, exact asset amount, expiry, accepted network/token, and unique payment reference.
4. **Chain adapters:** independent adapters verify transactions and finality according to each chain's rules. Do not use one generic confirmation count.
5. **Settlement service:** reconcile verified payments with the travel order and merchant/supplier settlement status. Maintain auditable internal records without publishing customer payment histories.
6. **Refund service:** refund to a verified customer-selected destination under clear policy; validate network and asset carefully.
7. **Monitoring and reconciliation:** reconcile order totals, payments, fees, refunds, FLYUSD reserve backing, token supply, and treasury balances.

## Traveler payment flow

1. Traveler selects a travel service on Flysmartglobal.
2. Checkout displays the exact fiat reference price and exact FLYUSD amount (or native FLY amount if explicitly supported), quote source and expiry, network, token identity, network fee, refund terms, and third-party processing fee.
3. Wallet independently displays and verifies merchant recipient, amount, asset, network, fee, and invoice reference.
4. Payment is submitted. The service waits for chain-specific finality and risk checks before confirming the booking as paid.
5. Flysmartglobal records payment status against the order and returns a verifiable receipt. Personal itinerary data stays off-chain.
6. Underpayment, overpayment, delayed payment, reorganization, wrong-network payment, and refund cases follow explicit reconciliation workflows.
7. Merchant conversion from FLYUSD to bank USD is not automatic or guaranteed; it requires an actual provider, banking access, legal approval, fees, and settlement controls.

## Privacy boundaries

- Do not publish traveler names, passport details, email, phone, itinerary, booking IDs, or customer account IDs in transaction calldata, memos, events, or public metadata.
- On FLY CHAIN, customer-to-merchant payments should use the reviewed shielded payment path if merchant checkout can safely support it.
- Public-chain token transfers on Ethereum, BNB Smart Chain, TRON, and Solana are generally publicly observable. A multi-chain asset does not inherit FLY CHAIN shielded privacy.
- Payment processors and exchanges may retain customer identity, payment, device, IP, and booking records under their own policies and applicable law.

## Bridge and liquidity safety

A bridge is not required for every multi-chain payment. Prefer established exchange, payment processor, or network-native settlement integrations where their trust and compliance models fit.

If bridging is used, independently review bridge infrastructure, prove one-to-one backing, prevent duplicate issuance, set exposure caps, use multi-party controls and hardware-backed keys, and disclose fees, delays, custody assumptions, and privacy leakage. A multisignature alone is not sufficient security.

## Security and compliance requirements

- Separate customer wallet funds, merchant funds, FLYUSD reserves, bridge reserves, and company treasury.
- Never store traveler wallet seed phrases or private keys on Flysmartglobal servers.
- Protect checkout against invoice substitution, replay, duplicate payment, wrong-network payment, amount manipulation, callback forgery, and webhook replay.
- Apply privacy-by-design and data minimization while meeting applicable consumer protection, tax, sanctions, anti-fraud, and payment-service obligations.
- Obtain jurisdiction-specific legal advice before offering token issuance, custody, exchange, fiat conversion, or payment services.

## Delivery roadmap

1. Finalize FLY Layer-1 consensus, state machine, native asset supply, and privacy architecture.
2. Specify FLYUSD reserve, issuer, redemption, mint/burn policy, and legal structure.
3. Implement and test FLYUSD asset rules on a local network with mock reserves only; no real funds.
4. Complete independent cryptographic, consensus, and stablecoin-control reviews.
5. Build wallet and merchant checkout with exact asset/network identity and verified payment adapters.
6. Add external networks one at a time after security and legal reviews.
7. Launch real-value payments only after reserves, redemption, banking, audits, supplier agreements, and operational drills are real and verified.

## Current implementation status

This document is a proposal. No live FLY or FLYUSD network asset, reserve, issuer, redemption service, bridge, payment gateway, merchant checkout, supplier settlement integration, or production wallet exists in this repository.
