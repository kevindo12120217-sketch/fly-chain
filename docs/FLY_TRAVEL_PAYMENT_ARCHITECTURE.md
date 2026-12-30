# FLY travel payment and multi-chain service architecture

Status: product and architecture proposal only. No token, payment gateway, merchant integration, wallet, bridge, or chain deployment described here is currently live.

## Product vision

FLY is intended to become a payment and utility asset for the Flysmartglobal travel ecosystem at the future domain `https://flysmartglobalword.com` (purchased by the project owner through Namecheap; the website is not yet complete or deployed). Travelers may eventually acquire FLY, hold it in a self-custody wallet, and use it to pay for supported travel services. The ecosystem may include services such as flights, hotels, tours, transfers, activities, and other travel products only where those services are actually offered and integrated.

The payment experience should be simple: choose a service, see the total price and payment terms, select an available FLY network/payment method, approve the payment in the wallet, and receive a verifiable booking/payment receipt.

This goal does not mean every external travel supplier accepts FLY directly. Flysmartglobal must integrate each supplier's booking and settlement workflow and clearly show the accepted payment methods.

## Asset model: one economic asset, explicit network representations

- Native FLY on FLY CHAIN is the canonical asset and source of truth for native-chain issuance.
- FLY representations on Ethereum, BNB Smart Chain, TRON, Solana, or other networks are separate network-specific assets, not the same ledger entry.
- Each representation must have a published chain identifier, token contract/program address, decimals, issuer/bridge model, supply cap, and verification page.
- Never imply that a token with the ticker FLY on an arbitrary chain is official without an authenticated registry and user-facing verification.
- Do not deploy copies to every chain just for visibility. Add networks based on traveler demand, wallet support, liquidity, supplier payment needs, and security review.

## Multi-chain architecture

1. **Canonical asset registry:** publish official FLY network IDs, contract/program addresses, decimals, and supported status, signed through a controlled release process.
2. **Wallet network selector:** make the chosen network and asset explicit; validate addresses and show the correct network fee asset before approval.
3. **Payment orchestrator:** create a quote/invoice with merchant ID, booking/order ID, currency, amount, expiry, accepted network/token, and unique payment reference. Do not put personal travel data on public chains.
4. **Chain adapters:** independent adapters verify transactions and finality according to each chain's rules. Do not use one generic confirmation count.
5. **Settlement service:** reconcile the verified payment with the travel order and the merchant/supplier's settlement status. Maintain auditable internal records without publishing customer payment histories.
6. **Refund service:** refund to a verified customer-selected destination under clear policy; validate network and asset carefully to prevent wrong-chain loss.
7. **Monitoring and reconciliation:** continuously reconcile order totals, payments, fees, refunds, bridge backing, and treasury balances.

## Traveler payment flow

1. Traveler selects a travel service on Flysmartglobal.
2. Checkout displays the exact fiat reference price, FLY amount, exchange-rate source, quote expiry, network, token identity, network fee, refund terms, and any third-party processing fee.
3. Traveler connects a wallet or uses a supported hosted checkout only if custody responsibilities and risks are clearly disclosed.
4. Wallet independently displays and verifies merchant recipient, amount, asset, network, fee, and invoice reference.
5. Payment is submitted. The service waits for chain-specific finality and risk checks before confirming the booking as paid.
6. Flysmartglobal records the payment status against the order and returns a receipt. Personal itinerary data stays off-chain.
7. If the payment is underpaid, overpaid, delayed, replaced, or sent on the wrong network, use a documented support and reconciliation process; do not silently mark it paid.

## Privacy boundaries

- Do not publish traveler names, passport details, email, phone, itinerary, booking IDs, or customer account IDs in transaction calldata, memos, events, or public metadata.
- On FLY CHAIN, customer-to-merchant payments should use the reviewed shielded payment path if merchant checkout can safely support it.
- Public-chain token transfers on Ethereum, BNB Smart Chain, TRON, and Solana are generally publicly observable. A multi-chain FLY token does not inherit FLY CHAIN shielded privacy.
- Never describe an external-chain transfer as private merely because the FLY brand or wallet is used.
- Where a merchant needs proof of payment, provide an order-specific receipt or scoped user-authorized disclosure instead of a public customer profile or transaction-history page.
- Payment processors and exchanges may retain customer identity, payment, device, IP, and booking records under their own policies and applicable law.

