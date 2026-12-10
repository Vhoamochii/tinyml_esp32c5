import os

os.makedirs('shared/tinyol-core/src', exist_ok=True)
os.makedirs('shared/tinyol-core/tests', exist_ok=True)

# File asm_riscv.rs
with open('shared/tinyol-core/src/asm_riscv.rs', 'w') as f:
    f.write('''// Assembly RISC-V cho ESP32-C5
pub fn asm_dot_product(a: &[f32], b: &[f32]) -> f32 {
    debug_assert_eq!(a.len(), b.len(), "Hai vector phai cung do dai");
    let n = a.len();
    if n == 0 { return 0.0; }

    #[cfg(target_arch = "riscv32")]
    {
        unsafe {
            let mut sum: f32 = 0.0;
            let a_ptr = a.as_ptr();
            let b_ptr = b.as_ptr();
            core::arch::asm!(
                "fmv.w.x {sum}, zero",
                "li {i}, 0",
                "2:",
                "bge {i}, {n}, 3f",
                "slli {tmp}, {i}, 2",
                "add {tmp_a}, {a_ptr}, {tmp}",
                "add {tmp_b}, {b_ptr}, {tmp}",
                "flw {fa0}, 0({tmp_a})",
                "flw {fa1}, 0({tmp_b})",
                "fmul.s {fa2}, {fa0}, {fa1}",
                "fadd.s {sum}, {sum}, {fa2}",
                "addi {i}, {i}, 1",
                "j 2b",
                "3:",
                sum = inout(freg) sum,
                a_ptr = in(reg) a_ptr,
                b_ptr = in(reg) b_ptr,
                n = in(reg) n,
                i = out(reg) _,
                tmp = out(reg) _,
                tmp_a = out(reg) _,
                tmp_b = out(reg) _,
                fa0 = out(freg) _,
                fa1 = out(freg) _,
                fa2 = out(freg) _,
                options(nostack)
            );
            sum
        }
    }

    #[cfg(not(target_arch = "riscv32"))]
    {
        let mut sum = 0.0f32;
        for i in 0..n {
            sum += a[i] * b[i];
        }
        sum
    }
}
''')
print("[OK] Da tao asm_riscv.rs")

# File test
with open('shared/tinyol-core/tests/asm_dot_product_test.rs', 'w') as f:
    f.write('''use tinyol_core::asm_riscv::asm_dot_product;

#[test]
fn test_happy_path() {
    let a = vec![1.0, 2.0, 3.0, 4.0];
    let b = vec![5.0, 6.0, 7.0, 8.0];
    let result = asm_dot_product(&a, &b);
    assert!((result - 70.0).abs() < 1e-6);
}

#[test]
fn test_empty() {
    let a: Vec<f32> = vec![];
    let b: Vec<f32> = vec![];
    assert_eq!(asm_dot_product(&a, &b), 0.0);
}

#[test]
fn test_single() {
    assert!((asm_dot_product(&[3.0], &[4.0]) - 12.0).abs() < 1e-6);
}

#[test]
#[should_panic(expected = "Hai vector phai cung do dai")]
fn test_diff_len() {
    asm_dot_product(&[1.0, 2.0], &[3.0]);
}
''')
print("[OK] Da tao test file")

# Them export vao lib.rs
lib_path = 'shared/tinyol-core/src/lib.rs'
with open(lib_path, 'r') as f:
    content = f.read()
if 'pub mod asm_riscv;' not in content:
    with open(lib_path, 'a') as f:
        f.write('\npub mod asm_riscv;\n')
    print("[OK] Da them export vao lib.rs")
else:
    print("[OK] lib.rs da co export")

