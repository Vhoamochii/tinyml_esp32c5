#![no_std]
#![no_main]

//! T11 - Kiem nhan so nguyen tren bo (docs/T10_v3_dang_ky_truoc.md muc 16, kiem tra bat buoc 2).
//!   1. Trung bit: K1 dot16 va K2 sr_row16 ban hop ngu so voi ban Rust tren 10.000 dau vao ngau nhien
//!      va cac truong hop bien (+-127, -128, d kep +-D_MAX, d = 0, z = 0).
//!   2. Thoi gian: trung binh ns/lan goi cua K1, K2 (Rust, hop ngu) va hai phep tuong duong so thuc
//!      mem cua Q3 (16 MAC f32; cap nhat + lam tron ngau nhien 16 trong so) de dat so do vao boi canh.

use core::hint::black_box;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::Instant;
use esp_println::println;
use fw_esp32c5::algo::{dot16_asm, dot16_rust, sr_row16_asm, sr_row16_rust, Row16, D_MAX};

esp_bootloader_esp_idf::esp_app_desc!();

const N_RAND: u32 = 10_000;
const N_BENCH: u32 = 20_000;

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    fn row(&mut self) -> Row16 {
        let mut r = Row16([0; 16]);
        for v in r.0.iter_mut() { *v = (self.next() >> 24) as u8 as i8; }
        r
    }
}

/// So sanh mot bo dau vao; tra true neu hai ban trung (ket qua, hang, trang thai rng, so lan kep).
fn same(q: &Row16, z: &Row16, d: i32, st: u32) -> bool {
    let ok1 = dot16_asm(q, z) == dot16_rust(q, z);
    let (mut qa, mut qr) = (*q, *q);
    let (mut sa, mut sr) = (st, st);
    let ka = sr_row16_asm(&mut qa, z, d, &mut sa);
    let kr = sr_row16_rust(&mut qr, z, d, &mut sr);
    ok1 && qa == qr && sa == sr && ka == kr
}

/// ns trung binh moi lan goi f (vong N_BENCH lan).
fn bench<F: FnMut()>(mut f: F) -> u32 {
    let t0 = Instant::now();
    for _ in 0..N_BENCH { f(); }
    ((t0.elapsed().as_micros() as u64 * 1000) / N_BENCH as u64) as u32
}

#[main]
fn main() -> ! {
    let _p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    println!("[T11B][START] kiem nhan so nguyen: {} dau vao ngau nhien + bien, {} lan do", N_RAND, N_BENCH);

    // 1. Trung bit
    let mut r = Rng(0x2026_1210);
    let mut lech = 0u32;
    for _ in 0..N_RAND {
        let (q, z) = (r.row(), r.row());
        let d = ((r.next() as i32) >> 8).clamp(-D_MAX, D_MAX);
        if !same(&q, &z, d, r.next() | 1) { lech += 1; }
    }
    let edges: [(i8, i8, i32); 8] = [(127, 127, D_MAX), (-128, 127, D_MAX), (-128, -128, -D_MAX), (127, -128, -D_MAX),
                                     (0, 0, 0), (5, 100, 0), (-127, 1, 1), (127, 1, -1)];
    let mut lech_bien = 0u32;
    for &(qv, zv, d) in edges.iter() {
        if !same(&Row16([qv; 16]), &Row16([zv; 16]), d, 99) { lech_bien += 1; }
    }
    println!("[T11][PARITY] ngau_nhien_lech={}/{} bien_lech={}/{} -> {}", lech, N_RAND, lech_bien, edges.len(),
        if lech == 0 && lech_bien == 0 { "PASS" } else { "FAIL" });

    // 2. Thoi gian (ns/lan goi)
    let (q, z) = (r.row(), r.row());
    let s1 = 0.0123f32;
    let sz = 4.0f32 / 127.0;
    let t_dot_r = bench(|| { black_box(dot16_rust(black_box(&q), black_box(&z))); });
    let t_dot_a = bench(|| { black_box(dot16_asm(black_box(&q), black_box(&z))); });
    // Q3: 16 MAC f32 tren gia tri giai luong tu (cung phep tinh voi MlpQ3Packed lop 1)
    let t_dot_f = bench(|| {
        let (q, z) = (black_box(&q), black_box(&z));
        let mut acc = black_box(0.1f32);
        for i in 0..16 { acc += (q.0[i] as f32 * s1) * (z.0[i] as f32 * sz); }
        black_box(acc);
    });
    let mut st = 7u32;
    let mut qq = q;
    let t_sr_r = bench(|| { black_box(sr_row16_rust(black_box(&mut qq), black_box(&z), black_box(1234), &mut st)); });
    let t_sr_a = bench(|| { black_box(sr_row16_asm(black_box(&mut qq), black_box(&z), black_box(1234), &mut st)); });
    // Q3: cap nhat so thuc + lam tron ngau nhien 16 trong so (cung phep tinh voi MlpQ3Packed lop 1)
    let t_sr_f = bench(|| {
        let z = black_box(&z);
        let g = black_box(0.0371f32);
        for i in 0..16 {
            let v = qq.0[i] as f32 * s1 - 0.05 * g * (z.0[i] as f32 * sz);
            st ^= st << 13; st ^= st >> 17; st ^= st << 5;
            let u = (st >> 8) as f32 * (1.0 / 16_777_216.0);
            let mut t = libm::floorf(v / s1 + u);
            if t > 127.0 { t = 127.0 } else if t < -127.0 { t = -127.0 }
            qq.0[i] = t as i8;
        }
        black_box(&qq);
    });
    println!("[T11][BENCH] K1_dot16 ns: so_thuc_q3={} rust_int={} asm_int={}", t_dot_f, t_dot_r, t_dot_a);
    println!("[T11][BENCH] K2_sr_row16 ns: so_thuc_q3={} rust_int={} asm_int={}", t_sr_f, t_sr_r, t_sr_a);
    println!("[T11B][DONE]");
    loop {}
}
