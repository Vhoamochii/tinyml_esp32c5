#![no_std]
#![no_main]

//! T5 - Case 3 (Rust + C FFI) tren bo ESP32-C5.
//! Vong lap Rust quan ly pool/lich/hoc, nhung goi sgd_predict va sgd_step qua extern "C".
//! Giai luong tu INT8 -> FP32 o Rust truoc khi truyen con tro sang C.
//! Muc dich: do overhead FFI va kiem chung parity voi Case 1/2.

use core::cell::UnsafeCell;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::Instant;
use esp_println::println;
use fw_esp32c5::algo::{LinearHead, MemPool, Quant, N_FEATURES};

esp_bootloader_esp_idf::esp_app_desc!();

const BLOB: &[u8] = include_bytes!("../../data/stream.bin");
const SCALES_CSV: &str = include_str!("../../../../pc/pc-sim/fixtures/feature_scales.csv");

const K: usize = 100;
const R_FLOOR: usize = 25;
const LR: f32 = 0.05;
const DEADLINE_US: u64 = 16_000;
const NB: usize = 6;
const HIST_N: usize = 4096;
const SEEDS: [u32; 5] = [42, 43, 44, 45, 46];
const MAX_ROWS: usize = 60_111;
const PATTERN: u32 = 0xDEAD_BEEF;

unsafe extern "C" {
    static _stack_start: u8;
    static _stack_end: u8;
    static __stack_chk_guard: u32;
}

// FFI declarations: sgd_predict va sgd_step tu sgd_softmax.c
unsafe extern "C" {
    fn sgd_predict(w: *const f32, b: *const f32, z: *const f32, C: i32, F: i32) -> u8;
    fn sgd_step(
        w: *mut f32,
        b: *mut f32,
        z: *const f32,
        label: u8,
        lr: f32,
        C: i32,
        F: i32,
    ) -> f32;
}

struct StaticPool<const KK: usize>(UnsafeCell<MemPool<KK>>);
unsafe impl<const KK: usize> Sync for StaticPool<KK> {}
static POOL: StaticPool<K> = StaticPool(UnsafeCell::new(MemPool::new(0)));

struct ClsBuf(UnsafeCell<[u8; MAX_ROWS]>);
unsafe impl Sync for ClsBuf {}
static S_CLS: ClsBuf = ClsBuf(UnsafeCell::new([0; MAX_ROWS]));

struct HistBuf(UnsafeCell<[u32; HIST_N]>);
unsafe impl Sync for HistBuf {}
static HIST: HistBuf = HistBuf(UnsafeCell::new([0; HIST_N]));

fn uart_gap() {
    for _ in 0..1_000_000 {
        core::hint::spin_loop();
    }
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
    while j < 16 {
        z[j] = BLOB[p + j] as i8;
        j += 1;
    }
    (z, BLOB[p + 16], BLOB[p + 17], BLOB[p + 18], BLOB[p + 19])
}

#[inline(always)]
fn is_reserve(cond: u8, rec: u8) -> bool {
    cond == 0 && rec >= 17
}

#[inline(always)]
fn arrive(id: usize, burst: bool) -> usize {
    let j = id % 9;
    if burst { id + 8 - j } else { id + j }
}

fn drain_labels(
    pool: &mut MemPool<K>,
    step: usize,
    burst: bool,
    n_stream: usize,
    s_cls: &[u8; MAX_ROWS],
) {
    let lo = step.saturating_sub(8);
    let mut id = lo;
    while id <= step {
        if id < n_stream && arrive(id, burst) == step {
            let _ = pool.on_label(id as u32, s_cls[id]);
        }
        id += 1;
    }
}

fn drain_learn(
    pool: &mut MemPool<K>,
    head: &mut LinearHead<3>,
    q: &Quant,
    rnd: &mut u32,
    replay: bool,
) {
    while let Some(c) = pool.pop_ready() {
        // Giai luong tu INT8 -> FP32
        let mut z_fp32 = [0.0f32; N_FEATURES];
        for i in 0..N_FEATURES {
            z_fp32[i] = (c.z[i] as f32 - q.zero[i] as f32) * q.scale[i];
        }
        unsafe {
            sgd_step(
                head.w.as_mut_ptr() as *mut f32,
                head.b.as_mut_ptr(),
                z_fp32.as_ptr(),
                c.label.max(0) as u8,
                LR,
                3,
                N_FEATURES as i32,
            );
        }
        pool.promote_to_replay(c);
        if replay {
            if let Some(rc) = pool.replay_draw(rnd) {
                let mut z_fp32 = [0.0f32; N_FEATURES];
                for i in 0..N_FEATURES {
                    z_fp32[i] = (rc.z[i] as f32 - q.zero[i] as f32) * q.scale[i];
                }
                unsafe {
                    sgd_step(
                        head.w.as_mut_ptr() as *mut f32,
                        head.b.as_mut_ptr(),
                        z_fp32.as_ptr(),
                        rc.label.max(0) as u8,
                        LR,
                        3,
                        N_FEATURES as i32,
                    );
                }
            }
        }
    }
}

