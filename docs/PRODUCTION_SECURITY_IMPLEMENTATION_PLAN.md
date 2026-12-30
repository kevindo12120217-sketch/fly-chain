# Production security implementation program

Status: engineering plan and release gates. This document does not claim that any
of the integrations below are implemented, independently audited, or production
ready. The current chain remains a prototype.

## Non-negotiable release rule

Do not launch a public mainnet, accept real-value deposits, or enable FLYUSD
issuance until every applicable gate in this document has passed and the evidence
is checked into a release record. A green Rust unit-test workflow is not a
security audit or proof of BFT correctness.

## Workstream A — exclusive remote validator signer

### Threats to close

- Two node processes attempting to sign with the same validator identity.
- Restore of an old disk snapshot or backup after newer votes were signed.
- Cloning a validator volume or moving a key to a second host.
- Concurrent requests, retries, signer failover, network partitions, and partial
  persistence failures.
- A compromised node asking the signer to sign conflicting consensus messages.

### Required architecture

1. CometBFT is the only source of consensus sign bytes. The signer must implement
   the exact, version-pinned CometBFT private-validator / remote-signer protocol;
   do not invent a second vote format or translate FLY application votes into
   CometBFT votes.
2. Keep private key material inside a dedicated signer boundary (HSM, supported
   hardware security module, or isolated signer service). Consensus nodes never
   receive exportable validator private keys.
3. Enforce one active signing authority per validator identity using a
   linearizable lease/fencing mechanism. A lease timeout alone is insufficient:
   every signing request must carry a monotonically increasing fencing epoch
   that the signer itself checks and durably advances.
4. Store the last signed height, round, step, sign bytes / sign-byte digest,
   signature, validator identity, chain ID, and fencing epoch in rollback-resistant
   storage. A disk-local journal is not sufficient.
5. Atomically serialize requests per validator. Exact retries return the
   already-recorded signature; a different sign request at the same H/R/S is
   rejected; stale H/R/S and stale fencing epochs fail closed.
6. On storage uncertainty, loss of quorum, lease ambiguity, HSM failure, or
   recovery mismatch, stop signing. Never fall back to local key files.
7. Failover requires explicit fencing of the previous signer, monotonic-state
   reconciliation, and an operator-approved recovery procedure. Never permit
   two signers to become active because a health check timed out.

### Required adversarial tests

- Two independent node processes send simultaneous conflicting requests.
- Two signer replicas race for the same validator identity.
- Rewind signer database and restore old VM / volume snapshots.
- Replay requests after restart and after failover.
- Kill the signer between durable state write and response delivery.
- Partition the lease coordinator and signer storage.
- Simulate HSM/network timeout and verify fail-closed behavior.
- Prove that the same key cannot be activated in a second environment.

Acceptance: test evidence demonstrates no conflicting signatures under every
fault injection case; external reviewer approves storage consistency, fencing,
backup, and disaster-recovery design.

## Workstream B — real CometBFT ABCI 2.0 and four-validator testnet

### Integration contract

- Select and pin one maintained CometBFT release and its exact ABCI protocol.
- Implement a FLY ABCI application server; a Rust library or CometBFT kvstore
  example is not a FLY chain node.
- Map Info, InitChain, CheckTx, PrepareProposal, ProcessProposal, FinalizeBlock,
  Commit, Query, and snapshot lifecycle to the existing deterministic FLY
  execution and state-root functions.
- Bind every committed application hash to the exact post-state root.
- Ensure deterministic transaction ordering, validation, execution, and error
  behavior across platforms and validator processes.
- Use the CometBFT private-validator remote signer for consensus votes and
  proposals; do not use the prototype ValidatorSafetyStore as a replacement.
- Configure authenticated peer identity, private RPC, resource limits, metrics,
  and safe snapshot restore.

### Four-validator acceptance network

Run four separate CometBFT processes and four separate FLY ABCI processes,
each with its own validator identity, data directory, and persistent volume.
The local network must use a fixed genesis, chain ID, software versions, and
documented reproducible commands.

Automated acceptance suite:
1. Start all four validators from a clean genesis and wait for commits.
2. Submit valid signed transfers and compare height, block ID, app hash, and FLY
   state root on all four nodes at each committed height.
3. Restart one validator and verify safe catch-up.
4. Stop one validator and verify expected quorum/liveness behavior.
5. Partition and reconnect peers; verify honest nodes converge.
6. Submit malformed, wrong-chain, replayed, and unauthorized transactions.
7. Corrupt a snapshot and verify rejection before activation.
8. Exercise validator-set change only through the selected engine's supported
   protocol and prove all nodes agree on activation height.
9. Verify no RPC or signer endpoint is unintentionally exposed to the public
   network.

A four-key unit test or four replicas in one process does not satisfy this gate.

## Workstream C — Android and iPhone hardware-backed wallet keys

### Android

- Native Android module uses Android Keystore; prefer StrongBox when present.
- Generate keys on-device; private key bytes must not be exportable to Dart,
  JavaScript, logs, analytics, crash reports, or app storage.
