# FLYUSD stablecoin design

Status: proposed protocol and product design only. FLYUSD is not issued, backed, redeemable, audited, or available for payment. No peg is currently guaranteed.

## Asset roles

- FLY is the native asset of the independent FLY CHAIN. It is used for protocol fees, validator incentives, and network security as those mechanisms are finalized.
- FLYUSD is a separate USD-referenced payment asset intended to target 1 FLYUSD = 1 USD.
- FLYUSD must not replace or silently redefine native FLY. Both assets have distinct identifiers, supply accounting, risk disclosures, and wallet presentation.

## Value and redemption model

A USD target is credible only if the issuer can support issuance and redemption under clear, enforceable terms. A ticker, smart contract, algorithm, or statement of intent does not create a dollar reserve or guarantee market price.

Before any real-value issuance, the project must select and legally approve a reserve and redemption model with, at minimum:

1. Eligible USD-denominated reserve assets, held with appropriately regulated and independent custodians.
2. Segregation of customer backing assets from operating funds and other treasury assets.
3. One-for-one issuance controls: mint only after reserve funds are received and reconciled; burn or permanently retire tokens as redemptions are completed.
4. Clear redemption eligibility, fees, minimums, processing times, jurisdictions, and contingency procedures.
5. Frequent public supply/reserve reporting and independent attestations or audits at a cadence appropriate to the risk.
6. Liquidity, insolvency, custodian, banking, operational, cyber, and legal risk disclosures.
7. A documented process for reserve shortfalls, freezes required by law, compromised keys, erroneous issuance, and orderly wind-down.

Do not claim guaranteed 1:1 redemption or full backing until the legal issuer, reserve assets, custody arrangements, banking rails, independent assurance, and enforceable redemption rights actually exist.

## FLY CHAIN protocol requirements

- Assign a permanent chain-scoped asset ID such as `FLYUSD`; ticker text alone is never an asset identity.
- Use an explicit precision policy (proposed 6 decimals for payment accounting, subject to protocol review) and integer arithmetic only.
- FLYUSD issuance and destruction must use a dedicated, auditable policy path. Do not use the generic owner-mintable custom-token prototype as a production stablecoin issuer.
- Separate roles for issuance, reserve reconciliation, emergency pause, and software upgrades. Require multi-party authorization and hardware-backed key custody for privileged actions.
- Enforce supply accounting, authorization, replay protection, event/audit records, and atomic state transitions at consensus level.
- Support transfers and merchant invoices without putting customer names, email, phone, passport details, or booking data on-chain.
- If shielded FLYUSD transfers are later supported, prove supply conservation and valid mint/burn transitions in the reviewed zero-knowledge circuit. Do not assume that the current privacy research scaffold provides this.

## Payment and wallet behavior

- Display native FLY and FLYUSD as different assets, with different risk explanations.
- For FLYUSD checkout, quote the USD amount and the exact FLYUSD amount, network, asset ID, recipient, expiry, and network fee before wallet approval.
- A merchant may accept FLYUSD only after independent chain verification and finality checks. A wallet broadcast or browser callback is not payment proof.
- Do not automatically convert merchant receipts into bank USD or promise instant redemption. Fiat settlement requires an actual provider, banking access, jurisdictional approval, fees, and reconciliation.
- External-chain representations, if ever supported, are separate assets with explicit issuer/bridge and backing risks. They do not inherit the security or privacy of native FLYUSD on FLY CHAIN.

## Release gates

1. Decide the issuer and legal structure, target jurisdictions, and redemption rights.
2. Obtain legal review for issuance, custody, payments, consumer disclosures, AML/sanctions obligations, and any licensing requirements.
3. Secure banking, custody, reserve investment policy, reconciliation, and independent assurance arrangements.
4. Specify and independently review the on-chain asset policy, mint/burn controls, governance, emergency procedures, and supply invariants.
5. Implement reserve monitoring and transparent reporting, then test on a local network and public testnet with no real funds.
6. Complete independent security audits, operational drills, and public documentation before any mainnet issuance.
7. Start with capped issuance only after all gates pass; continuously reconcile on-chain supply against eligible reserves.

## Current implementation status

The repository now contains an experimental in-memory FLYUSD issuance state machine in `crates/chain-core/src/stablecoin.rs`, alongside the generic token registry. It models a distinct asset ID, six-decimal integer units, issuer-only minting, holder burns, a separate reserve-guardian role, monotonic reserve-report sequence numbers, a reserve ceiling, and an emergency pause. Its `ReserveAttestation` is only an internal trust-boundary placeholder: there is no signed bank/custodian report verifier, reserve feed, legal issuer, real USD reserve, redemption service, independent assurance, or production governance. The generic owner-mintable token registry is not suitable for FLYUSD production issuance. There is no FLYUSD asset deployed, no reserve, issuer, bank/custodian, redemption service, oracle, audited mint/burn controller, privacy proof, or payment acceptance. Do not send funds to any address claiming to issue FLYUSD.
