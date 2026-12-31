# FLY Ecosystem — Free-First, Testnet-First Roadmap

**Decision:** Build the combined FLY Chain + FLY + FLYUSD + Flysmart Global ecosystem.  
**Budget policy:** Free-first; use open-source tooling and free tiers where suitable. Any unavoidable paid infrastructure, legal work, independent audit, or custody/reserve cost requires owner approval before commitment.  
**Release posture:** Testnet only. No mainnet, public token sale, real-value rewards, customer funds, or live FLYUSD issuance in this phase.

## 1. Product thesis and scope

Flysmart Global is the user-facing travel marketplace and service layer. FLY Chain is the ledger/settlement infrastructure. FLY is the proposed native network asset. FLYUSD is a proposed USD-referenced stablecoin concept and remains disabled until issuer, reserves, redemption rights, independent assurance, operational controls, and jurisdictional compliance are established.

The three strategic directions are pursued in sequence, not all launched at once:

1. **Ecosystem:** chain, wallet, explorer, developer tools, governance and community.
2. **Travel utility:** travel search, affiliate referrals, merchant checkout sandbox, rewards ledger and refund flows.
3. **Payments:** test-only payment simulations first; real payment rails only after legal, security, banking/custody and partner approval.

## 2. Non-negotiable safety and release gates

- Clearly label all faucet balances, testnet assets and reward points as having no monetary value and no redemption promise.
- Keep FLYUSD minting disabled outside isolated tests. Never describe it as USD-backed, redeemable or pegged until independently evidenced reserves and enforceable redemption arrangements exist.
- Do not accept deposits, sell tokens, promise returns, advertise price appreciation, or use customer money to fund development.
- Never store seed phrases or private keys on Flysmart servers. Wallet signing stays client-side; mobile secure hardware integration is a separate release gate.
- Do not connect the experimental chain to production travel checkout or customer funds.
- Treat privacy as a threat-modelled feature, not a promise of anonymity. Do not market shielded transactions until reviewed cryptography and independent review are complete.
- No mainnet launch until consensus safety, genesis/supply integrity, validator operations, recovery, monitoring, incident response, independent security review and jurisdiction-specific legal review are signed off.

## 3. Workstreams and acceptance criteria

### W0 — B1 node and security baseline (blocking)

**Scope**
- Finish the current authenticated node serving/syncing scope.
- Run formatting, workspace tests, Clippy with warnings denied, and RustSec dependency audit.
- Add adversarial mTLS/P2P tests: invalid identity/certificate, wrong chain ID, truncated and oversized frames, slow/stalled peers, reconnect storms, seed failure, bounded concurrency and memory/CPU exhaustion.
- Verify two-or-more independent processes can sync, restart, replay and recover from persisted certified blocks.
- Publish reproducible test commands, CI links, known limitations and an explicit B1 acceptance report.

**Acceptance**
- All required CI jobs green on the exact PR head.
- No unresolved critical/high finding in the scoped B1 review.
- Tests prove the documented behaviors; no test is replaced by a prose claim.
- B1 is described only as an authenticated serving/syncing node, not a complete BFT blockchain.

### W1 — Consensus and validator safety

**Scope**
- Select and pin a supported CometBFT release; do not build a bespoke BFT protocol without a separate security case.
- Implement the ABCI 2.0 application boundary and deterministic state transitions.
- Design and test four independent validator processes, validator-set genesis, key rotation, downtime, partitions, restart and upgrade procedures.
- Implement a remote signer with exclusive signing authority and rollback-resistant monotonic state. A local disk journal alone is not sufficient protection against cloned/restored disks.
- Keep consensus keys separate from wallet and application keys.

**Acceptance**
- Four independent processes reach and maintain consensus in repeatable integration tests.
- Adversarial tests demonstrate safety under the documented fault assumptions and liveness after recovery.
- Signing tests cover duplicate, stale and conflicting height/round/step requests and signer restart/rollback scenarios.
- Validator and chain upgrades are documented and rehearsed.

### W2 — FLY protocol, supply and tokenomics

**Scope**
- Finalize chain ID, address format, transaction format, fee policy, genesis parameters and protocol versioning.
- Define a deterministic supply schedule and genesis allocation before any public distribution.
- Publish allocations, vesting, treasury controls, emission limits and governance/change-control rules.
- Keep the proposed 1,000,000,000 FLY maximum supply explicitly provisional until enforced by protocol code and verified by tests.
- Separate on-chain FLY from off-chain Flysmart reward points; points are not transferable tokens and carry no cash value.

**Acceptance**
- Supply invariant tests prove issuance cannot exceed the approved cap.
- Genesis file and allocation report are reproducible and independently reviewable.
- No hidden mint authority or undocumented admin key.
- User-facing token documentation clearly explains risks and non-investment utility.

### W3 — FLY Wallet

**Scope**
- Continue the Rust wallet-core prototype only as a library; do not call it a released mobile wallet.
- Define recovery, backup, address validation, transaction preview, fee display, chain-ID checks and signing UX.
- Build Android/iOS clients only after platform secure storage integration is specified: Android Keystore/StrongBox where supported; iOS Keychain/Secure Enclave where supported.
- Add dependency, supply-chain, fuzz and malformed-keystore tests.
- Do not transmit private keys, seed phrases or decrypted keystore material to APIs.

**Acceptance**
- Threat model and key lifecycle reviewed.
- Platform key custody tests pass on real supported devices before release.
- Recovery and transaction-signing flows independently tested.
- No real-fund use until independent wallet security review passes.

