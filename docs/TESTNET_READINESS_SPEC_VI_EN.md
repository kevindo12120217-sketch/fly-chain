# FLY Chain — Yêu cầu sẵn sàng Testnet / Testnet Readiness Requirements

**Trạng thái / Status:** Engineering acceptance specification — NOT an implementation or audit-completion claim.  
**Phạm vi / Scope:** Independent FLY Chain testnet and future Flysmart Global App integration.  
**Môi trường / Environment:** Testnet and sandbox only until separate written approval.

## Nguyên tắc an toàn / Safety principles

- Không đánh dấu FLY Chain hoàn tất chỉ vì mã nguồn build thành công. Việc nghiệm thu cần bằng chứng chạy thực tế, kiểm thử, audit và phục hồi dữ liệu.
- Build success alone does not mean FLY Chain is complete. Acceptance requires evidence from real operation, testing, security review, and data recovery.
- Không triển khai Mainnet, không nhận/gửi tài sản thật, không cung cấp dịch vụ lưu ký và không bật mint/redeem FLYUSD trong phạm vi này.
- No Mainnet deployment, real-asset deposits or transfers, custody service, or FLYUSD mint/redeem is permitted in this scope.
- Không tự ý chốt tổng cung, lịch phát hành, staking hoặc reward trước khi thiết kế kinh tế token và consensus được phê duyệt.
- Do not finalize supply, issuance, staking, or rewards before token economics and consensus design are approved.
- Mọi mục nghiệm thu phải liên kết tới commit, CI run, test output, cấu hình môi trường và bằng chứng có thể tái lập.
- Every acceptance item must link to a commit, CI run, test output, environment configuration, and reproducible evidence.

## 1. Blockchain Core

### Tiếng Việt
- Hoàn thiện node lifecycle, networking, peer discovery, peer scoring/limits và đồng bộ blockchain.
- Hoàn thiện consensus, validator lifecycle, quorum, fork choice và finality; xác định rõ các giả định an toàn và mô hình lỗi.
- Hoàn thiện transaction validation, block validation, state transition, state root và xử lý giao dịch trùng/replay.
- Kiểm tra restart, resync, crash consistency, snapshot restore và phục hồi sau mất kết nối.
- Chứng minh nhiều node độc lập có thể tham gia testnet, đồng bộ cùng chain và xử lý node khởi động lại.

### English
- Complete node lifecycle, networking, peer discovery, peer scoring/limits, and blockchain synchronization.
- Complete consensus, validator lifecycle, quorum, fork choice, and finality; document safety assumptions and the fault model.
- Complete transaction validation, block validation, state transitions, state roots, and duplicate/replay handling.
- Test restart, resynchronization, crash consistency, snapshot restoration, and recovery after connectivity loss.
- Demonstrate that multiple independently operated nodes can join the testnet, converge on the same chain, and recover after restart.

## 2. FLY Native Coin

### Tiếng Việt
- FLY là native coin duy nhất của FLY Chain; không tạo token gốc cạnh tranh trong core.
- Hỗ trợ chuyển FLY, truy vấn số dư, nonce/replay protection và tính phí giao dịch.
- Chỉ thiết kế/bật staking và validator rewards nếu phù hợp với consensus đã được kiểm chứng; phải có test kinh tế và chống thao túng.
- Thiết kế giới hạn cung và cơ chế phát hành minh bạch, có thể kiểm chứng on-chain.
- Chưa chốt tổng cung hoặc bật phát hành Mainnet cho đến khi tokenomics được phê duyệt bằng văn bản.
- Testnet coin phải được ghi rõ là tài sản thử nghiệm, không có giá trị quy đổi hoặc cam kết giá trị.

### English
- FLY is the sole native coin of FLY Chain; the core must not introduce a competing native asset.
- Support FLY transfers, balance queries, nonce/replay protection, and transaction fees.
- Design/enable staking and validator rewards only if justified by verified consensus, with economic and manipulation-resistance tests.
- Design a transparent, on-chain-verifiable supply cap and issuance mechanism.
- Do not finalize total supply or enable Mainnet issuance until tokenomics receive written approval.
- Testnet coins must be clearly identified as experimental and carry no redemption value or value guarantee.

## 3. FLY Name

### Tiếng Việt
- Xây dựng name registry cho định danh như `kevin.fly`.
- Hỗ trợ đăng ký, tra cứu, cập nhật bản ghi và chuyển quyền sở hữu.
- Bảo đảm tính duy nhất theo quy tắc chuẩn hóa tên; kiểm tra Unicode/confusable, spoofing, hết hạn và tranh chấp.
- Quyền thay đổi/chuyển tên phải được xác thực bằng chữ ký của chủ sở hữu hiện tại; có cơ chế khôi phục/quản trị minh bạch.
- Thiết kế miễn phí đăng ký cơ bản giai đoạn đầu; mọi giới hạn/chính sách phải công khai.

