# FLY Chain Dual-Network Customer Launch Plan (VI/EN)

**Status:** Implementation plan and release gates. This document is not a declaration that Testnet or Mainnet is live, audited, or production-ready.

## 1. Product objective

Deliver a smooth, unified FLY ecosystem for customers across the Flysmart Global website, Android, and iOS:

- Public customer Testnet for safe, clearly-labelled trial use.
- A separately configured Mainnet built in parallel and released only after independent security, consensus, operations, and legal/compliance gates pass.
- One wallet experience with explicit network identity, safe network switching, balance, receive, send, fee preview, transaction history, FLY Name, and explorer links.
- Account identity and wallet key custody remain separate. Backend services must never receive seed phrases, private keys, or wallet unlock passphrases.
- Testnet assets are valueless test units and must never be represented as redeemable or transferable to Mainnet.

## 2. Network separation (mandatory)

Testnet and Mainnet must have distinct:

- Chain IDs, genesis files, validator sets, peer networks, RPC/API endpoints, database/storage namespaces, telemetry labels, faucet policies, and explorer environments.
- Wallet signing domains and transaction replay-protection rules.
- Token supply, treasury, fee, and upgrade governance configurations.
- Deployment credentials, secrets, access policies, and release pipelines.

The wallet must display a persistent network label and warning before signing. A transaction created for one chain must be rejected by another chain. Mainnet endpoints must not be selectable in customer builds until the Mainnet release gate is approved.

## 3. Customer Testnet launch scope

### Required customer journeys

1. Install/open wallet and see a clear Testnet badge.
2. Create or import a wallet using supported recovery flows; verify backup and recovery before funding.
3. Receive test FLY from a rate-limited faucet with abuse protection.
4. View balance and transaction status with clear pending/confirmed/failed states.
5. Estimate fees, review recipient/network/amount, sign locally, and broadcast a signed transaction.
6. View transaction history and open the matching Testnet explorer record.
7. Resolve a FLY Name only when name registration/resolution is actually implemented and verified.
8. Report a problem without exposing secrets; support diagnostics must redact addresses where appropriate and never collect keys or recovery phrases.

### Testnet service readiness

- Reproducible genesis and documented validator bootstrap.
- Multiple independently operated validators/nodes and tested peer discovery.
- Health checks, metrics, structured logs, alerting, backups, restore drills, and incident runbooks.
- Rate-limited faucet; no faucet access to Mainnet.
- API gateway with TLS, authentication/rate limits for sensitive endpoints, strict input validation, request IDs, and abuse monitoring.
- Explorer/indexer consistency checks against node state.
- Load, soak, restart, partition, resynchronization, and adversarial P2P/TLS tests.
- Customer beta support process, feedback collection, status page, and rollback/disable procedures.

## 4. Mainnet release gates

Mainnet is a separate production release, not a rename or copy of Testnet.

### Gate M0 — Protocol and economics
- Freeze chain ID, genesis, supply rules, decimal/base-unit representation, fee policy, validator policy, upgrade rules, and governance.
- Publish reproducible genesis artifacts and verify all independent operators derive identical genesis hashes.
- Review token issuance, treasury, allocations, and privileged operations.

### Gate M1 — Consensus and safety
- Complete and adversarially test the actual BFT proposal/vote/locking/view-change/validator-set lifecycle, or explicitly adopt and independently validate a mature consensus implementation.
- Demonstrate quorum safety, liveness under defined fault assumptions, equivocation handling, validator rotation, and safe restart/recovery.
- Do not describe static certificate checks as a complete BFT consensus implementation.

### Gate M2 — Security
- Close all critical/high findings or document a formally approved, narrowly-scoped exception with compensating controls.
- Independent protocol, wallet, cryptography, infrastructure, and application security audits.
- Fuzzing, property tests, differential tests, dependency and supply-chain review, penetration tests, and reproducible build verification.
- Verify anti-double-sign protection and its rollback threat model; local disk-only state is not sufficient against all rollback attacks.
- Verify snapshot authenticity, state-root validation, TLS identity lifecycle, key rotation, backup security, and incident response.

### Gate M3 — Operations and resilience
- Production validator diversity and operational independence.
- Monitoring, paging, DDoS controls, capacity/load tests, backup and disaster recovery exercises.
- Documented emergency pause/containment authority, key compromise response, upgrade/rollback policy, and public incident communications.
- Staged rollout and rehearsed genesis ceremony with independently verified artifacts.

### Gate M4 — Wallet and customer readiness
- Native Android/iOS key protection implemented and reviewed; platform claims must match actual cryptographic support.
- Web signing threat model reviewed; no plaintext secrets in browser storage or backend.
- Recovery, transaction simulation/fee display, phishing protections, network switching, accessibility, localization, and support flows tested.
- App signing, release provenance, store review, privacy policy, terms, and customer disclosures completed.

