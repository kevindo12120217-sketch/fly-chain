# Flysmart Global × FLY Ecosystem — integration starter

**Status: integration specification / testnet-only starter. No production endpoint or live payment is enabled.**

This repository is the Rust blockchain prototype, not the Flysmart Global website source. The intended site domain is `https://flysmartglobalword.com`, but the website is not yet complete/deployed. This folder prepares the integration boundary without pretending to modify the website.

## Target architecture

```text
Flysmart Global web app (separate repository)
  -> Flysmart backend / payment orchestrator
      -> booking/order database (PII stays off-chain)
      -> FLY integration API (future service)
          -> merchant-payments state machine
          -> independently verified chain adapter (not implemented)
      -> affiliate provider links (partner-approved tracking only)
  -> FLY Wallet (future client app; keys remain client-side)
  -> Explorer (read-only, future)
```

The browser must never call a validator/RPC directly to decide an order is paid. The backend owns invoice creation, quote expiry, accepted recipient/asset, idempotency, reconciliation and audit events. Only a trusted chain verifier may report a payment as verified/final.

## What is safe to integrate now

1. Add a clearly labelled **FLY testnet demo** area, feature-flagged OFF by default.
2. Display network status and read-only explorer data only after a verified read API exists.
3. Simulate invoice creation and payment status using mock/test fixtures; never accept money or trigger a real booking.
4. Keep travel search and supplier booking on the existing provider flow. Affiliate URLs must be partner-approved and disclose commission relationships.
5. Keep traveler name, email, phone, passport, itinerary and booking reference in Flysmart's existing off-chain systems. Use opaque random order references only across the integration boundary.
6. Keep reward points separate from FLY and label all test assets/points as having no monetary value.

## Explicitly not enabled

- Mainnet, real FLY transfers, token sales, custody, deposits or customer funds.
- FLYUSD issuance, redemption, USD conversion, reserve or peg claims.
- Production checkout, booking confirmation based on blockchain, automatic refunds, bridges or cross-chain transfers.
- Private-key/seed-phrase collection by Flysmart servers.

## Required backend API boundary

The existing contract is in `docs/FLYSMARTGLOBAL_CHECKOUT_INTEGRATION.md`. The future backend should expose authenticated, rate-limited endpoints equivalent to:

- `POST /api/v1/payment-invoices` — create a server-priced invoice.
- `GET /api/v1/payment-invoices/{invoice_id}` — return backend-derived status.
- `POST /api/v1/payment-invoices/{invoice_id}/cancel` — idempotent cancellation.
- Internal-only verified-payment ingestion — never exposed to browser clients.

Every invoice must bind server-generated invoice ID, opaque order reference, chain ID, exact asset ID, recipient, integer amount, expiry and idempotency key. Reject client-supplied recipient/amount overrides. Verify transaction uniqueness, exact chain/asset/recipient/amount and chain-specific finality before changing order status.

## Configuration

Use `testnet.config.example.json` only as a template. Do not insert secrets or invent a live RPC URL. The example deliberately disables checkout and FLYUSD.

## Integration sequence

- **I0 — identify the actual website repository:** confirm the separate Flysmart Global frontend/backend repository and its framework before changing UI or routes.
- **I1 — read-only surface:** network status, testnet notice and explorer links; no wallet connection required.
- **I2 — sandbox invoice:** mock provider, deterministic fixtures, idempotency and audit log.
- **I3 — verified testnet payments:** only after node consensus/finality, API authentication, chain verifier, persistence and adversarial tests pass.
- **I4 — production review:** independent audits, legal review, supplier/payment agreements, custody/reserve evidence and explicit owner approval. Not part of this branch.

## Acceptance checklist for this starter

- [x] Website/backend separation documented.
- [x] Testnet-only and disabled-by-default behavior documented.
- [x] PII and key-custody boundaries documented.
- [x] Invoice and verification contract linked to existing specification.
- [ ] Actual Flysmart website repository identified and integrated.
- [ ] HTTP API, database, chain verifier and end-to-end tests implemented.
- [ ] B1 and consensus/finality release gates passed.

Do not mark this integration complete until the unchecked items have evidence.