### English
- Build a name registry for wallet identities such as `kevin.fly`.
- Support registration, lookup, record updates, and ownership transfer.
- Enforce uniqueness using canonicalization rules; address Unicode/confusable characters, spoofing, expiry, and disputes.
- Name updates/transfers must be authorized by the current owner's signature, with transparent recovery/governance procedures.
- Plan for free basic registration initially; publish all limits and policies.

## 4. FLYUSD

### Tiếng Việt
- Chỉ chuẩn bị kiến trúc kỹ thuật và sandbox; không phát hành token đại diện tiền thật.
- Không quảng cáo là stablecoin được bảo chứng khi chưa có dự trữ được xác minh, pháp nhân phát hành, quyền đòi tài sản và kiểm toán độc lập.
- Không mint/redeem, nhận tiền pháp định hoặc nhận tài sản thật trong Testnet.
- Sandbox phải dùng dữ liệu/tài sản giả lập, có nhãn rõ ràng và không thể nhầm với sản phẩm thật.

### English
- Prepare technical architecture and a sandbox only; do not issue a token representing real money.
- Do not market it as a reserve-backed stablecoin without verified reserves, a legal issuer, enforceable redemption rights, and an independent audit.
- No mint/redeem, fiat intake, or real-asset deposits are allowed on Testnet.
- The sandbox must use simulated data/assets, be clearly labeled, and be impossible to confuse with a live product.

## 5. Wallet and Explorer

### Tiếng Việt
- Hoàn thiện ví FLY cho Android, iOS và giao diện web phù hợp.
- Private key/seed phrase phải được tạo, lưu, ký và khôi phục ở phía client; không gửi về backend, analytics, crash logs hoặc telemetry.
- Dùng Android Keystore và iOS Keychain/Secure Enclave khi phù hợp; mã hóa backup và kiểm tra quy trình khôi phục.
- Cung cấp cảnh báo phishing, xác nhận địa chỉ/người nhận, bảo vệ clipboard và kiểm tra giao dịch trước khi ký.
- Explorer hiển thị block, transaction, validator, trạng thái finality và địa chỉ/số dư công khai; không làm lộ dữ liệu nhạy cảm.

### English
- Complete the FLY wallet for Android, iOS, and an appropriate web interface.
- Private keys/seed phrases must be generated, stored, used for signing, and recovered client-side; never send them to the backend, analytics, crash logs, or telemetry.
- Use Android Keystore and iOS Keychain/Secure Enclave where appropriate; encrypt backups and test recovery.
- Provide phishing warnings, recipient/address confirmation, clipboard protections, and pre-sign transaction review.
- The Explorer must display blocks, transactions, validators, finality status, and public address/balance data without exposing sensitive information.

## 6. Security and Audit

### Tiếng Việt
- Rà soát logic, trust boundaries, phân quyền, xác thực, quản lý khóa, cấu hình và dependency/supply chain.
- Kiểm thử replay, double-spend, nonce sai, chữ ký sai, giao dịch không hợp lệ, block sai, equivocation và lỗi đồng thuận.
- Kiểm thử mTLS, xác thực danh tính validator/peer, timeout, rate limiting, DoS/resource exhaustion, API authorization, logging và monitoring.
- Kiểm tra backup, restore, snapshot integrity, key rotation, incident response và khả năng rollback an toàn.
- Chạy unit, integration, end-to-end, property-based, fuzz, regression và security tests; lưu lại seed/corpus và kết quả.
- Lập báo cáo findings theo Critical/High/Medium/Low/Informational, gồm tác động, điều kiện khai thác, bằng chứng, chủ sở hữu, commit khắc phục và retest.
- Các giới hạn chưa thể giải quyết bằng phần mềm (ví dụ rollback dữ liệu ký validator trên thiết bị lưu trữ không có monotonic hardware/remote witness) phải được ghi rõ là risk/blocker, không được tuyên bố đã khắc phục.

### English
- Review logic, trust boundaries, authorization, authentication, key management, configuration, and dependency/supply-chain security.
- Test replay, double-spend, invalid nonces/signatures/transactions/blocks, equivocation, and consensus failures.
- Test mTLS, validator/peer identity, timeouts, rate limiting, DoS/resource exhaustion, API authorization, logging, and monitoring.
- Verify backup, restore, snapshot integrity, key rotation, incident response, and safe rollback procedures.
- Run unit, integration, end-to-end, property-based, fuzz, regression, and security tests; retain seeds/corpora and results.
- Publish findings rated Critical/High/Medium/Low/Informational with impact, exploit conditions, evidence, owner, remediation commit, and retest.
- Any risk not solvable by software alone (for example, rollback of validator signing state on storage without monotonic hardware or a remote witness) must remain explicitly documented as a risk/blocker, not marked fixed.