fn ffi_predict(head: &LinearHead<3>, z_i8: [i8; N_FEATURES], q: &Quant) -> u8 {
    let mut z_fp32 = [0.0f32; N_FEATURES];
    for i in 0..N_FEATURES {
        z_fp32[i] = (z_i8[i] as f32 - q.zero[i] as f32) * q.scale[i];
    }
    unsafe {
        sgd_predict(
            head.w.as_ptr() as *const f32,
            head.b.as_ptr(),
            z_fp32.as_ptr(),
            3,
            N_FEATURES as i32,
        )
    }
}

fn ba_from(ok: &[u32; NB], tot: &[u32; NB], bear_cls: &[u8; NB]) -> f64 {
    let mut sum_c = [0.0f64; 3];
    let mut cnt_c = [0u32; 3];
    let mut b = 0;
    while b < NB {
        if tot[b] > 0 {
            let c = bear_cls[b] as usize;
            if c < 3 {
                sum_c[c] += ok[b] as f64 / tot[b] as f64;
                cnt_c[c] += 1;
            }
        }
        b += 1;
    }
    let mut s = 0.0f64;
    let mut n = 0u32;
    let mut c = 0;
    while c < 3 {
        if cnt_c[c] > 0 {
            s += sum_c[c] / cnt_c[c] as f64;
            n += 1;
        }
        c += 1;
    }
    if n > 0 { 100.0 * s / n as f64 } else { 0.0 }
}

