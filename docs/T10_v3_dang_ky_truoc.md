# T10 - Giao thức v3: đăng ký trước khi có kết quả fold

Ngày chốt: 2026-12-09. File này được commit trước khi chạy bất kỳ fold kiểm định nào.

## 1. Lý do

T7 (v2, tag `t7-done`) cho mức quên 41,4 ± 0,8 điểm (rải) và 41,1 ± 0,7 (đợt) trên sáu ổ kiểm thử. Trên ba ổ chọn cấu hình, con số này chỉ là 12,5 điểm. Có hai vấn đề:

1. R thu hồi theo FIFO, nên mẫu 1.500 vòng/phút bị thay hết khoảng 100 bước sau khi đổi tốc độ (Limitation 4).
2. Ba ổ chọn cấu hình không dự báo được mức quên trên tập kiểm thử (Limitation 9).

Kết quả v2 giữ nguyên là kết quả chính của T7. v3 là phân tích bổ sung, được ghi vào sổ độ lệch (D18).

## 2. Ứng viên (duy nhất, chọn trước)

- **M0 (v2):** R thu hồi FIFO, sàn mềm r = 0.
- **M1 (v3):** R lấy mẫu kiểu reservoir (Vitter, Algorithm R; Chaudhry và cộng sự 2019). Sức chứa R = K − Q = 80 ô, suy ra từ cấu hình, không có tham số chỉnh. Mẫu thứ n đã học được nhận vào R với xác suất 80/n và thay một ô R ngẫu nhiên. Bộ sinh số là xorshift32 riêng của vùng nhớ, gieo từ hạt giống của lượt chạy.
- **Đối chứng:** tắt học lại.

Mọi tham số khác giữ như v2: K = 100, Q = 20, ngân sách 4, lịch xen kẽ, lr 0,05, hạt giống 42-46, hai lịch trả nhãn.

## 3. Fold kiểm định (không dùng ổ kiểm thử)

| Fold | Ổ luồng | W0 dùng cho fold |
|---|---|---|
| V1 | K001, KI04, KA04 | Huấn luyện lại trên 5 ổ còn lại: K002, K003, KI16, KI17, KA15 |
| V2 | K002, KI16, KA15 | Huấn luyện lại trên K001, K003, KI04, KI17, KA04 |
| V3 | K003, KI17, KA15 | Huấn luyện lại trên K001, K002, KI04, KI16, KA04 |
| C | K004, KI14, KA16 (tập chọn cấu hình) | W0 của T3 (8 ổ huấn luyện) |

- W0 của mỗi fold V được huấn luyện như T3 (N15, bản ghi 1-16, 5 epoch, lr 0,05, hạt giống 2026), nhưng không dùng ổ của chính fold đó.
- Chỉ có hai ổ KA trong tập huấn luyện, nên V2 và V3 dùng chung KA15. Hai fold này không độc lập ở lớp OR.
- Chuẩn hóa dùng `fixtures/feature_norm.csv` như v2.

## 4. Quy tắc chọn (cố định)

Chỉ số được tính trên 4 fold × 2 lịch × 5 hạt giống = 40 lượt cho mỗi phương án.

Chọn M1 và chuyển sang chạy lần hai trên tập kiểm thử (T7b) khi đạt **cả hai** điều kiện:

1. Mức quên trung bình của M1 thấp hơn M0 ít nhất **2 điểm %**.
2. BA mới trung bình của M1 không thấp hơn M0 quá **1 điểm %**.

Nếu không đạt, giữ v2, không mở lại tập kiểm thử, và báo kết quả fold như một phân tích chẩn đoán.

Bảng fold báo cả số liệu theo từng fold, kể cả fold mà M1 kém hơn M0.

## 5. Nếu chọn M1

1. Firmware Case 1 và Case 3 bật reservoir. Chạy trên bo với tập chọn cấu hình: mã kiểm tra phải trùng PC.
2. Khóa `config_lock.json` v3.0.0, rồi gắn tag `t7b-lock`.
3. Chạy T7b đúng một lần trên sáu ổ kiểm thử, rồi gắn tag `t7b-done`.
4. Bài báo báo cả v2 và v3, nói rõ tập kiểm thử đã được mở lần hai sau khi thấy kết quả v2.

## 6. Kết quả fold (chạy sau commit `cbf79db`; log `logs/T10_fold_*.txt`, `logs/T10_fold_summary.txt`)

| Fold | Phương án | BA mới (%) | Mức quên (điểm %) | BA cũ sau (%) |
|---|---|---|---|---|
| V1 | M0 FIFO | 98,38 ± 0,05 | 7,19 ± 0,52 | 92,47 |
| V1 | M1 reservoir | 97,88 ± 0,18 | 2,77 ± 0,65 | 96,90 |
| V1 | Tắt học lại | 98,19 ± 0,00 | 5,67 ± 0,11 | 94,00 |
| V2 | M0 FIFO | 99,31 ± 0,03 | 33,69 ± 0,11 | 66,31 |
| V2 | M1 reservoir | 89,40 ± 1,22 | 29,27 ± 4,37 | 70,73 |
| V2 | Tắt học lại | 99,18 ± 0,02 | 34,10 ± 0,02 | 65,90 |
| V3 | M0 FIFO | 88,91 ± 0,13 | 36,71 ± 0,41 | 61,42 |
| V3 | M1 reservoir | 85,15 ± 0,40 | 11,17 ± 3,06 | 87,12 |
| V3 | Tắt học lại | 88,72 ± 0,33 | 34,53 ± 0,12 | 63,33 |
| C | M0 FIFO | 99,39 ± 0,03 | 12,47 ± 1,03 | 87,53 |
| C | M1 reservoir | 99,07 ± 0,06 | 0,11 ± 0,13 | 99,89 |
| C | Tắt học lại | 99,15 ± 0,03 | 10,60 ± 0,07 | 89,40 |

Tổng hợp trên 40 lượt mỗi phương án:

