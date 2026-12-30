# FLY CHAIN Privacy Protocol Research Notes

## Decision status

**Provisional research preference: shielded-note / zero-knowledge proof architecture. No cryptographic implementation has been selected or approved.**

The project is comparing two established families of privacy designs. This note is not a security assessment or endorsement of any fork.

## Option A — Monero-style confidential transactions

Monero combines sender ambiguity using ring signatures, receiver unlinkability using one-time stealth addresses, and amount confidentiality using RingCT. Its official documentation describes these as separate privacy mechanisms and emphasizes that user behavior, key disclosure, and endpoint compromise can still expose information.

Potential advantages:
- Privacy is mandatory for ordinary transactions in the protocol.
- A mature operational model focused on private payments.
- Clear separation from public-account EVM semantics.

Questions and costs:
- Evaluate the exact current upstream code, license, consensus coupling, and ability to adapt safely to a new independent chain.
- Ring construction, decoy selection, transaction size, verification cost, and wallet scanning need expert review.
- Do not assume Monero code can be transplanted into a new chain without deep protocol changes.

## Option B — Zcash-style shielded notes

Modern Zcash shielded designs use commitments, nullifiers, encrypted note data, and zero-knowledge proofs. The network can verify authorization and value conservation while private transaction details remain shielded.

Potential advantages:
- Explicit shielded-note model and public verification of private transfers.
- Modern proof-system designs such as Orchard/Halo 2 are documented in public specifications.
- Supports viewing capabilities and selective disclosure patterns that can help users manage records.

Questions and costs:
- Proof generation can be computationally and memory intensive, especially on mobile devices.
- Wallet scanning, encrypted note discovery, proving-key management, proof verification, and upgrade compatibility are substantial engineering work.
- Trusted setup, proof-system assumptions, circuit correctness, and supply integrity require specialist review. Do not assume every ZK system has the same setup properties.

## Current recommendation

Continue with Option B as the first research prototype, not as a final production decision. It appears to provide a clear route to private-by-default transfers with publicly verifiable supply rules and scoped disclosure. Confirm the exact upstream implementation, current maintenance, license, audits, mobile performance, and integration complexity before writing production code.

## Required evaluation checklist

- Upstream repository health, security advisories, maintenance and release cadence.
- License compatibility for the intended project and distribution.
- Independent audits and known vulnerabilities.
- Formal specification and test vectors.
- Proof-generation performance on representative Android and iPhone devices.
- Verification cost and maximum proof resources per block.
- Wallet scanning bandwidth and remote-node metadata leakage.
- Key derivation, recovery, viewing-key scopes, and hardware-backed storage.
- Supply conservation, fee accounting, issuance and reward correctness.
- Consensus integration and upgrade path.
- Legal review for target markets and intended use cases.

## References

- Monero official FAQ: https://www.getmonero.org/get-started/faq/
- Monero remote-node privacy documentation: https://docs.getmonero.org/interacting/remote-nodes/
- Zcash protocol specification: https://zips.z.cash/protocol/protocol.pdf
- Zcash ZIP 224 Orchard shielded protocol: https://zips.z.cash/zip-0224
- Zcash shielded address documentation: https://zcash.readthedocs.io/en/master/rtd_pages/addresses.html

## Do not infer

- No claim that FLY CHAIN is as private as Monero or Zcash.
- No claim of perfect anonymity or untraceability.
- No production code, testnet, wallet, or mainnet is created by this research note.
