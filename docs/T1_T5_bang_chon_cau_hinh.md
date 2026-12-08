# T1 + T5 - Chọn cấu hình trên 3 ổ chọn cấu hình (K004, KI14, KA16)

Bản Rust tham chiếu `pc/pc-sim/src/protocol_v2.rs` (dùng chung `tinyol-core` với firmware).
Cố định: W0 (SHA256 8c59fadc...), lr 0,05, INT8, Q = 20, ngân sách 4 SGD/bước, 5 hạt giống 42-46,
hai lịch trả nhãn (rải, đợt), mỗi lượt bộ nhớ rỗng. Tái lập:
`cd pc/pc-sim && cargo run --release --bin cfg_sweep -- t1` và `-- t5 0`.
Log đầy đủ: `logs/T1_sweep_config.txt`, `logs/T5_sched_config.txt`; số liệu từng lượt: `pc/pc-sim/results/t1_runs.csv`, `t5_runs.csv`.

## T1. Probe đường b = ⌊rK⌋ và bộ đếm (K = 100, trung bình 5 hạt giống)

| Phương án | r | b | BA mới rải | BA mới đợt | Quên rải | Quên đợt | floor_blocks | Đỉnh P/Q/R (đợt) |
|---|---|---|---|---|---|---|---|---|
| Sàn mềm (mượn ô) | 0% | 0 | 99,41 | 99,38 | 12,48 | 12,46 | 0 | 9/9/98 |
| Sàn mềm | 25% | 25 | 99,41 | 99,38 | 12,48 | 12,46 | 0 | 9/9/98 |
| Sàn mềm | 50% | 50 | 99,41 | 99,38 | 12,48 | 12,46 | 0 | 9/9/98 |
| Chia cứng | 25% | 25 | 99,43 | 99,42 | 12,66 | 11,40 | 0 | 9/9/25 |
| Chia cứng | 50% | 50 | 99,42 | 99,42 | 11,73 | 10,84 | 0 | 9/9/50 |
| Tắt học lại | - | 0 | 99,18 | 99,13 | 10,53 | 10,66 | 0 | 9/9/98 |
| Giữ nguyên W0 | - | - | 62,85 | 62,85 | 0,00 | 0,00 | 0 | - |

Kết luận probe: với một yêu cầu nhãn mỗi bước và độ trễ ≤ 8 bước, P + Q ≤ 18 ô, nên với sàn mềm
R luôn lớn hơn b khi K ≥ 18/(1 − r). Sàn không bao giờ bị chạm (`floor_blocks = 0`), vì vậy r = 0/25/50%
cho kết quả trùng từng chữ số. Đây là lý do các log sweep cũ (`log_case3_cfg_r*.txt`) trùng nhau, chứ không
phải lỗi nối tham số.

## T1. Chế độ làm đầy K (sàn mềm, lịch đợt, seed 42)

| K | r | b | Nhãn khớp (%) | floor_blocks | Ghép trượt | BA mới | Quên |
|---|---|---|---|---|---|---|---|
| 16 | 0% / 25% | 0 / 4 | 100,00 | 0 | 0 | 99,44 | 11,13 |
| 16 | 50% | 8 | 88,89 | 3.001 | 3.001 | 99,41 | 11,83 |
| 12 | 0% / 25% | 0 / 3 | 100,00 | 0 | 0 | 99,44 | 10,77 |
| 12 | 50% | 6 | 66,68 | 9.003 | 9.003 | 99,17 | 11,48 |

Khi K đủ nhỏ để vùng nhớ đầy, sàn có tác dụng và sweep cho kết quả khác nhau. Bảo vệ R làm mất mẫu chờ
nhãn ở P mà không giảm quên.

## T1. Bảng chọn theo quy tắc (giữ mức quên ≤ mốc r = 0 ở cả hai lịch → BA mới cao nhất → quên thấp → r nhỏ)

| K | Họ chính sách | r = 0% | r = 25% | r = 50% | Chọn |
|---|---|---|---|---|---|
| 100 | Sàn mềm (đối chứng chính) | đạt, BA 99,39 | đạt, BA 99,39 | đạt, BA 99,39 | **r = 0%** (bằng điểm → r nhỏ) |
| 100 | Chia cứng | - | không đạt (quên rải 12,66 > 12,48) | đạt, BA 99,42 | r = 50% |
| 48 | Sàn mềm | đạt | đạt | đạt | r = 0% |
| 16 | Sàn mềm | đạt | đạt | không đạt | r = 0% |

Cấu hình khóa cho phép so lịch: K = 100, sàn mềm, r = 0% (b = 0), Q = 20, ngân sách 4.

## T5. Hai lịch học ở r = 0% (K = 100, trung bình 5 hạt giống)

| Lịch | Q | Lịch nhãn | BA mới | Quên | Học đầu | Loại ở Q | Lượt ôn | Quyền còn cuối | Lượt hoãn | Chờ P50/P95 (bước) |
|---|---|---|---|---|---|---|---|---|---|---|
| Xen kẽ | 20 | rải | 99,41 | 12,48 | 27.016 | 0 | 27.020 | 0 | 0 | 0/0 |
| Xen kẽ | 20 | đợt | 99,38 | 12,46 | 27.015 | 0 | 27.020 | 0 | 0 | 2/4 |
| Ưu tiên Q | 20 | rải | 99,41 | 12,48 | 27.016 | 0 | 27.020 | 0 | 0 | 0/0 |
| Ưu tiên Q | 20 | đợt | 99,37 | 12,62 | 27.018 | 0 | 27.020 | 0 | 27.018 | 1/2 |
| Xen kẽ | 6 | đợt | 99,15 | 12,43 | 18.012 | 9.006 | 18.014 | 0 | 0 | 1/2 |
| Ưu tiên Q | 6 | đợt | 99,16 | 12,33 | 18.012 | 9.006 | 18.014 | 0 | 18.012 | 0/1 |

("Học đầu" đếm trong luồng; phần học thêm lúc xả hàng nằm ở cột `tail_firsts` của CSV.)

Chọn lịch theo quy tắc: ở lịch nhãn bất lợi (đợt), BA hai lịch chênh 0,01 điểm (< 2 điểm), nên xét mức quên lớn
nhất: xen kẽ 12,48, ưu tiên Q 12,62. Kết quả: **khóa lịch xen kẽ**. Ưu tiên Q giảm P95 chờ từ 4 xuống 2 bước
nhưng không đổi số mẫu học; với Q = 6 cả hai lịch mất 1/3 số mẫu ở Q, khớp mô phỏng 60/90 của đề cương.
