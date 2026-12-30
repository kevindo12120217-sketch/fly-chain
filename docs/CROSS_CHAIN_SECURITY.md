# Cross-Chain Compatibility and Security Plan

## Goal

The long-term goal is to let the FLY ecosystem interact with:

- TRON (TRX / TRON network)
- Solana
- BNB Smart Chain (BSC)
- Ethereum

This is a design target, not a statement that integrations or bridges are currently implemented.

## Important distinction

FLY CHAIN is planned as an independent network with its own native FLY asset. FLY on another network would be a network-specific representation (for example, a wrapped or bridged FLY token), unless a later governance decision chooses a different model.

A wallet supporting several networks does not make those networks technically interchangeable. Each network has different address formats, transaction formats, signature systems, fee assets, finality rules, and smart-contract environments.

## Proposed architecture

1. **Canonical FLY ledger:** the independent FLY CHAIN ledger is the source of truth for native FLY.
2. **Chain adapters:** separate, isolated modules for Ethereum, BNB Smart Chain, TRON, and Solana. Each adapter must validate that network's native transaction and finality rules.
3. **Token contracts/programs:** deploy a distinct representation on each supported network only after review. EVM networks use EVM-compatible contracts; Solana requires a Solana program/token design; TRON requires TRON-compatible contracts and tooling.
4. **Wallet network layer:** display the selected network clearly, use the correct address validation and fee asset, and never silently treat addresses from different networks as equivalent.
5. **Explorer/indexer:** identify chain ID, transaction hash, token contract or mint address, confirmations/finality, and bridge status for every cross-chain transfer.

## Bridge security requirements

Cross-chain bridges are high-risk infrastructure. A bridge must not be built or launched merely to make the asset appear on more networks.

Before any bridge is enabled:

- Prefer a mature, independently audited interoperability protocol over inventing a bridge or validator-signing scheme.
- Document the trust model: who can authorize minting, releasing, pausing, and upgrading.
- Require independent security reviews of contracts/programs, relayers, message verification, and operational infrastructure.
- Use narrowly scoped roles, multi-party approval, hardware-backed key custody where appropriate, key rotation, and a documented recovery process.
- Enforce replay protection, unique message IDs, source/destination chain identifiers, amount bounds, rate limits, and pause controls.
- Reconcile locked, burned, minted, and released balances across all networks.
- Define confirmations/finality per source chain; never rely on a single generic confirmation count.
- Monitor abnormal flows and provide incident response, public status reporting, and tested recovery procedures.
- Start with capped testnet transfers and gradually increase limits only after independent review.

A multisignature or threshold signer setup alone does not make a bridge safe. A compromised quorum, flawed message verification, or unsafe upgrade can still put all bridged assets at risk.

## Supply accounting

The proposed 1,000,000,000 FLY maximum supply is not yet a finalized genesis rule. Before cross-chain issuance, define whether bridged representations are backed by locked native FLY or by a burn-and-mint mechanism.

For a lock-and-mint design, every wrapped token unit must be backed by native FLY verifiably locked under the documented bridge rules. For a burn-and-release design, burns and releases must be proven and reconciled. Do not count wrapped representations as new independent supply, and do not allow multiple networks to mint against the same backing.

No allocations, decimals, bridge limits, or token contract addresses are finalized in this project yet.

## Implementation order

1. Finish and test the native FLY CHAIN state machine and transaction verification.
2. Define chain IDs, token units, supply accounting, and governance.
3. Build read-only network adapters and explorers first.
4. Evaluate established bridge/interoperability providers and their audits, trust assumptions, supported networks, and incident history.
5. Test one network at a time on testnets with strict caps.
6. Conduct independent audits and operational drills before any mainnet bridge.
7. Add remaining networks only after the same review gates pass.

## Non-goals for the current prototype

- No live bridge, wrapped token, production token contract, or production signing keys.
- No promise of compatibility until each network integration has passed tests and review.
- No user funds should be deposited into this prototype.
