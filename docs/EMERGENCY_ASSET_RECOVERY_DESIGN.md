# FLY CHAIN Emergency Asset Recovery (EAR) Design

Status: design specification only. This document does not claim that the current prototype implements alerts, freezes, burns, recovery minting, or production incident response.

## 1. Goals and non-goals

EAR is intended to detect and contain confirmed asset-compromise incidents, preserve an auditable record, and restore affected users' verified balances without silently changing the monetary policy.

EAR must not infer theft from a transfer alone. A valid signed transfer can be malicious, coerced, or legitimate; chain data alone cannot reliably distinguish those cases. Automated signals may open an incident, but must never by themselves authorize irreversible burn or recovery mint operations.

EAR does not promise that stolen assets can always be recovered, that external chains can be frozen, or that a compromised private key can be made safe.

## 2. Asset identity and supply invariants

Every supported asset must have a canonical asset ID, issuer/authority policy, decimals, maximum supply, current supply, and explicit recovery policy. Native FLY and each token are separate assets. Wrapped assets on external chains require a separate bridge/custody policy and cannot be treated as if FLY CHAIN controls the external ledger.

For each asset, record a policy-defined reference supply and the supply immediately before an incident. Do not assume that the original genesis supply is the correct target forever: normal mint/burn operations may legitimately change supply. Recovery must restore only independently verified victim entitlements, not blindly reset all assets to a historical number.

A recovery mint must be accounted for in a dedicated recovery issuance record and remain subject to the asset's cap and governance policy. If the cap prevents restoration, stop and require a documented governance decision; never silently raise the cap.

## 3. Alert and incident lifecycle

1. **Signal:** monitoring detects indicators such as abnormal signing patterns, compromised validator keys, unusual issuer activity, bridge/custodian alerts, or user reports. Signals are evidence, not proof.
2. **Open incident:** create a unique incident ID and append a tamper-evident incident record containing asset IDs, affected addresses, observed transaction references, evidence hashes, timestamps, and reporter/source identity. Do not publish private victim data.
3. **Contain:** an emergency guardian may pause the affected asset or narrowly scoped operations under a pre-authorized policy. A pause is reversible and preferable to immediate destruction. Global chain halt requires a separate, higher threshold.
4. **Verify:** independent incident responders validate ownership, key compromise, affected balances, and evidence. Affected users must have a challenge/appeal path. A destination address must be re-verified through a secure recovery process; never send replacement assets to an address presumed compromised.
5. **Approve:** irreversible actions require a threshold of independent, pre-registered recovery/governance signers, with conflict-of-interest controls, expiry, and a public reason code. The alerting service must not possess burn or mint keys.
6. **Quarantine / mark:** record confirmed stolen asset lots as tainted with incident ID and provenance. A mark is metadata; it does not itself prove criminal conduct and must not automatically blacklist unrelated holders or every downstream recipient.
7. **Burn or immobilize:** prefer quarantine/immobilization where protocol and law require reversibility. Burn only if the asset policy explicitly permits it and a threshold-approved recovery proposal identifies exact amounts and source balances. Record the burn transaction and evidence.
8. **Restore:** issue replacement units only for verified losses, to a newly verified safe address or a user-controlled recovery claim. Mint exactly the approved amount per claim, not a blanket amount equal to an assumed original supply. Deduplicate claims by incident ID, asset ID, victim identity proof, and claim nonce.
9. **Close and audit:** publish an incident summary, approval references, aggregate amounts frozen/burned/reissued, unresolved claims, and post-incident review. Preserve confidential evidence off-chain with access controls; publish its hash on-chain.

## 4. Required safeguards

- Separate monitoring, pause, verification, burn, and mint authorities.
- Threshold approvals from independent keys; no single admin or bot can perform irreversible recovery.
- Timelock and public notice for non-immediate recovery actions, with emergency exceptions narrowly scoped and later audited.
- Replay protection and idempotent incident/claim IDs.
- Per-asset and per-incident amount caps; checked arithmetic; no supply-cap bypass.
- Atomic state transitions: failed recovery must leave balances and supply unchanged.
- Immutable event history for signal, pause, verification, approval, mark, burn, reissue, appeal, and closure.
- Rate limits, authenticated monitoring feeds, signed evidence, key rotation, and offline recovery keys.
- Affected users can contest false positives; mistaken marks and freezes have a defined unfreeze/correction process.
- Alerts must never reveal seed phrases, private keys, passwords, or sensitive victim information.
- No automatic confiscation solely because an address received funds from a marked address; taint propagation requires explicit policy and due process.

