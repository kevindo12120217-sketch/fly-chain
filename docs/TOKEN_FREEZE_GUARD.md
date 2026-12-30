# Token Freeze Guard — Prototype Security Boundary

## Implemented behavior

The in-memory `TokenRegistry` now keeps a private set of frozen token IDs.

- The configured token owner can freeze or unfreeze that token through `set_frozen`.
- `mint`, `transfer`, and `burn` return `TokenError::TokenFrozen` while a token is frozen.
- The registry exposes `is_frozen` for read-only status checks.
- Unit tests cover unauthorized freeze attempts, blocked supply/balance operations, and owner unfreeze.

## Important security limits

This is a prototype guard, not a production emergency-stop system.

1. Owner-only control is a single-authority model. It is not the Recovery Council's 4-of-7 authorization.
2. The token registry is in-memory and is not persisted or replicated by chain consensus. A restart loses its freeze state.
3. Token registry state is not yet integrated into block execution, native FLY balances, FLYUSD, merchant payments, or chain adapters.
4. The token definition and registry expose prototype state fields; this is not a hardened privileged API boundary.
5. A freeze does not reverse transfers already finalized and does not recover stolen assets.

## Required work before production

- Move token balances, supply, and freeze flags into deterministic consensus state.
- Require authenticated, chain-bound, replay-protected governance transactions for freeze and unfreeze.
- Bind emergency freeze approvals to an incident ID, asset ID, scope, expiry, and policy version.
- Persist and replicate the resulting state through consensus; test restart, replay, fork, and validator-failure behavior.
- Separate emergency containment authority from recovery mint/burn authority.
- Complete independent security review, fuzzing, and adversarial tests.

Until these requirements are met, do not use this module to custody or control real assets.
