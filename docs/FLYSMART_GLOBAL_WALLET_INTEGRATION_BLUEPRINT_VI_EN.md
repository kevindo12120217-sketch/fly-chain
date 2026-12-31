# Flysmart Global + FLY Wallet Integration Blueprint
# Kiến trúc tích hợp Flysmart Global + FLY Wallet

**Status / Trạng thái:** Implementation blueprint and API contract proposal. Not a claim of a shipped wallet, completed integration, or security certification.  
**Network / Mạng:** Testnet only until explicit release approval.  
**Repository / Kho mã nguồn:** `kevindo12120217-sketch/fly-chain`

## 1. Product outcome / Mục tiêu sản phẩm

### Tiếng Việt
FLY Wallet phải được tích hợp như một capability của Flysmart Global trên website và ứng dụng Android/iOS. Người dùng có thể dùng cùng một chuẩn địa chỉ, giao dịch và tài khoản hiển thị trên các nền tảng; nhưng khóa ký vẫn được tạo và giữ cục bộ trên thiết bị. Tài khoản Flysmart Global chỉ quản lý hồ sơ, phiên đăng nhập và quyền sử dụng dịch vụ, không có quyền chi tiêu tài sản.

### English
FLY Wallet is an integrated capability of Flysmart Global on web and Android/iOS. Users share the same address, transaction, and account-display standards across platforms, while signing keys are generated and retained locally. A Flysmart Global account manages profile, sessions, and service entitlements only; it cannot spend wallet assets.

## 2. Trust boundaries / Ranh giới tin cậy

1. **Flysmart identity service:** authentication, profile, session, and app permissions. It never receives wallet secrets.
2. **Wallet client / SDK:** address validation, transaction construction, local signing, keystore lifecycle, recovery UX, and network allowlisting.
3. **FLY Chain Gateway:** authenticated public RPC/API proxy, rate limiting, request validation, caching of public chain data, and observability. It is not a signer or custodian.
4. **FLY Chain nodes:** consensus, mempool, transaction validation, state, balances, and finality.
5. **Explorer/indexer:** read-only derived public data. It must not become an authority for balances or finality; clients verify against trusted node responses/proofs where available.

Never let the identity backend call a wallet signing method, request a seed phrase, or hold a user's spending key. Never put secrets in URLs, browser localStorage, application logs, analytics, crash reports, push notifications, or support tickets.

## 3. Recommended repository layout / Cấu trúc mã nguồn đề xuất

The current repository already contains a Rust `fly-wallet-core` prototype. Keep protocol and cryptographic logic in Rust and expose a narrow, versioned FFI boundary only after the API is stabilized.

```text
fly-chain/
  crates/
    fly-wallet-core/          # Rust wallet primitives; no network or UI
    fly-wallet-ffi/           # planned: narrow UniFFI/C ABI bridge, audited
    fly-wallet-api-types/     # planned: versioned request/response schemas
  integrations/
    web/
      packages/fly-wallet-sdk/ # planned: TypeScript client + typed RPC adapter
      apps/flysmart-web/       # separate Flysmart website repository/app
    mobile/
      packages/fly-wallet-sdk/ # planned: shared typed interface
      android/                 # native secure storage adapter
      ios/                     # native secure storage adapter
  services/
    fly-chain-gateway/         # planned: public RPC/API edge, no key custody
    fly-explorer-indexer/      # planned: read-only indexing
  docs/
    FLYSMART_GLOBAL_WALLET_INTEGRATION_BLUEPRINT_VI_EN.md
```

Do not create parallel cryptographic implementations in TypeScript, Kotlin, and Swift. One reviewed Rust core should define canonical transaction bytes and signing rules; platform adapters provide secure storage, device authentication, and user interface only. The final FFI choice must be proven compatible with supported platforms and audited before release.

## 4. Wallet client responsibilities / Trách nhiệm phía ví