### W4 — Explorer and public developer testnet

**Scope**
- Build read-only explorer pages for network status, blocks, transactions, validators and testnet faucet status.
- Publish node setup guide, testnet genesis, chain ID, RPC/API schema, SDK examples and status/incident page.
- Provide a rate-limited testnet faucet with anti-Sybil controls and transparent per-address limits.
- Use free CI and static hosting tiers where available; document quota and uptime limitations.

**Acceptance**
- Explorer data is derived from verified node/API responses and labels testnet clearly.
- Faucet cannot issue mainnet or redeemable assets.
- A new developer can run a local node and submit a test transaction from documentation alone.

### W5 — FLYUSD research and sandbox only

**Scope**
- Keep the current reserve-gated state machine as a prototype, not an issued stablecoin.
- Document issuer, legal claim, reserve asset eligibility, segregation, custodian, independent attestation frequency, redemption SLA, fees, insolvency treatment, freeze/pause authority and incident procedures.
- Design a sandbox invoice/payment simulation using non-redeemable test units.
- Do not connect to a bank, mint real units, or accept fiat until an approved issuer/custodian, actual reserves, independent assurance and applicable licences/permissions are in place.

**Acceptance**
- Sandbox clearly states “test only — no monetary value”.
- Mint/burn and reserve controls have adversarial tests.
- No public claim of 1:1 backing or redemption without current independent evidence and enforceable legal terms.

### W6 — Flysmart Global travel and merchant integration

**Scope**
- Build a provider-agnostic travel search and affiliate-link registry. Only use partner-approved tracking links and disclose affiliate relationships.
- Keep airline/hotel booking and payment with the partner until a signed merchant agreement and approved payment flow exist.
- Build a sandbox checkout contract: create invoice, quote expiry, payment intent, confirmation proof, idempotency, refund, cancellation, reconciliation and webhook signature verification.
- Keep customer PII and travel records off-chain. Store only minimal references or cryptographic commitments where justified.
- Make FLY/FLYUSD payment options invisible or marked “testnet demo” until release gates are passed.

**Acceptance**
- Sandbox can complete success, underpayment, overpayment, duplicate webhook, expired quote, refund and cancellation tests.
- Affiliate click attribution is validated with the partner; never assume a normal URL earns commission.
- No live customer payment is routed through testnet.

### W7 — Community and free-first growth

**Scope**
- Launch public project documentation, GitHub discussions/issues, Telegram/Discord community rules and a public roadmap.
- Recruit testnet users and developers through education, reproducible tasks, bug reports and open-source contributions.
- Reward verified contributions with non-transferable points or testnet tokens only; publish eligibility and anti-Sybil rules.
- Publish monthly metrics: active testnet wallets, successful test transactions, independent nodes, returning testers, developer contributions, open security findings and incident response time.
- Never reward wash transactions, fake volume, spam referrals or misleading promotion.

**Acceptance**
- Every campaign has a public scope, eligibility, privacy notice, abuse controls and clear no-monetary-value statement.
- Metrics count unique verified activity rather than raw clicks or wallet creation alone.

## 4. Suggested delivery sequence

| Phase | Focus | Exit condition |
|---|---|---|
| P0 | B1 and CI/security baseline | B1 acceptance report and green CI |
| P1 | CometBFT/ABCI + four-process validator test network | Reproducible consensus and signer safety tests |
| P2 | Protocol/genesis/supply + explorer + faucet | Deterministic supply and public testnet tooling |
| P3 | Wallet client security + developer onboarding | Secure mobile custody review and end-to-end testnet use |
| P4 | Flysmart travel sandbox + rewards points | Partner-approved affiliate tracking and tested sandbox checkout |
| P5 | FLYUSD legal/reserve design review | Issuer/reserve/redemption/compliance evidence; otherwise remain disabled |
| P6 | Independent audits and public testnet hardening | Findings remediated and independently retested |

Phases can overlap only when dependencies are satisfied. P0 and P1 block any public chain launch. P5 blocks any real FLYUSD issuance. P6 blocks mainnet.

## 5. Free-first operating policy

- Prefer Rust open-source crates, CometBFT, GitHub Actions free allowance, static documentation hosting and local/containerized multi-node tests.
- Do not assume free tiers are unlimited or production-reliable. Track quotas and avoid putting user funds or critical availability on free infrastructure.
- Keep all secrets in local secure stores or approved secret managers; never commit secrets.
- Ask the project owner before any paid service, domain upgrade, audit engagement, legal service, custodian, cloud instance or app-store expense.
- “Free-first” does not mean skipping independent audit, legal review, reliable custody or reserve verification. If those cannot be funded, remain in testnet.

## 6. Project dashboard — required fields

Track each work item with: owner, status (not started/in progress/blocked/done), linked PR/commit, CI run, test evidence, security severity, dependencies, cost, and acceptance reviewer. A task is done only when its acceptance evidence is linked.

## 7. Immediate next actions

1. Finish and evidence B1 on the existing security PR; do not merge or mark complete on prose alone.
2. Review the existing production security implementation plan against W1–W5 and resolve conflicts before coding.
3. Pin the selected CometBFT release and write the ABCI 2.0 interface design before implementing adapters.
4. Add a four-process integration-test harness and rollback-resistant signer design.
5. Keep all Flysmart checkout and FLYUSD functionality in sandbox mode.
