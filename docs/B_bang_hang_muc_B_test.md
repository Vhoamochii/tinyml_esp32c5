# Hang muc B - bang va do thi (tap kiem thu)

Nguon: `pc/pc-sim/results/b_*_test.csv`, sinh boi `b_analysis` va `scripts/b_plots.py`. Head trien khai Q3i (Case 3/3r), M4b, 5 hat giong x 2 lich nhan.

## Bang theo tung o

Trung binh 10 luot (5 hat giong x 2 lich). Recall cu cham tren N15 ban ghi 17-20.

| fold | o | lop | recall moi 900 vg/ph (%) | recall cu truoc (%) | recall cu sau (%) | quen (diem) |
|---|---|---|---|---|---|---|
| test | K005 | K | 96.74 | 99.99 | 94.17 | 5.82 |
| test | K006 | K | 92.55 | 100.00 | 85.13 | 14.87 |
| test | KA22 | KA | 94.69 | 99.67 | 86.06 | 13.61 |
| test | KA30 | KA | 86.01 | 99.38 | 96.19 | 3.19 |
| test | KI18 | KI | 95.85 | 99.98 | 89.21 | 10.77 |
| test | KI21 | KI | 95.08 | 99.89 | 93.74 | 6.15 |

## So o R con mau 1500 vg/ph theo so mau 900 vg/ph da den

| mau 900 da den | test |
|---|---|
| 0.0 | 80.0 |
| 1000.0 | 76.2 |
| 2000.0 | 72.8 |
| 5000.0 | 64.6 |
| 10000.0 | 53.4 |
| 15000.0 | 47.0 |

## Chi so phuc hoi sau doi toc do (D16)

So mau 900 vg/ph (trung vi 10 luot) den khi BA cua so truot 60 mau lan dau >= BA cu truoc doi toc do; ben vung = 10 cua so lien tiep dat nguong (dinh nghia cua stream_runner cu, E1b/E1e).

| head | fold | ba_truoc | quen | ba_moi | phuc_hoi_lan_dau | phuc_hoi_ben_vung | luot_khong_ben_vung |
|---|---|---|---|---|---|---|---|
| Q3i_int | test | 99.82 | 9.07 | 93.49 | 4533.00 | 5198.00 | 0 |
| Q3p_packed | test | 99.81 | 8.73 | 93.57 | 3999.00 | 5578.00 | 0 |