## 7. Flysmart Global Integration

### Tiếng Việt
- Xây dựng API có versioning, authentication, authorization, rate limiting, idempotency và audit logging.
- Tách biệt danh tính/dữ liệu người dùng, điểm FLY Rewards và tài sản on-chain; không tự động quy đổi Rewards thành FLY.
- Giai đoạn đầu chỉ cho phép testnet faucet và giao dịch testnet; không thanh toán tiền thật, không nạp/rút tiền thật.
- Định nghĩa rõ API boundary, quyền truy cập, dữ liệu tối thiểu và chính sách bảo vệ dữ liệu.

### English
- Build versioned APIs with authentication, authorization, rate limiting, idempotency, and audit logging.
- Separate user identity/data, FLY Rewards points, and on-chain assets; do not automatically convert Rewards into FLY.
- Initially allow only testnet faucet and testnet transactions; no real-money payments, deposits, or withdrawals.
- Clearly define API boundaries, access rights, data minimization, and data-protection policies.

## 8. Acceptance deliverables / Hồ sơ nghiệm thu

| # | Tiếng Việt | English |
|---|---|---|
| 1 | Mã nguồn, branch và commit GitHub có thể truy xuất | Traceable source code, branch, and GitHub commits |
| 2 | Hướng dẫn cài đặt/chạy node từ môi trường sạch | Clean-environment node installation and runbook |
| 3 | Testnet nhiều node độc lập, có log đồng bộ và finality | Multi-node independent testnet with sync and finality logs |
| 4 | Ví testnet gửi/nhận FLY thành công, có transaction IDs | Successful testnet FLY send/receive with transaction IDs |
| 5 | FLY Name đăng ký/tra cứu/cập nhật/chuyển quyền thành công | Successful FLY Name register/lookup/update/transfer |
| 6 | Explorer đọc block/transaction/validator/address | Explorer reads blocks/transactions/validators/addresses |
| 7 | CI xanh trên commit nghiệm thu và báo cáo test đầy đủ | Green CI on the acceptance commit and complete test report |
| 8 | Security audit report và danh sách lỗi còn tồn tại | Security audit report and open-findings register |
| 9 | Tài liệu triển khai, backup, restore và incident response | Deployment, backup, restore, and incident-response documentation |

## 9. Release gates / Cổng phát hành

### Gate A — Core correctness
- Consensus safety/liveness assumptions documented and tested.
- Transaction/block/state invariants covered by tests.
- No unresolved Critical/High findings in the accepted scope.

### Gate B — Multi-node testnet
- At least three independently started nodes (or a documented justified topology) connect, synchronize, restart, and converge.
- Evidence includes node configs, logs, block heights/hashes, finality proofs, and reproducible commands.
- Network partition/rejoin and faulty-peer cases are exercised.

### Gate C — Wallet, Name, Explorer
- Testnet send/receive, wallet recovery, name lifecycle, and explorer queries pass end-to-end.
- No private key or seed phrase appears in server requests, logs, telemetry, or crash reports.

### Gate D — Security and operations
- CI passes on the exact release candidate commit.
- Fuzz/property/integration/security tests have recorded outcomes.
- Backup/restore drill and incident-response tabletop or exercise are documented.
- External independent security review is completed before any production-value use.

### Gate E — Approval
- Product, engineering, security, and legal/compliance owners sign off on scope and residual risks.
- Mainnet and real-asset functionality remain disabled unless separately approved.

## 10. Current known blockers / Rủi ro đã biết

The following items must not be treated as complete without new evidence:
- Full BFT consensus integration (proposal/vote/locking/view-change/validator-set lifecycle and end-to-end finality).
- Protection against local rollback of validator anti-double-sign state where no trusted monotonic storage/remote witness exists.
- Production-grade mobile key custody using native platform secure storage and verified recovery.
- Independently authenticated FLYUSD reserve/issuer/redemption design; no real FLYUSD issuance is in scope.
- Real multi-node mTLS synchronization/restart and adversarial network test evidence.
- FLY Name lifecycle and Explorer end-to-end implementation/evidence.
- Independent external security audit.

## 11. Evidence register / Sổ bằng chứng

For each test or finding, record:
- Requirement ID and test/finding ID.
- Repository, branch, exact commit SHA, and CI run URL/status.
- Environment and exact commands/configuration.
- Expected result and observed result.
- Logs/artifacts with secrets removed.
- Finding severity, remediation commit, retest result, and residual risk.
- Reviewer and approval date.

**Acceptance statement / Tuyên bố nghiệm thu:** FLY Chain is Testnet Ready only after all applicable release gates pass with reproducible evidence and the required owners approve the residual risks. A successful build or unit-test suite alone is insufficient. Mainnet, real-asset custody, real payments, and FLYUSD mint/redeem remain prohibited until separately approved.
