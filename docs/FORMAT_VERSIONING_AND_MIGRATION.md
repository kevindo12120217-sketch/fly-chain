# FLY CHAIN format versioning and migration policy

## Current prototype formats

The current development branch uses the following versioned encodings:

- P2P frames: protocol version 2, magic `FLYP`, 10-byte header, postcard payload, maximum payload 2 MiB.
- Chain snapshots: snapshot format version 3, `FLYSTORE3` magic, postcard payload, maximum store size 64 MiB. Version 2 (`FLYSTORE2`) snapshots are rejected; no automatic v2-to-v3 migration is implemented.
- FLY Wallet encrypted keystore: keystore version 2, postcard envelope, Argon2id-derived key and XChaCha20-Poly1305 authenticated encryption.

These are prototype formats. They are not yet a stable public compatibility promise.

## Breaking change from the earlier prototype

The move from bincode to postcard changed the serialized representation. Version 2 readers do not automatically decode the earlier bincode representation. Changing a version field or file magic does not convert the underlying bytes.

**Do not overwrite or delete any older wallet keystore or chain database when testing this branch.** Keep an offline backup of the original file before trying a new build. If a wallet contains funds, do not use this prototype to hold or move them.

## Required migration behavior before public testnet

A production-quality migration must be implemented and tested before format stabilization:

1. Identify the old format using an unambiguous magic/version header before attempting deserialization.
2. Parse legacy data with strict input-size and collection-size bounds.
3. For wallet migration, decrypt the legacy keystore only in the local wallet process, verify the recovered key/address, then re-encrypt into the new format. Never send the passphrase or seed to a server.
4. For chain storage migration, replay and validate all legacy blocks against the configured genesis and validator trust configuration before writing a new snapshot.
5. Write the new file to a separate temporary destination, fsync it, verify it by reopening, then atomically switch files while preserving a recoverable backup.
6. Reject unknown versions and malformed data without modifying the source file.
7. Test interrupted migration, disk-full errors, wrong passphrases, corrupted input, duplicate migration, and rollback/restore behavior.

No automatic legacy bincode migration or chain-snapshot v2-to-v3 migration is currently implemented. Version 2 chain snapshots are rejected without modifying the source file. This document records the limitation and required release gate; it does not claim migration support.

## Compatibility policy

- Never silently reinterpret bytes under a different format version.
- Never downgrade a wallet or chain database automatically.
- Keep explicit version checks and bounded decoding.
- Publish format changes and migration instructions before asking users to upgrade.
- A format change must pass unit tests, migration tests, and independent review before it is used with real assets.
