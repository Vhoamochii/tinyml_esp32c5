# Probe da ngung dung

- asm_probe_fpu.rs.disabled: dung freg/fadd.s/fmul.s, can extension F.
  Target build la riscv32imac (khong co F) nen cargo build --bins that bai.
  Can chay thi doi target sang riscv32imafc-unknown-none-elf.
- create_asm_files.py.disabled: sinh asm_riscv.rs (FP32 dot product) va
  append `pub mod asm_riscv;` vao lib.rs. Huong C-FFI/FP32 da bo, thay bang
  asm_replay.rs (integer xorshift32 + remu). Chay script nay se pha build.
