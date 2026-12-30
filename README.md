# FLY CHAIN

Independent blockchain research and development project for the Flysmartglobal ecosystem.

> **Status: early scaffold / prototype planning. Not a live network.**
> This repository does not contain a production-ready blockchain, audited consensus, a deployed mainnet, or a transferable FLY coin.

## Project direction

- Network: an independent chain, not an ERC-20/BEP-20 token.
- Native asset name: FLY.
- Proposed maximum supply: 1,000,000,000 FLY (subject to final tokenomics and genesis decisions).
- Target clients: Android and iPhone wallets, plus a web explorer and Flysmartglobal payment integration.
- Long-term interoperability goal: TRON, Solana, BNB Smart Chain, and Ethereum, using separately reviewed network adapters and bridge integrations.
- Initial engineering priority: protocol specification, safe implementation, tests, and testnet readiness.

## Repository layout

- `docs/PROTOCOL.md` — protocol goals and transaction model.
- `docs/CONSENSUS.md` — consensus requirements and safety assumptions.
- `docs/TOKENOMICS.md` — decisions required before defining genesis supply.
- `docs/SECURITY.md` — security and release gates.
- `docs/CROSS_CHAIN_SECURITY.md` — cross-chain architecture and security requirements for TRON, Solana, BNB Smart Chain, and Ethereum.
- `crates/chain-core` — minimal Rust core scaffold.
- `config/genesis.example.json` — explicitly non-production genesis example.

## Development stages

1. Specify protocol, accounts, fees, supply policy, and governance.
2. Implement deterministic state transitions and unit tests.
3. Implement and test consensus with independent validators.
4. Run a public testnet and perform independent security reviews.
5. Only then consider a mainnet launch, legal review, and public distribution.

## Important

Do not send private keys, seed phrases, passwords, or API tokens to contributors. Never use real funds with this prototype. A mainnet launch requires reviewed code, tested validator operations, monitoring, backups, incident response, and legal/compliance work.
