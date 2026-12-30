# FLY CHAIN Privacy-First Architecture
## Status and decision

**Status: architecture proposal — not implemented, audited, or deployed.**

The project direction is changed from a public EVM-compatible account chain to an independent, privacy-first Layer-1. Privacy is a protocol property, not a wallet setting.

### Product goals

- Native asset: FLY (proposed supply policy remains undecided).
- Private-by-default payments: public observers should not learn sender, recipient, or transfer amount from ordinary shielded transfers.
- Public verification: every full node must still be able to verify authorization, conservation of value, fee rules, and absence of double-spends.
- User-controlled disclosure: wallet owners should be able to export records and selectively disclose payment information to counterparties, accountants, auditors, or other authorized parties.
- Self-custody: private spending keys remain under the user's control.
- Android and iPhone wallet: official FLY Wallet is the primary wallet target.
- Network access privacy: minimize metadata leakage from wallet-to-node communication.

### Explicit non-goals

- Do not promise perfect anonymity or that activity can never be traced.
- Do not build features intended to evade lawful reporting, sanctions, or investigations.
- Do not invent cryptographic primitives or write a new proving system.
- Do not claim Trust Wallet compatibility. Trust Wallet is primarily a wallet interface; supporting this protocol requires an agreed address, transaction, key, scanning, and signing integration. EVM custom-network support alone is insufficient.
- Do not preserve EVM compatibility as a requirement if it compromises default privacy.

## Recommended research direction

Evaluate a shielded-note architecture inspired by modern Zcash Orchard-style designs and Halo 2 proof systems, against Monero's ring-signature / confidential-transaction model.

A shielded-note model is the current preferred research candidate because it supports public verification of private transfers using commitments, nullifiers, encrypted note data, and zero-knowledge proofs. This is not authorization to copy or deploy protocol code without a full review.

### Candidate transaction model

1. A payment creates encrypted output notes for recipients.
2. The ledger records note commitments in an append-only commitment tree.
3. A spend reveals a nullifier to prevent the same note being spent twice.
4. A zero-knowledge proof demonstrates that the spend is authorized, inputs exist, value is conserved, and fees obey protocol rules, without publishing private note details.
5. The transaction is accepted only after consensus validates the proof and all public consensus rules.
6. Wallets scan compact block data locally and decrypt only notes intended for their viewing keys.

### Privacy defaults

- Shielded transfers are the default and, subject to feasibility review, the only ordinary payment type.
- Avoid transparent-to-shielded and shielded-to-transparent conversion paths in the initial design; conversion can leak amounts and create privacy boundaries.
- No public account balance or public sender/recipient fields for shielded payments.
- Use fresh diversified payment addresses where supported by the selected protocol.
- Do not put names, emails, phone numbers, or identity data in transaction memos or public metadata.
- Wallets should warn before any operation that reveals information.

## Key hierarchy and wallet model

The wallet specification must distinguish:
- spending key: authorizes spending; never shared;
- viewing capability: permits limited transaction discovery/decryption, without spending authority where the selected protocol supports this;
- payment address: safe to share to receive funds;
- recovery material: generated and backed up locally, never sent to FLY servers.

The final derivation scheme, backup format, hardware support, and viewing-key scopes must follow the selected upstream protocol and undergo review. Never invent a key derivation scheme.

## Node and network privacy

Cryptographic privacy does not hide IP addresses or all network metadata.

- Prefer local full-node operation for users who need the strongest practical metadata protection.
- Design wallet/node protocols to avoid sending address-specific scans to untrusted remote nodes.
- Evaluate Tor/I2P or equivalent proxy support for wallet-to-node traffic.
- Avoid telemetry by default; make any optional diagnostics explicit and data-minimized.
- Document what remote nodes, RPC operators, peers, and service providers can observe.
- Never log viewing keys, spending keys, seed phrases, plaintext notes, or wallet scan results.

## Consensus and FLY monetary policy

Privacy proofs do not define consensus. Select a mature, independently reviewed consensus implementation separately.

Before a testnet, specify:
- block production and finality;
- validator admission, rotation, and key custody;
- proof verification limits and denial-of-service protections;
- fee calculation that does not reveal shielded transfer amounts;
- supply conservation across shielded notes and any issuance/reward mechanism;
- transparent public accounting of aggregate issuance and destruction without exposing individual payments;
- upgrade and emergency procedures.

