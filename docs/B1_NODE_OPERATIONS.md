# B1 — Node runtime operations

This document describes the current **serving-only** FLY CHAIN node runtime.
It is an engineering prototype, not a validator consensus implementation or a
mainnet deployment guide.

## Current capabilities

- Opens the local persistent chain store and replays every stored certified
  block against the configured validator set before listening.
- Acquires an exclusive OS-level lock for the store's lifetime, preventing a
  second node process from concurrently opening the same data path for writes.
- Serves bounded P2P Hello, Ping/Pong, and certified-block range requests over
  mutual TLS.
- Requires the remote peer certificate to chain to configured CA roots and
  match an out-of-band SHA-256 leaf-certificate pin.
- Optionally synchronizes from an ordered list of trusted seed endpoints.
  Failed endpoints are skipped; the next seed is tried. A later retry starts
  again from the first endpoint.
- Checks chain ID, protocol version, response bounds, contiguous block heights,
  transaction signatures, validator certificates, and local tip stability
  before committing a received batch.
- Uses bounded peer counts, socket timeouts, OS interrupt/termination signal
  handling, peer-handler draining, and a stoppable/joined sync worker.

## CLI

Required options:

```text
fly-node \
  --chain-id fly-testnet \
  --node-id node-a \
  --store ./data/fly-chain.store \
  --validators <comma-separated-64-hex-validator-public-keys> \
  --listen 0.0.0.0:7443 \
  --tls-cert ./certs/node-a-server-chain.pem \
  --tls-key ./certs/node-a-server-key.pem \
  --client-ca ./certs/validator-client-ca.pem \
  --peer-pins <comma-separated-sha256-leaf-pins>
```

Optional outbound sync:

```text
  --sync-peers 10.0.0.2:7443,10.0.0.3:7443 \
  --peer-server-name node-seed.flychain.internal \
  --peer-ca ./certs/seed-ca.pem \
  --client-cert ./certs/node-a-client-chain.pem \
  --client-key ./certs/node-a-client-key.pem \
  --peer-pin <sha256-leaf-pin>
```

The legacy singular `--sync-peer` option is accepted for compatibility.
The current CLI uses one outbound TLS server name and one outbound leaf pin
for all configured seed addresses. Configure endpoints that intentionally
share that certificate identity, or use a separately managed configuration
when seeds have distinct identities. Do not disable certificate verification.

## Genesis file

The CLI requires `--genesis`. The file is UTF-8 JSON matching the
`LedgerState` shape. Example for a test network:

```json
{
  "chain_id": "fly-testnet",
  "accounts": {
    "fly1example": {
      "balance": 1000000,
      "nonce": 0
    }
  },
  "fee_pool": 0
}
```

Use integer amounts in the smallest FLY unit. Every node in the same network
must receive byte-for-byte equivalent genesis semantics and the same validator
set. Verify the genesis file hash through an authenticated out-of-band channel
before starting nodes. Do not use the sample allocation for real funds.

## Provisioning requirements

1. Generate private keys on the target node or in an approved secret manager.
   Never commit private keys, passwords, or production certificates to Git.
2. Issue separate server and client certificates from the operator-controlled
   CA. Use unique node identities and short, managed validity periods.
3. Verify the SHA-256 fingerprint of each leaf certificate through a trusted,
   independent channel before configuring pins.
4. Keep validator public keys, genesis state, chain ID, and certificate
   inventory under change control. The validator set must match the set used to
   certify stored blocks.
5. Restrict the P2P port at the network firewall to known validator networks.
   The process-level peer cap is not a substitute for network controls.
6. Back up the store before upgrades. Test restore and replay against the
   exact genesis and validator set before replacing a live data directory.
7. Do not copy a live store while its node is running. The store lock prevents
   concurrent writers but is not a backup coordination or rollback-protection
   mechanism. Stop the node and use a tested backup procedure.

## Important limitations — B1 is not mainnet-ready

- The CLI loads an explicit JSON genesis file and rejects a chain-ID mismatch.
  Operators must still distribute and verify the genesis file and validator
  public-key set out of band; the CLI does not provide a genesis ceremony or
  signed configuration registry.
- The node serves certified blocks; it does not produce blocks, run BFT rounds,
  accept transaction submission, or implement a mempool RPC.
- Seed failover is ordered and sequential, not peer discovery, quorum-based
  source selection, or Byzantine peer scoring.
- Shutdown is graceful for normal Ctrl-C/termination handling: the listener
  stops accepting, drains admitted peer handlers, then the CLI joins the
  outbound sync worker. A forced process kill or machine failure cannot run
  this cleanup path.
- A certificate pin authenticates a TLS key, not the validator's consensus
  authority by itself. Keep the pin-to-validator registry authoritative.
- Local filesystem snapshots are not rollback-resistant. A copied or restored
  old data volume can roll back local state.
- An automated two-process acceptance test now launches independent `fly-node`
  processes with separate stores and ephemeral mutual-TLS identities. It starts
  the syncing node before its seed, verifies retry/reconnect, syncs a
  quorum-certified block, gracefully stops both processes, and reopens the
  destination store to verify replay. This is a localhost CI test, not a
  multi-host, adversarial-network, or production-scale test.
- No independent external penetration test has been completed for this runtime.

Do not use this prototype to custody real assets, issue FLYUSD, or advertise a
production blockchain. Those gates are tracked in
`PRODUCTION_SECURITY_IMPLEMENTATION_PLAN.md`.
