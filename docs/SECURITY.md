# Security Policy and Launch Gates

## Never commit

- Private keys, seed phrases, passwords, access tokens, or production credentials.
- Real user financial or identity data.
- Unreviewed production genesis keys.

## Required before testnet

- Unit, integration, property-based, and fuzz tests for parsing and state transitions.
- Dependency and build review.
- Reproducible builds and documented node operations.
- Safe key generation, storage, backup, and rotation procedures.

## Required before mainnet

- Independent security audit and remediation of findings.
- Consensus adversarial testing and multiple independent validator operators.
- Monitoring, alerting, backups, disaster recovery, and incident response.
- Public protocol and economic documentation.
- Legal and compliance review for the intended operating jurisdictions.

This repository is an early prototype scaffold and must not be used to custody funds.