| Phương án | BA mới (%) | Mức quên (điểm %) |
|---|---|---|
| M0 FIFO | 96,50 | 22,52 |
| M1 reservoir | 92,87 | 10,83 |
| Tắt học lại | 96,31 | 21,22 |

**Áp quy tắc mục 4:**

- Điều kiện 1 (giảm quên ≥ 2 điểm): **đạt**, giảm 11,68 điểm.
- Điều kiện 2 (BA mới không giảm quá 1 điểm): **không đạt**, giảm 3,62 điểm.

**Kết luận: giữ v2, không mở lại tập kiểm thử.** Kết quả fold được báo như phân tích chẩn đoán.

**Nhận xét:**

1. Các fold V2 và V3 tái hiện mức quên cao (33,7 và 36,7 điểm), gần với tập kiểm thử (41 điểm). Fold C chỉ cho 12,5 điểm. Như vậy ba ổ chọn cấu hình đánh giá thấp mức quên.
2. Reservoir giữ được mẫu 1.500 vòng/phút và giảm quên ở cả bốn fold, từ 4,4 đến 25,5 điểm. Đổi lại, BA mới giảm, nặng nhất ở V2 (−9,9 điểm). Đây là đánh đổi giữa ổn định và khả năng thích nghi.
3. Tắt học lại gần như không khác FIFO. Học lại FIFO trong v2 không bảo vệ được kiến thức cũ.

## 7. Vòng 2 - đăng ký trước (2026-12-10, trước khi có kết quả vòng 2)

Theo yêu cầu, vòng 2 thử chưng cất tri thức. Bài báo sẽ ghi rõ đây là vòng thứ hai trên cùng các fold.

**Ứng viên duy nhất M2 = DER++** (Buzzega và cộng sự, NeurIPS 2020), dạng rút gọn cho lớp tuyến tính:

- R lấy mẫu kiểu reservoir như M1 (sức chứa 80 ô).
- Ngay sau lần học đầu, mỗi mẫu lưu 3 logit của head, s = Wz + b, vào ô của nó. Mỗi ô tăng 12 B.
- Mỗi lần ôn dùng một bước SGD trên hàm mất CE(nhãn) + (α/2)·‖s − s_lưu‖². Gradient theo s là (p − y) + α·(s − s_lưu).
- **α = 0,5**, cố định, không chỉnh.
- Khác bản gốc: CE và chưng cất dùng chung một mẫu ôn, không rút mẫu thứ hai. Làm vậy để giữ nguyên ngân sách 4 SGD mỗi bước.

**Quy tắc chọn: giữ nguyên mục 4** (so với M0 FIFO trên 4 fold × 2 lịch × 5 hạt giống):

1. Mức quên giảm ít nhất 2 điểm.
2. BA mới giảm không quá 1 điểm.

M1 được báo lại để đối chiếu, không được chọn lại.

**Nếu không đạt:** chuyển sang hướng mô hình học sâu nhỏ (tiny deep learning). Hướng đó sẽ có đăng ký riêng, trước khi chạy.

## 8. Kết quả vòng 2 (commit mã `b4a1d91`; log `logs/T10r2_fold_*.txt`, `logs/T10r2_fold_summary.txt`)

Các phương án M0, M1 và tắt học lại chạy lại trong vòng 2 cho kết quả trùng từng dòng với vòng 1 ở cả 4 fold. Bảng dưới là trung bình trên 5 hạt giống × 2 lịch.

| Fold | M0 FIFO: BA mới / quên | M1 reservoir: BA mới / quên | M2 DER++: BA mới / quên |
|---|---|---|---|
| V1 | 98,38 / 7,19 | 97,88 / 2,77 | 95,09 / 1,54 |
| V2 | 99,31 / 33,69 | 89,40 / 29,27 | 73,94 / 21,62 |
| V3 | 88,91 / 36,71 | 85,15 / 11,17 | 79,69 / 6,80 |
| C | 99,39 / 12,47 | 99,07 / 0,11 | 37,26 / 1,04 |
| **Tổng (40 lượt)** | **96,50 / 22,52** | **92,87 / 10,83** | **71,49 / 7,75** |

**Áp quy tắc cho M2:**

- Mức quên giảm 14,76 điểm: **đạt** (cần ít nhất 2 điểm).
- BA mới giảm 25,01 điểm: **không đạt** (giới hạn 1 điểm).

**Kết luận: không chọn M2, giữ v2, không mở lại tập kiểm thử.**

Với lớp tuyến tính, chưng cất logit (α = 0,5) kéo head về trạng thái 1.500 vòng/phút mạnh đến mức ở fold C không học được điều kiện 900 vòng/phút: BA mới chỉ còn 37%. Theo đăng ký, không chỉnh α sau khi xem kết quả. Đánh đổi giữa ổn định và khả năng thích nghi càng rõ: M0, M1 và M2 nằm trên cùng một đường, phương án nào giảm quên nhiều hơn thì cũng mất BA mới nhiều hơn.

## 9. Chẩn đoán sức chứa (sau vòng 2, trước vòng 3; `pc/pc-sim/diag_capacity.py`, `logs/T10_capacity_diag.txt`)

Phép thử là học đồng thời, ngoại tuyến: học trên bản ghi 1-16 của cả hai tốc độ, đánh giá trên bản ghi 17-20. Kết quả là BA ở N15 / N09 (%).

| Fold | Tuyến tính 16→3 | MLP 16→8→3 | MLP 16→16→3 |
|---|---|---|---|
| V1 | 98,9 / 98,8 | 99,1 / 99,2 | 99,3 / 98,7 |
| V2 | **89,7 / 89,8** | **99,7 / 99,7** | 99,8 / 99,8 |
| V3 | 97,8 / 90,2 | 99,2 / 90,4 | 99,0 / 91,2 |
| C | 100 / 100 | 100 / 100 | 100 / 100 |

Kết luận:

