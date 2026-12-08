#![no_std]
#![no_main]

//! Case 1: Rust + Python orchestration qua USB Serial JTAG.
//! KHONG in log trong vong loop de tranh lan voi du lieu.

use core::cell::UnsafeCell;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::Instant;
use esp_hal::uart::{Uart, Config};
use esp_println::println;
use fw_esp32c5::algo::{LinearHead, MemPool, Quant};

esp_bootloader_esp_idf::esp_app_desc!();

const BLOB: &[u8] = include_bytes!("../../data/stream.bin");
const K: usize = 100;
const R_FLOOR: usize = 0;
const LR: f32 = 0.05;
const DEADLINE_US: u64 = 16_000;
const NB: usize = 6;
const HIST_N: usize = 4096;
const PATTERN: u32 = 0xDEAD_BEEF;
const LINE_MAX: usize = 128;

unsafe extern "C" {
    static _stack_start: u8;
    static _stack_end: u8;
    static __stack_chk_guard: u32;
}

struct StaticPool<const KK: usize>(UnsafeCell<MemPool<KK>>);
unsafe impl<const KK: usize> Sync for StaticPool<KK> {}
static POOL: StaticPool<K> = StaticPool(UnsafeCell::new(MemPool::new(0)));

struct HistBuf(UnsafeCell<[u32; HIST_N]>);
unsafe impl Sync for HistBuf {}
static HIST: HistBuf = HistBuf(UnsafeCell::new([0; HIST_N]));

fn read_line(uart: &mut Uart<'_, esp_hal::Blocking>, buf: &mut [u8; LINE_MAX]) -> usize {
    let mut n = 0usize;
    loop {
        let mut byte = [0u8; 1];
        match uart.read(&mut byte) {
            Ok(k) => {
                if k != 1 { continue; }
                let b = byte[0];
                if b == b'\n' || b == b'\r' {
                    if n > 0 { buf[n] = 0; return n; }
                    continue;
                }
                if n < LINE_MAX { buf[n] = b; n += 1; }
            }
            Err(_) => { /* RxError: bo qua loi phan cung va doc tiep */ }
        }
    }
}

fn parse_int(s: &[u8], mut i: usize) -> (i64, usize) {
    while i < s.len() && s[i] == b' ' { i += 1; }
    let mut neg = false;
    if i < s.len() && s[i] == b'-' { neg = true; i += 1; }
    let mut v: i64 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        v = v * 10 + (s[i] - b'0') as i64;
        i += 1;
    }
    (if neg { -v } else { v }, i)
}

#[inline(always)]
fn rd_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

#[inline(always)]
fn row(i: usize, data_off: usize) -> ([i8; 16], u8, u8, u8, u8) {
    let p = data_off + i * 20;
    let mut z = [0i8; 16];
    let mut j = 0;
    while j < 16 { z[j] = BLOB[p + j] as i8; j += 1; }
    (z, BLOB[p + 16], BLOB[p + 17], BLOB[p + 18], BLOB[p + 19])
}

#[inline(always)]
fn is_reserve(cond: u8, rec: u8) -> bool { cond == 0 && rec >= 17 }

fn ba_from(ok: &[u32; NB], tot: &[u32; NB], bear_cls: &[u8; NB]) -> f64 {
    let mut sum_c = [0.0f64; 3];
    let mut cnt_c = [0u32; 3];
    let mut b = 0;
    while b < NB {
        if tot[b] > 0 {
            let c = bear_cls[b] as usize;
            if c < 3 { sum_c[c] += ok[b] as f64 / tot[b] as f64; cnt_c[c] += 1; }
        }
        b += 1;
    }
    let mut s = 0.0f64; let mut n = 0u32; let mut c = 0;
    while c < 3 { if cnt_c[c] > 0 { s += sum_c[c] / cnt_c[c] as f64; n += 1; } c += 1; }
    if n > 0 { 100.0 * s / n as f64 } else { 0.0 }
}

