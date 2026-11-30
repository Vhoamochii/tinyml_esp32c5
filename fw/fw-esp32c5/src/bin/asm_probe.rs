#![no_std]
#![no_main]

// File test doc lap de kiem thu inline assembly RISC-V truoc khi tich hop vao Case 3.
// Chi kiem tra 3 phep toan co ban: cong so nguyen, cong FP32, nhan FP32.

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    println!("[PROBE][START] Kiem tra inline asm RISC-V cho ESP32-C5 (RV32IMAC)");

    // Test 1: Phep cong so nguyen (Integer addition) - Kiem tra co ban
    let a: i32 = 10;
    let b: i32 = 20;
    let c: i32;
    unsafe {
        core::arch::asm!(
            "add {rd}, {rs1}, {rs2}",
            rd = out(reg) c,
            rs1 = in(reg) a,
            rs2 = in(reg) b,
        );
    }
    println!("[PROBE][TEST1] Integer: {} + {} = {} (expected 30)", a, b, c);

    // Test 2: Phep cong so thuc FP32 (Single-precision float addition)
    // ESP32-C5 co FPU nen phai su dung thanh ghi freg va lenh fadd.s
    let x: f32 = 1.5;
    let y: f32 = 2.5;
    let z: f32;
    unsafe {
        core::arch::asm!(
            "fadd.s {rd}, {rs1}, {rs2}",
            rd = out(freg) z,
            rs1 = in(freg) x,
            rs2 = in(freg) y,
        );
    }
    println!("[PROBE][TEST2] FP32 Add: {} + {} = {} (expected 4.0)", x, y, z);

    // Test 3: Phep nhan so thuc FP32 (Single-precision float multiplication)
    // Lenh nay se duoc dung trong ham asm_dot_product sau nay
    let p: f32 = 3.0;
    let q: f32 = 4.0;
    let r: f32;
    unsafe {
        core::arch::asm!(
            "fmul.s {rd}, {rs1}, {rs2}",
            rd = out(freg) r,
            rs1 = in(freg) p,
            rs2 = in(freg) q,
        );
    }
    println!("[PROBE][TEST3] FP32 Mul: {} * {} = {} (expected 12.0)", p, q, r);

    println!("[PROBE][DONE] Hoan tat kiem tra asm. Neu khong co loi compile va ket qua dung, FPU hoat dong tot.");
    loop {}
}
