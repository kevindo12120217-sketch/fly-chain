# FLY CHAIN Smart Contracts and Token Lifecycle

**Status: architecture decision and implementation plan. No VM, compiler, testnet, explorer, deployed contract, or mainnet exists yet.**

## Product requirement

FLY CHAIN must eventually let developers write, compile, deploy, verify, and call smart contracts on FLY CHAIN itself. It must support fungible tokens and other application contracts, with a developer experience familiar to Ethereum and BNB Smart Chain.

The ten external networks in the multi-chain registry are interoperability targets. They are not the execution engine for FLY CHAIN and do not make FLY a token on those networks.

## Recommended execution strategy

FLY CHAIN is privacy-first. The shielded native FLY payment state machine is the priority and must not be replaced by a transparent EVM account ledger.

A deterministic EVM-compatible environment may be evaluated for general-purpose developer contracts because Solidity and Ethereum/BNB tooling are widely used. Treat it as a distinct contract execution capability with explicit public-data warnings and strict isolation from the shielded native-payment rules.

This is a proposed direction, not an implemented VM. Do not claim EVM compatibility until the selected maintained runtime passes conformance, determinism, resource-isolation, and security tests across independent nodes. If EVM compatibility conflicts with the privacy or security invariants of native FLY, preserve the privacy/security invariants and revise the contract design instead.

## Native FLY and user-created tokens

Keep two concepts separate:
- **FLY** is the native asset used for network fees, validator economics, and protocol-level functions. Its issuance and supply rules belong to consensus/genesis, not to an ERC-20 contract.
- **User-created tokens** are smart-contract assets deployed by users. A first release should support a reviewed ERC-20-compatible fungible-token template with explicit name, symbol, decimals, initial supply, and optional capped/fixed-supply behavior.

A token factory or one-click token creator is a later convenience layer. It must deploy audited, version-pinned templates and show the owner/admin powers clearly. Avoid hidden mint, blacklist, pause, upgrade, or tax privileges. If any privileged function exists, disclose it before deployment and emit standard events.

## Required developer interfaces

Before public testnet:
- JSON-RPC endpoints with chain identity and standard EVM methods needed by wallets and developer tools.
- Solidity compiler workflow with pinned compiler versions and reproducible builds.
- Contract deployment, calls, logs/events, receipts, gas accounting, revert behavior, and deterministic state transitions.
- ERC-20 conformance tests and negative tests (unauthorized mint, overflow/underflow, replay, wrong chain, malformed calldata).
- Local single-node development network and multi-node deterministic test suite.
- Faucet restricted to testnet; no faucet or test tokens on mainnet.
- Explorer/indexer that independently checks blocks, transactions, contract addresses, token metadata, and event logs.

## Network and chain identity

Reserve a unique FLY CHAIN chain ID before publishing wallet configuration or testnet. Do not reuse Ethereum (1), BNB Smart Chain (56), Base (8453), Arbitrum One (42161), Polygon PoS (137), or any other network's chain ID.

Use separate identities and genesis configurations for:
- local development network;
- public testnet;
- mainnet.

Testnet assets have no promised mainnet value. Testnet state must not be copied into mainnet. Mainnet genesis, native FLY supply, validator set/bootstrap, and upgrade policy require explicit review and reproducible release artifacts.

## Speed, throughput, and low-fee design requirements

Fast transfers and predictable low fees are first-class protocol requirements. They must be achieved through measured engineering, not by simply setting fees to zero or weakening validation.

### Performance targets to validate

The following are engineering goals for devnet/testnet planning, not current performance claims or guarantees:
- Aim for sub-second transaction inclusion under normal, healthy network conditions.
- Aim for practical user-visible finality in a few seconds, with the exact target determined by the selected consensus protocol and validator topology.
- Measure sustained throughput and latency at realistic validator counts, geographic distribution, and adversarial load. Publish p50, p95, and p99 latency, transactions per second, failure rate, and resource usage.
- Test congestion, validator restarts, network partitions, spam, and recovery before setting public service-level claims.

Do not advertise a transactions-per-second figure until independent repeatable benchmarks support it. Fast block production is not the same as secure finality.

### Fee model

Design a low and predictable native-FLY fee model:
- Keep ordinary native transfers inexpensive, with a clearly disclosed minimum anti-spam charge.
- Smart-contract execution pays according to deterministic computation and storage use; more expensive operations must consume more gas.
- Use a protocol-defined base fee and bounded congestion adjustment, with a transparent maximum-fee estimate before wallet signing.
- Consider a bounded priority tip for users who need faster inclusion during congestion; never make tips mandatory in normal conditions.
- Prevent fee-market manipulation, denial-of-service, state-bloat attacks, and validator under-compensation.
- Review fee parameters through measured testnet data and a documented governance process. Do not promise a fixed fiat-equivalent fee because FLY's market price can change.

### Engineering choices to evaluate

- A high-performance, deterministic execution client with optimized state access and caching that cannot change consensus results.
- Efficient transaction and block encoding, signature verification, batching where safe, and parallel execution only for transactions proven to have no conflicting state dependencies.
- A consensus protocol with fast, clearly defined finality and safe behavior during partitions; choose it only after threat-model and validator simulations.
- Pruning and state-growth controls that preserve independent verification and recovery.
- Rate limits, per-account or per-resource anti-spam controls, and mempool policies that do not censor valid low-fee transactions arbitrarily.
- RPC redundancy, peer diversity, monitoring, and geographically distributed validators.

### Required performance gates

Before public testnet, build repeatable benchmarks for transfer-only and smart-contract workloads. Before mainnet, demonstrate target latency and throughput under load, bounded fee behavior during congestion, safe finality, spam resistance, state growth controls, and recovery from validator/network failures. Publish the benchmark methodology and raw results.

## Privacy boundary

An EVM-compatible public contract is transparent by default: calldata, contract storage, token balances, transfers, and events are generally publicly observable. ERC-20 tokens do not inherit the shielded privacy design proposed for native FLY.

Therefore:
- Never describe ordinary ERC-20-style tokens as private or untraceable.
- Keep private customer payments separate from transparent public contract activity until a reviewed privacy-preserving contract model exists.
- Do not leak shielded-note secrets or private wallet scanning keys to public contracts, RPC providers, or explorers.
- Document metadata and network-level privacy limitations.

## Release gates

1. Select and review the exact EVM runtime/client and deterministic fork configuration.
2. Implement execution in the state transition pipeline; pin runtime version and gas rules.
3. Pass EVM conformance and cross-node determinism tests.
4. Deploy a local multi-validator devnet and exercise Solidity deployment and calls.
5. Publish a public testnet with chain ID, RPC, explorer, faucet, genesis, validator instructions, and incident reporting.
6. Run independent protocol, VM, wallet, bridge-boundary, and contract-template security reviews; fix findings.
7. Conduct a testnet soak period, upgrades/reorg/finality tests, backup/recovery drills, and reproducible release builds.
8. Only after governance, legal, security, validator, and operational gates are met, consider mainnet launch.

No mainnet date, token price, exchange listing, or asset value should be promised before these gates are satisfied.

## Current implementation status

The repository currently contains an educational account/token ledger prototype and a typed registry for ten external networks. It does **not** yet implement an EVM, Solidity execution, JSON-RPC, token deployment, token factory, local/public testnet, faucet, explorer, validator consensus, or mainnet. Existing token code must not be represented as deployable smart contracts.