- Ở V2, lớp tuyến tính không đủ sức chứa để phục vụ cả hai tốc độ. Vì vậy mọi cách giữ mẫu cũ đều buộc phải đánh đổi BA mới, đúng như M1 và M2 cho thấy.
- MLP với 8 nút ẩn gỡ được giới hạn này.
- Ở V3, N09 dừng quanh 90% với mọi mô hình. Giới hạn nằm ở bộ đặc trưng, không ở mô hình.

## 10. Vòng 3 (tiny deep learning) - đăng ký trước (2026-12-10, trước khi viết mã vòng 3)

**Mô hình:** MLP 16→8→3, ReLU, FP32, 163 tham số (652 B).

- Kích thước ẩn H = 8 chọn từ chẩn đoán mục 9: H nhỏ nhất đạt BA ≥ 99% ở cả hai tốc độ trên V2. Đây là lựa chọn dựa trên fold kiểm định; tập kiểm thử không tham gia.
- Mỗi bước SGD lan truyền ngược qua cả hai lớp, lr 0,05.
- Ngân sách 4 SGD mỗi bước, lịch xen kẽ, K = 100, Q = 20, như v2.

**W0:** tiền huấn luyện như T3, cùng dữ liệu theo fold (N15, bản ghi 1-16, 5 epoch, lr 0,05, hạt giống 2026).

- Khởi tạo He: `default_rng(2026).standard_normal · sqrt(2/fan_in)`, lớp 1 rồi lớp 2. Bias bằng 0.
- Blob f32 little-endian theo thứ tự W1[8][16], b1[8], W2[3][8], b2[3].

**Ứng viên:**

- **M3a:** MLP với R FIFO (bộ nhớ v2).
- **M3b:** MLP với R reservoir (như M1).

**Quy tắc:**

1. Mỗi ứng viên được so với M0 (tuyến tính, FIFO) bằng cùng hai điều kiện ở mục 4: quên giảm ít nhất 2 điểm, BA mới giảm không quá 1 điểm.
2. Nếu cả hai ứng viên đạt, chọn ứng viên có mức quên trung bình thấp hơn. Nếu bằng nhau, chọn M3a vì đơn giản hơn.

**Nếu có ứng viên đạt:** làm tiếp các bước ở mục 5, gồm firmware, chạy trên bo với tập chọn cấu hình, khóa v3.0.0 và chạy T7b. Ngoài ra phải đo thêm thời gian cập nhật trên bo và kiểm tra hạn 16 ms.

**Nếu không đạt:** dừng, giữ v2, và báo cả ba vòng như phân tích chẩn đoán.

## 11. Kết quả vòng 3 (commit mã `f1cd5e3`; log `logs/T10r3_fold_*.txt`, `logs/T10r3_fold_summary.txt`)

Mỗi ô là BA mới / mức quên (%), trung bình 5 hạt giống × 2 lịch.

| Fold | M0 tuyến tính FIFO | M1 tuyến tính reservoir | M3a MLP FIFO | M3b MLP reservoir |
|---|---|---|---|---|
| V1 | 98,38 / 7,19 | 97,88 / 2,77 | 98,16 / 5,28 | 97,82 / 1,58 |
| V2 | 99,31 / 33,69 | 89,40 / 29,27 | 98,95 / 33,87 | 98,06 / 1,97 |
| V3 | 88,91 / 36,71 | 85,15 / 11,17 | 87,50 / 31,78 | 83,87 / 2,62 |
| C | 99,39 / 12,47 | 99,07 / 0,11 | 99,78 / 27,95 | 99,66 / 0,05 |
| **Tổng (40 lượt)** | **96,50 / 22,52** | **92,87 / 10,83** | **96,10 / 24,72** | **94,85 / 1,55** |

**Áp quy tắc mục 10:**

- **M3a:** mức quên tăng 2,20 điểm, không đạt điều kiện 1. BA mới giảm 0,40 điểm, đạt điều kiện 2. Kết quả: **không đạt**.
- **M3b:** mức quên giảm 20,96 điểm, đạt điều kiện 1. BA mới giảm 1,65 điểm, vượt giới hạn 1 điểm. Kết quả: **không đạt**.

**Kết luận theo đăng ký: không có ứng viên nào đạt; giữ v2, không mở lại tập kiểm thử.**

Không nới ngưỡng sau khi đã thấy kết quả.

**Nhận xét (phân tích chẩn đoán):**

1. M3b giảm mức quên 93% (22,5 → 1,55 điểm) và giữ BA cũ trên 95% ở cả bốn fold. Trong tất cả phương án đã thử, M3b có đánh đổi tốt nhất: nó đúng như giả thuyết ở mục 9, khi có đủ sức chứa thì giữ mẫu cũ không còn phải hy sinh nhiều BA mới.
2. Phần BA mới bị mất chủ yếu ở V3 (−5,0 điểm, từ 88,9 xuống 83,9%), fold mà N09 bị giới hạn ở khoảng 90% bởi bộ đặc trưng. Các fold còn lại thay đổi trong khoảng từ −1,25 đến +0,27 điểm.
3. MLP với FIFO (M3a) không giảm quên. Sức chứa chỉ có ích khi bộ nhớ thực sự giữ mẫu cũ.

## 12. Vòng 4 - đăng ký trước (2026-12-10, trước khi viết mã vòng 4)

**Mục tiêu:** giảm quên tiếp, nhưng giữ BA mới trong giới hạn của quy tắc. Mọi thứ chạy ở FP32, trước khi lượng tử INT8/FP16. Vòng này dùng lại 4 fold đã dùng ở vòng 1-3. Đây là vòng thứ tư, nên bài báo phải nêu thiên lệch do chọn lặp trên cùng các fold.

**Ứng viên**, mỗi ứng viên có một cơ chế và không có tham số tự do:

