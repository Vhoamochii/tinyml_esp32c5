# ESP32-C5 TinyML Online Learning Dashboard

> Đồ án Hệ thống Nhúng & TinyML — Hệ thống học máy tăng cường trực tuyến (Online Incremental Learning) trên vi điều khiển ESP32-C5 (RISC-V), sử dụng Rust `no_std`. Dự án tập trung vào tối ưu hóa bộ nhớ, giảm thiểu hiện tượng quên (Catastrophic Forgetting) thông qua cơ chế Replay Buffer, và so sánh hiệu năng giữa hai lịch học: Rải (ROI) và Đợt (DOT).

![Rust](https://img.shields.io/badge/Rust-no__std-orange)
![ESP32-C5](https://img.shields.io/badge/ESP32--C5-RISC--V-green)
![Python](https://img.shields.io/badge/Python-3.9+-yellow)
![pyserial](https://img.shields.io/badge/pyserial-UART%20Gateway-blue)
![TinyML](https://img.shields.io/badge/TinyML-Online%20SGD-purple)

---

## 1. Thông tin dự án & Hướng dẫn đối chiếu

### 1.1. Nhận diện
- **Tên dự án:** ESP32-C5 TinyML Online Learning Dashboard.
- **Mục tiêu:** Xây dựng hệ thống nhúng bare-metal bằng Rust, thực hiện dự đoán (predict) và học (SGD) trực tiếp trên thiết bị với ràng buộc bộ nhớ nghiêm ngặt. Đánh giá parity giữa Pure Rust Standalone (Case 2) và Rust + Python UART Orchestration (Case 1).

### 1.2. Môi trường
- **Ngôn ngữ:** Rust (2024 edition, `no_std`), Python 3.9+ (Gateway/Orchestration).
- **Thư viện (Rust):** `esp-hal` (~1.2.2), `esp-println`, `esp-backtrace`, `libm`, `nb`.
- **Thư viện (Python):** `pyserial`, `numpy`, `pandas`.
- **Công cụ:** `espup` (Espressif Rust toolchain), `espflash`, `cargo`.

### 1.3. Lệnh
- **Build Firmware (Case 2 - Pure Rust):**
  ```bash
  cd fw/fw-esp32c5
  cargo build --release --bin t5_eval_case2
  ```
- **Flash lên bo:**
  ```bash
  espflash flash --chip esp32c5 ../../target_pc/riscv32imac-unknown-none-elf/release/t5_eval_case2
  ```
- **Chạy Gateway Python (Case 1 - UART Orchestration):**
  ```bash
  cd ~/Work/Project_ESP32C5
  python3 -u pc/pc_uart_case1.py 2>&1 | tee pc/pc-sim/t5_case1_uart.log
  ```

### 1.4. Quy ước
- **Protocol UART (Case 1):**
  - `R  `: Reset pool, khởi tạo lượt mới.
  - `W  `: Gửi 1 mẫu dữ liệu (16 bytes INT8 + metadata).
  - `L  `: Gửi nhãn trễ (delayed label) để kích hoạt SGD.
  - `E`: Kết thúc lượt, yêu cầu bo tính toán và trả về thống kê (BA, Forget, RAM).
  - `X`: Kết thúc chương trình, quét RAM watermark.
- **Phản hồi từ bo:** `K` (Ack), `P ` (Prediction), `[T5][...]` (Log thống kê).
- **Xử lý lỗi:** Firmware sử dụng `read_byte` với `nb::Result` để xử lý UART blocking an toàn, tránh treo luồng chính. Python gateway tắt DTR/RTS để ngăn bo tự reset.

### 1.5. Minh chứng
- **Giao diện:** Dashboard HTML/JS (Chart.js) trực quan hóa BA, Mức quên và P95 Latency theo từng seed và lịch học.
- **Hiệu năng:**
  - Độ chính xác (BA): ~96.34% (cả hai lịch).
  - Mức quên (Forgetting): ~41.6% (điểm %).
  - Độ trễ P95: Lịch Rải (ROI) ~260µs (ổn định), Lịch Đợt (DOT) ~1757µs (do xử lý burst 9 nhãn cùng lúc).
  - RAM: Peak stack được giám sát chặt chẽ qua cơ chế Watermark (Pattern filling `0xDEADBEEF`).

---

## 2. Giới thiệu

**ESP32-C5 TinyML Online Learning** giải quyết bài toán học liên tục (Continual Learning) trên thiết bị biên có tài nguyên hạn chế. Thay vì load model cố định, hệ thống cập nhật trọng số (weights) của lớp Linear Head (3 classes, 16 features) trực tiếp bằng thuật toán SGD với Cross-Entropy loss.

Để chống lại Catastrophic Forgetting, hệ thống duy trì một Replay Buffer (kích thước K=100, floor=25). Khi có nhãn mới đến, hệ thống không chỉ học mẫu mới mà còn xen kẽ (interleave) học lại các mẫu cũ được lấy ngẫu nhiên từ buffer.

Dự án được thiết kế module hóa, tách biệt hoàn toàn logic thuật toán (`shared/tinyol-core`) và logic vận hành trên bo (`fw/fw-esp32c5`), đảm bảo tính tái lập (parity) tuyệt đối giữa các phương pháp triển khai.

---

## 3. Tính năng nổi bật

### 3.1. Kiến trúc Bộ nhớ An toàn (Memory Safety)
- **Static Allocation:** Toàn bộ bộ nhớ (Pool, Head, Histogram) được cấp phát tĩnh (`static`), không sử dụng heap, loại bỏ rủi ro fragmentation.
- **RAM Watermarking:** Cơ chế điền pattern vào stack để đo chính xác lượng stack thực tế bị tiêu thụ, phát hiện sớm nguy cơ stack overflow.

### 3.2. Chiến lược Lập lịch (Scheduling Strategies)
- **Lịch Rải (ROI - Spread):** Nhãn được gửi đều đặn, hệ thống học xen kẽ 1 mẫu mới + 1 mẫu replay. P95 cực thấp (~260µs), phù hợp hệ thống real-time cứng.
- **Lịch Đợt (DOT - Burst):** Nhãn được gửi dồn vào cuối chu kỳ. Giảm overhead giao tiếp, nhưng P95 tăng vọt (~1757µs) do phải xử lý nhiều bước SGD liên tiếp.

### 3.3. Gateway Python Robust
- Script `pc_uart_case1.py` được thiết kế với cơ chế tắt DTR/RTS để ngăn ESP32-C5 tự động reset vào chế độ Download.
- Xử lý decode UTF-8 với `errors='replace'` và timeout linh hoạt, đảm bảo không crash khi có log rác hoặc nhiễu đường truyền.

### 3.4. Cập nhật gần đây
- Hoàn thiện và kiểm chứng parity 100% cho Case 2 (Pure Rust Standalone) trên bo thật với 5 seeds (42-46).
- Fix lỗi serial disconnect: Loại bỏ hoàn toàn việc PySerial tự động toggle DTR/RTS gây reset bo ESP32-C5.
- Tách biệt rõ ràng 3 Case: Case 1 (UART Orchestration - đã có code, chờ test full hardware), Case 2 (Pure Rust - đã hoàn thiện), Case 3 (Rust + C FFI - đang tạm hoãn do giới hạn toolchain cross-compile RISC-V GCC cho `math.h`).

---

## 4. Công nghệ sử dụng

| Thành phần | Công nghệ |
| :--- | :--- |
| **Firmware** | Rust (`no_std`), `esp-hal`, RISC-V assembly |
| **Thuật toán ML** | Online SGD, Softmax, Cross-Entropy, Replay |
| **Gateway** | Python 3.9+, `pyserial` |
| **Công cụ Flash** | `espflash`, `cargo` |
| **Visualization** | HTML5, Vanilla JS, Chart.js (Dashboard) |

---

## 5. Cấu trúc thư mục

```text
tinyml_esp32c5/
├── fw/
│   └── fw-esp32c5/                  # Firmware Rust cho ESP32-C5
│       ├── src/
│       │   └── bin/
│       │       ├── main.rs          # Entry point mặc định
│       │       ├── t5_eval_case1.rs # Rust + Python UART Orchestration
│       │       └── t5_eval_case2.rs # Pure Rust Standalone (Đã test OK)
│       ├── Cargo.toml
│       └── build.rs
├── shared/
│   └── tinyol-core/                 # Thư viện thuật toán dùng chung (no_std)
│       └── src/
│           ├── head_linear.rs       # Linear Head, SGD step, Predict
│           └── mem_pool.rs          # Replay Buffer management
├── pc/
│   └── pc-sim/
│       ├── fixtures/                # Dataset (features_paderborn.csv)
│       └── results_case1_uart.csv   # Kết quả benchmark
└── README.md                        # Tài liệu này
```

---

## 6. Hướng dẫn cài đặt & Chạy

### Bước 1: Cài đặt Rust Toolchain cho Espressif
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install espup
espup install --targets esp32c5
source $HOME/export-esp.sh
```

### Bước 2: Chuẩn bị môi trường Python
```bash
conda create -n tinyml_env python=3.9 -y
conda activate tinyml_env
pip install pyserial numpy pandas
```

### Bước 3: Build và Flash Firmware (Case 2)
```bash
cd fw/fw-esp32c5
cargo build --release --bin t5_eval_case2
espflash flash --chip esp32c5 ../../target_pc/riscv32imac-unknown-none-elf/release/t5_eval_case2
```

### Bước 4: Chạy Dashboard
Mở file `dashboard.html` (đã cung cấp trong repo hoặc tạo mới) bằng trình duyệt web để xem biểu đồ kết quả.

---

## 7. Giới hạn & Lưu ý kỹ thuật

- **Case 1 (UART Orchestration):** Firmware và Python script đã hoàn thiện và pass smoke test. Việc chạy full benchmark 10 lượt yêu cầu kết nối phần cứng liên tục trong ~40 phút.
- **Case 3 (Rust + C FFI):** Tạm hoãn. Việc nhúng `sgd_softmax.c` yêu cầu toolchain `riscv32-esp-elf-gcc` với đầy đủ newlib (`math.h`), hiện đang gặp xung đột với cấu hình mặc định của crate `cc` trên môi trường Ubuntu.
- **USB Serial JTAG:** Kênh log và kênh dữ liệu dùng chung một cổng (`/dev/ttyACM0`). Firmware được thiết kế để KHÔNG in log trong vòng lặp xử lý mẫu, chỉ trả về `P \n` để tránh làm nhiễu parser của Python.

---

## 8. Kho mã nguồn

[GitHub Repository: feature/rust-python-xor](https://github.com/Vhoamochii/tinyml_esp32c5/tree/feature/rust-python-xor)

---

## 9. License

Dự án phục vụ mục đích học tập, nghiên cứu và phát triển cá nhân.
