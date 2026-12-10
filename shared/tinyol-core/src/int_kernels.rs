//! T10 vong 6 (docs/T10_v3_dang_ky_truoc.md muc 16): hai nhan so nguyen cua lop 1 head Q3i.
//!   K1 dot16: tich vo huong 16 phan tu i8 x i8 -> i32 (dung tuyet doi).
//!   K2 sr_row16: cap nhat 16 trong so i8 bang lam tron ngau nhien fixed-point Q16:
//!      x = xorshift32(x); u = x >> 16; t = d * z_i + u; q' = kep(q + (t >> 16), +-127)
//! Moi nhan co ban Rust (Case 3r, va tham chieu PC) va ban hop ngu RISC-V rv32imac (Case 3).
//! Tren PC (khong phai riscv32) ban hop ngu goi ban Rust; tinh trung bit kiem tren bo (t11_kernel_probe).

/// Mot hang 16 so i8 can 4 byte de nap 4 byte/lenh lw.
#[repr(C, align(4))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Row16(pub [i8; 16]);

/// Gioi han |d| (Q16) de d * z + u khong tran i32: 2^23 * 128 + 65535 < 2^31.
pub const D_MAX: i32 = 1 << 23;

// ------------------------------------------------------------------ ban Rust
#[inline(never)]
pub fn dot16_rust(q: &Row16, z: &Row16) -> i32 {
    let mut acc = 0i32;
    for i in 0..16 { acc += q.0[i] as i32 * z.0[i] as i32; }
    acc
}

/// Tra so lan kep +-127 trong hang.
#[inline(never)]
pub fn sr_row16_rust(q: &mut Row16, z: &Row16, d: i32, rng: &mut u32) -> u32 {
    let mut x = *rng;
    let mut sat = 0u32;
    for i in 0..16 {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let t = d.wrapping_mul(z.0[i] as i32).wrapping_add((x >> 16) as i32);
        let mut v = q.0[i] as i32 + (t >> 16);
        if v > 127 { v = 127; sat += 1; } else if v < -127 { v = -127; sat += 1; }
        q.0[i] = v as i8;
    }
    *rng = x;
    sat
}

// ------------------------------------------------------------------ ban hop ngu
/// K1: 4 vong lw, moi tu tach 4 byte co dau bang slli/srai, nhan mul, cong dong.
#[inline(never)]
pub fn dot16_asm(q: &Row16, z: &Row16) -> i32 {
    #[cfg(target_arch = "riscv32")]
    {
        let acc: i32;
        unsafe {
            core::arch::asm!(
                "li {acc}, 0",
                "li {n}, 4",
                "2:",
                "lw {a}, 0({pq})",
                "lw {b}, 0({pz})",
                // byte 0
                "slli {x}, {a}, 24", "srai {x}, {x}, 24",
                "slli {y}, {b}, 24", "srai {y}, {y}, 24",
                "mul {x}, {x}, {y}", "add {acc}, {acc}, {x}",
                // byte 1
                "slli {x}, {a}, 16", "srai {x}, {x}, 24",
                "slli {y}, {b}, 16", "srai {y}, {y}, 24",
                "mul {x}, {x}, {y}", "add {acc}, {acc}, {x}",
                // byte 2
                "slli {x}, {a}, 8", "srai {x}, {x}, 24",
                "slli {y}, {b}, 8", "srai {y}, {y}, 24",
                "mul {x}, {x}, {y}", "add {acc}, {acc}, {x}",
                // byte 3
                "srai {x}, {a}, 24",
                "srai {y}, {b}, 24",
                "mul {x}, {x}, {y}", "add {acc}, {acc}, {x}",
                "addi {pq}, {pq}, 4",
                "addi {pz}, {pz}, 4",
                "addi {n}, {n}, -1",
                "bnez {n}, 2b",
                acc = out(reg) acc,
                n = out(reg) _,
                a = out(reg) _,
                b = out(reg) _,
                x = out(reg) _,
                y = out(reg) _,
                pq = inout(reg) q.0.as_ptr() => _,
                pz = inout(reg) z.0.as_ptr() => _,
                options(readonly, nostack)
            );
        }
        acc
    }
    #[cfg(not(target_arch = "riscv32"))]
    { dot16_rust(q, z) }
}

/// K2: vong 16 phan tu; xorshift32, lb z, mul d, cong u, srai 16, cong q, kep +-127, sb.
#[inline(never)]
pub fn sr_row16_asm(q: &mut Row16, z: &Row16, d: i32, rng: &mut u32) -> u32 {
    #[cfg(target_arch = "riscv32")]
    {
        let mut x = *rng;
        let sat: u32;
        unsafe {
            core::arch::asm!(
                "li {sat}, 0",
                "li {n}, 16",
                "li {hi}, 127",
                "li {lo}, -127",
                "2:",
                // xorshift32
                "slli {t}, {x}, 13", "xor {x}, {x}, {t}",
                "srli {t}, {x}, 17", "xor {x}, {x}, {t}",
                "slli {t}, {x}, 5", "xor {x}, {x}, {t}",
                // t = d * z_i + (x >> 16)
                "lb {v}, 0({pz})",
                "mul {v}, {v}, {d}",
                "srli {t}, {x}, 16",
                "add {v}, {v}, {t}",
                "srai {v}, {v}, 16",
                // v = q_i + v, kep +-127
                "lb {t}, 0({pq})",
                "add {v}, {v}, {t}",
                "ble {v}, {hi}, 3f",
                "mv {v}, {hi}",
                "addi {sat}, {sat}, 1",
                "j 4f",
                "3:",
                "bge {v}, {lo}, 4f",
                "mv {v}, {lo}",
                "addi {sat}, {sat}, 1",
                "4:",
                "sb {v}, 0({pq})",
                "addi {pq}, {pq}, 1",
                "addi {pz}, {pz}, 1",
                "addi {n}, {n}, -1",
                "bnez {n}, 2b",
                x = inout(reg) x,
                d = in(reg) d,
                sat = out(reg) sat,
                n = out(reg) _,
                hi = out(reg) _,
                lo = out(reg) _,
                t = out(reg) _,
                v = out(reg) _,
                pq = inout(reg) q.0.as_mut_ptr() => _,
                pz = inout(reg) z.0.as_ptr() => _,
                options(nostack)
            );
        }
        *rng = x;
        sat
    }
    #[cfg(not(target_arch = "riscv32"))]
    { sr_row16_rust(q, z, d, rng) }
}