### Common behavior / Hành vi chung
- Generate keys using a cryptographically secure random source on the user's device.
- Derive and validate addresses using a versioned, documented FLY address/key standard.
- Build transactions using chain ID, sender, recipient, amount, fee, nonce, and protocol version.
- Fetch network parameters and account nonce from a trusted endpoint; display the selected network prominently.
- Show a human-readable transaction review before signing: network, recipient address/name, amount, fee, total, nonce, and expiry where supported.
- Sign locally; broadcast only the signed transaction.
- Verify returned transaction ID and query inclusion/finality separately.
- Never trust a name resolution alone: resolve `kevin.fly` to an address, show both, and require confirmation for first-time or changed recipients.

### Web / Website
- Prefer a browser extension or isolated wallet worker with a narrow message interface; do not store plaintext private keys or seed phrases in localStorage, sessionStorage, IndexedDB, cookies, or service-worker caches.
- For an embedded web wallet, use WebCrypto only for supported primitives and do not silently export raw key material. Browser secure storage is weaker and more variable than native hardware-backed storage; clearly communicate the risk.
- Use strict CSP, Trusted Types where available, dependency pinning, SRI for external assets, no third-party scripts on wallet/signing routes, and hardened origin checks.
- Bind wallet requests to the exact website origin and display origin in the approval UI. Prevent clickjacking and transaction request substitution.
- Prefer connecting to a separately installed wallet/provider for higher-value use rather than silently creating a browser-hot wallet.

### Android
- Store wrapping keys in Android Keystore; require user authentication for sensitive operations where supported.
- Store only encrypted keystore blobs in app-private storage. Exclude secrets and wallet databases from Android cloud backup unless a separately reviewed encrypted backup flow is intentionally implemented.
- Use explicit app-to-native signing boundary, verified intents/deep links, and strict exported-component settings.
- Protect against overlay/tapjacking and clipboard substitution; require transaction confirmation on a trusted app screen.

### iOS
- Store key-encryption material in Keychain with device-only accessibility where appropriate.
- Use Secure Enclave only for key types and signing algorithms actually supported by the selected design; do not claim Secure Enclave protects Ed25519 unless the exact implementation is validated.
- Exclude sensitive wallet material from unintended iCloud/device backups and diagnostics.
- Validate universal links, app-bound domains, and transaction handoff; require explicit Face ID/Touch ID/device-passcode authorization for sensitive actions.

## 5. Integration API contract / Hợp đồng API tích hợp

The API is a public-chain data and transaction-relay interface, not a custodial wallet API. Use HTTPS, strict schemas, request size limits, authentication for user-specific services, rate limits, idempotency, and structured redacted logs.

| Method | Endpoint | Purpose / Mục đích |
|---|---|---|
| GET | `/api/v1/chain/status` | chain ID, node health, finalized height |
| GET | `/api/v1/chain/params` | address format, fee policy, protocol versions |
| GET | `/api/v1/accounts/{address}` | confirmed balance and nonce |
| GET | `/api/v1/accounts/{address}/transactions` | public transaction list, pagination |
| POST | `/api/v1/transactions/estimate-fee` | estimate fee; no signing |
| POST | `/api/v1/transactions/broadcast` | submit signed transaction only |
| GET | `/api/v1/transactions/{txid}` | status, block, confirmations/finality |
| GET | `/api/v1/names/{name}` | resolve FLY Name |
| POST | `/api/v1/names/registration-quote` | quote registration operation |
| POST | `/api/v1/names/transactions` | relay owner-signed name operation |
| GET | `/api/v1/validators` | validator and finality information |

### API rules / Quy tắc API
- `POST /transactions/broadcast` accepts a signed, canonical transaction envelope; it must never accept a seed phrase, private key, raw signing key, passphrase, or unlocked keystore.
- The server validates schema, chain ID, size, signature, replay/nonce conditions, and rate limits before relay; consensus nodes remain the final validation authority.
- Use idempotency keys for safe client retries, but never treat an idempotency key as authorization.
- Return stable error codes: `INVALID_NETWORK`, `INVALID_ADDRESS`, `INVALID_SIGNATURE`, `NONCE_MISMATCH`, `INSUFFICIENT_BALANCE`, `FEE_TOO_LOW`, `RATE_LIMITED`, `NODE_UNAVAILABLE`.
- All amount values use integer base units as decimal strings. Never use floating-point values for balances, fees, or amounts.
- Every response includes `api_version`, `chain_id`, and a request/correlation ID. Include finality status separately from mempool acceptance.
- CORS must allow only explicitly configured Flysmart origins. CORS is not authentication.
- Do not log full wallet addresses unless operationally necessary; never log secrets or full signed payloads by default.

