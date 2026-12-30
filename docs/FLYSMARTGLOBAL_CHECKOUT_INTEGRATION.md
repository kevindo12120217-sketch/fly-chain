# Flysmartglobal checkout integration contract

Status: integration contract and deterministic Rust business-logic prototype only. This is not a deployed HTTP API or a live payment service.

## Purpose

Prepare Flysmartglobal for a future FLY payment option without putting traveler data on-chain or falsely marking an order paid. The website must treat FLY as unavailable until a real network, audited payment verifier, wallet, legal review, and merchant settlement operations exist.

## Recommended service boundary

The future website at `https://flysmartglobalword.com` should call a dedicated backend service, not connect directly to a blockchain from browser code:

```text
Flysmartglobal website
  -> Checkout backend
      -> Invoice service
      -> Chain-specific verification adapters
      -> Payment reconciliation database
      -> Booking/order system
      -> Merchant settlement and refund service
```

Never put private keys, seed phrases, validator keys, or RPC credentials in browser JavaScript or public site configuration.

## Create invoice request

Future endpoint: `POST /api/v1/payment-invoices`

Example request:

```json
{
  "order_reference": "opaque-order-reference",
  "fiat_currency": "USD",
  "fiat_amount_minor": 12900,
  "payment_method": {
    "chain_id": "fly-devnet-1",
    "asset_id": "FLY_NATIVE"
  }
}
```

The backend must derive the accepted recipient, conversion quote, FLY amount, quote source, and expiry from trusted server-side configuration. Never accept the merchant recipient or payable amount from an untrusted browser request without server validation.

Future response:

```json
{
  "invoice_id": "opaque-invoice-id",
  "order_reference": "opaque-order-reference",
  "status": "open",
  "chain_id": "fly-devnet-1",
  "asset_id": "FLY_NATIVE",
  "recipient": "merchant-receiving-address",
  "amount_minor": "125000000",
  "decimals": 6,
  "fiat_currency": "USD",
  "fiat_amount_minor": 12900,
  "quote_expires_at": "2030-01-01T00:00:00Z"
}
```

Amounts are strings in JSON to avoid JavaScript floating-point precision loss. The example values and identifiers are placeholders, not live FLY network settings or a real exchange rate.

## Payment status

Future endpoint: `GET /api/v1/payment-invoices/{invoice_id}`

The backend may return only statuses supported by verified backend state:

- `open`: invoice created; no qualifying payment seen.
- `underpaid`: finalized verified payments total less than the invoice amount.
- `paid`: exact amount received and all chain-specific finality/risk checks passed.
- `overpaid`: received amount exceeds invoice amount; route to explicit reconciliation/refund handling.
- `expired`: invoice window closed without qualifying completion.
- `cancelled`: order/invoice cancelled under server policy.

Do not treat a wallet broadcast, browser callback, explorer link, or unverified webhook as proof of payment. The chain adapter must independently validate chain, asset identity, recipient, amount, transaction uniqueness, and chain-specific finality/reorganization risk.

## Security and privacy rules

- Use opaque order references. Never send names, email, phone, passport data, itinerary, or account IDs to the chain.
- Bind each invoice to a server-generated unique ID, order reference, exact chain ID, exact asset ID, exact recipient, exact amount, and expiry.
- Make payment processing idempotent. The same chain transaction/payment ID must never settle an invoice twice.
- Treat each network and asset as a separate identity. A ticker symbol such as FLY is not sufficient to identify an asset.
- Keep a tamper-evident audit trail of invoice creation, payment observations, finality changes, refunds, and operator actions.
- Enforce authentication, authorization, rate limits, CSRF protection where relevant, strict input validation, TLS, secret management, and webhook signature/replay checks.
- Never automatically refund an overpayment to the transaction sender. Refund destination and policy must be separately verified.
- Do not promise shielded privacy for external public chains. Privacy properties must match the actual network and payment path.

## Current code in this repository

`crates/merchant-payments` implements a pure Rust invoice state machine for exact chain/asset/recipient matching, finalized-payment gating, partial payments, overpayments, expiry, cancellation, duplicate-payment rejection, and arithmetic overflow checks.

It is not yet connected to an HTTP server, database, FLY node, live chain adapter, FX provider, booking engine, wallet, or refund system. The current Rust `VerifiedPayment` input is a trusted internal boundary: production code must ensure only a verified chain adapter can construct/submit it.

## Release gates before enabling on the website

1. Run and pass workspace tests in CI.
2. Build authenticated invoice APIs with database transactions and idempotency constraints.
3. Implement and independently test at least one real chain verification adapter.
4. Complete FLY chain identity, asset registry, wallet, finality and reorganization rules.
5. Add booking integration, refund/reconciliation workflows, operational monitoring, and incident response.
6. Complete security review, jurisdiction-specific legal review, supplier/payment-provider agreements, and production readiness approval.

The intended website domain is `https://flysmartglobalword.com` (purchased through Namecheap); the website is not yet complete or deployed. Until every gate is satisfied, show no live FLY checkout option on Flysmartglobal. A disabled "Coming later" UI may be considered separately, but must not suggest payments are currently accepted.
