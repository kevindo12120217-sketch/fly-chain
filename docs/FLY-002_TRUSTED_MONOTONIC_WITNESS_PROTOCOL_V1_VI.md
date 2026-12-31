# FLY-002 — Đặc tả giao thức Trusted Monotonic Witness (bản thiết kế, chưa triển khai)

Ngày: 2026-12-31  
Trạng thái: **DESIGN ONLY — NOT IMPLEMENTED — NOT APPROVED FOR PRODUCTION**  
Phạm vi: chống rollback trạng thái chống double-sign của validator khi snapshot/clone/restore ổ đĩa cục bộ.

## 1. Mục tiêu và ranh giới bảo mật

Journal cục bộ hiện xác thực chữ ký và thứ tự vote nhưng chấp nhận một snapshot cũ hợp lệ. Witness phải cung cấp điểm neo freshness nằm ngoài miền rollback của validator. Mọi chữ ký consensus phải bị chặn nếu witness không xác nhận được chuyển trạng thái an toàn.

Witness không thay thế BFT consensus, không tự quyết định vote hợp lệ về mặt consensus, không bảo vệ khóa ký nếu host đã bị chiếm quyền, và không chứng minh validator-set/round-lock logic đầy đủ. Cần kiểm toán riêng các bất biến proposal/prevote/precommit/locking/view-change.

## 2. Trust boundary và điều kiện bắt buộc

1. Witness chạy trong miền quản trị và lưu trữ độc lập với validator host, journal, backup và snapshot.
2. Witness cung cấp giao dịch linearizable, durable và atomic compare-and-advance. Nhiều replica chỉ được dùng nếu có consensus/quorum và chống rollback của chính witness.
3. Validator xác thực witness bằng trust root provisioned ngoài băng; witness xác thực validator bằng mTLS hoặc chữ ký request gắn với identity đã đăng ký. Không chấp nhận trust-on-first-use.
4. Namespace phải ràng buộc tối thiểu: protocol version, chain ID, validator public-key fingerprint/address, witness tenant/cluster và epoch của validator-set.
5. Mọi lỗi xác thực, timeout, split-brain, response không xác minh được, storage uncertainty hoặc witness unavailable đều **fail closed**: không ký vote.
6. Không có fallback sang local-only journal, cache, file counter, mock witness hay chế độ offline ký.

## 3. Mô hình dữ liệu chuẩn

Mỗi namespace (chain_id, validator_id, validator_set_epoch) giữ một record có tối thiểu:

- protocol_version
- namespace
- sequence — số tăng đơn điệu do witness cấp
- state_digest — digest của trạng thái an toàn trước đó
- height, round, step
- block_hash
- consensus_lock_digest và valid_round/valid_block_digest nếu protocol consensus yêu cầu
- request_id — idempotency key duy nhất
- request_digest — hash của toàn bộ payload canonical
- witness_epoch và witness_signature

Payload phải canonical, domain-separated, length-delimited và có version. Không dùng serialization không canonical để tạo digest. step phải là enum có mã wire cố định; reject giá trị không biết. Digest sử dụng thuật toán được chốt trong phiên bản giao thức, không suy luận từ cấu hình peer.

## 4. Giao thức reserve-before-sign

1. Validator tạo payload vote dự kiến và request_id ổn định; tính request_digest.
2. Validator gửi AdvanceRequest(namespace, expected_sequence, expected_state_digest, next_state, request_id, request_digest) qua kênh xác thực.
3. Witness kiểm tra identity, chain/validator/epoch, tính hợp lệ của chuyển trạng thái theo policy được triển khai, và kiểm tra CAS trên sequence + state digest.
4. Witness atomically ghi trạng thái mới và response đã ký. Chỉ một request cạnh tranh trên cùng predecessor được commit.
5. Validator xác minh witness signature, namespace, sequence, request digest, next-state digest và witness epoch.
6. Chỉ sau khi xác minh receipt thành công, signer mới được phép tạo chữ ký vote tương ứng. Sau đó local journal có thể lưu bản sao để phục hồi/quan sát, nhưng không phải freshness authority.
7. Nếu bước 2–5 timeout hoặc kết quả không rõ, validator retry **cùng request_id và cùng request_digest**. Không được tự tạo request thay thế hoặc ký trước.
8. Nếu witness trả conflict, validator dừng ký, tải trạng thái witness đã xác thực và vào quy trình reconcile/recovery được phê duyệt; tuyệt đối không tự ghi đè.

**Lưu ý:** reserve-before-sign có thể làm witness tiến lên trong khi tiến trình crash trước khi tạo chữ ký. Đây là trạng thái an toàn nhưng có thể làm validator mất khả năng ký tiến trình tiếp theo. Cần quy trình recovery idempotent và kiểm toán; không được rollback witness để “mở khóa”.

## 5. Quy tắc idempotency và cạnh tranh

- Cùng request_id + cùng request_digest: trả lại đúng receipt đã commit, không tăng sequence lần nữa.
- Cùng request_id nhưng digest khác: reject và ghi security event.
- Hai request khác nhau cùng predecessor: tối đa một request commit; request còn lại nhận conflict.
- Sequence không tăng, state digest không khớp, namespace/epoch sai, hoặc state transition lùi: reject.
- Witness phải chống replay qua restart/restore và phải bảo vệ bảng idempotency cùng record trạng thái trong cùng giao dịch durable.
- Không coi timestamp của validator là freshness authority.