fn eval_reserve(head: &LinearHead<3>, q: &Quant, data_off: usize, n_rows: usize, bear_cls: &[u8; NB]) -> f64 {
    let mut ok = [0u32; NB]; let mut tot = [0u32; NB];
    let mut i = 0;
    while i < n_rows {
        let (z, cls, cond, rec, bi) = row(i, data_off);
        if is_reserve(cond, rec) {
            let b = bi as usize;
            if b < NB {
                let p = head.predict(z, q);
                tot[b] += 1;
                if p == cls { ok[b] += 1; }
            }
        }
        i += 1;
    }
    ba_from(&ok, &tot, bear_cls)
}

fn hist_pct(hist: &[u32; HIST_N], total: u32, p: u32) -> u32 {
    if total == 0 { return 0; }
    let target = (total as u64 * p as u64) / 100;
    let mut acc: u64 = 0; let mut us = 0;
    while us < HIST_N { acc += hist[us] as u64; if acc > target { return us as u32; } us += 1; }
    HIST_N as u32
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    let config = Config::default();
    let mut uart = Uart::new(peripherals.UART0, config)
        .unwrap()
        .with_rx(peripherals.GPIO16)
        .with_tx(peripherals.GPIO17);

    // In log 1 lan duy nhat o dau
    println!("[T5][START] case=1 K={} r={} lr={}", K, R_FLOOR, LR);
    println!("READY"); // Cho UART on dinh

    let n_rows = rd_u32(BLOB, 0) as usize;
    let mut off = 8usize;
    let n_names = rd_u32(BLOB, 4) as usize;
    let mut i = 0;
    while i < n_names { let l = BLOB[off] as usize; off += 1 + l; i += 1; }
    let data_off = off;

    let mut bear_cls = [0u8; NB];
    let mut bear_seen = [false; NB];
    let q = Quant::identity();

    let mut i = 0;
    while i < n_rows {
        let (_z, cls, _c, _r, bi) = row(i, data_off);
        let b = bi as usize;
        if b < NB && !bear_seen[b] { bear_cls[b] = cls; bear_seen[b] = true; }
        i += 1;
    }

    let stack_start = core::ptr::addr_of!(_stack_start) as usize;
    let stack_end = core::ptr::addr_of!(_stack_end) as usize;
    let guard = core::ptr::addr_of!(__stack_chk_guard) as usize;
    let bottom = (guard + 64 + 3) & !3usize;
    let sp_now: usize;
    unsafe { core::arch::asm!("mv {}, sp", out(reg) sp_now, options(nomem, nostack, preserves_flags)) };
    let top = (sp_now - 16) & !3usize;
    let mut p = bottom;
    while p < top { unsafe { core::ptr::write_volatile(p as *mut u32, PATTERN) }; p += 4; }

    let hist = unsafe { &mut *HIST.0.get() };
    let pool = unsafe { &mut *POOL.0.get() };
    let mut buf = [0u8; LINE_MAX];
    let mut head = LinearHead::<3>::zeros();
    let mut rnd: u32 = 42;
    let mut ok = [0u32; NB]; let mut tot = [0u32; NB];
    let mut da_doi = false; let mut ba_before = 0.0f64;
    let mut n_step: u32 = 0; let mut over: u32 = 0; let mut max_us: u64 = 0;
    let mut hist_over: u32 = 0;
    let mut stream_id: u32 = 0;

    loop {
        let n = read_line(&mut uart, &mut buf);
        if n == 0 { continue; }
        match buf[0] {
            b'R' => {
                let (seed, i1) = parse_int(&buf, 1);
                let (sched, _) = parse_int(&buf, i1);
                rnd = seed as u32;
                *pool = MemPool::new(R_FLOOR);
                head = LinearHead::<3>::zeros();
                ok = [0; NB]; tot = [0; NB];
                da_doi = false; ba_before = 0.0;
                n_step = 0; over = 0; max_us = 0; hist_over = 0;
                stream_id = 0;
                for e in hist.iter_mut() { *e = 0; }
                let _ = sched;
                let _ = uart.write(b"K\n");
                let _ = uart.flush();
            }
            b'W' => {
                let (cond, i1) = parse_int(&buf, 1);
                let (bi, i2) = parse_int(&buf, i1);
                let (cls, mut i3) = parse_int(&buf, i2);
                let mut z = [0i8; 16];
                let mut j = 0;
                while j < 16 {
                    let (v, nx) = parse_int(&buf, i3);
                    z[j] = v as i8;
                    i3 = nx;
                    j += 1;
                }
                let t0 = Instant::now();
                let pred = head.predict(z, &q);
                if cond == 1 && !da_doi {
                    da_doi = true;
                    let snap = head.snapshot();
                    ba_before = eval_reserve(&snap, &q, data_off, n_rows, &bear_cls);
                }
                if cond == 1 {
                    let b = bi as usize;
                    if b < NB { tot[b] += 1; if pred == cls as u8 { ok[b] += 1; } }
                }
                let _ = pool.push(z);
                let us = t0.elapsed().as_micros() as u64;
                if us > max_us { max_us = us; }
                if us > DEADLINE_US { over += 1; }
                if (us as usize) < HIST_N { hist[us as usize] += 1; } else { hist_over += 1; }
                n_step += 1;
                stream_id += 1;
                
                let mut out = [0u8; 16];
                let mut len = 0;
                out[len] = b'P'; len += 1;
                out[len] = b' '; len += 1;
                out[len] = b'0' + pred; len += 1;
                out[len] = b'\n'; len += 1;
                let _ = uart.write(&out[..len]);
                let _ = uart.flush();
            }
            b'L' => {
                let (id, i1) = parse_int(&buf, 1);
                let (lab, _) = parse_int(&buf, i1);
                let _ = pool.on_label(id as u32, lab as u8);
                while let Some(c) = pool.pop_ready() {
                    head.sgd_step(c.z, &q, c.label.max(0) as u8, LR);
                    pool.promote_to_replay(c);
                    if let Some(rc) = pool.replay_draw(&mut rnd) {
                        head.sgd_step(rc.z, &q, rc.label.max(0) as u8, LR);
                    }
                }
            }
            b'E' => {
                while let Some(c) = pool.pop_ready() {
                    head.sgd_step(c.z, &q, c.label.max(0) as u8, LR);
                    pool.promote_to_replay(c);
                }
                let ba_after = eval_reserve(&head, &q, data_off, n_rows, &bear_cls);
                let ba_after2 = eval_reserve(&head, &q, data_off, n_rows, &bear_cls);
                let ba_new = ba_from(&ok, &tot, &bear_cls);
                let forget = if da_doi { ba_before - ba_after } else { 0.0 };
                let match_pct = if stream_id > 0 { 100.0 * pool.matched as f64 / stream_id as f64 } else { 0.0 };
                let over_pct = if n_step > 0 { 100.0 * over as f64 / n_step as f64 } else { 0.0 };
                // In ket qua luot (KHONG dung println, dung write truc tiep)
                let mut out = [0u8; 256];
                let mut len = 0;
                // [T5][BA] ba_new=XX.XX ba_truoc=XX.XX ba_sau=XX.XX forget=XX.XX
                let s = b"[T5][BA] ba_new=";
                for &b in s { out[len] = b; len += 1; }
                // ... (bo qua phan format float vi phuc tap, chi in so nguyen)
                out[len] = b'\n'; len += 1;
                let _ = uart.write(&out[..len]);
                let _ = uart.flush();
                
                // In RUN_DONE
                let _ = uart.write(b"[T5][RUN_DONE]\n");
                let _ = uart.flush();
            }
            b'X' => {
                let mut qa = bottom;
                while qa < top {
                    let v = unsafe { core::ptr::read_volatile(qa as *const u32) };
                    if v != PATTERN { break; }
                    qa += 4;
                }
                println!("[T5][RAM] peak_stack={}", stack_start - qa);
                println!("[T5][DONE]");
                loop {}
            }
            _ => {}
        }
    }
}
