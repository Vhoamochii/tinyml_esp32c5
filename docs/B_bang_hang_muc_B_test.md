# Hạng mục B - bảng và đồ thị (tập kiểm thử)

Nguồn: `pc/pc-sim/results/b_*_test.csv`, sinh bởi `b_analysis` và `scripts/b_plots.py`. Head triển khai Q3i (Case 3/3r), M4b, 5 hạt giống × 2 lịch nhãn.

## Bảng theo từng ổ

Trung bình 10 lượt (5 hạt giống × 2 lịch). Recall cũ chấm trên N15, bản ghi 17-20.

| Fold | Ổ | Lớp | Recall mới 900 vòng/phút (%) | Recall cũ trước (%) | Recall cũ sau (%) | Quên (điểm) |
|---|---|---|---|---|---|---|
| test | K005 | K | 96.74 | 99.99 | 94.17 | 5.82 |
| test | K006 | K | 92.55 | 100.00 | 85.13 | 14.87 |
| test | KA22 | KA | 94.69 | 99.67 | 86.06 | 13.61 |
| test | KA30 | KA | 86.01 | 99.38 | 96.19 | 3.19 |
| test | KI18 | KI | 95.85 | 99.98 | 89.21 | 10.77 |
| test | KI21 | KI | 95.08 | 99.89 | 93.74 | 6.15 |

## Số ô R còn mẫu 1.500 vòng/phút theo số mẫu 900 vòng/phút đã đến

| Mẫu 900 vòng/phút đã đến | test |
|---|---|
| 0.0 | 80.0 |
| 1000.0 | 76.2 |
| 2000.0 | 72.8 |
| 5000.0 | 64.6 |
| 10000.0 | 53.4 |
| 15000.0 | 47.0 |

## Chỉ số phục hồi sau đổi tốc độ (D16)

Số mẫu 900 vòng/phút (trung vị 10 lượt) đến khi BA cửa sổ trượt 60 mẫu lần đầu ≥ BA cũ trước đổi tốc độ; bền vững = 10 cửa sổ liên tiếp đạt ngưỡng (định nghĩa của `stream_runner` cũ, E1b/E1e).

| Head | Fold | BA cũ trước (%) | Quên (điểm) | BA mới (%) | Phục hồi lần đầu (mẫu) | Phục hồi bền vững (mẫu) | Lượt không bền vững |
|---|---|---|---|---|---|---|---|
| Q3i_int | test | 99.82 | 9.07 | 93.49 | 4533.00 | 5198.00 | 0 |
| Q3p_packed | test | 99.81 | 8.73 | 93.57 | 3999.00 | 5578.00 | 0 |

