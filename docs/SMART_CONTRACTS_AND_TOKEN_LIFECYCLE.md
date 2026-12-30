# FLY CHAIN Smart Contracts and Token Lifecycle

**Status: architecture decision and implementation plan. No VM, compiler, testnet, explorer, deployed contract, or mainnet exists yet.**

## Product requirement

FLY CHAIN must eventually let developers write, compile, deploy, verify, and call smart contracts on FLY CHAIN itself. It must support fungible tokens and other application contracts, with a developer experience familiar to Ethereum and BNB Smart Chain.

The ten external networks in the multi-chain registry are interoperability targets. They are not the execution engine for FLY CHAIN and do not make FLY a token on those networks.

## Recommended execution strategy

Adopt an EVM-compatible execution environment for the first smart-contract release, subject to a separate technical and security review of the chosen maintained execution client/runtime and its licensing.

Reasons:
- Solidity and standard developer tooling are widely used across Ethereum and BNB Smart Chain.
- Existing ERC-20-compatible contracts and tools can be adapted with a FLY CHAIN-specific chain ID, RPC endpoint, wallet configuration, and explorer.
- The same contract bytecode can be deterministic across validators only if the runtime version, fork rules, gas schedule, precompiles, and transaction encoding are fixed by protocol rules.

This is a proposed decision, not an implemented VM. Do not claim EVM compatibility until conformance tests pass on multiple independent nodes.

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
