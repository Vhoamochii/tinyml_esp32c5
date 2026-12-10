# ESP32-C5 TinyML Online Learning

> Đồ án Hệ thống Nhúng & TinyML: học tăng cường trực tuyến (online incremental learning) cho chẩn đoán hư hỏng ổ lăn trên vi điều khiển ESP32-C5 (RISC-V, không FPU), viết bằng Rust `no_std`. Dữ liệu rung Paderborn; mô hình học tiếp khi tốc độ vận hành đổi từ 1.500 sang 900 vòng/phút, nhãn về trễ. Dự án đo mức quên (catastrophic forgetting), độ chính xác và thời gian trên bo thật, và so sánh bốn cách triển khai: Rust + Python qua UART, Rust thuần, Rust với nhân INT8 số nguyên, và Rust + hợp ngữ RISC-V.

![Rust](https://img.shields.io/badge/Rust-no__std-orange)
![ESP32-C5](https://img.shields.io/badge/ESP32--C5-RISC--V%20rv32imac-green)
![Python](https://img.shields.io/badge/Python-3.10-yellow)
![INT8](https://img.shields.io/badge/Head-INT8%20464%20B-blue)
![TinyML](https://img.shields.io/badge/TinyML-Online%20SGD%20%2B%20Reservoir-purple)

---

## 1. Thông tin dự án & Hướng dẫn đối chiếu

### 1.1. Nhận diện
- **Tên dự án:** ESP32-C5 TinyML Online Learning.
- **Mục tiêu:** dự đoán và học (SGD) trực tiếp trên bo với bộ nhớ cố định, giữ kiến thức cũ khi điều kiện vận hành đổi, và chứng minh bản chạy trên bo trùng từng bit với bản tham chiếu trên PC (`pred_fnv`, `head_fnv`).
- **Cấu hình khóa hiện hành:** `pc/config_lock.json` v3.0.0 (tag `t7b-lock`): MLP 16→16→3 (M4b), bộ nhớ K = 100 ô với R lấy mẫu reservoir 80 ô, Q = 20, ngân sách 4 bước SGD mỗi mẫu, lr 0,05, head lưu INT8 (Q3 / Q3i, 464 B).

### 1.2. Môi trường
- **Ngôn ngữ:** Rust stable (firmware edition 2024, `no_std`; thư viện chung edition 2021), Python 3.10.
- **Thư viện (Rust):** `esp-hal` ~1.2.2, `esp-println` 0.17, `esp-backtrace` 0.19, `libm`.
- **Thư viện (Python):** `pyserial`, `numpy`, `pandas`, `scipy`, `matplotlib`; `vibdata` để đọc dữ liệu thô Paderborn.
- **Công cụ:** `rustup` (target `riscv32imac-unknown-none-elf`), `espflash` 4.x, `cargo`.

### 1.3. Lệnh
- **Kiểm thử thư viện chung và bản tham chiếu PC:**
  ```bash
  cargo test --workspace
  ```
- **Build firmware (ví dụ Case 3, nhân INT8 bằng hợp ngữ, tập chọn cấu hình):**
  ```bash
  cd fw/fw-esp32c5
  CARGO_TARGET_DIR=$PWD/target_local cargo build --release \
      --target riscv32imac-unknown-none-elf --bin t7_case3 --features cfgset,q3i_asm
  ```
- **Chạy một phiên trên bo (build → flash → chụp log → so với PC):**
  ```bash
  bash scripts/board_session.sh int-all        # kiểm nhân + 4 case trên tập chọn cấu hình
  CONFIRM_T7B=yes bash scripts/board_session.sh t7b   # lượt duy nhất trên tập kiểm thử (đã chạy, tag t7b-done)
  ```
- **Giá trị kỳ vọng trên PC (bản tham chiếu Rust):**
  ```bash
  cd pc/pc-sim
  HEAD=q3i RESERVOIR=1 MLP16_W0_PATH=fixtures_folds/C/mlp16_w0.bin \
      cargo run --release --bin cfg_sweep -- expect fixtures_val/features_val.csv
  ```

### 1.4. Quy ước
- **Bốn case** (cùng thuật toán, cùng W0, cùng luồng dữ liệu):

  | Case | Chạy ở đâu | Cách tính head | Firmware / feature |
  | :--- | :--- | :--- | :--- |
  | 1 | Bo + PC qua UART0 115200 baud | INT8, số thực mềm | `t7_case1 --features q3` + `pc/pc_case1_v2.py` |
  | 2 | Chỉ bo, Rust | INT8, số thực mềm | `t7_case2 --features q3` |
  | 3r | Chỉ bo, Rust | INT8, lớp 1 nhân số nguyên | `t7_case3 --features q3i` |
  | 3 | Chỉ bo, Rust + hợp ngữ rv32imac | INT8, lớp 1 nhân số nguyên bằng hợp ngữ | `t7_case3 --features q3i_asm` |

- **Tập dữ liệu:** 8 ổ huấn luyện W0, 3 ổ chọn cấu hình (`cfgset`), 6 ổ kiểm thử chỉ mở trong lượt khóa (T7, T7b). Tập chấm quên là N15 bản ghi 17-20, nằm ngoài luồng và ngoài bộ nhớ.
- **Lịch trả nhãn:** rải (`roi`, trễ j) và đợt (`dot`, trễ 8 − j) theo nhóm 9; hạn mỗi bước 16 ms.
- **Log:** mọi dòng có tiền tố `[MODULE][TAG]`; kiểm thử in `[TEST][Feature][Case] expected=... actual=... PASS/FAIL`.
- **Đăng ký trước:** mỗi vòng thử nghiệm ghi ứng viên và quy tắc chọn vào `docs/T10_v3_dang_ky_truoc.md` trước khi viết mã; mọi độ lệch so với đề cương ghi ở `docs/T8_so_do_lech_pham_vi_limitations.md`.

### 1.5. Minh chứng
- **Trùng bit PC-bo:** 40/40 lượt T7b khớp kỳ vọng PC; nhân hợp ngữ trùng bản Rust 0/10.000 lệch trên bo.
- **Hiệu năng trên tập kiểm thử (T7b, trung bình 5 hạt giống × 2 lịch):**

  | Chỉ số | Case 1 | Case 2 | Case 3r | Case 3 |
  | :--- | :--- | :--- | :--- | :--- |
  | BA mới (%) | 93,57 | 93,57 | 93,49 | 93,49 |
  | Mức quên (điểm) | 8,73 | 8,73 | 9,07 | 9,07 |
  | Toàn vòng P50, lịch rải (µs) | 3.662 | 3.685 | 964 | 950 |
  | Quá hạn 16 ms trên bo | 0 | 0 | 0 | 0 |
  | RAM đỉnh (B) | 76.216 | 130.968 | 130.896 | 130.576 |

- **So với v2 (head tuyến tính, FIFO):** mức quên trên tập kiểm thử giảm từ khoảng 41 xuống 8-10 điểm; BA mới giảm từ khoảng 96% xuống 93,5%.
- **Bảng đầy đủ:** `docs/T7b_bang4_bang5.md` (v3), `docs/T7_bang4_bang5.md` (v2), `docs/B_bang_hang_muc_B_test.md` (theo từng ổ).

---

## 2. Giới thiệu

**ESP32-C5 TinyML Online Learning** giải quyết bài toán học liên tục trên thiết bị biên. Mỗi cửa sổ rung 1.024 mẫu (64 kHz) được trích 16 đặc trưng, lượng tử INT8, rồi đưa vào head MLP 16→16→3 (lành K, hỏng vòng trong KI, hỏng vòng ngoài KA). Head dự đoán ngay khi mẫu đến, và học bằng SGD khi nhãn về trễ vài bước.

Để chống quên khi tốc độ đổi, hệ thống dùng một vùng nhớ chung K = 100 ô chia ba phần: P (mẫu chờ nhãn), Q (mẫu đã có nhãn chờ học lần đầu) và R (mẫu để ôn lại, lấy mẫu reservoir). Mỗi bước, bộ học xen kẽ học mẫu mới và ôn mẫu cũ trong ngân sách 4 bước SGD.

Logic thuật toán nằm trong thư viện chung `shared/tinyol-core` (`no_std`), được dùng nguyên vẹn bởi firmware (`fw/fw-esp32c5`) và bản tham chiếu PC (`pc/pc-sim`). Nhờ vậy, mọi lượt chạy trên bo được đối chiếu từng bit với PC.

---

## 3. Tính năng nổi bật

### 3.1. Kiến trúc Bộ nhớ An toàn (Memory Safety)
- **Cấp phát tĩnh:** vùng nhớ mẫu, head và histogram thời gian đều là `static`, không dùng heap.
- **Đo stack đỉnh:** điền mẫu vào vùng stack rồi quét lại để đo stack thực dùng; RAM đỉnh = RAM tĩnh của ELF + stack đỉnh.
- **Head INT8 464 B:** trọng số lưu i8 với thang cố định theo hàng, cập nhật bằng làm tròn ngẫu nhiên; không giữ bản FP32.

### 3.2. Chiến lược Lập lịch (Scheduling Strategies)
- **Lịch rải (ROI):** nhãn về đều; toàn vòng P95 khoảng 1,0 ms ở Case 3.
- **Lịch đợt (DOT):** nhãn về dồn theo nhóm 9; toàn vòng P95 khoảng 1,9 ms ở Case 3, vẫn xa hạn 16 ms.
- **Ngân sách học:** tối đa 4 bước SGD mỗi mẫu, lịch xen kẽ học mới / ôn lại, mẫu ôn chọn ngẫu nhiên trong R.

### 3.3. Nhân INT8 bằng hợp ngữ RISC-V
- **K1 `dot16`:** tích vô hướng 16 phần tử i8 × i8 → i32, nạp 4 byte mỗi lệnh `lw`.
- **K2 `sr_row16`:** cập nhật một hàng 16 trọng số bằng làm tròn ngẫu nhiên fixed-point Q16 (xorshift32), chỉ dùng lệnh số nguyên.
- Đổi số thực mềm sang số nguyên nhanh khoảng 3,8 lần toàn vòng; hợp ngữ nhanh thêm 1-4% so với cùng thuật toán viết bằng Rust (Case 3r).

### 3.4. Cập nhật gần đây
- Khóa cấu hình v3.0.0 và chạy T7b trên tập kiểm thử cho đủ bốn case (tag `t7b-lock` → `t7b-done`).
- Port firmware của nhóm (Case 2) sang giao thức v2, giữ bài tự kiểm tra gốc.
- Hạng mục B: bảng theo từng ổ, ma trận nhầm lẫn, vết mẫu cũ trong R, chỉ số phục hồi, thử quy tắc chia P = λ × d, khám phá dữ liệu và phép thử bỏ đặc trưng DC.

---

## 4. Công nghệ sử dụng

| Thành phần | Công nghệ |
| :--- | :--- |
| **Firmware** | Rust (`no_std`), `esp-hal`, hợp ngữ RISC-V rv32imac |
| **Thuật toán ML** | MLP 16→16→3, SGD trực tuyến, softmax + cross-entropy, bộ nhớ P/Q/R với reservoir, INT8 làm tròn ngẫu nhiên |
| **Bản tham chiếu PC** | Rust (`pc-sim`, dùng chung `tinyol-core`) |
| **Gateway Case 1** | Python 3.10, `pyserial` |
| **Công cụ Flash** | `espflash`, `cargo` |
| **Phân tích & đồ thị** | Python, `pandas`, `scipy`, `matplotlib` |

---

## 5. Cấu trúc thư mục

```text
tinyml_esp32c5/
├── shared/
│   └── tinyol-core/                 # Thư viện thuật toán dùng chung (no_std)
│       ├── src/
│       │   ├── mem_pool.rs          # Vùng nhớ P/Q/R, reservoir, thu hồi ô
│       │   ├── learner.rs           # Lịch học xen kẽ, ngân sách SGD
│       │   ├── head_linear.rs       # Head tuyến tính (v2) + trait Head
│       │   ├── head_mlp.rs          # MLP 16→16→3 FP32
│       │   ├── head_quant.rs        # Biến thể lượng tử Q1/Q2/Q3
│       │   ├── head_int.rs          # Q3 lưu INT8 thật, Q3i lớp 1 số nguyên
│       │   ├── int_kernels.rs       # Nhân K1/K2: bản Rust và hợp ngữ RISC-V
│       │   └── feature_extract.rs   # Trích 16 đặc trưng trên bo
│       └── tests/                   # Kiểm thử độc lập từng module
├── fw/
│   └── fw-esp32c5/                  # Firmware Rust cho ESP32-C5
│       ├── src/bin/
│       │   ├── t7_case1.rs          # Case 1: bo + Python qua UART
│       │   ├── t7_case2.rs          # Case 2: Rust thuần (port firmware nhóm)
│       │   ├── t7_case3.rs          # Case 3 / 3r: nhân INT8 hợp ngữ / Rust
│       │   ├── t11_kernel_probe.rs  # Kiểm trùng bit + đo thời gian nhân
│       │   ├── t4_extract_probe.rs  # Trích đặc trưng trên bo
│       │   └── t9_label_cases.rs    # Các trường hợp nhãn trùng / Q đầy
│       └── data/                    # Luồng dữ liệu và W0 nhúng vào firmware
├── pc/
│   ├── pc-sim/                      # Bản tham chiếu Rust trên PC
│   │   ├── src/bin/cfg_sweep.rs     # Quét cấu hình, sinh giá trị kỳ vọng
│   │   ├── src/bin/b_analysis.rs    # Phân tích hạng mục B
│   │   ├── fixtures*/               # Đặc trưng INT8, W0 theo fold
│   │   └── results/                 # CSV kết quả
│   ├── pc_case1_v2.py               # Gateway UART cho Case 1
│   ├── data_loader_vibdata.py       # Đọc dữ liệu thô, trích đặc trưng
│   └── config_lock.json             # Cấu hình khóa v3.0.0 + SHA256
├── scripts/
│   ├── board_session.sh             # Build → flash → chụp log → so PC
│   ├── compare_board_pc.py          # Đối chiếu mã kiểm tra bo và PC
│   ├── lock_config.py               # Khóa cấu hình trước khi mở tập kiểm thử
│   ├── t7b_tables.py                # Bảng 4/5 của T7b
│   ├── b_plots.py                   # Bảng và đồ thị hạng mục B
│   └── eda_paderborn.py             # Khám phá dữ liệu (chỉ ổ train/cấu hình)
├── docs/                            # Đăng ký trước, bảng kết quả, sổ độ lệch, hình
├── logs/                            # Log chạy trên bo và PC (T7, T7b, T10, T11, B)
├── archive/legacy/                  # Mã và log v1, bản nháp (không còn dùng)
└── README.md                        # Tài liệu này
```

---

## 6. Hướng dẫn cài đặt & Chạy

### Bước 1: Cài đặt Rust Toolchain cho ESP32-C5
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add riscv32imac-unknown-none-elf
cargo install espflash
```

### Bước 2: Chuẩn bị môi trường Python
```bash
conda create -n tinyml_pc python=3.10 -y
conda activate tinyml_pc
pip install pyserial numpy pandas scipy matplotlib vibdata
```

### Bước 3: Kiểm thử trên PC
```bash
cargo test --workspace
python3 scripts/test_compare_board_pc.py
```

### Bước 4: Build, Flash và đối chiếu trên bo
```bash
# Cắm bo vào /dev/ttyUSB0 (CH340). Trong máy ảo, nếu espflash báo "Failed to open serial port",
# rút cáp, cắm lại và kết nối lại thiết bị vào máy ảo.
ESPFLASH_RESET="--after watchdog-reset" bash scripts/board_session.sh int-all
```

### Bước 5: Bảng và đồ thị
```bash
python3 scripts/b_plots.py              # 4 fold
python3 scripts/b_plots.py --sfx _test  # tập kiểm thử (lượt T7b)
python3 scripts/eda_paderborn.py        # cần dữ liệu thô trong pc/data/paderborn_vibdata
```

---

## 7. Giới hạn & Lưu ý kỹ thuật

- **Ước lượng trên fold lạc quan:** cấu hình được chọn qua nhiều vòng trên cùng 4 fold; mức quên trên tập kiểm thử (8-10 điểm) cao gấp khoảng 6 lần trên fold (1,45 điểm). T7b là lần mở thứ hai tập kiểm thử, sau khi đã thấy kết quả v2.
- **Trích đặc trưng trên bo** (FFT f32 1.024 điểm) mất khoảng 35 ms mỗi cửa sổ, vượt hạn 16 ms; các lượt T7/T7b dùng đặc trưng tính sẵn.
- **Case 1** phụ thuộc UART 115200 baud: ở lịch đợt khoảng 17% bước quá hạn khứ hồi phía PC, dù phần tính trên bo không quá hạn.
- **Điều kiện ghi dữ liệu Paderborn:** độ lệch DC và nền nhiễu tần số cao khác nhau theo lớp; bỏ hai đặc trưng DC làm BA mới giảm 0,76 điểm trên 4 fold. Chưa kiểm trên tập dữ liệu hay cảm biến khác.
- **Chưa đo năng lượng** và chưa đo dưới các trạng thái Wi-Fi.
- **Histogram thời gian** trên bo bão hòa ở 4.096 µs; P95 của Case 1/2 ở lịch đợt chỉ biết là ≥ 4.096 µs.
- Danh sách đầy đủ: `docs/T8_so_do_lech_pham_vi_limitations.md`.

---

## 8. Kho mã nguồn

[GitHub Repository: main](https://github.com/Vhoamochii/tinyml_esp32c5/tree/main)

---

## 9. License

Dự án phục vụ mục đích học tập, nghiên cứu và phát triển cá nhân.
