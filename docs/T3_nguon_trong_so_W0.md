# T3 - Nguồn trọng số đầu W0 và đối chiếu 832 cửa sổ

## Mã băm
- `fw/fw-esp32c5/data/head_w0.bin`: 204 byte (51 số f32 LE, W[3][16] theo hàng rồi b[3])
- SHA256 W0: `8c59fadc2408d88fc628fcd94b71ef0f047ce9d79621a233027268c7617c6661`
- FNV-1a 32 bit sau 12 bước đối chiếu (in trên bo và PC): `5609576d`
- Log: `logs/T3_pretrain_w0.log`; siêu dữ liệu: `pc/pc-sim/fixtures/head_w0.json`

## Cách tạo (tái lập: `cd pc/pc-sim && python3 pretrain_head.py`)
- Dữ liệu: 8 ổ huấn luyện K001, K002, K003, KI04, KI16, KI17, KA04, KA15, chỉ N15_M07_F10.
- Bản ghi 1-16 để học (32.034 cửa sổ), 17-20 để theo dõi (8.027 cửa sổ).
- Tiền xử lý giống hệt luồng phát: chuẩn hóa mean/std của train N15, winsor ±4σ, INT8 thang 4/127.
- SGD từng mẫu, FP32, lr = 0,05, 5 lượt, hạt giống xáo trộn 2026, cùng công thức `LinearHead::sgd_step`.
- BA theo dõi (N15, bản ghi 17-20) = 97,63%. BA trên N09 của chính 8 ổ (chỉ tham khảo) = 64,37%.

## Đối chiếu nguồn
| Kiểm tra | Kết quả |
|---|---|
| Ổ trong train.npz đúng 8 ổ Bảng 1 | PASS |
| Trùng ổ với tập chọn cấu hình/kiểm thử | Không trùng |
| Chuẩn hóa của luồng phát (`feature_norm.csv`) = mean/std train N15 tính lại | PASS, sai lệch 0 |
| Thang lượng tử 4/127 dùng chung PC/bo | PASS (cùng bit f32) |
| Python-Rust 12 bước SGD từ W0 (4 cửa sổ/lớp) | PASS, sai lệch lớn nhất 4,77e-7 |

## Ghi chú 832 cửa sổ
Đề cương ban đầu nêu 832 cửa sổ theo dõi (26 bản ghi × 32 cửa sổ) lấy từ phép chia 13 ổ huấn luyện
(2 khỏe/5 vòng trong/6 vòng ngoài). Repo này không lưu danh sách mã ổ, mã băm tệp hay trọng số của
phép chia đó, nên không xác minh được nguồn và không loại trừ được việc trùng với ổ chọn cấu hình
hoặc kiểm thử. Theo đề cương phương pháp mục 2, W0 được huấn luyện lại trên 8 ổ huấn luyện và
trọng số cũ không được dùng. Bộ trích xuất là hàm đặc trưng cố định (16 đặc trưng thống kê/phổ),
không có trọng số học nên không cần huấn luyện lại; phần "hiệu chuẩn INT8" là chuẩn hóa + thang
4/127 đã tính trên train N15 (xem dòng NORM_CHECK).
