# Flysmartglobal checkout integration contract

Status: integration contract and deterministic Rust business-logic prototype only. This is not a deployed HTTP API or a live payment service.

## Purpose and payment asset

Prepare Flysmartglobal for future payments without putting traveler data on-chain or falsely marking an order paid.

The intended asset roles are:
- `FLY_NATIVE`: native FLY CHAIN coin; variable market value, not a USD stablecoin.
- `FLYUSD`: proposed USD-referenced payment asset targeting 1 FLYUSD = 1 USD. It is not currently issued, backed, redeemable, or available. The peg cannot be promised until reserves, enforceable redemption, independent assurance, banking, legal review, and release gates are satisfied.

The website must treat all FLY payment methods as unavailable until a real network, audited payment verifier, wallet, legal review, and merchant settlement operations exist.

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
      -> FLYUSD reserve reconciliation (for FLYUSD only)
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
    "asset_id": "FLYUSD"
  }
}
```

The backend must derive the accepted recipient, conversion quote, FLYUSD amount, quote source, and expiry from trusted server-side configuration. Never accept the merchant recipient or payable amount from an untrusted browser request without server validation. The example values are placeholders, not live network settings or an exchange quote.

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
- Treat `FLY_NATIVE` and `FLYUSD` as different asset IDs. A ticker symbol alone is never an asset identity.
- For FLYUSD, reconcile circulating on-chain supply against eligible reserves. Do not treat token supply alone as proof of USD backing.
- Keep a tamper-evident audit trail of invoice creation, payment observations, finality changes, refunds, reserve reconciliations, and operator actions.
- Enforce authentication, authorization, rate limits, strict input validation, TLS, secret management, and webhook signature/replay checks.
- Do not automatically refund an overpayment to the transaction sender. Refund destination and policy must be separately verified.
- Do not promise shielded privacy for external public chains.

## Current code in this repository

`crates/merchant-payments` implements a pure Rust invoice state machine for exact chain/asset/recipient matching, finalized-payment gating, partial payments, overpayments, expiry, cancellation, duplicate-payment rejection, and arithmetic overflow checks.

It is not yet connected to an HTTP server, database, FLY node, live chain adapter, FX provider, booking engine, wallet, or refund system. The current Rust `VerifiedPayment` input is a trusted internal boundary: production code must ensure only a verified chain adapter can construct/submit it.

## Release gates before enabling on the website

1. Run and pass workspace tests in CI.
2. Build authenticated invoice APIs with database transactions and idempotency constraints.
3. Implement and independently test at least one real chain verification adapter.
4. Complete FLY CHAIN consensus, asset registry, wallet, finality and reorganization rules.
5. For FLYUSD, complete issuer/reserve/redemption arrangements, legal review, independent assurance, and on-chain mint/burn security review.
6. Add booking integration, refund/reconciliation workflows, operational monitoring, and incident response.
7. Complete security review, jurisdiction-specific legal review, supplier/payment-provider agreements, and production readiness approval.

The intended website domain is `https://flysmartglobalword.com` (purchased through Namecheap); the website is not yet complete or deployed. Until every gate is satisfied, show no live FLY payment option on Flysmartglobal. A disabled "Coming later" UI may be considered separately, but must not suggest payments are currently accepted.
