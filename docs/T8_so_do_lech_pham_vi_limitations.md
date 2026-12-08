# T8 - Sổ độ lệch, câu phạm vi và Limitations

Trạng thái: **đã duyệt (2026-12-08)**; bổ sung số đo T4 trên bo cùng ngày; D17 và Limitation 9 đã duyệt (2026-12-09). Mỗi mục ghi căn cứ (commit, log) để người duyệt kiểm lại.

## 1. Sổ độ lệch so với đề cương

| # | Nội dung đề cương | Thực tế | Căn cứ | Ảnh hưởng và xử lý |
|---|---|---|---|---|
| D1 | Sáu ổ kiểm thử chỉ mở sau khi khóa cấu hình | Tập kiểm thử đã được chạy hai lần với giao thức cũ (W0 = 0, cập nhật không giới hạn, cách chọn ôn cũ) trước khi khóa cấu hình v2 | commit `2a3fe43`, `536d39d`; `log_case3_testset*.txt` | Mọi lựa chọn của v2 (r, lịch học, ngân sách, W0) chỉ dựa trên tập chọn cấu hình (`docs/T1_T5_bang_chon_cau_hinh.md`). Số liệu cũ trên tập kiểm thử không dùng để chọn và không đưa vào Bảng 5. T7 là lượt duy nhất của giao thức v2, không phải lần nhìn đầu tiên vào sáu ổ. |
| D2 | Sweep r = 0/25/50% cho kết quả theo từng mức | Ba log sweep cũ trùng từng chữ số; header `log_case3_cfg_r25.txt` ghi nhầm `r=50` | `logs_archive_v1_timing/`, `log_case3_cfg_r*.txt` | Probe T1 chứng minh sàn mềm không bao giờ bị chạm (`floor_blocks = 0`, P + Q ≤ 18 < K − b). Lỗi nhãn header là lỗi ghi log, không đổi kết quả. |
| D3 | `config_lock.json` v1.0.0 khớp firmware | v1 ghi r = 25%, firmware chạy r = 0% | `pc/config_lock.json` (git trước `a296b20`) | Thay bằng v2.0.0 sinh tự động (`scripts/lock_config.py`) kèm SHA256 artefact. |
| D4 | Case 1 và Case 3 cùng phép tính | Case 1 cũ dùng `Quant::identity()` (thang 1 thay vì 4/127), gửi lớp thật cùng cửa sổ, học ngay sau từng nhãn và không in BA; chỉ chạy thử 5 mẫu | `archive/wip_case1/`, `t5_eval_case1.rs` | Đây là khác biệt đã xác định giữa hai bảng số cũ (BA 78,99/91,63% so với 96,31%), chưa chứng minh là nguyên nhân duy nhất. Case 1 v2 dùng chung `tinyol-core`, cùng thang, nhãn chỉ ở PC; với bộ giả, mã kiểm tra trùng bản tham chiếu. |
| D5 | Chọn đều trong mẫu R đủ điều kiện, bỏ qua ID vừa học | `replay_draw` cũ quay số trên toàn R và mất lượt khi trúng ID vừa học | `mem_pool.rs` | v2 dùng `replay_draw_elig`, giữ quyền ôn khi chưa có mẫu hợp lệ. Kết quả v2 không so được từng bit với log cũ. |
| D6 | Báo tỷ lệ quá hạn vì P95 không thấy mọi lần trễ | Commit cũ loại điểm ngoại lai 414 ms khỏi thống kê | commit `6d564d9` | v2 không loại điểm nào; báo P99, max và số bước quá hạn. |
| D7 | Năm hạt giống định trước (đề xuất 11, 22, 33, 44, 55) | Dùng 42-46, khóa trước khi chạy v2 | `pc/config_lock.json` | Cả hai bộ đều định trước; không chọn hạt giống sau khi xem kết quả. |
| D8 | M = 2.000 byte cho vùng mẫu, Q tối đa 6 ô (đề xuất) | Giữ K = 100 ô (32 byte/ô trên RISC-V), Q = 20 | `[T7][CFG] cell_bytes/pool_bytes` | Q = 6 chạy như phân tích độ nhạy ở T5 (mất 1/3 mẫu ở lịch đợt). |
| D9 | Ngân sách thời gian cập nhật mỗi bước | Ngân sách tính bằng số SGD (4 lượt/bước), không bằng µs | `learner.rs` | Ngân sách đếm lượt giữ PC và bo tất định, cho phép đối chiếu mã kiểm tra; thời gian thực đo riêng và so với hạn 16 ms. |
| D10 | Bộ trích xuất INT8 huấn luyện trên PC, suy luận bằng LiteRT Micro | Bộ trích là hàm 16 đặc trưng thống kê/phổ cố định, lượng tử INT8 bằng chuẩn hóa + thang 4/127; không dùng LiteRT | `data_loader_vibdata.py`, `feature_extract.rs` | Không có trọng số trích xuất cần đối chiếu; mã INT8 PC-host khớp 12/12 cửa sổ. |
| D11 | Đối chiếu nguồn 832 cửa sổ | Không xác minh được (không có mã ổ hay mã băm) | `docs/T3_nguon_trong_so_W0.md` | W0 huấn luyện lại trên 8 ổ huấn luyện (SHA256 `8c59fadc...`). |
| D12 | Xen kẽ thứ tự chạy case trên cùng bo theo từng lượt | Hai firmware riêng; chạy theo khối (toàn bộ Case 1, rồi toàn bộ Case 3) | `scripts/board_session.sh t7` | BA, quên và nhãn khớp tất định, kiểm bằng mã kiểm tra PC-bo, nên thứ tự không đổi các chỉ số này. Thứ tự chỉ có thể ảnh hưởng số đo thời gian (nhiệt, trạng thái nguồn). |
| D13 | Đo năng lượng, Wi-Fi tắt/nhàn/truyền | Chưa đo | - | Đưa vào Limitations. |
| D14 | Chia cứng, chế độ làm đầy K, tắt học lại, giữ nguyên W0 | Chỉ chạy trên bản Rust tham chiếu PC | `logs/T1_sweep_config.txt` | Cùng mã `tinyol-core` với bo; chưa đo thời gian trên bo cho các biến thể này. |
| D15 | Bảng 5 có Case 1, 2, 3 | T7 chỉ gồm Case 1 và Case 3 (theo danh sách việc T1-T8) | - | Case 2 không chạy lại theo giao thức v2. |
| D16 | Chỉ số phục hồi sau đổi tốc độ (BA cửa sổ trượt) | Có ở `stream_runner` cũ, chưa có trong giao thức v2 | `stream_runner.rs` | Bổ sung sau nếu cần cho bài báo; không ảnh hưởng Bảng 5. |
| D17 | Ngưỡng quá hạn khóa trước khi mở tập kiểm thử | Phạm vi ngưỡng (vòng trên bo hay khứ hồi UART) chỉ được ghi rõ sau khi chạy Case 1 trên tập chọn cấu hình, trước T7 | `pc/config_lock.json` (`overdue_scope`), commit `2d4efbf` | Chốt theo câu phạm vi đã duyệt: ngưỡng áp cho vòng đo trên bo; quá hạn khứ hồi UART của Case 1 báo riêng (lịch đợt 2,47 ± 0,12% trên tập kiểm thử). Tập kiểm thử chưa mở tại thời điểm chốt (tag `t7-lock` sau commit này). |

