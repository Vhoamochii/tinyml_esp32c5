# Specifications: Case 3 - Rust + Assembly RISC-V (Replay Sampler)

## 1. Kien truc tong the
De an: chan doan loi o lan bang hoc truc tuyen tren ESP32-C5 khi nhan den tre
(bo du lieu Paderborn, 3 lop, 16 dac trung INT8, lop tuyen tinh FP32 Wz+b,
SGD cross-entropy, bo nho P/Q/R dung chung K o).
Ba case so sanh tren cung luong tin hieu:
- Case 1: firmware Rust + Python die phoi qua UART (PC phat mau va nhan).
- Case 2: Pure Rust standalone (firmware tu chay predict/SGD/replay tu blob nhung san).
- Case 3 (nhanh nay): giong Case 2, chi khac o buoc chon mau hoc lai:
  xorshift32 va phep lay chi so modulo viet bang inline assembly RISC-V integer.
Pham vi asm chi nam o replay sampler. Predict, SGD va quan ly P/Q/R giu nguyen
bang Rust y het Case 2 de bao toan parity bit-exact.

## 2. Tech stack
- Ngon ngu: Rust no_std; esp-hal 1.2.2; esp-backtrace; libm.
- Target build: riscv32imac-unknown-none-elf.
  Ly do: build script cua esp-hal v1.2.2 chi chap nhan target imac cho ESP32-C5;
  target imafc bi tu choi, nen khong the dung thanh ghi FPU (freg can feature f).
- Assembly: chi dung lenh integer slli, srli, xor va remu (extension M).
- Cong cu: rustup stable 1.100.1, cargo, espflash.

## 3. Cac quyet dinh thiet ke quan trong
1. Doi huong tu FP32 asm sang integer asm: phuong an dung freg/fmul.s that bai vi
   target imac khong co extension F. Phuong an thay the toi uu replay sampler,
   dung tam cua continual learning (chong catastrophic forgetting), va tao duoc
   khac biet do duoc cho Bang 5 (P95, RAM dinh).
2. Parity bit-exact: asm tai dung chuoi xorshift32 (x ^= x<<13; x ^= x>>17;
   x ^= x<<5) bang slli/srli/xor, va dung remu cho phep chia du, khop hoan toan
   voi phep % cua Rust tren u32. Cung hat giong thi Case 3 va Case 2 chon dung
   chuoi mau hoc lai.
3. API khong pha vo: mem_pool.rs them ham replay_draw_asm ben canh replay_draw;
   ham cu giu nguyen, Case 1 va Case 2 khong bi anh huong.
4. Firmware sinh bang patch: t5_eval_case3.rs duoc tao tu t5_eval_case2.rs bang
   dung 2 diem thay doi: replay_draw( thanh replay_draw_asm( (1 cho) va tien to
   log case=2 thanh case=3 asm-replay (9 cho). Da xac nhan bang diff.
5. Kiem thu doc lap truoc tich hop: 9 test trong tests/asm_replay_test.rs
   (3 happy path, 5 edge case, 1 error path) doi chieu ban tham chieu pure Rust
   tren PC; cac suite test cu van PASS (regression).

## 4. Cau truc file lien quan
shared/tinyol-core/src/asm_replay.rs        : asm_xorshift32, asm_select_index
shared/tinyol-core/src/mem_pool.rs          : replay_draw (Rust) + replay_draw_asm (asm)
shared/tinyol-core/tests/asm_replay_test.rs : 9 test doc lap
fw/fw-esp32c5/src/bin/t5_eval_case2.rs      : Case 2 (ban tham chieu)
fw/fw-esp32c5/src/bin/t5_eval_case3.rs      : Case 3 (ban patch cua Case 2)
fw/fw-esp32c5/rust-toolchain.toml           : khai bao target imac va imafc

## 5. Cai dat va chay
Test logic tren PC:
  cd shared/tinyol-core && cargo test
Cross-compile firmware:
  cd fw/fw-esp32c5
  cargo build --target riscv32imac-unknown-none-elf --release --bin t5_eval_case3
Flash len bo:
  espflash flash --chip esp32c5 target_local/riscv32imac-unknown-none-elf/release/t5_eval_case3
Giao thuc thuc nghiem (theo de cuong muc 5):
- Nam hat giong dinh truoc cho moi to hop (case, lich tra nhan); hai lich:
  trai (do tre j buoc) va dot (9 nhan ve cung mot buoc).
- Moi luot chay khoi dong lai tu trong so 0 va bo nho rong; xen ke thu tu case
  tren cung bo; ghep cap theo cung ID, thu tu phat va hat giong.
- Chi so Bang 5: BA moi (%), muc quen (diem %), nhan khop (%), RAM dinh (byte),
  P95 vong (us), qua han (%).

## 6. Rollback
Xoa fw/fw-esp32c5/src/bin/t5_eval_case3.rs va ham replay_draw_asm trong
mem_pool.rs la ve nguyen trang thai Case 2. Nhanh feature/rust-asm-case3
tach biet khoi feature/rust-python-xor nen khong anh huong code dang chay.

## 7. Giao thuc v2 (T1-T9, nhanh feature/rust-asm-case3)
Thay the giao thuc t5_eval_case*; cac bin cu giu nguyen de truy lai log cu.
### 7.1 Thanh phan
- shared/tinyol-core: mem_pool (san mem/chia cung, tran Q -> QFull, dem floor_blocks,
  dinh P/Q/R, replay_draw_elig), learner (xen ke / uu tien Q, quyen on <= K, ngan sach
  SGD/buoc, dem deferred), label_cases (T9), feature_extract (16 dac trung, FFT f32).
- pc/pc-sim: protocol_v2 (ban tham chieu), bin cfg_sweep (t1 / t5 / expect),
  case1_board_sim (bo gia giao thuc Case 1), make_stream_manifest.py (T2),
  pretrain_head.py (T3), make_raw_segment.py (T4).
- fw/fw-esp32c5/src/bin: t9_label_cases, t4_extract_probe, t7_case3 (feature cfgset =
  tap chon cau hinh), t7_case1 (UART0 115200, lenh R/C/W/E/T/F/X).
- pc/pc_case1_v2.py: PC phat luong + nhan theo lich cho Case 1.
- scripts/lock_config.py -> pc/config_lock.json v2 + .sha256; scripts/board_session.sh;
  scripts/compare_board_pc.py (parity PC-bo, RAM ELF, Bang 4/5).
### 7.2 Cau hinh khoa (tren tap chon cau hinh, xem docs/T1_T5_bang_chon_cau_hinh.md)
K=100, san mem r=0%, Q=20, ngan sach 4 SGD/buoc, lich xen ke, lr 0.05, W0 tu T3,
hat giong 42-46, hai lich nhan rai/dot nhom 9, han 16 ms.
### 7.3 Quy tac tap kiem thu
Khong chay cfg_sweep expect hay danh gia nao tren fixtures/features_paderborn.csv
truoc T7. T7 chi chay qua `CONFIRM_T7=yes bash scripts/board_session.sh t7`, can cay git
sach, config_lock.sha256 khop, approved=true va chua co tag t7-lock.
### 7.4 Do lech va pham vi
docs/T8_so_do_lech_pham_vi_limitations.md.
