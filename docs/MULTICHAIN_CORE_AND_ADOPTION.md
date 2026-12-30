# Multi-chain core and adoption-based network plan

Status: architecture specification only. No production chain adapter, wallet integration, bridge, exchange engine, or wrapped FLY asset is implemented.

## First principle: keep FLY CHAIN independent

The native FLY CHAIN remains its own Layer-1 with its own consensus, validators, transaction format, privacy protocol, state machine, and native FLY asset. External networks are connected through isolated adapters; they do not become FLY validators and cannot change FLY consensus.

This document plans network connectivity for a future wallet/application and, only after separate security reviews, optional asset interoperability. It does not turn FLY into a token on another chain.

## Networks requested

| Network | Technical family | Why it matters | Initial support scope |
|---|---|---|---|
| Ethereum (ETH) | EVM, account-based | Deep smart-contract and DeFi ecosystem; largest DeFi TVL in current DeFiLlama snapshot | Read-only indexing and transaction verification first; later audited EVM adapter |
| BNB Smart Chain (BNB) | EVM, account-based | High transaction activity and broad retail/DeFi use | Read-only indexing and transaction verification first; later EVM adapter |
| Solana (SOL) | Solana runtime, account/program model | Very high transaction activity and large active-address footprint | Separate Solana adapter; never treat as EVM |
| TRON (TRX) | TVM/EVM-derived, account-based | Large active-address footprint and major USDT settlement usage | Separate TRON adapter; verify TRON-specific finality and resource/fee model |
| Bitcoin (BTC) | UTXO, Proof of Work | Major independent monetary network; useful for BTC observation and payment verification | Read-only UTXO/indexer and confirmation tracking first; no smart-contract assumptions |

## Additional networks worth monitoring

- **Base:** accepted for the planned initial network set; Ethereum Layer 2, with rollup-aware finality handling required.
- **Arbitrum One:** accepted for the planned initial network set; Ethereum Layer 2, with rollup-aware finality handling required.
- **Sui:** accepted for the planned initial network set; use its object-based model, not an EVM adapter.
- **Aptos:** accepted for the planned initial network set; use its Move/account model, not an EVM adapter.
- **Polygon PoS:** accepted for the planned initial network set; separate EVM chain ID and Polygon-specific finality assumptions.

## Adoption snapshot (30 December 2026)

Public dashboards do not measure “people” directly. Active addresses can include multiple addresses per person, bots, exchanges, and automated applications. Transaction counts can be inflated by high-frequency activity. TVL measures deposited DeFi value, not users. Use several metrics together and refresh them before launch.

Observed public indicators:
- Token Terminal's daily active-address dashboard showed approximately TRON 3.6M, BNB Chain 2.6M, Solana 2.6M, Ethereum 465K, and Bitcoin 454K in its latest displayed snapshot.
- Token Terminal's monthly active-address dashboard showed Solana about 41.5M, BNB Chain 35.1M, and TRON 17.3M.
- DeFiLlama's 30 December 2026 chain snapshot showed Ethereum leading DeFi TVL at about $33.3B, followed by Base about $4.1B and Solana about $4.1B.
- A DeFiLlama transaction dashboard snapshot showed Solana with the highest daily transaction volume among the listed networks, followed by BNB Chain, Aptos, Sui, and TRON. The exact values vary by dashboard methodology and time window.

These metrics support prioritizing the five requested networks, plus Base and Arbitrum as EVM ecosystem extensions. They do not prove that any network is universally “best.”

## Recommended delivery order

### Stage 0 — architecture and safety (now)
- Keep the native FLY Layer-1 specification separate from all external chain adapters.
- Define a common adapter interface for chain identity, address validation, transaction parsing, fee asset, confirmation/finality, reorg handling, and health status.
- Define per-network threat models and test vectors.
- Do not custody user keys in a centralized service.

### Stage 1 — read-only connectivity
1. Bitcoin: UTXO/block/confirmation observer.
2. Ethereum and BNB Smart Chain: EVM read-only RPC/indexer adapters with explicit chain IDs.
3. TRON: TRON-specific read-only adapter.
4. Solana: Solana-specific read-only adapter.
5. Base and Arbitrum One: use separate chain IDs and rollup/finality-aware logic.
6. Polygon PoS: use a separate chain identity and finality model.
7. Sui and Aptos: implement separate adapters for their native execution models.

Read-only means the system can inspect and verify public chain data; it does not sign, send, bridge, or custody funds.

### Stage 2 — wallet transaction support
- Add per-chain address validation, local transaction construction, explicit fee display, hardware-backed signing, and verified transaction intent.
- Use native network libraries and maintained upstream implementations. Never reuse one chain's signature or address rules for another.
- Make the selected network unmistakable before signing. Block wrong-network and wrong-token transfers.

### Stage 3 — optional interoperability
- Evaluate established bridge/interoperability systems only after independent review.
- Start on testnets with capped values and independent monitoring.
- Require message replay protection, chain/domain separation, supply reconciliation, multi-party key controls, pause/recovery drills, and external audits.
- Never describe a wrapped/bridged FLY representation as native FLY CHAIN coin.
- No bridge or wrapped asset is authorized by this plan.

## Common adapter contract

Each adapter must expose, at minimum:
- Immutable network identifier and genesis/checkpoint identity.
- Native address and asset validation.
- Transaction decode/encode using that chain's canonical format.
- Signature/authorization verification using that chain's own rules.
- Fee and resource model.
- Confirmation, finality, fork/reorg, and rollback semantics.
- Trusted-node/RPC assumptions and independent verification mode.
- Rate limits, timeout behavior, health checks, and incident status.
- Test vectors for valid, invalid, replayed, wrong-network, malformed, and reorganized transactions.

The adapter must fail closed: uncertain finality, invalid proofs, mismatched chain identity, or unavailable verification must never be reported as a successful payment.

## Security boundaries

- A third-party RPC response is not consensus truth. Critical payment verification must use independently verified data or a documented quorum/trust model.
- Do not put customer travel identity or private FLY transaction details on public chains.
- Do not assume privacy on Bitcoin, Ethereum, BNB, TRON, Solana, Base, or Arbitrum. Their public ledgers expose different forms of transaction metadata.
- A bridge is a separate high-risk system and must not be a dependency of native FLY consensus.
- Exchange deposits/withdrawals remain subject to the exchange's own records, policies, and identity checks.
- No single operator may silently mint native FLY or seize customer spending keys.

## Current implementation status

The repository now contains an initial Rust adapter crate with typed descriptors for ten networks and a read-only adapter trait. This is scaffolding only: no production RPC adapter, transaction verifier, chain indexer, wallet integration, exchange engine, bridge, wrapped FLY asset, production validator, or mainnet exists. The crate's unit tests have been added but have not yet been executed in CI. No user funds should be sent to this project.