## 2. Câu phạm vi (đường b của T4)

Trong luồng chính, bo phát lại 16 đặc trưng INT8 đã trích sẵn trên PC. Phép trích đặc trưng trên bo chỉ chạy trên một đoạn rung ngắn: 12 cửa sổ 1.024 mẫu của ba ổ chọn cấu hình, ở N09_M07_F10, bản ghi 1. Vì vậy các số BA mới, mức quên, nhãn khớp, P95 vòng và tỷ lệ quá hạn trong Bảng 5 chỉ thuộc phần phân loại và học. Chi phí trích đặc trưng được báo riêng bằng đồng hồ trích ở T4 và phải cộng thêm khi suy ra tải của toàn hệ thống. Đo trên bo (240 lần, 12 cửa sổ × 20 lặp, `logs/T4_extract_board_*.txt`): trích P95 = 35.131 µs, dự đoán P95 = 73 µs, cập nhật P95 = 161 µs, cả vòng P95 = 35.299 µs; cả 240/240 lần vượt hạn 16 ms. Vì vậy với bộ trích f32 hiện tại, bo không xử lý kịp luồng 64 kHz nếu tự trích đặc trưng; đây là lý do chọn đường b. Với Case 1, thời gian khứ hồi có UART do PC đo và được báo tách khỏi P95 vòng đo trên bo.