### Example transaction envelope / Ví dụ phong bì giao dịch

```json
{
  "api_version": "1",
  "chain_id": "fly-test-1",
  "signed_transaction": "<base64 canonical signed transaction>",
  "idempotency_key": "<random per-operation key>"
}
```

This is a shape proposal only. The exact binary/canonical encoding and signature domain must be defined by the FLY protocol before implementation. Never accept arbitrary client JSON as consensus signing bytes.

## 6. Website and mobile user journeys / Luồng người dùng

1. User signs in to Flysmart Global using the identity service.
2. User selects **Create FLY Wallet** or **Connect Existing Wallet**.
3. Wallet client generates/restores the wallet locally and displays the recovery ceremony. The identity service receives only the public address and an optional user-approved association proof.
4. User confirms backup completion; app must not upload the phrase or private key.
5. Wallet dashboard reads confirmed balance and transaction history from the gateway.
6. For sending, user selects recipient, resolves FLY Name, checks exact address, enters amount, reviews fee and network, and approves local signing.
7. Client broadcasts the signed transaction and tracks mempool, included, and finalized states separately.
8. User can disconnect wallet from the Flysmart profile without deleting or transferring the on-chain wallet.

Never equate Flysmart account recovery with wallet recovery. Losing the Flysmart password must not grant wallet access; losing wallet recovery material must not be recoverable by support staff.

## 7. Security controls / Kiểm soát bảo mật

- **Network separation:** distinct chain IDs, RPC origins, genesis hashes, and wallet badges for local/dev/testnet/mainnet. Mainnet disabled until explicit approval.
- **Transaction safety:** strict address parsing, integer arithmetic, checked overflow, nonce validation, chain/domain separation, replay protection, signature verification, and deterministic fee rules.
- **Key custody:** local generation/signing; native secure storage; encrypted backup; memory zeroization where feasible; no secrets in telemetry; no server-side signing.
- **Web defense:** CSP, Trusted Types, dependency review, phishing-resistant origin binding, anti-clickjacking, no third-party scripts on signing pages.
- **Mobile defense:** Keystore/Keychain, biometric/device auth, root/jailbreak risk signaling, overlay/tapjacking defense, deep-link validation, backup exclusion.
- **API defense:** TLS, authn/authz, rate limiting, DDoS protection, schema validation, bounded request sizes, idempotency, redacted audit logs, key rotation, and least-privilege service accounts.
- **Privacy:** do not expose user profile ↔ address mappings publicly by default; no wallet addresses or transaction details in analytics; explain public-chain metadata honestly.
- **Recovery:** tested backup/restore, device-loss flow, migration, versioned keystore upgrade, and incident response.
- **Supply chain:** locked dependencies, SBOM, reproducible builds, signed release artifacts, secret scanning, dependency vulnerability checks, and independent review.

No design can guarantee perfect security. Security claims must be limited to tested controls and independent review findings.

## 8. Identity and Rewards separation / Tách biệt danh tính và Rewards

- Flysmart account ID is an off-chain identity identifier, not a wallet address and not a signing credential.
- FLY Rewards points remain a separate off-chain loyalty ledger unless a future, approved conversion specification says otherwise.
- Do not represent reward points as FLY coin or promise a conversion rate.
- Any future rewards-to-chain campaign requires fraud controls, accounting reconciliation, user consent, legal review, and explicit testnet/mainnet environment separation.

## 9. Implementation phases / Các giai đoạn triển khai

