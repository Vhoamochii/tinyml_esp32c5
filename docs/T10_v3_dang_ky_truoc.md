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
