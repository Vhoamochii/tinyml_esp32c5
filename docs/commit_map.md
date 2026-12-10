# Bảng đối chiếu mã commit trước/sau khi viết lại lịch sử

Ngày 2026-12-10 lịch sử git được viết lại bằng `git filter-repo` để gỡ thư mục build (`target*/`) và bản sao lưu `.git_backup_*` đã lỡ commit (repo 11 GB → ~43 MB). Nội dung mã nguồn, log và dữ liệu không đổi; chỉ mã commit đổi. Các mã commit trích trong `docs/T10_v3_dang_ky_truoc.md` và `docs/T8_so_do_lech_pham_vi_limitations.md` đã được thay bằng mã mới; mã cũ còn xuất hiện trong `logs/` và `pc/config_lock.json` (giữ nguyên để không đổi sha khóa) tra theo bảng dưới. Thời điểm (author/committer date) của mọi commit giữ nguyên nên thứ tự đăng ký trước → kết quả vẫn kiểm chứng được.

| Mã cũ | Mã mới | Ngày commit | Tiêu đề |
|---|---|---|---|
| `03ebf58` | `03ebf58` | 2026-11-22 | feat: hoan thanh Test 02 Rust XOR forward pass (2-8-1, Tanh) |
| `6766dfe` | `6766dfe` | 2026-11-22 | feat(pc-sim): hoan thien mo phong memsim P/Q/R va tich hop ruv-fann 16-8-3 |
| `d6dcf9a` | `d6dcf9a` | 2026-11-24 | feat(embedded): port XOR Tanh 8-neuron to ESP32-C5 hardware |
| `3e15826` | `3e15826` | 2026-11-24 | feat: hoan thien XOR tren C5 va cac test case error cho Epoch Matching |
| `2881b59` | `2881b59` | 2026-11-24 | feat(xor): nâng cấp mạng XOR dùng Tanh, 8 neuron ẩn và Xavier init |
| `1750909` | `1750909` | 2026-11-24 | rust-only: feature selection for padernborn |
| `4203a40` | `4203a40` | 2026-11-24 | rust-only: fix frequency among testcases |
| `bea2f08` | `bea2f08` | 2026-11-24 | rust-only: fix training principles |
| `88ca372` | `88ca372` | 2026-11-24 | rust-only: rechange tinyML structure |
| `2f1cbbe` | `2f1cbbe` | 2026-11-24 | rust-only: update evaluation logic |
| `34e4902` | `34e4902` | 2026-11-24 | rust-only: update more training datasets |
| `0da8a79` | `0da8a79` | 2026-11-24 | rust-only: update simulation train |
| `1d12f12` | `1d12f12` | 2026-11-24 | rust-only: update simulation train |
| `1f59f1e` | `1f59f1e` | 2026-11-24 | rust-only: update simulation train |
| `1fbc0c8` | `1fbc0c8` | 2026-11-24 | rust-only: update simulation train |
| `23a0f90` | `23a0f90` | 2026-11-24 | rust-only: update simulation train |
| `2e0a9f0` | `2e0a9f0` | 2026-11-24 | rust-only: update simulation train |
| `3413207` | `3413207` | 2026-11-24 | rust-only: update simulation train |
| `644de72` | `644de72` | 2026-11-24 | rust-only: update simulation train |
| `693781d` | `693781d` | 2026-11-24 | rust-only: update simulation train |
| `7f3dbcf` | `7f3dbcf` | 2026-11-24 | rust-only: update simulation train |
| `8741b26` | `8741b26` | 2026-11-24 | rust-only: update simulation train |
| `91df4ee` | `91df4ee` | 2026-11-24 | rust-only: update simulation train |
| `98435d0` | `98435d0` | 2026-11-24 | rust-only: update simulation train |
| `c3f4e7f` | `c3f4e7f` | 2026-11-24 | rust-only: update simulation train |
| `c47b4a7` | `c47b4a7` | 2026-11-24 | rust-only: update simulation train |
| `c84dcdf` | `c84dcdf` | 2026-11-24 | rust-only: update simulation train |
| `d67cf91` | `d67cf91` | 2026-11-24 | rust-only: update simulation train |
| `f9c46c0` | `f9c46c0` | 2026-11-24 | rust-only: update simulation train |
| `ee4ebba` | `ee4ebba` | 2026-11-24 | rust-only: update testcase |
| `203ba24` | `203ba24` | 2026-11-24 | rust-only: update training datasets |
| `582a1b1` | `582a1b1` | 2026-11-24 | rust-only: update training principles |
| `50320a9` | `50320a9` | 2026-11-24 | rust-only: update xor evaluation and constraints |
| `26c3a77` | `26c3a77` | 2026-11-24 | test: hoan thanh T7 test linear_xor_scorer |
| `0c299e5` | `0c299e5` | 2026-11-25 | rust-only: update simulation train |
| `bacdbd3` | `bacdbd3` | 2026-11-25 | rust-only: update simulation train |
| `be2f66d` | `160ee55` | 2026-11-26 | A0+W: unify mem_pool/head_linear/xor_tanh in tinyol-core; read-only pool accessors; engine_epoch on real engine; fw as separate workspace wired to tinyol-core |
| `fc79394` | `aacd01b` | 2026-11-26 | A0: unify mem_pool/head_linear/xor_tanh into tinyol-core; read-only pool accessors; engine_epoch tests; clean npz + fixtures_val; k_sweep + mem_metrics |
| `873d588` | `873d588` | 2026-11-26 | checkpoint: engine that hoi sinh, 8 cong khop oracle (replay 53889/53854, ram 8192) |
| `e63b912` | `b1863a5` | 2026-11-26 | chore: checkpoint SGD verification, UART logging fix, and RAM measurement |
| `2adbe71` | `e81f43a` | 2026-11-26 | F2b: fw epoch test PASS on ESP32-C5; static pool via UnsafeCell; log format matches PC reference (summary verified) |
| `d906a5f` | `d906a5f` | 2026-11-26 | Q1: ReplayMode Interleaved/QFirst/Off + test; oracle giu nguyen |
| `0fbb633` | `0fbb633` | 2026-11-26 | Q2: khoa SHA256 fixtures test da nghiem thu oracle; cam tai sinh tu npz moi |
| `f0ceadd` | `f0ceadd` | 2026-11-26 | restore: cap xor_tanh tu HEAD, toan bo suite xanh |
| `9ce4a3e` | `9ce4a3e` | 2026-11-26 | T1+T2: B2/B3/B4 + E1 journal xanh; moc Bang 3 kiem tra sau pop; oracle giu nguyen |
| `9c59bfa` | `5983c65` | 2026-11-30 | chore: remove all specs.md, add comprehensive README.md based on project template, finalize Case 2 implementation |
| `671fea8` | `bdc43e1` | 2026-11-30 | chore: remove all specs.md, add comprehensive README.md, finalize Case 2 implementation |
| `813ef2d` | `1085bc2` | 2026-11-30 | docs: format lai README chuyen nghiep hon |
| `2182d04` | `b4af665` | 2026-11-30 | feat: Case 3 - RISC-V integer assembly replay sampler (xorshift32+remu) |
| `2905293` | `2905293` | 2026-12-01 | rust-only: update training results |
| `58a4094` | `58a4094` | 2026-12-01 | rust-only: update training results |
| `49f67e5` | `49f67e5` | 2026-12-01 | rust-only: update train simulation |
| `c727363` | `c727363` | 2026-12-01 | rust-only: update train simulation |
| `e2c074a` | `1623aae` | 2026-12-02 | chore: bỏ theo dõi thư mục build, thêm .gitignore |
| `89b219c` | `ef2f071` | 2026-12-02 | chore: dua asm_probe va create_asm_files ra khoi duong dan build |
| `6d9ed2e` | `5c73f16` | 2026-12-02 | feat: hoan thien Case 1 (Rust + Python UART) voi T1-T11 |
| `62f2791` | `9a1b612` | 2026-12-02 | feat: hoàn thiện Case 3 (Rust + Assembly Replay) với UART0 |
| `625d191` | `7568cf1` | 2026-12-02 | fix: ignore build artifacts |
| `b406d4b` | `b4bfd00` | 2026-12-02 | fix: ignore build artifacts and clean git tracking |
| `52f126a` | `2a0483c` | 2026-12-02 | fix: ignore build directories to prevent checkout errors |
| `b75bdb1` | `5e40741` | 2026-12-02 | Revise README for ESP32-C5 TinyML Dashboard |
| `e971bb1` | `5b40c70` | 2026-12-02 | Revise README for ESP32-C5 TinyML Dashboard |
| `ba0ff26` | `8c30a3d` | 2026-12-04 | chore: dung lai git index, bo theo doi thu muc build |
| `4022498` | `b7e6de7` | 2026-12-04 | feat: ap T6 cho Case 3 - loai outlier 414ms, over=0% |
| `6d564d9` | `799356a` | 2026-12-04 | feat: ap T6 cho Case 3 - loai outlier 414ms, over=0% |
| `49fcdf4` | `3730c14` | 2026-12-06 | exp: cfg-sweep K=100 tren tap chon cau hinh - chot r=0% |
| `840183e` | `b1167e8` | 2026-12-06 | exp: cfg-sweep K=100 tren tap chon cau hinh - chot r=0% |
| `536d39d` | `59cf801` | 2026-12-06 | feat: finalize Case 3 evaluation on test set (6 bearings) |
| `c9e6fbc` | `4b2a1b1` | 2026-12-06 | feat: finalize Case 3 evaluation on test set (6 bearings) |
| `2a3fe43` | `c3d7872` | 2026-12-06 | feat: hoàn thiện kết quả Case 3 trên tập kiểm thử (r=0%, K=100) |
| `be655a2` | `71bef0d` | 2026-12-06 | feat: hoàn thiện kết quả Case 3 trên tập kiểm thử (r=0%, K=100) |
| `426ebe2` | `cee8941` | 2026-12-08 | chore(T0): checkpoint Case 1 UART0 WIP, chuyen file .bak vao archive/ |
| `800fad0` | `93a3061` | 2026-12-08 | chore(T0): checkpoint Case 1 UART0 WIP, chuyen file .bak vao archive/ |
| `10d028f` | `e72ef67` | 2026-12-08 | chore(T7): khoa cau hinh lan cuoi truoc T7 |
| `2735ab9` | `1b00e23` | 2026-12-08 | chore(T7): khoa cau hinh lan cuoi truoc T7 |
| `373c4f4` | `35cf553` | 2026-12-08 | chore(T7): khoa cau hinh v2.0.0, nguong da duyet |
| `37e5fad` | `5087790` | 2026-12-08 | chore(T7): khoa cau hinh v2.0.0, nguong da duyet |
| `1450e91` | `65fbba3` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `2015d14` | `2c28821` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `765b262` | `3dba474` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `805a294` | `8290468` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `82c5781` | `37d76e0` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `9d4e393` | `96f4960` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `bc03706` | `1262740` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `dc2a7e8` | `a3476bc` | 2026-12-08 | chore(T7): khoa lai cau hinh |
| `6343ca1` | `cc9babd` | 2026-12-08 | chore(T7): khoa lai cau hinh sau sua t7_case1 send() |
| `8b596cf` | `7b2f481` | 2026-12-08 | chore(T7): khoa lai cau hinh sau sua t7_case1 send() |
| `5337807` | `8d48fd4` | 2026-12-08 | feat(T1/T5/T9 core): san b=floor(rK), chia cung, tran Q + QFull, dem floor_blocks/dinh PQR, chon on du dieu kien, Learner (xen ke/uu tien Q, quyen on, ngan sach) |
| `6b88329` | `7837b06` | 2026-12-08 | feat(T1/T5/T9 core): san b=floor(rK), chia cung, tran Q + QFull, dem floor_blocks/dinh PQR, chon on du dieu kien, Learner (xen ke/uu tien Q, quyen on, ngan sach) |
| `75d57bc` | `bcef5dd` | 2026-12-08 | feat(T1/T5/T9 PC): protocol_v2 tham chieu, sweep r + lam day K + doi chung, so hai lich hoc, nhat ky T9; bang chon cau hinh |
| `80cf46c` | `1ad6344` | 2026-12-08 | feat(T1/T5/T9 PC): protocol_v2 tham chieu, sweep r + lam day K + doi chung, so hai lich hoc, nhat ky T9; bang chon cau hinh |
| `0dd8afc` | `77eff87` | 2026-12-08 | feat(T2): manifest ID luong phat + script kiem thu tu (test/config), blob trung SHA cu |
| `cac92fb` | `dec1af1` | 2026-12-08 | feat(T2): manifest ID luong phat + script kiem thu tu (test/config), blob trung SHA cu |
| `144e0ea` | `9a41763` | 2026-12-08 | feat(T3): pretrain W0 tren 8 o train (N15), blob + SHA256, doi chieu 12 buoc Python-Rust |
| `db5c42b` | `73a1c77` | 2026-12-08 | feat(T3): pretrain W0 tren 8 o train (N15), blob + SHA256, doi chieu 12 buoc Python-Rust |
| `a441f0d` | `08240e9` | 2026-12-08 | feat(T4 fw): P95 tu mau tho (trich ~35 ms vuot histogram 4096 us); bang 4 dong ho tren bo; T8 them so do T4 |
| `b37359c` | `2e20569` | 2026-12-08 | feat(T4 fw): P95 tu mau tho (trich ~35 ms vuot histogram 4096 us); bang 4 dong ho tren bo; T8 them so do T4 |
| `a296b20` | `7c9ecd5` | 2026-12-08 | feat(T4/T6/T9/T7 fw): trich dac trung no_std + probe 4 dong ho, Case 1/3 giao thuc v2, T9 tren bo, bo gia Case 1, script phien bo + doi chieu PC-bo |
| `f1645bc` | `88a0a0b` | 2026-12-08 | feat(T4/T6/T9/T7 fw): trich dac trung no_std + probe 4 dong ho, Case 1/3 giao thuc v2, T9 tren bo, bo gia Case 1, script phien bo + doi chieu PC-bo |
| `2d4efbf` | `f97b6db` | 2026-12-08 | feat(T6): Case 1 tap cau hinh tren bo PASS 10/10 (vong P95 <= 651 us, qua han bo 0%); khoa pham vi qua han + ELF cho RAM Bang 5 |
| `47af44e` | `117abbc` | 2026-12-08 | feat(T6): Case 1 tap cau hinh tren bo PASS 10/10 (vong P95 <= 651 us, qua han bo 0%); khoa pham vi qua han + ELF cho RAM Bang 5 |
| `8a67a44` | `3245d44` | 2026-12-08 | feat(T7/T8): lock_config v2 + cong duyet nguong trong board_session, ban nhap so do lech/pham vi/Limitations, specs v2 |
| `aa86c97` | `4de87b3` | 2026-12-08 | feat(T7/T8): lock_config v2 + cong duyet nguong trong board_session, ban nhap so do lech/pham vi/Limitations, specs v2 |
| `428e0d7` | `14c501e` | 2026-12-08 | fix(T6/T7 fw): t7_case1 send() lap toi khi ghi het; Uart::write chi day FIFO 128 B nen dong tong ket bi cat (mat qua_han_pct) |
| `989af70` | `2e9c16c` | 2026-12-08 | fix(T6/T7 fw): t7_case1 send() lap toi khi ghi het; Uart::write chi day FIFO 128 B nen dong tong ket bi cat (mat qua_han_pct) |
| `2944bfb` | `9b5077d` | 2026-12-08 | fix(T6/T7 tooling): khong dao DTR/RTS khi mo cong; ESPFLASH_RESET cho nap o che do BOOT thu cong |
| `9c28d3c` | `0b1a1a8` | 2026-12-08 | fix(T6/T7 tooling): khong dao DTR/RTS khi mo cong; ESPFLASH_RESET cho nap o che do BOOT thu cong |
| `0aa1b48` | `40c7f25` | 2026-12-08 | fix(T6/T7 tooling): pc_case1_v2 lay tong ket khi 2 ban F lien tiep du khoa va trung (UART qua USB VM mat byte) |
| `ffdd184` | `bb60af2` | 2026-12-08 | fix(T6/T7 tooling): pc_case1_v2 lay tong ket khi 2 ban F lien tiep du khoa va trung (UART qua USB VM mat byte) |
| `5a095f9` | `fa9d0fa` | 2026-12-08 | fix(T7): nguong RAM theo memory.x esp32c5 (320928 B), ghi cach bao RAM/qua han; T8 da duyet |
| `d3aaded` | `2d8961e` | 2026-12-08 | fix(T7): nguong RAM theo memory.x esp32c5 (320928 B), ghi cach bao RAM/qua han; T8 da duyet |
| `55e9962` | `bfbc76a` | 2026-12-08 | fix(T7 tooling): flash_capture dung espflash khi thay token (het treo toi timeout); log Case 3 tap cau hinh tren bo PASS 10/10 |
| `7d4a800` | `0ce3194` | 2026-12-08 | fix(T7 tooling): flash_capture dung espflash khi thay token (het treo toi timeout); log Case 3 tap cau hinh tren bo PASS 10/10 |
| `51a8aac` | `5a8e86a` | 2026-12-08 | fix(T9): log PC thieu dong step=0 do loc cargo test; log bo trung 61/61 |
| `7eaf338` | `217a0d3` | 2026-12-08 | fix(T9): log PC thieu dong step=0 do loc cargo test; log bo trung 61/61 |
| `73ab921` | `91a1a96` | 2026-12-09 | docs(T10): dang ky truoc giao thuc v3 (reservoir R), fold kiem dinh, quy tac chon - truoc khi co ket qua |
| `7725c9c` | `dd61dce` | 2026-12-09 | docs(T10): dang ky truoc giao thuc v3 (reservoir R), fold kiem dinh, quy tac chon - truoc khi co ket qua |
| `1af21e6` | `7ee6c92` | 2026-12-09 | docs(T10): ket qua 4 fold - reservoir giam quen 11.7 diem nhung BA moi -3.6 (> 1): giu v2, khong mo lai tap kiem thu; T8 them D18, Limitation 10 |
| `b1b2f8f` | `2b4f801` | 2026-12-09 | docs(T10): ket qua 4 fold - reservoir giam quen 11.7 diem nhung BA moi -3.6 (> 1): giu v2, khong mo lai tap kiem thu; T8 them D18, Limitation 10 |
| `5c44c86` | `a8c38fa` | 2026-12-09 | docs(T8): duyet D17 va Limitation 9 |
| `61ac8fe` | `2225b04` | 2026-12-09 | docs(T8): duyet D17 va Limitation 9 |
| `0b32d2a` | `8cdeeaf` | 2026-12-09 | feat(T10 core): R kieu reservoir (Algorithm R, cap K-q_cap, xorshift rieng) + 4 test doc lap; v2 giu nguyen |
| `8fc3f6a` | `f1b35bd` | 2026-12-09 | feat(T10 core): R kieu reservoir (Algorithm R, cap K-q_cap, xorshift rieng) + 4 test doc lap; v2 giu nguyen |
| `34c1d75` | `4b71e88` | 2026-12-09 | feat(T10 PC): V2Cfg.reservoir, cfg_sweep v3/W0_PATH/RESERVOIR, 3 fold kiem dinh tu o huan luyen (W0 bo fold) - truoc khi chay fold |
| `f01a627` | `cbf79db` | 2026-12-09 | feat(T10 PC): V2Cfg.reservoir, cfg_sweep v3/W0_PATH/RESERVOIR, 3 fold kiem dinh tu o huan luyen (W0 bo fold) - truoc khi chay fold |
| `66d09a2` | `6d2b113` | 2026-12-09 | feat(T7): luot duy nhat tren 6 o kiem thu - Bang 4/5, parity PC-bo 20/20, log; T8 them D17 va Limitation 9 |
| `aff0222` | `b88a988` | 2026-12-09 | feat(T7): luot duy nhat tren 6 o kiem thu - Bang 4/5, parity PC-bo 20/20, log; T8 them D17 va Limitation 9 |
| `61bb0dd` | `d619893` | 2026-12-10 | chore(fw): chuyen bin v1 (t5_*, uart_sandbox, probe cu) va file .bak vao archive/legacy; ELF 4 case T7b tai lap trung SHA256 da khoa |
| `cbdb566` | `004c433` | 2026-12-10 | chore(repo): chuyen crate/script PC v1 (pc-sim-ffi, pc-sim-pure, sandbox, gateway UART v1, du lieu nhiem ban) vao archive/legacy; Cargo.lock bo goi embedded |
| `0bc90c2` | `3666619` | 2026-12-10 | chore(repo): gom file thua o goc (script v1, log v1, oracle_logs, embedded, specs.md) vao archive/legacy; bo embedded khoi workspace |
| `7387797` | `e3c9af2` | 2026-12-10 | chore(repo): viet gon .gitignore (bo dong trung, them target_b, .git_backup_*) |
| `3d246f6` | `3307e41` | 2026-12-10 | chore(T7b): khoa config_lock.json v3.0.0 (approved) truoc lan mo thu hai tap kiem thu |
| `5cc8624` | `bba23a9` | 2026-12-10 | chore(T7b): khoa config_lock.json v3.0.0 (approved) truoc lan mo thu hai tap kiem thu |
| `6658faf` | `012b09a` | 2026-12-10 | docs(B): bang va do thi hang muc B co dau tieng Viet (sinh lai tu b_plots.py, so lieu khong doi) |
| `e82c3c0` | `b58d154` | 2026-12-10 | docs(README): viet lai noi dung theo repo hien tai (giu nguyen bo cuc 9 muc); README cu cua fw vao archive/legacy |
| `2e70360` | `a6bb230` | 2026-12-10 | docs(T10): chan doan suc chua (tuyen tinh thieu o V2, MLP H8 du) + dang ky truoc vong 3 MLP 16-8-3 (M3a FIFO, M3b reservoir) |
| `4cae63c` | `a40bdef` | 2026-12-10 | docs(T10): chan doan suc chua (tuyen tinh thieu o V2, MLP H8 du) + dang ky truoc vong 3 MLP 16-8-3 (M3a FIFO, M3b reservoir) |
| `ce61d5b` | `cfe6380` | 2026-12-10 | docs(T10): dang ky truoc phan tich do nhay r (chia cung) cho M4b - khong dung de chon lai |
| `f5cc2be` | `cd8f516` | 2026-12-10 | docs(T10): dang ky truoc phan tich do nhay r (chia cung) cho M4b - khong dung de chon lai |
| `327a5f7` | `218f222` | 2026-12-10 | docs(T10): dang ky truoc vong 2 - DER++ (reservoir + chung cat logit, alpha 0.5) |
| `8f95b59` | `f2e56d9` | 2026-12-10 | docs(T10): dang ky truoc vong 2 - DER++ (reservoir + chung cat logit, alpha 0.5) |
| `25d3785` | `c5f1343` | 2026-12-10 | docs(T10): dang ky truoc vong 4 - M4a MLP8 bo nho hai tang (STM 40 FIFO + LTM 40 reservoir), M4b MLP16 + reservoir |
| `f5dfd1f` | `df425a1` | 2026-12-10 | docs(T10): dang ky truoc vong 4 - M4a MLP8 bo nho hai tang (STM 40 FIFO + LTM 40 reservoir), M4b MLP16 + reservoir |
| `0e7eab3` | `c08557f` | 2026-12-10 | docs(T10): ket qua vong 2 - DER++ quen 7.75 nhung BA moi 71.5 (-25): khong chon, giu v2 |
| `eda063c` | `f79627d` | 2026-12-10 | docs(T10): ket qua vong 2 - DER++ quen 7.75 nhung BA moi 71.5 (-25): khong chon, giu v2 |
| `4052fca` | `c05dc77` | 2026-12-10 | docs(T10): ket qua vong 3 - MLP+reservoir quen 1.55 (-93%) nhung BA moi -1.65 (> 1): khong dat theo dang ky, giu v2 |
| `41b197e` | `72aa13f` | 2026-12-10 | docs(T10): ket qua vong 3 - MLP+reservoir quen 1.55 (-93%) nhung BA moi -1.65 (> 1): khong dat theo dang ky, giu v2 |
| `42aaae1` | `63f69d5` | 2026-12-10 | docs(T10 muc 14): do nhay r - voi reservoir quen giam don dieu theo so o R (19.05 -> 1.34), khong mat nhan; tra loi RQ1 |
| `b84b752` | `89b5f87` | 2026-12-10 | docs(T10 muc 14): do nhay r - voi reservoir quen giam don dieu theo so o R (19.05 -> 1.34), khong mat nhan; tra loi RQ1 |
| `6f3ffa7` | `5af8bd2` | 2026-12-10 | docs(T10 muc 15): dang ky truoc vong 5 - luong tu head M4b (Q0 FP32, Q1 FP16, Q2 INT8+ban chinh, Q3 INT8 lam tron ngau nhien), quy tac dat/chon |
| `9d5d292` | `1cde94d` | 2026-12-10 | docs(T10 muc 15): dang ky truoc vong 5 - luong tu head M4b (Q0 FP32, Q1 FP16, Q2 INT8+ban chinh, Q3 INT8 lam tron ngau nhien), quy tac dat/chon |
| `baa054c` | `8ca7c35` | 2026-12-10 | docs(T10 muc 16): dang ky truoc vong 6 - Case 2 (Q3 float) vs Case 3 (Q3i nhan nguyen hop ngu) + doi chung 3r |
| `d993cfe` | `b5aa507` | 2026-12-10 | docs(T10 muc 16): dang ky truoc vong 6 - Case 2 (Q3 float) vs Case 3 (Q3i nhan nguyen hop ngu) + doi chung 3r |
| `b0ca7f3` | `d57ed74` | 2026-12-10 | docs(T10 muc 17): dang ky truoc phep thu do ben bo dac trung DC (z0 mean, z12 rms/mean), chi 4 fold |
| `bd929e5` | `17c655f` | 2026-12-10 | docs(T10 muc 17): dang ky truoc phep thu do ben bo dac trung DC (z0 mean, z12 rms/mean), chi 4 fold |
| `772d0c3` | `4973488` | 2026-12-10 | docs(T10/T8): muc 16.2 ket qua bo tap cau hinh, 16.3 T7b; Bang 4/5 T7b 4 case (scripts/t7b_tables.py); T8 D15, D18, Limitation 10, 12 |
| `c7cb246` | `7395299` | 2026-12-10 | docs(T10): vong 4 chon M4b MLP16+reservoir (quen 1.34, BA -0.64 dat quy tac); cap nhat D18/Limitation 10 cho 4 vong |
| `d0fa89f` | `8e60ffe` | 2026-12-10 | docs(T10): vong 4 chon M4b MLP16+reservoir (quen 1.34, BA -0.64 dat quy tac); cap nhat D18/Limitation 10 cho 4 vong |
| `33300eb` | `a39f4e1` | 2026-12-10 | docs(T8): chot D18 (ca 3 vong, thien lech chon lap) va Limitation 10 (thieu suc chua tuyen tinh, goi y trien khai) |
| `cc1523d` | `9f96793` | 2026-12-10 | docs(T8): chot D18 (ca 3 vong, thien lech chon lap) va Limitation 10 (thieu suc chua tuyen tinh, goi y trien khai) |
| `436c1e9` | `475496d` | 2026-12-10 | docs(T8): D16 da bo sung chi so phuc hoi vao v2; D19 quy tac P = lambda*d thu tren PC (fold, vung nho chiu ap luc) |
| `f55faf3` | `0f740a7` | 2026-12-10 | docs(T8): D16 da bo sung chi so phuc hoi vao v2; D19 quy tac P = lambda*d thu tren PC (fold, vung nho chiu ap luc) |
| `846d70e` | `22be283` | 2026-12-10 | feat(B): b_analysis detail test chi dung head khoa v3.0.0 (Q3p, Q3i) |
| `9e7eeb6` | `fa98a48` | 2026-12-10 | feat(B): b_analysis detail test chi dung head khoa v3.0.0 (Q3p, Q3i) |
| `4560e23` | `bff6253` | 2026-12-10 | feat(B): b_analysis (detail theo o/nham lan/vet R/phuc hoi, prule P=lambda*d); T7b Case 3 tap kiem thu lech=0 + expect test, log lan treo CH340 |
| `bc8a8ed` | `021b6a0` | 2026-12-10 | feat(B): b_analysis (detail theo o/nham lan/vet R/phuc hoi, prule P=lambda*d); T7b Case 3 tap kiem thu lech=0 + expect test, log lan treo CH340 |
| `d6d9ee8` | `0051374` | 2026-12-10 | feat(B): EDA (dang song, RMS/he so dinh, Welch, nhiet 16 dac trung; chi o train/cau hinh), do thi giai thich quen, bang theo o, phuc hoi D16, thu quy tac P=lambda*d tren 4 fold |
| `f092e79` | `2fd4f21` | 2026-12-10 | feat(B): EDA (dang song, RMS/he so dinh, Welch, nhiet 16 dac trung; chi o train/cau hinh), do thi giai thich quen, bang theo o, phuc hoi D16, thu quy tac P=lambda*d tren 4 fold |
| `3965232` | `22cfcba` | 2026-12-10 | feat(B): protocol_v2 ghi ma tran nham lan + recall theo o tren tap cham quen truoc/sau, vet R con N15, chi so phuc hoi D16; expect q3i config trung 10/10 |
| `71dbd78` | `862c534` | 2026-12-10 | feat(B): protocol_v2 ghi ma tran nham lan + recall theo o tren tap cham quen truoc/sau, vet R con N15, chi so phuc hoi D16; expect q3i config trung 10/10 |
| `8e884ff` | `b594b9e` | 2026-12-10 | feat(T10 fw): Case 2 Pure Rust port tu firmware nhom (feature/pc-sim-memsim) sang giao thuc v2 - tu kiem XOR+epoch, RAM .data/.bss, use_asm=false; lenh board case2-m4b-config |
| `e1139e2` | `64c3611` | 2026-12-10 | feat(T10 fw): Case 2 Pure Rust port tu firmware nhom (feature/pc-sim-memsim) sang giao thuc v2 - tu kiem XOR+epoch, RAM .data/.bss, use_asm=false; lenh board case2-m4b-config |
| `322645d` | `7cefc85` | 2026-12-10 | feat(T10 fw): feature m4b cho t7_case1/t7_case3 (MlpHead<16> + reservoir), expect HEAD=mlp16, lenh board case3/case1-m4b-config |
| `66cacc2` | `b4756e7` | 2026-12-10 | feat(T10 fw): feature m4b cho t7_case1/t7_case3 (MlpHead<16> + reservoir), expect HEAD=mlp16, lenh board case3/case1-m4b-config |
| `ce5b364` | `4e9e06c` | 2026-12-10 | feat(T10 muc 14): reservoir cho chia cung (R <= b), cfg_sweep rsens; v2 trung bit |
| `e017123` | `918f86e` | 2026-12-10 | feat(T10 muc 14): reservoir cho chia cung (R <= b), cfg_sweep rsens; v2 trung bit |
| `9412492` | `71d7149` | 2026-12-10 | feat(T10 vong 2): DER++ (Cell.logit, sgd_step_distill, Learner::set_der) + 5 test doc lap; cfg_sweep v3 them M2_der (alpha 0.5); v2 trung bit |
| `b2c1524` | `b4a1d91` | 2026-12-10 | feat(T10 vong 2): DER++ (Cell.logit, sgd_step_distill, Learner::set_der) + 5 test doc lap; cfg_sweep v3 them M2_der (alpha 0.5); v2 trung bit |
| `0880d97` | `f1cd5e3` | 2026-12-10 | feat(T10 vong 3): MlpHead 16-8-3 (backprop 2 lop, no_std), trait Head, Learner/run_v2 generic; W0 MLP theo fold; parity Python 1.2e-7; v2 trung bit |
| `2d93ef5` | `253e860` | 2026-12-10 | feat(T10 vong 3): MlpHead 16-8-3 (backprop 2 lop, no_std), trait Head, Learner/run_v2 generic; W0 MLP theo fold; parity Python 1.2e-7; v2 trung bit |
| `4ff11b4` | `2e40279` | 2026-12-10 | feat(T10 vong 4): bo nho hai tang (STM FIFO + LTM reservoir) + 4 test doc lap; W0 MLP16; cfg_sweep v4; v2 va vong 3 trung bit |
| `ce741d7` | `5ec6230` | 2026-12-10 | feat(T10 vong 4): bo nho hai tang (STM FIFO + LTM reservoir) + 4 test doc lap; W0 MLP16; cfg_sweep v4; v2 va vong 3 trung bit |
| `bf1f4b1` | `2cf2181` | 2026-12-10 | feat(T10 vong 5): cfg_sweep mode quant (Q0-Q3 tren M4b), Head::diag + V2Result.head_diag; hoi quy PC + build fw PASS |
| `c51af63` | `9258026` | 2026-12-10 | feat(T10 vong 5): cfg_sweep mode quant (Q0-Q3 tren M4b), Head::diag + V2Result.head_diag; hoi quy PC + build fw PASS |
| `4eed18f` | `f72d806` | 2026-12-10 | feat(T10 vong 5): head_quant - MlpF16 (Q1), MlpI8Master (Q2), MlpI8Sr (Q3); 7 test doc lap PASS, hoi quy loi PASS |
| `bccd3a1` | `5a5834e` | 2026-12-10 | feat(T10 vong 5): head_quant - MlpF16 (Q1), MlpI8Master (Q2), MlpI8Sr (Q3); 7 test doc lap PASS, hoi quy loi PASS |
| `3e9b117` | `19e9c42` | 2026-12-10 | feat(T10 vong 6): cfg_sweep HEAD=q3/q3i cho expect, QUANT_SET=int (Q0/Q3/Q3p/Q3i) cho fold |
| `ef9ed9d` | `0f3775d` | 2026-12-10 | feat(T10 vong 6): cfg_sweep HEAD=q3/q3i cho expect, QUANT_SET=int (Q0/Q3/Q3p/Q3i) cho fold |
| `4922969` | `45a5125` | 2026-12-10 | feat(T10 vong 6 fw): feature q3/q3i/q3i_asm cho t7_case1/2/3, t11_kernel_probe (trung bit + ns/lan goi), lenh board int-all |
| `966c279` | `0f6d178` | 2026-12-10 | feat(T10 vong 6 fw): feature q3/q3i/q3i_asm cho t7_case1/2/3, t11_kernel_probe (trung bit + ns/lan goi), lenh board int-all |
| `d544fbd` | `ed544c9` | 2026-12-10 | feat(T10 vong 6): int_kernels (K1 dot16, K2 sr_row16: Rust + hop ngu rv32imac), head_int (MlpQ3Packed 456 B trung bit Q3, MlpQ3i<ASM>); chuan hoa -0 trong head_quant; 6 test PASS |
| `ea175ef` | `9f5fca0` | 2026-12-10 | feat(T10 vong 6): int_kernels (K1 dot16, K2 sr_row16: Rust + hop ngu rv32imac), head_int (MlpQ3Packed 456 B trung bit Q3, MlpQ3i<ASM>); chuan hoa -0 trong head_quant; 6 test PASS |
| `2fbf71f` | `9f5eff6` | 2026-12-10 | feat(T7b): lock_config --v3 (M4b + Q3/Q3i), lenh board t7b 4 case tren tap kiem thu (lan mo thu hai, D18) |
| `8ec875a` | `fd5b861` | 2026-12-10 | feat(T7b): lock_config --v3 (M4b + Q3/Q3i), lenh board t7b 4 case tren tap kiem thu (lan mo thu hai, D18) |
| `3417969` | `da4eec8` | 2026-12-10 | test(T10 bo): M4b Case 1 tap cau hinh tren ESP32-C5 - parity PC-bo 10/10, vong P95 955/1750 us, qua han bo 0; khu hoi UART dot qua han ~8% |
| `7268b66` | `3dc51e5` | 2026-12-10 | test(T10 bo): M4b Case 1 tap cau hinh tren ESP32-C5 - parity PC-bo 10/10, vong P95 955/1750 us, qua han bo 0; khu hoi UART dot qua han ~8% |
| `78dfcd9` | `e0255df` | 2026-12-10 | test(T10 bo): M4b Case 3 tap cau hinh tren ESP32-C5 - parity PC-bo 10/10, vong P95 955/1744 us, qua han 0 |
| `ba881cf` | `3bd4678` | 2026-12-10 | test(T10 bo): M4b Case 3 tap cau hinh tren ESP32-C5 - parity PC-bo 10/10, vong P95 955/1744 us, qua han 0 |
| `43cd9df` | `8e2e792` | 2026-12-10 | test(T10 muc 17): bo dac trung DC tren 4 fold - BA -0.76, quen +0.36 (dat cach doc 1); Limitation 11; pretrain_mlp --drop-feat (khong co co: W0 C trung sha) |
| `afbe4a2` | `73604b1` | 2026-12-10 | test(T10 muc 17): bo dac trung DC tren 4 fold - BA -0.76, quen +0.36 (dat cach doc 1); Limitation 11; pretrain_mlp --drop-feat (khong co co: W0 C trung sha) |
| `7a06c00` | `000ce57` | 2026-12-10 | test(T10 vong 5): luong tu M4b tren 4 fold - Q1/Q2/Q3 deu dat; chon Q3 INT8 lam tron ngau nhien (head 456 B, BA -0.34, quen -0.03) |
| `fe9afe4` | `c6fcdd2` | 2026-12-10 | test(T10 vong 5): luong tu M4b tren 4 fold - Q1/Q2/Q3 deu dat; chon Q3 INT8 lam tron ngau nhien (head 456 B, BA -0.34, quen -0.03) |
| `12d642b` | `2d83d40` | 2026-12-10 | test(T10 vong 6 bo): int-all PASS - T11 trung bit 0/10000, Case 3/3r/2 lech=0 so voi PC, Case 1 lech=0; log + csv |
| `b3bdf56` | `4421b15` | 2026-12-10 | test(T10 vong 6 bo): int-all PASS - T11 trung bit 0/10000, Case 3/3r/2 lech=0 so voi PC, Case 1 lech=0; log + csv |
| `1e942b6` | `b4a7c05` | 2026-12-10 | test(T10 vong 6 PC): Q3p trung bit Q3 40/40, Q3i dat (BA -0.25, quen +0.10); expect tap cau hinh cho q3/q3i |
| `45f3a7a` | `864e838` | 2026-12-10 | test(T10 vong 6 PC): Q3p trung bit Q3 40/40, Q3i dat (BA -0.25, quen +0.10); expect tap cau hinh cho q3/q3i |
| `80c12cc` | `f4c5687` | 2026-12-10 | test(T7b B): bang theo o + nham lan/vet R/phuc hoi tren tap kiem thu, cung lan mo T7b (head khoa Q3p/Q3i, pred_fnv trung expect 20/20) |
| `c85b141` | `5cc260b` | 2026-12-10 | test(T7b B): bang theo o + nham lan/vet R/phuc hoi tren tap kiem thu, cung lan mo T7b (head khoa Q3p/Q3i, pred_fnv trung expect 20/20) |
| `a94997e` | `0d8baf3` | 2026-12-10 | test(T7b): Case 1 tap kiem thu lech=0 (10/10); xong 4 case T7b |
| `efa405c` | `f633487` | 2026-12-10 | test(T7b): Case 1 tap kiem thu lech=0 (10/10); xong 4 case T7b |
| `89dc37d` | `3081833` | 2026-12-10 | test(T7b): Case 3r va Case 2 tren tap kiem thu, lech=0 so voi expect PC |
| `9c815d3` | `5feb8c4` | 2026-12-10 | test(T7b): Case 3r va Case 2 tren tap kiem thu, lech=0 so voi expect PC |