## 6. Timeout, crash và phục hồi

| Điểm crash | Hành vi bắt buộc |
|---|---|
| Trước khi witness commit | Retry cùng request; không ký |
| Witness commit, response bị mất | Retry cùng request ID; witness trả receipt gốc |
| Nhận receipt nhưng chưa ký | Reconcile bằng request ID; chỉ ký đúng payload đã reserve |
| Đã ký nhưng local journal chưa ghi | Lấy receipt và khôi phục cùng vote; không được reserve vote khác |
| Witness không truy cập được | Fail closed, không ký |
| Witness state không khớp local | Dừng validator và yêu cầu recovery có phê duyệt |
| Witness restore/split-brain | Ngừng ký toàn bộ namespace bị ảnh hưởng; điều tra và phục hồi từ trust root/backup độc lập |

Witness backup/restore phải có anti-rollback độc lập (ví dụ quorum-backed durable log và external checkpoint). Một bản backup đơn lẻ có thể bị restore về quá khứ không đủ điều kiện production.

## 7. Threat model và kiểm soát

| Đe dọa | Kiểm soát bắt buộc |
|---|---|
| Restore snapshot validator cũ | CAS witness ngoài host; local rollback không làm lùi witness |
| Clone hai validator cùng key | Atomic CAS; chỉ một tiến trình advance được; phát hiện duplicate identity |
| Replay request | request ID + digest + durable idempotency |
| MITM/giả witness | mTLS + pinned trust root + signed receipt + rotation policy |
| Witness rollback | replicated consensus/durable monotonic anchor, external checkpoint và restore drill |
| Witness DoS | fail closed; rate limit, bounded request, monitoring, tested recovery; không fallback ký |
| Operator sửa chain/validator ID | namespace ràng buộc identity và epoch đã provision |
| Crash giữa reserve/sign | retry idempotent, recovery không rollback |
| Compromised validator host | ngoài phạm vi witness đơn lẻ; cần HSM/remote signer giữ khóa và policy enforcement độc lập |

## 8. API contract tối thiểu (mô tả, chưa phải code)

- advance(request) -> SignedReceipt | Conflict | Rejected | Unavailable
- read_state(namespace) -> SignedState | Unavailable
- verify_receipt(receipt, pinned_trust_roots) -> VerifiedReceipt | Reject

advance phải linearizable theo namespace. SignedReceipt phải bao gồm toàn bộ request digest, state digest, sequence, namespace, witness epoch và signature. Không chấp nhận receipt chỉ chứa boolean success.

## 9. Kiểm thử chấp nhận bắt buộc

Trước khi tích hợp signer, phải có test tự động và test triển khai thực tế cho:

1. Hai client đồng thời advance cùng predecessor — đúng một commit.
2. Replay request giống hệt — trả receipt ban đầu, sequence không tăng thêm.
3. Reuse request ID với payload khác — reject.
4. Restore snapshot validator cũ — witness từ chối lùi trạng thái.
5. Clone cùng validator key trên hai host — không thể cùng advance hai nhánh.
6. Crash trước/sau commit, response drop, process kill và restart — không double-sign.
7. Witness replica partition/split-brain — không có hai receipt hợp lệ cho cùng predecessor.
8. Witness backup/restore và disaster recovery — không chấp nhận checkpoint cũ.
9. Certificate/trust-root rotation, revoke, epoch transition và chain mismatch.
10. Timeout, overload, malformed payload, oversized request, replay flood và rate-limit.
11. State-machine property tests/fuzzing trên canonical payload và transition rules.
12. End-to-end test trên actual provisioned witness, không chỉ mock/in-memory fake.

Mỗi test phải chứng minh invariant bằng log/receipt có thể tái lập; unit tests của adapter không thay thế test hệ thống.

## 10. Quyết định triển khai và các điều kiện còn thiếu

Chưa có lựa chọn/định danh nhà cung cấp witness, trust root, môi trường triển khai, SLA/availability policy, quy trình vận hành/rotation/recovery hoặc HSM/remote signer được xác nhận trong repository. Vì vậy không được viết adapter production, không được bật ký validator và không được tuyên bố FLY-002 đã khắc phục chỉ bằng một trait hoặc mock.

Trước khi code production, chủ dự án phải chốt và provision:
- witness service/operator và miền quản trị độc lập;
- trust roots, mTLS identity enrollment và quy trình thu hồi/rotation;
- linearizable storage/HA topology và anti-rollback proof;
- timeout/availability policy và incident/recovery runbook;
- validator-set epoch governance và quy trình key migration;
- môi trường staging có thể chạy adversarial integration tests.

## 11. Trạng thái audit

- FLY-002: **OPEN — PRODUCTION BLOCKER**.
- Local journal: **reproduction test confirms rollback acceptance**.
- Witness protocol: **design document only**.
- Production signer integration: **NOT IMPLEMENTED**.
- Independent review: **NOT PERFORMED**.
- Mainnet/real-value validator signing: **NO-GO**.