## Bridge and liquidity safety

A bridge is not required for every multi-chain payment. Prefer established exchange, payment processor, or network-native settlement integrations where their trust and compliance models fit.

If bridging is used:
- use independently reviewed bridge/interoperability infrastructure;
- document whether assets are locked/minted or burned/released;
- prove one-to-one backing and prevent duplicate issuance across networks;
- set per-transaction and aggregate exposure caps;
- use separated roles, multi-party controls, hardware-backed key management, monitoring, pause and recovery procedures;
- audit contracts/programs, relayers, message verification, and upgrade paths;
- begin with capped testnet trials and no real customer funds;
- disclose bridge fees, delays, custody assumptions, and privacy leakage.

A bridge can become a critical point of failure. A multisignature alone is not sufficient security.

## Merchant pricing, conversion, and settlement

- Show travelers a clear fiat reference price and a time-limited FLY quote.
- Define who bears exchange-rate movement, network fees, processor fees, and refund conversion differences.
- Merchants may choose to receive native FLY, an approved network representation, or fiat through a licensed payment provider where available.
- Do not promise instant fiat conversion or guaranteed liquidity until providers and jurisdictions are confirmed.
- Reconcile refunds, chargebacks where applicable, supplier cancellations, partial refunds, and booking changes.
- Do not promise that every airline, hotel, or supplier accepts FLY; availability depends on signed commercial integrations.

## Security and compliance requirements

- Separate customer wallet funds, merchant funds, bridge reserves, and company treasury.
- Never store traveler wallet seed phrases or private keys on Flysmartglobal servers.
- Use least-privilege service credentials, hardware-backed key custody, multi-party approval for treasury operations, signed releases, secret rotation, and immutable audit trails for privileged actions.
- Protect checkout against invoice substitution, replay, duplicate payment, wrong-network payment, amount manipulation, callback forgery, and webhook replay.
- Verify payments from chain data or trusted independently validated infrastructure; never rely solely on a client-side success screen or an unverified webhook.
- Apply privacy-by-design and data minimization while meeting applicable consumer protection, tax, sanctions, anti-fraud, and payment-service obligations.
- Obtain jurisdiction-specific legal advice before offering token sales, custody, exchange, fiat conversion, or payment services.

## Delivery roadmap

1. Define traveler and merchant use cases, jurisdictions, refund rules, and settlement preferences.
2. Build a non-custodial test checkout using mock FLY on a local/test network; no real funds.
3. Define invoice schema, payment status state machine, chain adapter interface, and reconciliation tests.
4. Complete FLY CHAIN privacy protocol and security reviews before shielded merchant payments.
5. Pilot one external chain only after selecting an audited token/bridge or payment provider and completing testnet and legal reviews.
6. Add additional networks one at a time based on demand and security acceptance.
7. Launch real-value payments only after independent audits, supplier contracts, operational drills, and legal approval.

## Acceptance tests

- Invoice amount, recipient, asset, chain, expiry, and order reference cannot be substituted without detection.
- Duplicate callbacks and replayed transactions cannot settle an order twice.
- A payment on the wrong chain or with the wrong token is not marked paid.
- Reorgs and chain-specific finality are handled correctly.
- Underpayment, overpayment, late payment, refund, cancellation, and partial refund paths reconcile correctly.
- No personal travel data appears in on-chain transaction payloads or public explorer views.
- A user can verify the official token contract/program and network before paying.
- Merchant settlement and bridge reserves reconcile to independent chain state.

## Current implementation status

This document is a proposal. No live FLY token on external chains, bridge, payment gateway, merchant checkout, travel-service payment acceptance, supplier settlement integration, or production wallet exists in this repository.
