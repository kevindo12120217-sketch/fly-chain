# FLY Wallet — Multilingual, Security Tiers, KYC and 12-Phase Delivery Roadmap
# FLY Wallet — Đa ngôn ngữ, phân tầng bảo mật, KYC và roadmap 12 giai đoạn

**Repository:** kevindo12120217-sketch/fly-chain  
**Branch:** security/production-readiness-roadmap  
**Status:** Product requirements and progress baseline. Not a claim of implemented or certified features.  
**Baseline date:** 2026-12-31

## A. Product promise

FLY Wallet is intended to provide a consistent experience inside Flysmart Global on web, Android and iOS. Customers should be able to choose a security and wallet setup that matches their needs without confusing wallet custody with identity verification.

Supported wallet capabilities must be introduced progressively and clearly labelled by network: Dev, Testnet, and Mainnet. Mainnet must remain disabled in customer builds until formal release approval.

## B. Multilingual requirements

### Initial launch languages
- Vietnamese (vi)
- English (en)
- Spanish (es)

### Planned expansion
- Simplified Chinese (zh-Hans)
- Traditional Chinese (zh-Hant)
- French (fr)
- Portuguese (pt)
- Japanese (ja)
- Korean (ko)
- German (de)
- Indonesian (id)
- Thai (th)
- Arabic (ar), including right-to-left layout testing

### Language behavior
- Detect the device/browser locale on first launch, then ask/allow the user to confirm.
- Provide a visible language selector in wallet settings and onboarding.
- Persist the selected locale locally; sync only the locale preference to the Flysmart profile if the user opts into account sync. Never sync wallet secrets.
- Use translation keys and locale files, not hard-coded UI strings.
- Localize onboarding, recovery warnings, transaction review, fee explanations, network labels, errors, KYC consent, privacy notices, support, and security alerts.
- Use professional human review for legal, KYC, financial, and recovery wording; machine translation alone is not sufficient for release.
- Support locale fallback to English for missing strings, with automated missing-key checks.
- Format dates, numbers, and currencies by locale, but store and transmit token amounts as integer base-unit decimal strings. Never use floating point for balances or fees.
- Test long text, accessibility, pluralization, Unicode names, and right-to-left layouts.

## C. Two independent security layers

### Layer 1 — Wallet security and custody (user-selectable)

This layer protects keys and approves transactions. It is not KYC.

Offer modes according to supported platform capabilities:

1. **Basic self-custody:** encrypted local keystore, strong unlock passphrase/PIN policy, recovery education and backup confirmation.
2. **Biometric-assisted unlock:** Face ID / Touch ID / Android biometric prompt combined with platform-protected key material where supported. Biometrics must unlock/authorize; they are not the wallet's only recovery factor.
3. **Daily-use wallet:** separate spending wallet with user-selected balance limits and optional transaction confirmation.
4. **Watch-only wallet:** view balances and activity without spending authority.
5. **Cold/offline wallet:** offline signer and authenticated air-gapped transaction approval; planned until the offline protocol and supported hardware are implemented and reviewed.
6. **Hardware wallet:** integrate only supported devices using documented, reviewed protocols.
7. **Advanced custody (future):** multisignature or policy-based approval only after protocol support, recovery design, and independent review.

Every mode must explain its trade-offs in plain language. Do not market a phone as cold storage simply because it is offline. Do not claim Secure Enclave support for an algorithm unless the exact implementation is verified. The backend never receives seed phrases, private keys, or wallet unlock passphrases.

### Layer 2 — Identity verification / KYC (service-dependent)

KYC is an identity and compliance layer for Flysmart services, not a wallet signing mechanism.

Offer differentiated account states:
- **Basic account:** email/phone or passkey authentication as appropriate; access only to services legally available without KYC. Self-custody wallet functions should not be blocked by default unless law or the specific service requires verification.
- **Standard KYC:** identity document and liveness/verification through an approved provider for services or limits that require it.
- **Enhanced KYC:** additional source-of-funds, address, or due-diligence checks only when required by risk, partner policy, or applicable law.
- **Business / Merchant verification:** organization identity, beneficial ownership, authorized representatives, and merchant due diligence where applicable.

KYC availability and thresholds must be determined by jurisdiction-specific legal/compliance review. Never promise that a tier is universally available or that KYC is optional where law makes it mandatory.

### KYC privacy and security controls
- Use a specialist KYC provider where appropriate; minimize collection and retain only what is required.
- Obtain explicit, localized consent and explain purpose, provider, retention, access, and appeal/review routes.
- Encrypt identity data in transit and at rest; isolate it from wallet key systems and general analytics.
- Never store identity documents, biometric templates, seed phrases, or private keys on-chain.
- Never use KYC approval as authority to sign or spend from a wallet.
- Apply least-privilege staff access, strong admin MFA, immutable access logs, retention/deletion schedules, incident response, and vendor due diligence.
- Redact sensitive data from application logs, crash reports, support tickets, and analytics.
- Support manual review, false-positive appeal, account recovery, and secure re-verification.
- KYC provider outages must fail safely: do not silently bypass required checks or permanently lock self-custody keys.
- Avoid collecting biometric data directly where the platform/provider can return a verification result without exposing the biometric template.

