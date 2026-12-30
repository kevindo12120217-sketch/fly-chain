# FLY CHAIN — Architecture Direction (Superseded)

**This document is retained for project history only.** Its EVM-compatible account-chain design is no longer the active direction.

The active architecture is documented in:
- `docs/PRIVACY_ARCHITECTURE.md`
- `docs/PRIVACY_THREAT_MODEL.md`
- `docs/FLY_WALLET_REQUIREMENTS.md`

The earlier EVM, Solidity, ERC-20, public account explorer, and BSC-like compatibility goals must not be treated as current requirements. A public EVM account model exposes transaction details and does not become private merely by adding a custom wallet.

The existing Rust account/token prototype is educational only and is not suitable as the privacy protocol or as a production source of truth.

No production network, shielded proof system, wallet, validator network, or mainnet exists.