## 5. Alert delivery

Node operators and wallet clients should support signed incident notifications over authenticated channels. Notifications should include incident ID, severity, affected asset IDs, action state, block height, and a verification link/reference. Clients must verify signatures and show unverified reports as untrusted. Push notification delivery is advisory only; consensus state remains authoritative.

## 6. Implementation phases

### Phase A — safe prototype
- Add typed incident records and explicit states: Detected, ContainmentApproved, Frozen, Verified, RecoveryApproved, Reissued, Closed, Rejected.
- Add append-only audit events and tests for invalid state transitions, replayed approvals, duplicate claims, and arithmetic overflow.
- Implement alert generation as a signal only; no automatic burn or mint.

### Phase B — governed recovery
- Integrate a threshold-signature governance module with independently provisioned keys.
- Add asset-specific pause and quarantine capabilities, then audited burn/reissue operations.
- Enforce per-asset supply policy and verified recovery claims.

### Phase C — production readiness
- External security review, threat modeling, fuzzing, formal/state-machine property tests, key ceremony, operational runbooks, monitoring redundancy, and public testnet exercises.
- Wallet and node alert delivery, privacy review, and legal review for relevant jurisdictions.
- Do not enable mainnet recovery automation until all critical reviews pass.

## 7. Current repository limitations

The current FLY CHAIN repository contains a basic account ledger, a minimal in-memory custom-token registry, and an in-memory FLYUSD prototype. These are not yet connected into one production state machine. The token registry has owner-controlled minting and holder burn, but no incident IDs, asset pause/quarantine, evidence verification, threshold recovery approvals, durable audit log, or safe recovery mint. The FLYUSD pause authority is a prototype guardian boundary, not a production multisignature system. There is no production alerting service or integrated mobile-wallet notification pipeline.

Therefore, this specification must not be represented as an already functioning automatic hack-recovery system.


## 8. Zero-trust authority model (recommended)

The 4-of-7 threshold is a proposed policy, not a current implementation. Before mainnet, the seven signers must be held by genuinely independent operators with separate infrastructure, separate hardware-backed/offline keys, and documented key-ceremony procedures. Seven keys controlled by one organization or stored on one server are not independent.

Use distinct authority sets:
- **Monitoring:** may submit signed evidence and open a provisional incident only.
- **Containment guardians:** may approve a short, scoped pause under a threshold policy; cannot burn or mint.
- **Incident reviewers:** verify evidence and affected balances; cannot execute recovery.
- **Recovery council:** approves exact burn/reissue proposals with a threshold signature; cannot alter validator membership or its own threshold.
- **Protocol governance:** handles policy changes through a separate, slower process and public notice.

A recovery proposal must commit to the chain ID, incident ID, asset ID, exact amount, source/tainted balance references, destination claim, claim nonce, expiry height, and policy version. Every signer must sign the same canonical proposal hash. Reject duplicate, expired, wrong-chain, wrong-asset, replayed, or policy-version-mismatched approvals. The execution path must verify the threshold certificate on-chain; a web dashboard or API response is never authorization.

No emergency mechanism can override transaction authentication or mint authority. Emergency pause must be narrowly scoped, time-limited, and unable to redirect user funds. Burn and recovery issuance are separate operations and must not share a hot key. Require independent review and a delay for irreversible execution; publish the exact proposal before execution where operationally safe.

## 9. Adversarial scenarios to test before activation

- One administrator account or one signer key is compromised: no irreversible action is possible.
- Monitoring provider is compromised or emits fabricated alerts: it can at most open a provisional incident.
- Fewer than the threshold number of recovery signers collude: no recovery execution.
- A signer submits an approval for a different amount, destination, chain, asset, or incident: proposal-hash verification rejects it.
- A claim is replayed or submitted twice: the incident/claim nonce registry rejects the second attempt.
- A victim's original wallet key is compromised: replacement is sent only to a separately verified safe destination.
- A false positive is reported: no burn occurs without verification and threshold approval; freeze has an appeal and expiry path.
- The recovery amount would exceed the asset cap: execution fails closed and requires a separate public governance change.
- External-chain assets are involved: FLY CHAIN does not claim it can freeze or burn assets on a chain it does not control.

A successful test suite is not a security audit. Mainnet activation requires independent review of implementation, signer operations, incident response, and legal obligations.
