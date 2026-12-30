# Ten-network interoperability and cross-chain security

## Scope

The FLY CHAIN adapter registry reserves these ten external networks:

1. Bitcoin
2. Ethereum
3. BNB Smart Chain
4. TRON
5. Solana
6. Base
7. Arbitrum One
8. Polygon PoS
9. Sui
10. Aptos

The current `chain-adapters` crate contains network identifiers, execution-family distinctions, EVM chain IDs, and a read-only adapter interface. All ten descriptors currently report `read_only_adapter_implemented = false`. No live RPC integration, deposits, withdrawals, bridge, swap, cross-chain messaging, or production asset transfer is implemented. This is an explicit capability boundary, not a claim that assets can already move between these networks.

## Intended architecture

- Each adapter must bind every RPC response and transaction to a configured network identity. EVM chain IDs are not sufficient alone; verify genesis/checkpoint identity and endpoint configuration.
- Each family gets a separate implementation: Bitcoin UTXO, EVM account, TRON account, Solana runtime, Sui object, and Aptos Move.
- The wallet must use the correct signing algorithm and address codec per network. FLY Ed25519 keys/addresses must not be reused as if they were Ethereum secp256k1 keys or Bitcoin addresses.
- A route planner will quote a source asset, destination asset, fees, limits, and expected finality. It must show the exact chain, token contract/mint/type, amount, decimals, recipient, and intermediary before the user approves.
- Cross-chain execution must be mediated by a separately audited bridge or messaging protocol. A route is disabled unless both endpoint adapters, asset mapping, verifier, liquidity/settlement path, and recovery path are active.
- The FLY L1 validator quorum is not automatically a bridge oracle. Bridge attestations need their own trust model, signer separation, quorum, replay protection, and monitoring.

## Mandatory security controls before enabling a route

1. Verify chain identity and endpoint authenticity; reject wrong-chain and forked endpoints.
2. Verify source transaction inclusion and chain-specific finality, including reorg handling.
3. Bind messages to source chain, destination chain, protocol version, asset identifier, amount, recipient, and unique nonce.
4. Enforce replay protection and idempotent processing on both sides.
5. Use per-asset decimal/precision rules and reject overflow, truncation, and ambiguous token aliases.
6. Enforce rate limits, per-transaction limits, daily limits, pause controls, and emergency shutdown.
7. Separate bridge validator keys from ordinary node and wallet keys; use hardware-backed custody and rotation.
8. Define timeout, refund, failed-destination, stuck-transfer, and dispute recovery flows.
9. Monitor supply conservation, wrapped/escrowed balances, mint/burn totals, and reserve solvency.
10. Complete adversarial testing, independent audits, bug bounty, and a staged low-value launch.

## Current status

The ten-network registry is a planning and type-safety foundation only. It must not be exposed in the wallet as a working bridge or swap feature until each route is implemented and independently reviewed. FLY and FLYUSD are not automatically bridged assets; any representation on an external chain requires a separately specified custody, backing, mint/burn, and redemption model.