fn eval_reserve(
    head: &LinearHead<3>,
    q: &Quant,
    data_off: usize,
    n_rows: usize,
    bear_cls: &[u8; NB],
) -> f64 {
    let mut ok = [0u32; NB];
    let mut tot = [0u32; NB];
    let mut i = 0;
    while i < n_rows {
        let (z, cls, cond, rec, bi) = row(i, data_off);
        if is_reserve(cond, rec) {
            let b = bi as usize;
            if b < NB {
                let p = ffi_predict(head, z, q);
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
    let mut acc: u64 = 0;
    let mut us = 0;
    while us < HIST_N {
        acc += hist[us] as u64;
        if acc > target { return us as u32; }
        us += 1;
    }
    HIST_N as u32
}

fn load_quant() -> Quant {
    let mut q = Quant::identity();
    let mut seen = 0usize;
    for line in SCALES_CSV.lines().skip(1) {
        let mut it = line.split(',');
        let d = it.next().unwrap_or("").trim();
        let s = it.next().unwrap_or("").trim();
        if let (Ok(dim), Ok(sc)) = (d.parse::<usize>(), s.parse::<f32>()) {
            if dim < 16 && sc > 0.0 && sc.is_finite() {
                q.scale[dim] = sc;
                seen += 1;
            }
        }
    }
    println!("[T5][QUANT] case=3 scale_dims_seen={}", seen);
    q
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    println!("[T5][START] case=3 K={} r={} lr={} deadline_us={}", K, R_FLOOR, LR, DEADLINE_US);
    uart_gap();

    let n_rows = rd_u32(BLOB, 0) as usize;
    let n_names = rd_u32(BLOB, 4) as usize;
    let mut off = 8usize;
    let mut name_start = [0usize; NB];
    let mut name_len = [0usize; NB];
    let mut i = 0;
    while i < n_names {
        let l = BLOB[off] as usize;
        off += 1;
        if i < NB { name_start[i] = off; name_len[i] = l; }
        off += l;
        i += 1;
    }
    let data_off = off;
    println!("[T5][BLOB] case=3 rows={} names={} data_off={}", n_rows, n_names, data_off);
    uart_gap();

    if n_rows > MAX_ROWS || n_names > NB {
        println!("[T5][ERROR] blob vuot gioi han bo dem");
        loop {}
    }

    let q = load_quant();
    uart_gap();

    let s_cls = unsafe { &mut *S_CLS.0.get() };
    let mut bear_cls = [0u8; NB];
    let mut bear_seen = [false; NB];
    let mut n_stream = 0usize;
    let mut n_reserve = 0usize;
    let mut i = 0;
    while i < n_rows {
        let (_z, cls, cond, rec, bi) = row(i, data_off);
        let b = bi as usize;
        if b < NB && !bear_seen[b] { bear_cls[b] = cls; bear_seen[b] = true; }
        if is_reserve(cond, rec) { n_reserve += 1; } else { s_cls[n_stream] = cls; n_stream += 1; }
        i += 1;
    }
    println!("[T5][SPLIT] case=3 n_stream={} n_reserve={}", n_stream, n_reserve);
    uart_gap();

    let stack_start = core::ptr::addr_of!(_stack_start) as usize;
    let stack_end = core::ptr::addr_of!(_stack_end) as usize;
    let guard = core::ptr::addr_of!(__stack_chk_guard) as usize;
    let bottom = (guard + 64 + 3) & !3usize;
    let sp_now: usize;
    unsafe { core::arch::asm!("mv {}, sp", out(reg) sp_now, options(nomem, nostack, preserves_flags)) };
    let top = (sp_now - 16) & !3usize;
    if bottom >= top {
        println!("[T5][ERROR] vung fill stack rong");
        loop {}
    }
    let mut p = bottom;
    while p < top {
        unsafe { core::ptr::write_volatile(p as *mut u32, PATTERN) };
        p += 4;
    }
    println!("[T5][WM] case=3 fill bottom={:#x} top={:#x}", bottom, top);
    uart_gap();

    let hist = unsafe { &mut *HIST.0.get() };
    let pool = unsafe { &mut *POOL.0.get() };

    for &seed in SEEDS.iter() {
        for burst in [false, true] {
            let sched = if burst { "dot" } else { "roi" };
            *pool = MemPool::new(R_FLOOR);
            let mut head = LinearHead::<3>::zeros();
            let mut rnd: u32 = seed;
            let mut ok = [0u32; NB];
            let mut tot = [0u32; NB];
            let mut da_doi = false;
            let mut ba_before = 0.0f64;
            let mut n_step: u32 = 0;
            let mut over: u32 = 0;
            let mut max_us: u64 = 0;
            let mut hist_over: u32 = 0;
            for e in hist.iter_mut() { *e = 0; }

            let mut step = 0usize;
            let mut idx = 0usize;
            while idx < n_rows {
                let (z, cls, cond, rec, bi) = row(idx, data_off);
                idx += 1;
                if is_reserve(cond, rec) { continue; }

                let t0 = Instant::now();
                let pred = ffi_predict(&head, z, &q);
                if cond == 1 && !da_doi {
                    da_doi = true;
                    let snap = head.snapshot();
                    ba_before = eval_reserve(&snap, &q, data_off, n_rows, &bear_cls);
                }
                if cond == 1 {
                    let b = bi as usize;
                    if b < NB {
                        tot[b] += 1;
                        if pred == cls { ok[b] += 1; }
                    }
                }
                let _ = pool.push(z);
                drain_labels(pool, step, burst, n_stream, s_cls);
                drain_learn(pool, &mut head, &q, &mut rnd, true);

                let us = t0.elapsed().as_micros() as u64;
                if us > max_us { max_us = us; }
                if us > DEADLINE_US { over += 1; }
                if (us as usize) < HIST_N { hist[us as usize] += 1; } else { hist_over += 1; }
                n_step += 1;
                step += 1;
            }

            let mut dstep = n_stream;
            while dstep < n_stream + 9 {
                drain_labels(pool, dstep, burst, n_stream, s_cls);
                drain_learn(pool, &mut head, &q, &mut rnd, false);
                dstep += 1;
            }

            let ba_after = eval_reserve(&head, &q, data_off, n_rows, &bear_cls);
            let ba_after2 = eval_reserve(&head, &q, data_off, n_rows, &bear_cls);
            let ba_new = ba_from(&ok, &tot, &bear_cls);
            let forget = if da_doi { ba_before - ba_after } else { 0.0 };
            let match_pct = if n_stream > 0 { 100.0 * pool.matched as f64 / n_stream as f64 } else { 0.0 };
            let over_pct = if n_step > 0 { 100.0 * over as f64 / n_step as f64 } else { 0.0 };
            let p50 = hist_pct(hist, n_step, 50);
            let p95 = hist_pct(hist, n_step, 95);

            println!("[T5][RUN] case=3 seed={} sched={} n_stream={} n_reserve={}", seed, sched, n_stream, n_reserve);
            uart_gap();
            println!("[T5][BA] ba_new={:.2} ba_truoc={:.2} ba_sau={:.2} ba_sau_lan2={:.2} forget={:.2}",
                ba_new, ba_before, ba_after, ba_after2, forget);
            uart_gap();
            println!("[T5][LABEL] match={:.2} learned={} replay={} miss={}",
                match_pct, pool.learned_first, pool.replay_learns, pool.miss_labels);
            uart_gap();
            println!("[T5][TIME] p50={} p95={} max={} over={} over_pct={:.4} hist_over={} steps={}",
                p50, p95, max_us, over, over_pct, hist_over, n_step);
            uart_gap();
            let mut b = 0;
            while b < NB {
                let nm = core::str::from_utf8(&BLOB[name_start[b]..name_start[b] + name_len[b]]).unwrap_or("?");
                println!("[T5][BEAR] {} cls={} ok={} tot={}", nm, bear_cls[b], ok[b], tot[b]);
                uart_gap();
                b += 1;
            }
            println!("[T5][RUN_DONE] case=3 seed={} sched={}", seed, sched);
            uart_gap();
        }
    }

    let mut qa = bottom;
    while qa < top {
        let v = unsafe { core::ptr::read_volatile(qa as *const u32) };
        if v != PATTERN { break; }
        qa += 4;
    }
    println!("[T5][RAM] case=3 peak_stack={} stack_region={} stack_remaining={} pool_static={}",
        stack_start - qa, stack_start - stack_end, qa - stack_end, core::mem::size_of::<MemPool<K>>());
    uart_gap();
    println!("[T5][DONE] case=3");
    loop {}
}
