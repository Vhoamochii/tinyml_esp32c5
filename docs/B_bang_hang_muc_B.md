# Hang muc B - bang va do thi (4 fold V1/V2/V3/C)

Nguon: `pc/pc-sim/results/b_*.csv`, sinh boi `b_analysis` va `scripts/b_plots.py`. Head trien khai Q3i (Case 3/3r), M4b, 5 hat giong x 2 lich nhan.

## Bang theo tung o

Trung binh 10 luot (5 hat giong x 2 lich). Recall cu cham tren N15 ban ghi 17-20.

| fold | o | lop | recall moi 900 vg/ph (%) | recall cu truoc (%) | recall cu sau (%) | quen (diem) |
|---|---|---|---|---|---|---|
| C | K004 | K | 99.99 | 100.00 | 100.00 | 0.00 |
| C | KA16 | KA | 99.66 | 100.00 | 100.00 | 0.00 |
| C | KI14 | KI | 99.87 | 100.00 | 99.89 | 0.11 |
| V1 | K001 | K | 96.84 | 99.56 | 98.45 | 1.11 |
| V1 | KA04 | KA | 99.95 | 100.00 | 99.62 | 0.38 |
| V1 | KI04 | KI | 96.46 | 99.70 | 94.16 | 5.54 |
| V2 | K002 | K | 99.93 | 100.00 | 99.94 | 0.06 |
| V2 | KA15 | KA | 98.13 | 100.00 | 96.16 | 3.84 |
| V2 | KI16 | KI | 95.60 | 100.00 | 97.34 | 2.66 |
| V3 | K003 | K | 99.95 | 99.90 | 99.56 | 0.34 |
| V3 | KA15 | KA | 80.43 | 99.69 | 96.93 | 2.76 |
| V3 | KI17 | KI | 80.54 | 95.68 | 95.13 | 0.55 |

## So o R con mau 1500 vg/ph theo so mau 900 vg/ph da den

| mau 900 da den | C | V1 | V2 | V3 |
|---|---|---|---|---|
| 0.0 | 80.0 | 80.0 | 80.0 | 80.0 |
| 1000.0 | 72.0 | 72.0 | 72.0 | 72.0 |
| 2000.0 | 65.4 | 65.4 | 65.6 | 65.4 |
| 5000.0 | 53.0 | 53.0 | 53.2 | 53.0 |
| 10000.0 | 39.6 | 39.6 | 39.8 | 39.6 |
| 15000.0 | 33.2 | 33.2 | nan | 33.2 |

## Chi so phuc hoi sau doi toc do (D16)

So mau 900 vg/ph (trung vi 10 luot) den khi BA cua so truot 60 mau lan dau >= BA cu truoc doi toc do; ben vung = 10 cua so lien tiep dat nguong (dinh nghia cua stream_runner cu, E1b/E1e).

| head | fold | ba_truoc | quen | ba_moi | phuc_hoi_lan_dau | phuc_hoi_ben_vung | luot_khong_ben_vung |
|---|---|---|---|---|---|---|---|
| Q0_fp32 | C | 100.00 | 0.03 | 99.85 | 86.00 | 146.00 | 0 |
| Q0_fp32 | V1 | 99.78 | 2.67 | 97.80 | 111.00 | 258.00 | 0 |
| Q0_fp32 | V2 | 100.00 | 2.27 | 98.25 | 933.00 | 942.00 | 0 |
| Q0_fp32 | V3 | 98.42 | 0.39 | 87.54 | 8611.00 | 7661.00 | 4 |
| Q3i_int | C | 100.00 | 0.04 | 99.84 | 86.00 | 153.50 | 0 |
| Q3i_int | V1 | 99.75 | 2.34 | 97.75 | 152.50 | 318.00 | 0 |
| Q3i_int | V2 | 100.00 | 2.19 | 97.89 | 979.50 | 988.50 | 0 |
| Q3i_int | V3 | 98.42 | 1.22 | 86.97 | 8559.50 | 8620.00 | 3 |

## Quy tac chia P = lambda x d (de cuong 1 muc 3.3), vung nho chiu ap luc

Chia cung P+Q <= K-b, b = K - P_muc - Q (Q = max(2, K/5)), R reservoir trong b o; lambda = 1 nhan/buoc, d quan sat: P95 = 8, trung binh = 4. Trung binh 4 fold x 10 luot.

| K | policy | ba_moi | quen | quen_max_fold | nhan_mat | q_drops | peak_p |
|---|---|---|---|---|---|---|---|
| 16 | P_lambda_d95 | 95.08 | 15.35 | 52.37 | 0.00 | 9008.50 | 9 |
| 16 | P_lambda_dtb | 95.06 | 9.81 | 35.77 | 1501.38 | 7507.12 | 8 |
| 16 | san_mem_M4b | 95.72 | 19.38 | 51.13 | 0.00 | 9008.50 | 9 |
| 24 | P_lambda_d95 | 95.25 | 6.08 | 33.37 | 0.00 | 7507.00 | 9 |
| 24 | P_lambda_dtb | 95.12 | 6.28 | 32.03 | 0.00 | 7507.00 | 9 |
| 24 | san_mem_M4b | 95.61 | 19.46 | 53.09 | 0.00 | 7507.00 | 9 |
| 48 | P_lambda_d95 | 95.57 | 3.32 | 31.50 | 0.00 | 0.00 | 9 |
| 48 | P_lambda_dtb | 95.72 | 2.33 | 13.63 | 0.00 | 0.00 | 9 |
| 48 | san_mem_M4b | 95.74 | 2.20 | 14.17 | 0.00 | 0.00 | 9 |
| 100 | P_lambda_d95 | 95.70 | 1.30 | 4.57 | 0.00 | 0.00 | 9 |
| 100 | P_lambda_dtb | 95.68 | 1.23 | 8.63 | 0.00 | 0.00 | 9 |
| 100 | san_mem_M4b | 95.61 | 1.45 | 7.56 | 0.00 | 0.00 | 9 |