### Phase 0 — Standards freeze
- Freeze chain ID/network registry, address format, transaction serialization, signing domain, nonce/fee semantics, and error taxonomy.
- Review the existing `fly-wallet-core` API and write cross-platform compatibility vectors.
- Define the threat model and privacy scope. Current transparent Ed25519 transactions must not be advertised as shielded.

### Phase 1 — SDK and gateway
- Implement typed API client, network allowlist, strict schemas, RPC gateway, and read-only account/transaction methods.
- Add contract tests, malformed-input tests, rate-limit tests, and API authorization tests.
- Add no-key-handling rule tests and secret scanning.

### Phase 2 — Web wallet
- Build connect/create/import UX and isolated signing boundary.
- Implement transaction review, local signing, broadcast, and status tracking.
- Complete browser threat-model and penetration tests before public exposure.

### Phase 3 — Android and iOS
- Add native secure-storage adapters and device-auth gates.
- Integrate shared Rust wallet core through reviewed FFI.
- Add recovery, migration, deep-link, QR, device-loss, and accessibility tests.
- Perform platform-specific security testing and reproducible release builds.

### Phase 4 — Testnet end-to-end
- Run independent nodes and gateway in testnet.
- Verify create/restore, send/receive, nonce/replay, wrong-chain rejection, network outage, restart, and finality tracking.
- Verify website, Android, and iOS produce byte-identical canonical transactions and matching signatures/verification results for shared test vectors.
- Publish test evidence and open findings.

### Phase 5 — Independent review and release approval
- Commission independent wallet, API, node, mobile, and web security review.
- Fix and retest Critical/High findings; document accepted residual risks.
- Mainnet remains disabled until formal product, engineering, security, and legal/compliance approval.

## 10. Acceptance checklist / Danh sách nghiệm thu

- [ ] One documented and versioned FLY wallet/address/transaction standard.
- [ ] Web, Android, and iOS use the same reviewed signing core and cross-platform test vectors.
- [ ] Seed phrase/private key never leaves the device; automated tests and traffic inspection confirm this.
- [ ] Browser wallet does not store plaintext secrets in web storage or expose signing to untrusted origins.
- [ ] Native Android Keystore and iOS Keychain integration verified on supported devices.
- [ ] Recovery and migration tested on clean devices.
- [ ] Testnet-only network allowlist and explicit mainnet kill switch verified.
- [ ] Balance, nonce, fee, broadcast, transaction status, and finality API contract tests pass.
- [ ] FLY Name resolution displays and verifies the underlying address.
- [ ] Website/mobile end-to-end send and receive succeed on multi-node testnet.
- [ ] No secrets in server logs, telemetry, analytics, crash reports, backups, or support systems.
- [ ] CI passes on the exact candidate commit; fuzz, integration, mobile, web, and API security results are attached.
- [ ] Independent audit findings and residual risks are published before real-value use.

## 11. Current repository reality / Tình trạng thực tế của repository

The current repository contains a Rust `fly-wallet-core` prototype with local encrypted keystore support and chain-bound Ed25519 signing. It is not a published web wallet, Android app, iOS app, or integrated Flysmart Global product. Native Android Keystore/iOS Keychain integration, mnemonic recovery, FFI, web isolation, API gateway, and end-to-end application integration remain implementation work. The current prototype uses transparent transactions; it does not provide shielded transaction privacy.

Kho mã nguồn hiện có prototype Rust `fly-wallet-core` với keystore mã hóa cục bộ và ký Ed25519 gắn với chain ID. Đây chưa phải ví web, ứng dụng Android/iOS đã phát hành hoặc sản phẩm Flysmart Global đã tích hợp. Tích hợp Android Keystore/iOS Keychain, khôi phục mnemonic, FFI, cô lập web, API gateway và tích hợp end-to-end vẫn là công việc cần triển khai. Prototype hiện tại dùng giao dịch minh bạch, chưa cung cấp quyền riêng tư giao dịch dạng shielded.

**Release rule / Quy tắc phát hành:** This blueprint is a build plan, not proof of completion. Do not accept real funds or enable Mainnet until all applicable acceptance checks pass and independent review/approval is recorded.
