// Replay sampler toi uu bang RISC-V integer assembly cho ESP32-C5.
// Chi dung thanh ghi integer (reg) va lenh extension M (remu),
// khong dung FPU, nen hop le voi target riscv32imac-unknown-none-elf.
// Tren PC (x86_64) dung ban Rust reference de kiem thu logic.

/// Buoc xorshift32: cap nhat trang thai PRNG va tra ve gia tri moi.
/// Chon xorshift32 vi chi ton 6 lenh (3 shift + 3 xor), khong can bo nho,
/// phu hop he nhung han che RAM va cho ket qua bit-exact giua asm va Rust.
pub fn asm_xorshift32(state: &mut u32) -> u32 {
    let mut s = *state;

    #[cfg(target_arch = "riscv32")]
    unsafe {
        core::arch::asm!(
            "slli {t}, {s}, 13",
            "xor {s}, {s}, {t}",
            "srli {t}, {s}, 17",
            "xor {s}, {s}, {t}",
            "slli {t}, {s}, 5",
            "xor {s}, {s}, {t}",
            s = inout(reg) s,
            t = out(reg) _,
            options(nomem, nostack)
        );
    }

    #[cfg(not(target_arch = "riscv32"))]
    {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
    }

    *state = s;
    s
}

/// Chon chi so mau trong khoang [0, count) de hoc lai.
/// Thuc hien dung thu tu nhu ban Rust trong replay_draw: cap nhat
/// xorshift32 truoc, roi lay phan du khi chia cho count (remu cho
/// ket qua giong het phep % cua Rust tren so nguyen khong dau).
/// Edge case: count == 0 tra ve 0 va khong doi trang thai, tranh chia cho 0.
pub fn asm_select_index(count: u32, state: &mut u32) -> u32 {
    debug_assert!(count > 0, "count phai lon hon 0");
    if count == 0 {
        return 0;
    }

    let mut s = *state;
    let idx: u32;

    #[cfg(target_arch = "riscv32")]
    unsafe {
        core::arch::asm!(
            "slli {t}, {s}, 13",
            "xor {s}, {s}, {t}",
            "srli {t}, {s}, 17",
            "xor {s}, {s}, {t}",
            "slli {t}, {s}, 5",
            "xor {s}, {s}, {t}",
            "remu {i}, {s}, {c}",
            s = inout(reg) s,
            c = in(reg) count,
            i = out(reg) idx,
            t = out(reg) _,
            options(nomem, nostack)
        );
    }

    #[cfg(not(target_arch = "riscv32"))]
    {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        idx = s % count;
    }

    *state = s;
    idx
}
