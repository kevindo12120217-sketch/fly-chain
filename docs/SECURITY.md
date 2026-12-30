# Security Policy and Launch Gates

## Never commit

- Private keys, seed phrases, passwords, access tokens, or production credentials.
- Real user financial or identity data.
- Unreviewed production genesis or validator keys.
- Wallet viewing keys, note plaintext, or private scan results.

## Privacy-specific requirements before testnet

- Select an established shielded protocol only after cryptography and license review.
- Independent review of proof circuits, proof verifier, commitment tree, nullifier handling, and supply conservation.
- Unit, integration, property-based, differential, and fuzz tests for transaction parsing, note handling, proofs, and consensus transitions.
- Proof resource limits and denial-of-service testing.
- Wallet key generation, recovery, local scanning, and remote-node metadata review.
- Document privacy limitations, disclosure behavior, and any transparent boundaries.
- Dependency and reproducible-build review.

## Required before mainnet

- Independent cryptography, consensus, wallet, and infrastructure audits; remediate critical and high findings.
- Adversarial consensus testing and multiple independent validator operators.
- Monitoring, alerting, backups, disaster recovery, and incident response.
- Public protocol, supply-integrity, privacy, and economic documentation.
- Key ceremonies and tested recovery/upgrade procedures.
- Legal and compliance review for intended operating jurisdictions.
- Explicit public go/no-go approval.

This repository is an early prototype scaffold and must not be used to custody funds. Privacy features are not implemented or audited.