- **M4a - MLP 16→8→3 với bộ nhớ hai tầng:**
  - Tầng ngắn hạn (STM): 40 ô FIFO. Mẫu vừa học đầu luôn vào STM.
  - Khi STM đầy, mẫu cũ nhất của STM được đưa sang tầng dài hạn (LTM), là reservoir 40 ô theo Algorithm R, với n đếm số mẫu đã đưa sang. Mẫu bị từ chối thì bị bỏ.
  - Học lại rút đều trên cả hai tầng, tổng 80 ô, bằng R của v2 nên không tốn thêm RAM.
  - Tỉ lệ 40/40 cố định là chia đôi; không thử tỉ lệ khác.
  - Cơ sở: hệ nhớ bổ trợ ngắn hạn/dài hạn (CLS-ER, Arani và cộng sự, ICLR 2022), rút gọn thành hai vùng đệm.
- **M4b - MLP 16→16→3 với reservoir 80 ô:**
  - Giống M3b, chỉ đổi H = 16 (323 tham số, 1.292 B).
  - W0 tiền huấn luyện như mục 10.
  - Cơ sở: chẩn đoán mục 9 cho thấy H = 16 có trần N09 ở V3 nhỉnh hơn H = 8 (91,2% so với 90,4%).

**Quy tắc:** giữ nguyên mục 4 và 10, so với M0 trên 40 lượt:

1. Quên giảm ít nhất 2 điểm.
2. BA mới giảm không quá 1 điểm.
3. Nếu cả hai ứng viên đạt, chọn ứng viên có mức quên thấp hơn. Nếu bằng nhau, chọn M4a vì ít RAM hơn.

M3b được báo lại để đối chiếu, không được chọn lại.

**Nếu đạt:** làm các bước ở mục 5. Ngoài ra lượng tử trọng số (INT8/FP16) phải được đăng ký riêng trước khi thử. T7b sẽ được ghi rõ là lần mở thứ hai tập kiểm thử, sau bốn vòng chọn trên fold.

**Nếu không đạt:** dừng tìm kiếm trên các fold này. Báo M3b và M4a/M4b là phân tích chẩn đoán, rồi chuyển sang bước lượng tử với v2.

## 13. Kết quả vòng 4 (commit mã `2e40279`; log `logs/T10r4_fold_*.txt`, `logs/T10r4_fold_summary.txt`)

Mỗi ô là BA mới / mức quên (%), trung bình 5 hạt giống × 2 lịch.

| Fold | M0 v2 | M3b MLP8 + reservoir | M4a MLP8 + hai tầng | M4b MLP16 + reservoir |
|---|---|---|---|---|
| V1 | 98,38 / 7,19 | 97,82 / 1,58 | 97,94 / 3,70 | 97,80 / 2,67 |
| V2 | 99,31 / 33,69 | 98,06 / 1,97 | 98,23 / 4,70 | 98,25 / 2,27 |
| V3 | 88,91 / 36,71 | 83,87 / 2,62 | 85,87 / 19,69 | 87,54 / 0,39 |
| C | 99,39 / 12,47 | 99,66 / 0,05 | 99,73 / 0,18 | 99,85 / 0,03 |
| **Tổng (40 lượt)** | **96,50 / 22,52** | **94,85 / 1,55** | **95,44 / 7,07** | **95,86 / 1,34** |

**Áp quy tắc mục 12:**

- **M4a:** mức quên giảm 15,45 điểm, đạt. BA mới giảm 1,06 điểm, vượt giới hạn 1 điểm. Kết quả: **không đạt**.
- **M4b:** mức quên giảm 21,17 điểm, đạt. BA mới giảm 0,64 điểm, trong giới hạn 1 điểm. Kết quả: **đạt**.

**Chọn: M4b (MLP 16→16→3 FP32, R reservoir 80 ô).**

**Nhận xét:**

1. So với v2, M4b giảm quên 94%. BA cũ sau khi đổi tốc độ đạt từ 97,1 đến 99,97% ở cả bốn fold.
2. Với cùng bộ nhớ reservoir, H = 16 lấy lại được BA mới ở V3: 87,54% so với 83,87% của H = 8. Điều này khớp với chẩn đoán sức chứa ở mục 9.
3. Bộ nhớ hai tầng (M4a) giúp BA mới, nhưng làm quên tăng mạnh ở V3 (19,7 điểm). Với 40 ô dài hạn, R không giữ đủ mẫu cũ.
4. M4b đạt sau bốn vòng chọn trên cùng 4 fold, và vượt ngưỡng BA với khoảng cách nhỏ (0,64 so với 1). Vì vậy kết quả trên tập kiểm thử (T7b) là phép xác nhận cần thiết.

**Bước tiếp theo theo đăng ký:**

1. Đăng ký trước phép lượng tử INT8/FP16 cho M4b và kiểm trên các fold.
2. Làm firmware, đo thời gian và RAM trên bo, kiểm tra hạn 16 ms.
3. Chạy trên bo với tập chọn cấu hình.
4. Khóa v3.0.0 và chạy T7b một lần, ghi rõ đây là lần mở thứ hai tập kiểm thử.

## 14. Phân tích độ nhạy r với chia cứng cho M4b - đăng ký trước (2026-12-10)

**Mục đích:** trả lời câu hỏi gốc của đề cương (RQ1: bảo vệ bao nhiêu ô cho mẫu cũ) dưới chính sách bộ nhớ M4b.

Đây là **phân tích độ nhạy, không dùng để chọn lại phương án.** M4b vẫn là phương án đã chọn ở vòng 4 (sàn mềm, R reservoir 80 ô = K − Q).

**Thiết lập:** MLP 16→16→3 với W0 của fold, R lấy mẫu reservoir, chia cứng với b = ⌊rK⌋:

- R tối đa b ô, chọn mẫu bằng Algorithm R.
- P + Q tối đa K − b ô. Q = 20 ≤ K − b ở mọi mức r dưới đây.

**Các mức r:**

| r | b | Ghi chú |
|---|---|---|
| 0% | 0 | Không giữ R nào, tức là tắt học lại trong thực tế |
| 25% | 25 | |
| 50% | 50 | |
| Đối chứng: M4b sàn mềm | R = 80 ô | |