### Gate M5 — Legal, financial, and launch approval
- Obtain jurisdiction-specific legal/compliance review for token distribution, customer access, payments, custody implications, stablecoin activity, and consumer disclosures.
- No FLYUSD issuance/redemption or reserve claims until backing, custody, redemption, attestations/audit, and legal approvals are independently established.
- Written launch approval by accountable project/security/operations owners.

## 5. Wallet and platform architecture

- Shared Rust wallet core remains the source of transaction encoding, signing rules, chain binding, and validation.
- Stabilize a narrow versioned API before introducing FFI.
- Implement and test platform adapters: Android native secure storage, iOS Keychain and supported secure hardware, and a web signing boundary with a documented browser threat model.
- Gateway accepts only validated signed transactions and public query requests; never private keys, seed phrases, or passphrases.
- Use integer base-unit decimal strings in APIs; never floating-point token amounts.
- Keep Flysmart account identity, FLY Rewards points, on-chain FLY, and any future FLYUSD liabilities separate in data models and UI.

## 6. Customer experience and release sequencing

1. Engineering/dev network: internal tests only.
2. Public Testnet: limited beta, test-only assets, clear warnings, faucet controls, feedback and monitoring.
3. Testnet hardening: fix beta findings, repeat regression and load tests, publish readiness evidence.
4. Mainnet candidate: separate genesis and validator rehearsal; no customer value until all Mainnet gates pass.
5. Mainnet staged launch: small controlled rollout, monitoring and incident response, then broader availability only after stability criteria are met.

Network switching must never silently move funds or imply that Testnet balances carry over to Mainnet.

## 7. Current implementation reality and known blockers

The repository currently contains a Rust chain core and a wallet-core prototype plus architecture/readiness documents. The wallet prototype is not a complete customer wallet or a platform-integrated audited signer. Existing audit notes identify open work around full BFT integration, anti-double-sign rollback resistance, snapshot authenticity, TLS lifecycle/DoS validation, and independent review. These must be resolved and evidenced before Mainnet.

This plan does not claim that a customer Testnet, Mainnet, public faucet, explorer, gateway, website integration, or Android/iOS apps currently exist. Proposed architecture paths are not treated as implemented components.

## 8. Evidence required for every release

For each gate, retain:
- exact commit SHA and build provenance;
- CI run URL and complete test results;
- test vectors and reproducible commands;
- audit findings with severity, owner, remediation commit, and retest evidence;
- deployment/genesis hashes and validator inventory;
- operational drill records and monitoring evidence;
- signed approval record.

A green CI run alone is not a security audit or a Mainnet approval.

---

# Kế hoạch ra mắt hai mạng FLY Chain (Tiếng Việt)

**Trạng thái:** Kế hoạch triển khai và điều kiện phát hành. Tài liệu này không khẳng định Testnet hay Mainnet đã hoạt động, đã được kiểm toán hoặc sẵn sàng production.

## 1. Mục tiêu

Xây dựng trải nghiệm FLY thống nhất cho khách hàng trên website Flysmart Global, Android và iPhone:

- Testnet công khai để khách hàng dùng thử an toàn, có nhãn phân biệt rõ.
- Mainnet được phát triển song song nhưng chỉ phát hành sau khi vượt qua kiểm định độc lập về bảo mật, đồng thuận, vận hành và pháp lý.
- Ví có tạo/khôi phục/kết nối, số dư, nhận/gửi, ước tính phí, lịch sử giao dịch, FLY Name và liên kết Explorer.
- Tài khoản Flysmart và khóa ví tách biệt. Máy chủ không được nhận seed phrase, private key hoặc mật khẩu mở ví.
- FLY Testnet chỉ là đơn vị thử nghiệm không có giá trị; không được quảng bá như tài sản có thể quy đổi hoặc chuyển sang Mainnet.

## 2. Tách biệt Testnet và Mainnet (bắt buộc)

Hai mạng phải có chain ID, genesis, validator set, mạng peer, RPC/API, vùng lưu trữ, telemetry, chính sách faucet, Explorer, khóa triển khai, secrets và pipeline phát hành riêng biệt.

Ví phải luôn hiển thị mạng đang dùng và cảnh báo trước khi ký. Giao dịch của mạng này phải bị mạng kia từ chối. Bản build dành cho khách hàng không được bật lựa chọn Mainnet trước khi cổng phát hành Mainnet được phê duyệt.

## 3. Phạm vi Testnet khách hàng

Khách hàng cần hoàn thành được các luồng: tạo/khôi phục ví; nhận FLY thử nghiệm qua faucet có giới hạn; xem số dư; ước tính phí; xác nhận người nhận, mạng và số tiền; ký cục bộ; broadcast giao dịch đã ký; xem trạng thái pending/confirmed/failed; xem lịch sử và mở giao dịch trên Testnet Explorer. FLY Name chỉ được hiển thị như chức năng hoạt động khi đăng ký và phân giải tên đã được triển khai, kiểm thử thực tế.