Kết luận chỉ áp dụng cho bo ESP32-C5 rev v1.0 chạy ở xung nhịp tối đa (`CpuClock::max`), các phiên bản ghi trong `pc/config_lock.json`, nhịp phát khai báo 16 ms mỗi cửa sổ (bước trượt 1.024 / 64.000 Hz) và sáu ổ kiểm thử. Độ trễ phản hồi trong thí nghiệm do phần mềm tạo theo hai lịch nhóm 9 (rải và đợt, trung bình 4 bước). Để ước lượng thời gian xác nhận của kỹ thuật viên tại nhà máy, cần có nhật ký hiện trường.

## 3. Limitations

1. Sáu ổ kiểm thử, mỗi lớp hai ổ, là quá ít để suy rộng. Kết quả cần được báo theo từng ổ và theo cặp (ổ, hạt giống); các cửa sổ cùng ổ không thay được cho số ổ độc lập.
2. Đổi tốc độ được tạo bằng cách nối hai đoạn đo ổn định (1.500 → 900 vòng/phút, cùng mô-men và tải). Kết quả mô tả sự thích nghi sau khi đổi điều kiện đo, không mô tả quá trình chuyển tốc liên tục.
3. Ở cấu hình đã khóa (K = 100, một yêu cầu nhãn mỗi bước, trễ ≤ 8 bước), sàn bảo vệ R không bao giờ có tác dụng. Câu hỏi "nên bảo vệ bao nhiêu ô cho mẫu cũ" chỉ có câu trả lời phân biệt được khi vùng nhớ chịu áp lực, tức K < 18/(1 − r), hoặc khi dùng chia cứng. Hai trường hợp này mới được khảo sát trên PC.
4. Học lại theo kiểu chọn đều trong R làm mức quên tăng so với tắt học lại (12,5 so với 10,5 điểm trên tập cấu hình). R bị mẫu 900 vòng/phút thay hết trong khoảng 100 bước sau khi đổi tốc độ. Giữ mẫu cũ theo lớp hoặc theo tốc độ (đề cương thực nghiệm mục 4.3) chưa được thử.
5. RAM đỉnh gồm cả bộ đệm đo đạc: ba histogram thời gian (3 × 16 KiB) ở cả hai case, và bảng nhãn của luồng (60 KiB) ở Case 3, vốn tự phát luồng trên bo. So RAM giữa hai case cần đọc cùng phần bóc tách này. Vùng nhớ mẫu chỉ chiếm `pool_bytes` (khoảng 3,8 KB).
6. Đồng hồ trên bo có độ phân giải 1 µs (`esp_hal::time::Instant`). Phép đo được lặp trong một phiên khởi động, không phải ba phiên độc lập như đề xuất.
7. Chưa đo năng lượng và chưa đo dưới các trạng thái Wi-Fi.
8. ESP32-C5 dùng target `riscv32imac`, không có FPU, nên mọi phép tính thực đều chạy bằng phần mềm. Số đo thời gian không chuyển sang được các vi điều khiển có FPU. Riêng phép trích (FFT f32 1.024 điểm và thống kê f64) mất khoảng 35 ms mỗi cửa sổ, gấp 2,2 lần hạn; chưa thử FFT điểm cố định, giảm số điểm hay cửa sổ chồng thưa hơn.
9. Mức quên trên tập kiểm thử (41,4 ± 0,8 điểm ở lịch rải, 41,1 ± 0,7 ở lịch đợt) cao gấp hơn ba lần trên tập chọn cấu hình (12,5 điểm). BA cũ 1.500 vòng/phút giảm từ 99,6% xuống khoảng 58% sau khi học luồng 900 vòng/phút, trong khi BA mới đạt 96,0-96,2%. Cấu hình chọn trên ba ổ chọn cấu hình vì vậy không giữ được kiến thức cũ trên sáu ổ kiểm thử; con số này được báo nguyên trạng, không chỉnh cấu hình sau khi xem tập kiểm thử.