Chạy trên 4 fold × 2 lịch × 5 hạt giống.

**Báo cáo:**

- BA mới, mức quên và nhãn khớp theo từng mức r.
- `floor_blocks` và số mẫu P bị thu hồi, để thấy chia cứng có lấy mất chỗ của mẫu đang chờ nhãn hay không.

Không có ngưỡng đạt/không đạt.

### 14.1 Kết quả (commit mã `918f86e`; `logs/T10_rsens_*.txt`, `logs/T10_rsens_summary.txt`)

Kiểm tra trước: đối chứng M4b sàn mềm trùng kết quả vòng 4 ở 40/40 lượt.

Trung bình 40 lượt mỗi mức:

| Chính sách | Số ô R | BA mới (%) | Mức quên (điểm) | Nhãn khớp (%) | Mẫu P bị thu hồi |
|---|---|---|---|---|---|
| Chia cứng r = 0% | 0 | 96,20 | 19,05 | 100 | 0 |
| Chia cứng r = 25% | 25 | 95,62 | 3,44 | 100 | 0 |
| Chia cứng r = 50% | 50 | 95,79 | 2,47 | 100 | 0 |
| Sàn mềm M4b | 80 | 95,86 | 1,34 | 100 | 0 |

**Trả lời RQ1:**

1. Khi R giữ mẫu bằng reservoir, mức quên giảm đơn điệu theo số ô R (19,05 → 3,44 → 2,47 → 1,34 điểm). BA mới gần như không đổi, nằm trong khoảng 95,6-96,2%.
2. Với K = 100, dành ô cho R không lấy mất chỗ của mẫu đang chờ nhãn: không mẫu P nào bị thu hồi, nhãn khớp 100%. Lý do là P + Q ≤ 18 ≤ K − b.
3. Vì vậy cấu hình tốt nhất là cho R dùng mọi ô mà P và Q không cần. Đó chính là sàn mềm, và nó phải đi cùng một chính sách giữ mẫu cũ. Chỉ với FIFO (v2), r = 0/25/50% không tạo khác biệt (T1), vì R chứa toàn mẫu mới.

**Quy tắc thiết kế cho bài:**

- Khi K ≥ 18/(1 − r), số ô dành cho R không làm mất nhãn.
- Lợi ích của các ô R phụ thuộc vào việc chọn mẫu nào để giữ: reservoir có lợi, FIFO không.

## 15. Vòng 5 - lượng tử head M4b - đăng ký trước (2026-12-10, trước khi viết mã vòng 5)

**Mục đích:** kiểm tra M4b (MLP 16→16→3 + R reservoir, sàn mềm) còn đạt khi trọng số head lưu ở độ chính xác thấp hơn FP32, và đo số byte head tiết kiệm được. ESP32-C5 không có FPU, nên mọi biến thể vẫn tính bằng FP32 phần mềm. Vòng này **không đặt mục tiêu về tốc độ**.

**Giữ cố định như M4b:** K = 100, Q = 20, sàn mềm, R reservoir 80 ô (hạt `seed ^ 0xA5A55A5A`), ngân sách 4 SGD/bước, lịch xen kẽ, lr 0,05, W0 MLP16 FP32 của từng fold, 4 fold × 5 hạt giống (42-46) × 2 lịch nhãn = 40 lượt mỗi biến thể. Đặc trưng trong ô nhớ vẫn là INT8 như mọi vòng trước.

**Biến thể** (W0 FP32 được lượng tử lúc nạp):

| Mã | Cách lưu tham số | Cập nhật SGD | Byte head |
|---|---|---|---|
| Q0 | FP32 (M4b gốc) | FP32 | 1.292 |
| Q1 | FP16 IEEE binary16 cho mọi tham số kể cả bias, làm tròn gần nhất về chẵn | Tính FP32 trên giá trị FP16, rồi làm tròn lại toàn bộ tham số về FP16 sau mỗi bước. Không có bản FP32 | 646 |
| Q2 | INT8 đối xứng theo hàng cho W1 (mỗi nơ-ron ẩn) và W2 (mỗi lớp), thang = max\|w\|/127 tính lại mỗi lần lượng tử; bias FP32 | Dự đoán và gradient dùng trọng số INT8 (STE); bước cập nhật cộng vào **bản FP32 chính**, rồi lượng tử lại | 1.292 + 304 + 76 |
| Q3 | INT8 như Q2 nhưng **không có bản FP32**; thang mỗi hàng cố định lúc nạp = 2·max\|w0\|/127 (dự phòng ×2), kẹp ±127; bias FP32 | Tính bước FP32 trên giá trị INT8 đã giải lượng tử, làm tròn ngẫu nhiên về lưới INT8 (xorshift32 hạt cố định `0x20260510`, đặt lại mỗi lượt) | 304 + 76 + 76 = 456 |

**Ghi chú về mô phỏng:** trên PC, Q1 giữ giá trị FP16 trong biến f32. Phép tính trùng bit với lưu u16, vì mọi giá trị FP16 biểu diễn đúng trong f32. Số byte ở cột cuối là số byte khi firmware lưu đúng kiểu.

**Kiểm tra trước:** Q0 phải trùng kết quả M4b vòng 4 ở 40/40 lượt.

**Quy tắc đạt** (so với Q0, trung bình 40 lượt):

- Mức quên tăng không quá 2,0 điểm.
- BA mới giảm không quá 1,0 điểm.
- Mọi lượt có tham số hữu hạn.

**Quy tắc chọn biến thể triển khai:**

1. Chỉ Q1 và Q3 được xét, vì Q2 tốn nhiều byte hơn Q0. Q2 chỉ để báo mức mất do suy luận INT8.
2. Trong các biến thể đạt, chọn biến thể có ít byte head nhất (Q3 trước Q1).
3. Nếu không biến thể nào đạt, T7b dùng Q0 (M4b FP32).
4. Nếu chọn Q1 hoặc Q3, cài lưu đúng kiểu trên firmware và chạy lại Case 3 trên tập chọn cấu hình để kiểm khớp PC-bo trước khi khóa v3.0.0.

