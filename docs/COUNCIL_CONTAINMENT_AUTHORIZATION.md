# Council-Signed Containment Authorization

## Scope

The recovery module now supports a 4-of-7 Ed25519 certificate over a
`ContainmentProposal`. The signed payload binds the chain ID, incident ID,
asset ID, exact containment scope, one-time action nonce, expiry height, and
policy version. A certificate cannot be replayed for a changed scope or
reused for the same incident nonce.

The registry records the approved containment request as an auditable
`ContainmentRecorded` event. The persistent single-process wrapper writes
the updated registry snapshot before publishing the in-memory change.

## Important boundary

This is **authorization and audit recording only**. It does not freeze or
unfreeze token balances, update the token registry, alter block execution,
or replicate state among validators. A recorded scope such as `freeze:FLY`
must not be interpreted as proof that FLY is frozen.

The existing token freeze prototype remains owner-authorized, in-memory, and
separate from the recovery council. The two systems are not integrated.

## Required production work

Before this can control assets, the chain needs a consensus-executed
containment transaction, deterministic state transition rules, validator
replication, durable nonce tracking in consensus state, explicit freeze and
unfreeze policy, authenticated governance/key rotation, and independent
security review. Emergency containment should have a narrowly defined scope
and expiry; recovery mint/burn authority must remain separate from freeze
authority.