- Check key attestation / hardware security level where supported and distinguish
  StrongBox, TEE, and software fallback in device capability reporting.
- Require user authentication for sensitive signing where product UX supports it.
- Test algorithm availability on target Android versions and devices. Do not
  claim Ed25519 is hardware-backed unless the exact device API and key type
  support it; choose a reviewed supported algorithm or an explicit alternative
  signing scheme without silently changing address derivation.

### iOS

- Native Swift module uses Keychain with Secure Enclave-backed keys when the
  selected algorithm and device support permit it.
- Verify Secure Enclave algorithm compatibility before selecting the chain's
  transaction signature scheme. Secure Enclave support must not be assumed for
  Ed25519.
- Use appropriate access control / user presence, device-only accessibility,
  and explicit backup / recovery behavior.
- Private key material must not cross the native boundary.

### Shared wallet gates

- Define a versioned signer abstraction and chain signature algorithm policy.
- If the chain's current Ed25519 scheme cannot be implemented in the secure
  hardware on target platforms, do not silently export the key or downgrade to
  software. Evaluate a protocol-level algorithm migration or a separate
  hardware-compatible account type with explicit UX and migration rules.
- Add device matrix tests, jailbreak/root threat model, biometric change,
  device-loss, restore, app reinstall, and signing-prompt tests.
- A software-encrypted Rust keystore is not equivalent to hardware custody.

## Workstream D — evidence-based FLYUSD reserves

FLYUSD issuance remains disabled. Do not mint, advertise as backed, or promise
redemption until a real issuer and reserve arrangements exist.

Required external evidence and controls:
1. Legal issuer, jurisdictions, licensing analysis, customer terms, and
   enforceable redemption rights.
2. Named bank/custodian, account ownership and segregation evidence, and
   reserve asset eligibility policy.
3. Direct bank/custodian data feed or independently authenticated statements.
   A screenshot, spreadsheet uploaded by the issuer, or self-signed JSON is not
   sufficient evidence by itself.
4. Independent auditor/attestation provider engagement, agreed assurance
   standard, scope, reporting cadence, and public report publication.
5. Reconciliation that compares eligible reserve assets, liabilities, token
   supply, pending mint/burn, fees, encumbrances, and settlement timing.
6. Signed, timestamped, replay-protected reports with key rotation, revocation,
   source provenance, and exception handling.
7. Independent review of the mint/burn controller, multi-party authorization,
   pause process, reserve shortfall response, and redemption operations.

The chain may verify authenticated reports and enforce issuance ceilings only
after the evidence schema, trust roots, freshness windows, and failure behavior
have been independently reviewed. An on-chain attestation is not itself proof
that bank assets exist.

## Workstream E — independent penetration test

The project team cannot label its own code review as an independent penetration
test. Engage a qualified external firm with a written scope and rules of
engagement. Provide a fixed commit, reproducible build, architecture, threat
model, and test environment; do not provide real customer funds or production
secrets.

Minimum scope:
- consensus safety, equivocation, signer concurrency, rollback, failover;
- ABCI transaction validation, state-root determinism, replay and chain-ID
  separation;
- P2P authentication, peer identity, DoS/resource exhaustion, RPC access control;
- snapshot import/export, backup restore, filesystem permissions and crash safety;
- wallet key custody, signing UX, native bridges, backup/recovery and mobile
  reverse engineering;
- FLYUSD privileged operations and reserve evidence ingestion (before issuance);
- dependency/supply-chain, CI permissions, build provenance and release process.

Require a severity-rated report, reproduction steps, remediation verification,
and retest. No unresolved Critical or High findings at launch; exceptions require
a documented risk owner and explicit governance approval. Publish a concise
security summary without exposing exploit details that would endanger users.

## Delivery sequence and hard dependencies

1. Freeze protocol versions and threat models; agree on CometBFT and signer
   interoperability before writing a custom signer.
2. Build the remote-signer integration and prove anti-concurrency / anti-rollback
   behavior using fault injection.
3. Build the ABCI adapter and deterministic state transition tests.
4. Bring up four isolated validators and pass the network acceptance suite.
5. Implement native Android and iOS key custody after resolving signature
   algorithm compatibility.
6. Obtain bank/custodian, legal issuer, and independent auditor commitments;
   keep FLYUSD disabled until evidence is live and reviewed.
7. Commission independent penetration testing against a frozen release
   candidate; remediate and retest.
8. Only then consider a public testnet or mainnet readiness decision.

## Current status snapshot

The repository currently has a deterministic Rust chain-core prototype,
static quorum-certificate verification, a local single-process vote journal,
TLS transport helpers, and design documents. It does not yet have the
rollback-resistant remote signer, CometBFT ABCI server, four-process FLY
testnet, native hardware-backed mobile wallet modules, authenticated bank
reserve evidence, independent reserve attestation, or an independent
penetration-test report.

No mainnet, real-value stablecoin issuance, or production security claim is
authorized by this plan.