**Báo cáo thêm (không có ngưỡng):** kết quả theo fold; với Q3, số lần tham số chạm biên ±127.

### 15.1 Kết quả (commit mã `9258026`; `logs/T10r5_quant_*.txt`, `logs/T10r5_quant_summary.txt`)

Kiểm tra trước: Q0 trùng M4b vòng 4 ở 40/40 lượt (cùng `head_fnv`).

Trung bình 40 lượt mỗi biến thể:

| Biến thể | Byte head | BA mới (%) | Mức quên (điểm) | BA giảm so Q0 | Quên tăng so Q0 | Kẹp ±127 | Kết luận |
|---|---|---|---|---|---|---|---|
| Q0 FP32 | 1.292 | 95,86 ± 4,93 | 1,34 ± 1,74 | - | - | - | mốc |
| Q1 FP16 | 646 | 95,83 ± 4,92 | 1,58 ± 2,04 | 0,03 | +0,24 | - | đạt |
| Q2 INT8 + bản chính | 1.672 | 95,84 ± 4,93 | 1,39 ± 1,66 | 0,02 | +0,05 | - | đạt (chỉ báo) |
| Q3 INT8 làm tròn ngẫu nhiên | 456 | 95,53 ± 5,18 | 1,31 ± 1,45 | 0,34 | −0,03 | 7.269 | đạt |

Theo fold (BA mới / mức quên):

| Fold | Q0 | Q1 | Q2 | Q3 |
|---|---|---|---|---|
| V1 | 97,80 / 2,67 | 97,73 / 2,99 | 97,75 / 2,56 | 97,73 / 2,35 |
| V2 | 98,25 / 2,27 | 98,19 / 2,52 | 98,23 / 2,34 | 97,65 / 2,13 |
| V3 | 87,54 / 0,39 | 87,55 / 0,77 | 87,53 / 0,64 | 86,88 / 0,75 |
| C | 99,85 / 0,03 | 99,85 / 0,04 | 99,85 / 0,03 | 99,84 / 0,03 |

**Chọn theo quy tắc đăng ký:** cả ba biến thể đều đạt. Trong Q1 và Q3, Q3 tốn ít byte hơn, nên **chọn Q3** (head 456 B, bằng 35% của FP32).

**Ghi nhận:**

- Ở Q3, tham số chạm biên ±127 tổng cộng 7.269 lần, tập trung ở V2 và V3. Thang dự phòng ×2 chưa đủ ở hai fold này, nhưng mức mất BA vẫn trong ngưỡng.
- BA mới của Q3 giảm nhiều nhất ở V2 và V3 (0,6-0,7 điểm), cũng là hai fold có kẹp biên.

**Bước tiếp theo theo mục 15:** cài Q3 với trọng số lưu đúng kiểu i8 trên firmware và chạy lại Case 3 trên tập chọn cấu hình để kiểm khớp PC-bo.

## 16. Vòng 6 - phân biệt Case 2 và Case 3 bằng nhân số nguyên - đăng ký trước (2026-12-10, trước khi viết mã vòng 6)

**Lý do:** trên bo, mỗi bước tốn khoảng 172 µs cho dự đoán và khoảng 700 µs cho cập nhật (2 lượt SGD), gần như toàn bộ là phép tính số thực mềm vì ESP32-C5 không có FPU. Phần hợp ngữ cũ của Case 3 chỉ là bộ chọn mẫu ôn, chưa tới 1 µs mỗi bước. Hai case vì vậy không khác nhau ở bất kỳ số đo nào và không dùng làm đối chứng được.

**Định nghĩa mới của các case** (cùng M4b: MLP 16→16→3, R reservoir, sàn mềm, K = 100, Q = 20, ngân sách 4, lr 0,05; trọng số lưu INT8 theo Q3):

| Case | Đường dữ liệu | Số học của head | Ngôn ngữ phần nóng |
|---|---|---|---|
| 1 | PC phát cửa sổ qua UART | Q3: số thực mềm trên trọng số INT8 giải lượng tử | Rust |
| 2 | Tự chạy trên bo (blob nhúng) | Q3, như Case 1 | Rust |
| 3r (đối chứng) | Tự chạy trên bo | **Q3i**: lớp 1 tính bằng số nguyên | Rust |
| 3 | Tự chạy trên bo | **Q3i**, trùng bit với 3r | Hợp ngữ RISC-V |

**Thuật toán Q3i** (khác Q3 chỉ ở lớp 1):

- *Trạng thái:* q1[16][16] và q2[3][16] kiểu i8, thang s1, s2 cố định lúc nạp như Q3, bias FP32, xorshift32 hạt `0x20260510`.
- *Lan truyền xuôi lớp 1:* acc_j = Σ_i q1[j][i]·z[i] tính bằng i32 (đúng tuyệt đối, |acc| ≤ 258.064 < 2^24); a_j = f32(acc_j)·(s1_j·s_z) + b1_j; h_j = max(a_j, 0). Lớp 2 tính bằng số thực trên q2·s2 như Q3.
- *Gradient:* g = softmax(s) − y; gh_j = (Σ_c w2[c][j]·g_c)·[a_j > 0], dùng W2 trước khi cập nhật. Lớp 2 và mọi bias cập nhật bằng số thực như Q3.
- *Cập nhật lớp 1, fixed-point:* d_j = −(lr·gh_j·s_z)/s1_j; D_j = round(d_j·2^16), kẹp trong ±2^23; với từng trọng số lấy u = (xorshift32 >> 16), t = D_j·z_i + u (i32), q' = q + (t >> 16) (dịch số học, tức làm tròn xuống), kẹp ±127 và đếm số lần kẹp.
- *Thứ tự rút số ngẫu nhiên giống Q3:* 256 trọng số lớp 1 theo hàng, rồi 48 trọng số lớp 2.

**Hai nhân hợp ngữ của Case 3** (chỉ dùng lệnh số nguyên rv32imac):