The proposed 1,000,000,000 FLY maximum supply is not finalized. Any shielded issuance design must prove supply integrity and prevent counterfeit notes.

## Explorer and observability

The explorer should show public chain health data such as block height, block timing, validator status, proof-verification status, and aggregate network statistics. It must not offer address-based transaction graph tracking for shielded activity.

Do not expose wallet-specific viewing information or decrypt private notes on a public explorer.

## Interoperability

EVM, TRON, Solana, BNB Smart Chain, and Ethereum assets are not natively private on FLY CHAIN. Bridges and wrapped assets can expose amounts, timing, counterparties, and custody relationships.

Interoperability is deferred. First deliver a privacy-preserving core protocol and wallet. Later integrations require separate threat models, caps, audits, and clear warnings that moving assets across networks may reveal information.

## Delivery phases

### Phase 0 — research and specification
- Compare Orchard/Halo 2-style shielded notes with Monero-style confidential transactions.
- Review upstream licenses, maintenance, implementation maturity, audits, proof performance, mobile requirements, and hardware constraints.
- Write formal threat model, supply-conservation rules, transaction format, key management, and disclosure model.
- No real assets, token sale, or mainnet.

### Phase 1 — isolated cryptographic prototype
- Integrate only mature upstream libraries after license and security review.
- Build a local proof-generation and verification demo using test values.
- Test note creation, spend authorization, nullifier uniqueness, value conservation, and malformed-proof rejection.
- Keep prototype code isolated from production consensus.

### Phase 2 — local multi-node test network
- Deterministic consensus and state transition.
- Proof verification in block validation.
- Wallet scanning and recovery tests.
- Fuzzing, property tests, performance benchmarks, and adversarial testing.

### Phase 3 — public testnet
- Independent node operators, monitoring, incident response, and documented limitations.
- External cryptography and consensus audits.
- No real user funds.

### Phase 4 — mainnet readiness
- Independent audits and remediation.
- Reproducible builds, key ceremonies, recovery drills, legal review, and explicit go/no-go approval.
- Mainnet is not automatic and must not be launched from this prototype.

## Current implementation reality

The existing Rust account ledger and token registry are educational prototypes. They expose account balances and transaction endpoints and are not privacy-preserving. They must not be used as the basis for a privacy mainnet. They will be retained only as historical learning material until a reviewed shielded state machine replaces them.

No shielded transaction protocol, zero-knowledge proof verifier, privacy wallet, consensus network, explorer, or mainnet has been implemented.


## Mandatory privacy-by-default policy

All ordinary customer-to-customer transfers must use the shielded transaction path. The default public interface must not expose customer wallet balances, wallet transaction histories, sender/recipient relationships, or transfer amounts. The public explorer must not provide address-based transaction-history or wallet-balance lookup for shielded activity.

The customer's own FLY Wallet may display their balance and history by locally decrypting wallet data with keys controlled by that customer. A node or explorer must not be able to decrypt that data merely from a public address.

This policy does not mean the network can skip validation. Validators must verify authorization, nullifier uniqueness, value conservation, fee rules, issuance limits, and consensus correctness. Public chain data may include block height, timestamps, validator health, and aggregate statistics, provided these do not disclose customer-level payment details.

Avoid optional transparent transfers in the initial customer payment product. Any future transparent mode, bridge, exchange integration, merchant reporting, or selective disclosure feature must clearly explain what information is revealed and require explicit user action where appropriate.

Network metadata is a separate risk: peers or remote RPC providers may observe IP addresses, connection timing, and transaction submission metadata. The protocol and wallet must document and mitigate these risks; cryptographic shielding alone does not hide them.


## Cold custody is separate from transaction privacy

FLY Wallet should offer an optional cold-storage path in addition to protocol-level shielded payments. A cold wallet protects spending keys by keeping them offline; shielded transactions protect customer payment data on-chain. Neither property implies the other.

The proposed wallet model includes an offline signer, an online watch-only/coordinator app, and an air-gapped transaction approval flow. The offline device must independently decode and verify transaction details before signing. Use a versioned, authenticated transfer format and reviewed hardware protocols. Do not call an ordinary online phone a cold wallet.

The cold-wallet design is a requirement only; it has not been implemented. Shielded proof generation and offline signing must be jointly benchmarked and reviewed before selecting the final protocol.