## D. Customer setup choices

Onboarding should explain choices without forcing every customer into an advanced configuration:
- Select language.
- Choose create wallet, import/restore, or watch-only.
- Choose an available wallet security mode and explain its risks.
- Complete recovery backup and recovery confirmation before receiving meaningful value.
- Connect or skip Flysmart identity account where permitted.
- Show KYC requirements only when the selected service, jurisdiction, or limit requires them.
- Clearly display current network and asset type. Testnet tokens are valueless test units.
- Allow security settings to be upgraded later; downgrade or disable security only after explicit warnings and re-authentication.

## E. Twelve-phase delivery roadmap and current status

Status is based on the repository at the baseline date. “Documented” does not mean implemented. A phase is complete only with code, tests, reproducible evidence, and acceptance.

| # | Phase | Current status | Exit evidence |
|---|---|---|---|
| 1 | Product scope, architecture, Testnet/Mainnet and wallet requirements | Documented; ongoing refinement | Approved specifications and threat models |
| 2 | Chain core, transaction rules, P2P, storage and adapters | Existing implementation; further verification required | Workspace tests, integration tests, deterministic protocol vectors |
| 3 | B1 node security and complete consensus | In progress / blockers open | B1 evidence pack; complete consensus integration or validated adopted implementation |
| 4 | Isolated Testnet infrastructure, genesis, validators and faucet | Not evidenced as deployed | Reproducible genesis, multi-node operation, faucet abuse controls, monitoring and recovery drills |
| 5 | Gateway API, RPC contract and Explorer/indexer | Architecture proposed; implementation not evidenced | Versioned API, contract/security tests, indexer consistency and public Testnet explorer |
| 6 | Wallet core hardening, recovery and transaction standard | Rust prototype exists; incomplete | Reviewed key lifecycle, recovery, signing vectors, fuzzing and independent wallet review |
| 7 | Multilingual wallet UX and accessibility | Requirements defined in this document; implementation not evidenced | vi/en/es complete, locale QA, translation review and automated missing-key checks |
| 8 | Two-layer wallet security, optional custody modes and KYC | Requirements defined in this document; implementation not evidenced | Threat model, custody-mode tests, KYC provider/legal review, privacy controls and audit |
| 9 | Flysmart Global website integration | Blueprint exists; app integration not evidenced | Web end-to-end tests, origin isolation, CSP and signed-transaction relay |
| 10 | Android and iOS applications | Blueprint exists; native apps/integration not evidenced | Native secure-storage tests, recovery tests, platform security review and signed release builds |
| 11 | Independent audit and Mainnet candidate | Not ready; NO-GO | Closed/retested critical-high findings, independent reports, genesis and validator rehearsal |
| 12 | Customer Testnet beta and staged Mainnet launch | Not launched/evidenced | Customer acceptance, incident readiness, legal approvals, staged rollout and explicit go decision |

### Current position summary
- Phases 1–2: foundations and specifications exist; phase 2 requires continued verification.
- Phase 3: in progress, with known consensus and validator-safety blockers.
- Phase 6: wallet-core prototype exists but is not a production wallet.
- Phases 4–5 and 7–10: not evidenced as completed implementations.
- Phases 11–12: not approved or launched.

Do not infer completion from document creation or a repository commit. Verify each item against code, test output, deployment evidence, and independent review.

## F. Mainnet and customer safety gates

- Testnet and Mainnet use different chain IDs, genesis, validator sets, peer networks, endpoints, storage, keys, faucet policies, and explorers.
- A Testnet transaction must be rejected on Mainnet and vice versa.
- Mainnet stays disabled in customer builds until every applicable protocol, security, operations, wallet, legal/compliance, and governance gate is approved.
- No real-value deposits, custody, FLYUSD issuance/redemption, or reserve claims before independent evidence and approvals.
- A passing CI pipeline is necessary but is not an audit.
- Keep customer-facing incident response, status communication, support escalation, and emergency containment procedures ready before public beta.

## G. Immediate engineering sequence

1. Reconcile this roadmap with the current B1 acceptance criteria and exact audit findings.
2. Inspect and test existing wallet-core APIs; define a stable versioned wallet interface and canonical transaction test vectors.
3. Add locale infrastructure and ship Vietnamese, English, and Spanish UI strings in the wallet application repository once its source is available.
4. Implement a versioned gateway/API only against real node capabilities; do not invent unsupported RPC behavior.
5. Build Testnet infrastructure and faucet/Explorer with strict network isolation.
6. Implement wallet security modes incrementally, beginning with supported self-custody and watch-only; cold/hardware/multisig only after reviewed designs.
7. Integrate KYC through an approved provider for applicable Flysmart services, separately from wallet key custody.
8. Complete web and native mobile integrations, independent reviews, and staged customer beta.
9. Keep Mainnet closed until all release gates are evidenced and approved.

## H. Scope boundary

This document records product requirements and a status baseline. It does not implement KYC, translation UI, cold signing, hardware wallet, multisig, Testnet infrastructure, Mainnet, or customer apps. Those require code in the relevant repositories, provider/platform integrations, tests, and approvals.