Hạ tầng Testnet cần genesis tái lập, nhiều node/validator, giám sát, cảnh báo, backup/restore, faucet chống lạm dụng, gateway có TLS và giới hạn truy cập, kiểm tra nhất quán Explorer/indexer, kiểm thử tải/soak/restart/partition/resync, quy trình hỗ trợ khách hàng và xử lý sự cố.

## 4. Cổng phát hành Mainnet

- **M0 — Giao thức và kinh tế:** chốt chain ID, genesis, nguồn cung, phí, validator, governance, nâng cấp và kiểm tra genesis độc lập.
- **M1 — Đồng thuận:** hoàn thiện và kiểm thử đối kháng vòng đời BFT thực tế (proposal, vote, locking, view-change, validator set), hoặc lựa chọn triển khai đồng thuận trưởng thành đã được thẩm định độc lập. Kiểm tra safety/liveness, equivocation, luân chuyển validator và khôi phục.
- **M2 — Bảo mật:** xử lý các lỗi critical/high; audit độc lập protocol, wallet, cryptography, hạ tầng và ứng dụng; fuzz/property/differential tests; kiểm tra dependency/supply-chain; penetration test; kiểm tra anti-double-sign, snapshot authenticity, TLS, key rotation và incident response.
- **M3 — Vận hành:** validator độc lập, monitoring/paging, chống DDoS, kiểm thử tải, backup/DR, diễn tập khẩn cấp, chính sách nâng cấp/rollback và quy trình genesis.
- **M4 — Ví và khách hàng:** tích hợp bảo vệ khóa native Android/iOS đúng với khả năng thực tế của nền tảng; rà soát web signing; kiểm tra recovery, phí, chống phishing, chuyển mạng, accessibility, localization, hỗ trợ và phát hành app.
- **M5 — Pháp lý và phê duyệt:** rà soát pháp lý theo khu vực đối với phân phối token, thanh toán, custody, stablecoin, bảo vệ người tiêu dùng và công bố thông tin. Không phát hành/đổi FLYUSD hoặc tuyên bố dự trữ cho đến khi tài sản bảo chứng, custody, redemption, xác nhận độc lập và phê duyệt pháp lý được thiết lập.

## 5. Kiến trúc ví

Dùng Rust wallet core chung cho logic giao dịch, ký, chain binding và kiểm tra. Ổn định API có phiên bản trước khi làm FFI. Xây adapter native Android/iOS và ranh giới ký web theo threat model. Gateway chỉ nhận giao dịch đã ký hợp lệ và truy vấn dữ liệu công khai, tuyệt đối không nhận khóa riêng/seed phrase/mật khẩu ví. API dùng chuỗi số nguyên theo base unit, không dùng floating point. Tách dữ liệu tài khoản Flysmart, điểm thưởng FLY Rewards, FLY on-chain và nghĩa vụ FLYUSD tương lai.

## 6. Trình tự ra mắt

1. Mạng dev nội bộ.
2. Public Testnet beta có cảnh báo, faucet giới hạn, monitoring và kênh phản hồi.
3. Khắc phục phát hiện beta, chạy lại regression/load tests và công bố bằng chứng readiness.
4. Mainnet candidate với genesis riêng và diễn tập validator; chưa đưa tài sản khách hàng vào trước khi mọi cổng Mainnet đạt.
5. Mainnet rollout theo từng giai đoạn, theo dõi ổn định trước khi mở rộng.

Chuyển mạng không được tự động di chuyển số dư hoặc khiến khách hàng hiểu rằng FLY Testnet có thể chuyển thành FLY Mainnet.

## 7. Thực trạng và điểm còn thiếu

Repository hiện có chain core Rust, wallet-core prototype và tài liệu kiến trúc/readiness. Wallet prototype chưa phải ví khách hàng hoàn chỉnh, chưa tích hợp nền tảng và chưa được audit độc lập. Các hạng mục còn mở được ghi nhận gồm tích hợp BFT đầy đủ, chống rollback cho anti-double-sign, xác thực snapshot, vòng đời TLS/kiểm thử DoS và review độc lập.

Tài liệu này không tuyên bố rằng Testnet khách hàng, Mainnet, faucet công khai, Explorer, gateway, website hoặc ứng dụng Android/iOS đã tồn tại. Đường dẫn kiến trúc đề xuất không được coi là code đã triển khai.

## 8. Bằng chứng phát hành

Mỗi cổng phải có commit SHA, provenance build, URL CI và kết quả test, test vectors/lệnh tái lập, hồ sơ audit và retest, hash genesis/deployment, danh sách validator, biên bản diễn tập vận hành và phê duyệt có trách nhiệm. CI xanh không đồng nghĩa với audit bảo mật hoặc phê duyệt Mainnet.
