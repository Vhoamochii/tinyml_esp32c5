#![no_std]
#![no_main]

//! T4 (de cuong M8 + M7): bo tu trich 16 dac trung tu doan rung tho ngan va do
//! bon dong ho: trich dac trung, du doan, cap nhat (SGD), toan vong.
//!
//! Doan tho: 12 cua so 1024 mau f32 (4 moi lop, o chon cau hinh, N09 ban ghi 1).
//! Doi chieu PC-bo:
//!   - ma INT8 bo trich so voi raw_seg_expect.bin (ma PC tren cung dau vao f32);
//!   - du doan va FNV trong so sau 12 SGD tu W0 so voi [T4][PC_EXPECT] cua
//!     pc/pc-sim/tests/feature_extract_test.rs (preds=[0,0,0,0,2,2,2,0,2,2,2,1],
//!     head_fnv=87a344d1).
//! Nhip khai bao: buoc truot 1024 mau o 64 kHz -> han T = 16.000 us moi cua so.
//! UART nam ngoai moi khoang do; moi luot lap dat lai head = W0.

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::Instant;
use esp_println::println;
use fw_esp32c5::algo::{extract, quantize, LinearHead, Norm, Quant, Twiddle, WIN};
use fw_esp32c5::bench::fnv_byte;
use core::cell::UnsafeCell;

esp_bootloader_esp_idf::esp_app_desc!();

const RAW: &[u8] = include_bytes!("../../data/raw_seg.bin");
const NORM: &[u8] = include_bytes!("../../data/feat_norm.bin");
const EXPECT: &[u8] = include_bytes!("../../data/raw_seg_expect.bin");
const W0: &[u8] = include_bytes!("../../data/head_w0.bin");
const N_WIN: usize = 12;
const REPS: usize = 20;
const LR: f32 = 0.05;
const DEADLINE_US: u32 = 16_000;

const N_MEAS: usize = N_WIN * REPS;
/// Luu tho tung lan do (4 dong ho x 240 lan): trich vuot xa 4096 us nen histogram 1 us bi tran.
struct Raw(UnsafeCell<[[u32; N_MEAS]; 4]>);
unsafe impl Sync for Raw {}
static H: Raw = Raw(UnsafeCell::new([[0; N_MEAS]; 4]));

/// Phan tu thu ceil(p*n/100) cua day da sap tang (cung quy tac P95 cua de cuong).
fn pct(v: &[u32], p: usize) -> u32 { v[((p * v.len() + 99) / 100).max(1) - 1] }

fn window(i: usize, x: &mut [f32; WIN]) -> u8 {
    let base = 8 + i * (4 + 4 * WIN);
    let cls = RAW[base];
    let mut k = 0;
    while k < WIN {
        let o = base + 4 + 4 * k;
        x[k] = f32::from_le_bytes([RAW[o], RAW[o + 1], RAW[o + 2], RAW[o + 3]]);
        k += 1;
    }
    cls
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _p = esp_hal::init(config);
    println!("[T4B][START] cua_so={} lap={} han_us={} (buoc truot 1024 / 64 kHz)", N_WIN, REPS, DEADLINE_US);

    let n_hdr = u32::from_le_bytes([RAW[0], RAW[1], RAW[2], RAW[3]]) as usize;
    let l_hdr = u32::from_le_bytes([RAW[4], RAW[5], RAW[6], RAW[7]]) as usize;
    let (Some(nm), Some(w0)) = (Norm::from_le_bytes(NORM), LinearHead::<3>::from_le_bytes(W0)) else {
        println!("[T4B][ERROR] blob chuan hoa hoac W0 hong");
        loop {}
    };
    if n_hdr != N_WIN || l_hdr != WIN || RAW.len() != 8 + N_WIN * (4 + 4 * WIN) || EXPECT.len() != N_WIN * 16 {
        println!("[T4B][ERROR] doan tho sai kich thuoc n={} L={} bytes={}", n_hdr, l_hdr, RAW.len());
        loop {}
    }
    let mut q = Quant::identity();
    for s in q.scale.iter_mut() { *s = 4.0f32 / 127.0f32; }
    let t_tw = Instant::now();
    let tw = Twiddle::new();
    println!("[T4B][INIT] twiddle_us={} w0_fnv={:08x}", t_tw.elapsed().as_micros(), w0.fnv32());

    let h = unsafe { &mut *H.0.get() };
    let mut x = [0f32; WIN];
    let mut code_bad = 0u32;
    let mut dead = 0u32;
    let mut over = 0u32;
    let mut pred_fnv = 0x811C_9DC5u32;
    let mut head_fnv0 = 0u32;
    let mut rep = 0;
    while rep < REPS {
        let mut head = w0.snapshot();
        let mut i = 0;
        while i < N_WIN {
            let cls = window(i, &mut x);
            let t0 = Instant::now();
            let f = extract(&x, &tw);
            let t1 = Instant::now();
            let Some(f) = f else { dead += 1; i += 1; continue; };
            let z = quantize(&f, &nm);
            let t2 = Instant::now();
            let p = head.predict(z, &q);
            let t3 = Instant::now();
            head.sgd_step(z, &q, cls, LR);
            let t4 = Instant::now();
            let e_us = (t2 - t0).as_micros() as u32; // trich gom ca chuan hoa + luong tu
            let p_us = (t3 - t2).as_micros() as u32;
            let u_us = (t4 - t3).as_micros() as u32;
            let l_us = (t4 - t0).as_micros() as u32;
            let _ = t1;
            let m = rep * N_WIN + i;
            h[0][m] = e_us; h[1][m] = p_us; h[2][m] = u_us; h[3][m] = l_us;
            if l_us > DEADLINE_US { over += 1; }
            if rep == 0 {
                pred_fnv = fnv_byte(pred_fnv, p);
                let mut bad = false;
                let mut k = 0;
                while k < 16 { if z[k] != EXPECT[i * 16 + k] as i8 { bad = true; } k += 1; }
                if bad { code_bad += 1; }
                println!("[T4B][WIN] idx={} cls={} pred={} code_ok={} z={:?}", i, cls, p, !bad, z);
            }
            i += 1;
        }
        if rep == 0 { head_fnv0 = head.fnv32(); }
        rep += 1;
    }
    println!("[T4B][PARITY] code_lech={}/{} cua_so_chet={} pred_fnv={:08x} head_fnv={:08x} (PC: head_fnv=87a344d1)",
        code_bad, N_WIN, dead, pred_fnv, head_fnv0);
    let names = ["trich", "du_doan", "cap_nhat", "toan_vong"];
    let mut c = 0;
    while c < 4 {
        h[c].sort_unstable();
        println!("[T4B][CLOCK] {} n={} p50={} p95={} p99={} max={} tran=0",
            names[c], N_MEAS, pct(&h[c], 50), pct(&h[c], 95), pct(&h[c], 99), h[c][N_MEAS - 1]);
        c += 1;
    }
    println!("[T4B][DEADLINE] han_us={} qua_han={}/{} ({:.2}%)", DEADLINE_US, over, N_MEAS, 100.0 * over as f64 / N_MEAS as f64);
    println!("[T4B][DONE]");
    loop {}
}