- K1: tích vô hướng 16 phần tử i8 × i8 → i32, nạp 4 byte mỗi lệnh `lw` từ mảng căn 4 byte.
- K2: cập nhật một hàng 16 trọng số bằng làm tròn ngẫu nhiên fixed-point (gồm xorshift32, nhân, dịch, kẹp).

**Kiểm tra bắt buộc:**

1. Head Q3 lưu INT8 thật (Case 1/2) phải trùng bit với Q3 mô phỏng (`head_fnv`) trên PC.
2. Trên bo, K1 và K2 viết bằng hợp ngữ phải trùng bit với bản Rust trên ít nhất 10.000 đầu vào ngẫu nhiên và các trường hợp biên (±127, −128, D kẹp).
3. Case 3 và 3r trên bo phải khớp kỳ vọng PC của Q3i ở 10/10 lượt trên tập chọn cấu hình.

**Quy tắc chất lượng cho Q3i** (cùng ngưỡng mục 15, so với Q0, 4 fold × 40 lượt): mức quên tăng không quá 2,0 điểm, BA mới giảm không quá 1,0 điểm, mọi tham số hữu hạn. Nếu Q3i không đạt, Case 3 vẫn được đo và báo như một đánh đổi tốc độ-độ chính xác, nhưng phương án triển khai chính của T7b là Case 2 (Q3).

**Số đo so sánh trên bo** (không có ngưỡng; báo đủ cả bốn case): P50/P95/max của dự đoán, cập nhật và toàn vòng; RAM đỉnh; số chu kỳ của K1 và K2 so với bản Rust. Phần chênh lệch được tách làm hai: Case 2 → 3r là lợi ích do số học nguyên; 3r → 3 là lợi ích do hợp ngữ.

### 16.1 Kết quả trên PC (commit mã `19e9c42`; `logs/T10r6_int_*.txt`, `logs/T10r6_int_summary.txt`)

Kiểm tra bắt buộc:

- Q3 sau khi chuẩn hóa −0 thành +0 (`ed544c9`, cần vì kiểu i8 không lưu được −0) trùng vòng 5 ở 40/40 lượt về BA mới, mức quên và số lần kẹp. Đây là thay đổi chỉ về biểu diễn, hành vi không đổi.
- Head Q3 lưu INT8 thật (Q3p, 456 B, dùng cho Case 1/2) trùng bit với Q3 mô phỏng ở 40/40 lượt (`head_fnv`).

Trung bình 40 lượt:

| Biến thể | BA mới (%) | Mức quên (điểm) | BA giảm so Q0 | Quên tăng so Q0 | Kẹp ±127 | Kết luận |
|---|---|---|---|---|---|---|
| Q0 FP32 | 95,86 ± 4,93 | 1,34 ± 1,74 | - | - | 0 | mốc |
| Q3 / Q3p (Case 1, 2) | 95,53 ± 5,18 | 1,31 ± 1,45 | 0,34 | −0,03 | 7.269 | đạt |
| Q3i (Case 3r, 3) | 95,61 ± 5,14 | 1,45 ± 1,75 | 0,25 | +0,10 | 6.673 | đạt |

Theo fold, BA mới / mức quên của Q3i: V1 97,75 / 2,34; V2 97,89 / 2,19; V3 86,97 / 1,22; C 99,84 / 0,04.

Vì Q3i đạt, Case 3 được đo như một phương án triển khai đầy đủ.

### 16.2 Kết quả trên bo, tập chọn cấu hình (commit `2d83d40`; `logs/T11_kernel_probe_board_20261210_134541.txt`, `logs/T10_case*-q3*_config_board_20261210_*.txt`, `logs/T10_case1_q3_config_board_20261210_141502.txt`)

Kiểm tra bắt buộc:

- K1 và K2 bản hợp ngữ trùng bản Rust trên bo: lệch 0/10.000 đầu vào ngẫu nhiên, 0/8 trường hợp biên.
- Case 3 và Case 3r khớp kỳ vọng PC của Q3i ở 10/10 lượt; Case 2 và Case 1 khớp kỳ vọng Q3 ở 10/10 lượt. Bài tự kiểm tra của firmware nhóm (Case 2) đạt (XOR 4/4, EPOCH).

Thời gian một lần gọi nhân (trung bình 20.000 lần, ns): K1 số thực mềm kiểu Q3 28.454, Rust số nguyên 988, hợp ngữ 795; K2 lần lượt 69.026, 2.197, 2.302. Bản hợp ngữ K2 chậm hơn Rust khoảng 5%; vẫn giữ như đăng ký.

Trung vị 5 hạt giống, µs:

| Chỉ số | Case 1 (Q3, UART) | Case 2 (Q3, Rust) | Case 3r (Q3i, Rust) | Case 3 (Q3i, hợp ngữ) |
|---|---|---|---|---|
| Dự đoán P50 | 376 | 377 | 94 | 90 |
| Cập nhật P50, lịch rải | 3.265 | 3.263 | 843 | 835 |
| Toàn vòng P50 / P95, lịch rải | 3.689 / 3.725 | 3.684 / 3.724 | 981 / 1.011 | 969 / 1.002 |
| Toàn vòng P95 / max, lịch đợt | ≥ 4.096 / 7.659 | ≥ 4.096 / 7.704 | 1.942 / 2.607 | 1.918 / 2.581 |
| Quá hạn 16 ms trên bo | 0 | 0 | 0 | 0 |

Tách phần chênh: Case 2 → 3r (số học nguyên) nhanh 3,9 lần ở bước cập nhật và 3,8 lần ở toàn vòng; 3r → 3 (hợp ngữ) nhanh thêm 1-4%. Phần cập nhật còn lại của Case 3 chủ yếu là lớp 2 và bias, vẫn tính số thực như đăng ký.

### 16.3 T7b - lần mở thứ hai tập kiểm thử (tag `t7b-lock` → `t7b-done`; `docs/T7b_bang4_bang5.md`)

Khóa `config_lock.json` v3.0.0 (commit `bba23a9`, approved), rồi chạy 4 case × 5 hạt giống × 2 lịch trên sáu ổ kiểm thử. Cả 40 lượt khớp kỳ vọng PC tính trước khi chạy bo (`logs/T7b_expect_q3*_test_pc.txt`).

Chạy lại: CH340 trong máy ảo treo hai lần đúng lúc nạp firmware (Case 3 lần đầu lúc 15:50, Case 3r lúc 16:07), trước khi bo in số liệu nào. Sau khi cắm lại, Case 3 rồi Case 3r, 2, 1 được chạy với đúng ELF đã khóa (build lại trùng SHA256). Không có lượt nào bị bỏ hay chạy lại sau khi đã có số liệu.

Trung bình 10 lượt mỗi case:

| Case | BA mới (%) | Mức quên (điểm) | Toàn vòng P50 lịch rải (µs) |
|---|---|---|---|
| Case 1 (Q3, UART) | 93,57 | 8,73 | 3.662 |
| Case 2 (Q3, Rust) | 93,57 | 8,73 | 3.685 |
| Case 3r (Q3i, Rust) | 93,49 | 9,07 | 964 |
| Case 3 (Q3i, hợp ngữ) | 93,49 | 9,07 | 950 |

So với T7 v2 (head tuyến tính, FIFO) trên cùng sáu ổ: mức quên giảm từ 41,4 / 41,1 điểm (rải / đợt) xuống 10,1 / 8,0 điểm (Q3i), BA cũ sau học tăng từ khoảng 58% lên 89,7-92,4%, BA mới giảm từ 96,0-96,2% xuống 92,9-94,2%. Mức quên trên tập kiểm thử cao hơn nhiều so với trên 4 fold (1,45 điểm), đúng rủi ro đã nêu ở D18: chọn lặp trên cùng 4 fold cho ước lượng lạc quan. Chi tiết theo ổ: `docs/B_bang_hang_muc_B_test.md`.

## 17. Phép thử độ bền - bỏ đặc trưng phụ thuộc độ lệch DC - đăng ký trước (2026-12-10, trước khi viết mã)

**Lý do.** Phân tích khám phá dữ liệu (hạng mục B, `docs/figs/eda/`, chỉ trên 8 ổ train và 3 ổ chọn cấu hình) cho thấy hai đặc trưng phụ thuộc độ lệch DC của cảm biến, `mean` (z0) và `rms/mean` (z12), tách ổ lành K khỏi KI/KA ở mọi ổ và cả hai tốc độ. Nền nhiễu trên 12 kHz cũng khác nhau theo lớp. Đây là dấu hiệu mô hình có thể học một phần điều kiện ghi dữ liệu thay vì hư hỏng. Phép thử này đo mức phụ thuộc đó.

**Thời điểm.** Đăng ký sau khi đã có kết quả T7b trên PC (lần mở thứ hai tập kiểm thử). Vì vậy phép thử **chỉ chạy trên 4 fold**, không chạy trên tập kiểm thử, không đổi cấu hình đã khóa v3.0.0 và không đổi firmware.

**Thiết lập (giữ nguyên mọi thứ của M4b + Q3i, chỉ đổi đặc trưng):**

- A0: M4b Q3i như mục 16 (đã có, 40 lượt).
- A1: đặt z0 = z12 = 0 cho mọi mẫu, cả khi tiền huấn luyện W0 MLP16 (cùng dữ liệu theo fold, 5 epoch, lr 0,05, hạt 2026) lẫn khi chạy luồng. Khi đầu vào bằng 0, cột trọng số tương ứng không đóng góp và không được cập nhật, tức tương đương bỏ hai đặc trưng.
- 4 fold × 5 hạt giống × 2 lịch nhãn = 40 lượt.

**Cách đọc (chỉ để báo cáo, không dùng để chọn):**

1. BA mới của A1 giảm không quá 1 điểm và mức quên tăng không quá 2 điểm so với A0: mô hình không phụ thuộc đáng kể vào độ lệch DC; ghi vào phần thảo luận như bằng chứng độ bền.
2. Ngược lại: ghi vào Limitations mức giảm theo từng fold và theo lớp, và nêu rằng kết quả chính có thể một phần dựa trên điều kiện ghi dữ liệu của Paderborn.

Kết quả được báo đủ theo từng fold, kể cả khi bất lợi.

### 17.1 Kết quả (commit mã sau `17c655f`; `logs/T10_r17_dcablate.txt`, `pc/pc-sim/results/b_dcablate.csv`)

A0 tái lập đúng Q3i của mục 16 (cùng `pred_fnv` 40/40). W0 không có z0, z12 (`pc/pc-sim/fixtures_folds_dc/`) đạt BA theo dõi N15 gần như cũ (fold C 98,72 so với 98,93%).

| Fold | BA mới A0 (%) | BA mới A1 (%) | Mức quên A0 | Mức quên A1 |
|---|---|---|---|---|
| V1 | 97,75 | 97,70 | 2,34 | 3,21 |
| V2 | 97,89 | 95,88 | 2,19 | 2,55 |
| V3 | 86,97 | 86,00 | 1,22 | 1,46 |
| C | 99,84 | 99,81 | 0,04 | 0,02 |
| **Trung bình 40 lượt** | **95,61 ± 5,14** | **94,85 ± 5,45** | **1,45 ± 1,75** | **1,81 ± 1,66** |

BA mới giảm 0,76 điểm (≤ 1) và mức quên tăng 0,36 điểm (≤ 2): theo cách đọc 1, mô hình không phụ thuộc đáng kể vào độ lệch DC. Riêng fold V2 BA mới giảm 2,0 điểm, nên phụ thuộc không bằng 0 ở mọi fold. Phép thử không kiểm được nền nhiễu tần số cao, vốn ảnh hưởng gián tiếp tới std, rms, kurtosis và entropy; điều này được ghi ở Limitations.
