#![no_std]
#![no_main]

//! T7 - Case 2 (Pure Rust tu chay tren bo), giao thuc v2 khoa o T1/T5.
//! Port tu firmware nhom (nhanh feature/pc-sim-memsim, embedded/firmware, commit 2905293):
//! giu tu kiem XOR + ghep nhan qua epoch truoc do va do RAM tinh .data/.bss; thay loi
//! tinyml-core bang tinyol-core, W0/luong/hat giong da khoa; bo che do luong UART (vai cua Case 1).
//!
//! Giong het ban tham chieu pc/pc-sim/src/protocol_v2.rs, use_asm = false (chon mau on bang Rust)
//! (Case 3 chi khac o asm_select_index; hai ban cung chuoi so):
//!   moi buoc: du doan -> push P -> nhan den han (ID tang dan) -> Learner.step.
//!   BA cu "truoc": ngay truoc cua so N09 dau; "sau": buoc phat cuoi, truoc xa Q.
//! Cau hinh khoa: K=100, r=0% (b=0, san mem), Q=20, ngan sach 4 SGD/buoc, lich
//! xen ke, lr 0.05, W0 SHA256 8c59fadc..., 5 hat giong x 2 lich nhan.
//! Bon dong ho: du doan, cap nhat (Learner.step, gom chon mau on), toan vong
//! (du doan + push + nhan + hoc); dong ho trich dac trung do o t4_extract_probe
//! vi luong chinh phat lai 16 dac trung da luu (pham vi: phan phan loai va hoc).
//! Feature `cfgset`: chay tap chon cau hinh (doi chieu PC-bo truoc kiem thu).

use core::cell::UnsafeCell;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::Instant;
use esp_println::println;
use fw_esp32c5::algo::{CellState, LearnCfg, LearnEvent, LearnSched, Learner, LinearHead, MemPool, MlpHead, Quant};
#[allow(unused_imports)]
use fw_esp32c5::algo::Head;
use fw_esp32c5::bench::{ba_bearing, fnv_byte, is_reserve, Blob, Hist};

esp_bootloader_esp_idf::esp_app_desc!();

#[cfg(not(feature = "cfgset"))]
const BLOB: &[u8] = include_bytes!("../../data/stream.bin");
#[cfg(feature = "cfgset")]
const BLOB: &[u8] = include_bytes!("../../data/stream_config.bin");
#[cfg(not(feature = "cfgset"))]
const SET: &str = "test";
#[cfg(feature = "cfgset")]
const SET: &str = "config";
#[cfg(not(feature = "m4b"))]
const W0: &[u8] = include_bytes!("../../data/head_w0.bin");
#[cfg(feature = "m4b")]
const W0: &[u8] = include_bytes!("../../data/mlp16_w0.bin");
/// T10: kieu head theo feature; m4b = MLP 16-16-3 + reservoir (docs/T10 muc 13)
#[cfg(not(feature = "m4b"))]
type Hd = LinearHead<3>;
#[cfg(all(feature = "m4b", not(any(feature = "q3", feature = "q3i", feature = "q3i_asm"))))]
type Hd = MlpHead<16>;
#[cfg(feature = "q3")]
type Hd = fw_esp32c5::algo::MlpQ3Packed<16>;
#[cfg(feature = "q3i")]
type Hd = fw_esp32c5::algo::MlpQ3i<16, false>;
#[cfg(feature = "q3i_asm")]
type Hd = fw_esp32c5::algo::MlpQ3i<16, true>;
#[cfg(not(feature = "m4b"))]
const HEAD_NAME: &str = "tuyen_tinh_fifo";
#[cfg(all(feature = "m4b", not(any(feature = "q3", feature = "q3i", feature = "q3i_asm"))))]
const HEAD_NAME: &str = "mlp16_reservoir";
#[cfg(feature = "q3")]
const HEAD_NAME: &str = "q3_int8_sothucmem";
#[cfg(feature = "q3i")]
const HEAD_NAME: &str = "q3i_int8_songuyen_rust";
#[cfg(feature = "q3i_asm")]
const HEAD_NAME: &str = "q3i_int8_songuyen_asm";

/// Nap W0: MLP16 FP32 roi doi sang kieu luu cua head (T10 vong 6, muc 16).
fn load_w0(b: &[u8]) -> Option<Hd> {
    #[cfg(not(any(feature = "q3", feature = "q3i", feature = "q3i_asm")))]
    { Hd::from_le_bytes(b) }
    #[cfg(any(feature = "q3", feature = "q3i", feature = "q3i_asm"))]
    { MlpHead::<16>::from_le_bytes(b).map(|m| Hd::from_fp32(&m)) }
}

const CASE: u8 = 2;
const USE_ASM: bool = false;
const K: usize = 100;
const R_PCT: u32 = 0;
const Q_CAP: usize = 20;
const BUDGET: u32 = 4;
const LR: f32 = 0.05;
const DEADLINE_US: u32 = 16_000;
const SEEDS: [u32; 5] = [42, 43, 44, 45, 46];
const MAX_ROWS: usize = 60_111;
const MAX_DELAY: usize = 8;
const PATTERN: u32 = 0xDEAD_BEEF;

unsafe extern "C" {
    static _stack_start: u8;
    static _stack_end: u8;
    static __stack_chk_guard: u32;
    // Moc vung tinh (cach do cua firmware nhom, linker script esp-hal 1.2)
    static _data_start: u32;
    static _data_end: u32;
    static _bss_start: u32;
    static _bss_end: u32;
}

struct Stat<T>(UnsafeCell<T>);
unsafe impl<T> Sync for Stat<T> {}
static POOL: Stat<Option<MemPool<K>>> = Stat(UnsafeCell::new(None));
// Lop that + dieu kien cua tung dong luong (bit 7 = N09); chi PC/bo phat dung, khong vao P/Q/R.
static S_CLS: Stat<[u8; MAX_ROWS]> = Stat(UnsafeCell::new([0; MAX_ROWS]));
static HP: Stat<Hist> = Stat(UnsafeCell::new(Hist::new()));
static HU: Stat<Hist> = Stat(UnsafeCell::new(Hist::new()));
static HL: Stat<Hist> = Stat(UnsafeCell::new(Hist::new()));

#[inline(always)]
fn arrive(id: usize, burst: bool) -> usize {
    let j = id % 9;
    if burst { id + 8 - j } else { id + j }
}

fn deliver(pool: &mut MemPool<K>, s: usize, burst: bool, n: usize, cls: &[u8; MAX_ROWS]) {
    let mut id = s.saturating_sub(MAX_DELAY);
    while id <= s {
        if id < n && arrive(id, burst) == s {
            let _ = pool.on_label(id as u32, cls[id] & 0x7F);
        }
        id += 1;
    }
}

/// Tao vung nho cho mot luot; m4b bat reservoir voi hat seed ^ 0xA5A55A5A (giong protocol_v2 PC).
fn new_pool(b: usize, seed: u32) -> Option<MemPool<K>> {
    #[allow(unused_mut)]
    let mut p = MemPool::<K>::with_policy(b, Q_CAP, false)?;
    #[cfg(feature = "m4b")]
    { if !p.set_reservoir(seed ^ 0xA5A5_5A5A) { return None; } }
    let _ = seed;
    Some(p)
}

fn eval_reserve(b: &Blob, head: &Hd, q: &Quant, bear_cls: &[u8; 8]) -> f64 {
    let mut ok = [0u32; 8];
    let mut tot = [0u32; 8];
    let mut i = 0;
    while i < b.n_rows {
        let (z, cls, cond, rec, bi) = b.row(i);
        if is_reserve(cond, rec) && (bi as usize) < 8 {
            tot[bi as usize] += 1;
            if head.predict(z, q) == cls { ok[bi as usize] += 1; }
        }
        i += 1;
    }
    ba_bearing(&ok, &tot, bear_cls, b.n_names)
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _p = esp_hal::init(config);
    let b_floor = MemPool::<K>::floor_from_pct(R_PCT);
    println!("[T7][START] case={} set={} K={} r={}% b={} q_cap={} budget={} lr={} sched=xen_ke asm={} deadline_us={}",
        CASE, SET, K, R_PCT, b_floor, Q_CAP, BUDGET, LR, USE_ASM, DEADLINE_US);
    println!("[T7][HEAD] {} head_bytes={}", HEAD_NAME, core::mem::size_of::<Hd>());
    // Tu kiem bat buoc (firmware nhom): XOR tanh 4/4 va ghep nhan qua epoch khop log PC T9
    let xor = tinyol_core::xor_tanh::run_xor_tanh_test_silent();
    let e0 = fw_esp32c5::algo::run_label_case(0, &mut |_| {});
    let e1 = fw_esp32c5::algo::run_label_case(1, &mut |_| {});
    let epoch_ok = e0.firsts == 10 && e0.head_fnv == 0x07c0_5544 && e1.head_fnv == 0x7289_047e;
    println!("[C2][SELFTEST] XOR={} ({}/4) EPOCH={} fnv={:08x}/{:08x}", if xor.passed() { "PASS" } else { "FAIL" },
        xor.correct, if epoch_ok { "PASS" } else { "FAIL" }, e0.head_fnv, e1.head_fnv);
    if !(xor.passed() && epoch_ok) { println!("[T7][ERROR] tu kiem that bai, dung"); loop {} }
    let Some(blob) = Blob::parse(BLOB) else { println!("[T7][ERROR] blob hong"); loop {} };
    let Some(w0) = load_w0(W0) else { println!("[T7][ERROR] W0 hong"); loop {} };
    if blob.n_rows > MAX_ROWS { println!("[T7][ERROR] blob vuot MAX_ROWS"); loop {} }
    let mut q = Quant::identity();
    for s in q.scale.iter_mut() { *s = 4.0f32 / 127.0f32; }
    println!("[T7][CFG] rows={} names={} w0_fnv={:08x} cell_bytes={} pool_bytes={} H_bytes={}",
        blob.n_rows, blob.n_names, w0.fnv32(), MemPool::<K>::cell_size_bytes(), core::mem::size_of::<MemPool<K>>(),
        core::mem::size_of::<MemPool<K>>() - K * MemPool::<K>::cell_size_bytes());

    let s_cls = unsafe { &mut *S_CLS.0.get() };
    let mut bear_cls = [0u8; 8];
    let mut n = 0usize;
    let mut n_res = 0usize;
    let mut i = 0;
    while i < blob.n_rows {
        let (_z, cls, cond, rec, bi) = blob.row(i);
        if (bi as usize) < 8 { bear_cls[bi as usize] = cls; }
        if is_reserve(cond, rec) { n_res += 1; } else { s_cls[n] = cls | (cond << 7); n += 1; }
        i += 1;
    }
    println!("[T7][SPLIT] set={} n_stream={} n_reserve={} tail_khong_du_nhom9={}", SET, n, n_res, n % 9);

    // Danh dau stack de do dinh (vung tu guard toi SP hien tai)
    let stack_start = core::ptr::addr_of!(_stack_start) as usize;
    let stack_end = core::ptr::addr_of!(_stack_end) as usize;
    let bottom = (core::ptr::addr_of!(__stack_chk_guard) as usize + 64 + 3) & !3usize;
    let sp_now: usize;
    unsafe { core::arch::asm!("mv {}, sp", out(reg) sp_now, options(nomem, nostack, preserves_flags)) };
    let top = (sp_now - 16) & !3usize;
    let mut p = bottom;
    while p < top { unsafe { core::ptr::write_volatile(p as *mut u32, PATTERN) }; p += 4; }

    let pool_slot = unsafe { &mut *POOL.0.get() };
    let (hp, hu, hl) = unsafe { (&mut *HP.0.get(), &mut *HU.0.get(), &mut *HL.0.get()) };
    let lcfg = LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: BUDGET, lr: LR, use_asm: USE_ASM };

    for &seed in SEEDS.iter() {
        for burst in [false, true] {
            let sched = if burst { "dot" } else { "roi" };
            *pool_slot = new_pool(b_floor, seed);
            let Some(pool) = pool_slot.as_mut() else { println!("[T7][ERROR] cau hinh vung nho"); loop {} };
            let mut head = w0.clone();
            let mut lr_ = Learner::new(lcfg, K as u32);
            let mut rnd = seed;
            let mut ok = [0u32; 8];
            let mut tot = [0u32; 8];
            let mut switched = false;
            let mut ba_before = 0.0f64;
            let mut r_old = [0u32; 3];
            let mut over = 0u32;
            let mut pred_fnv = 0x811C_9DC5u32;
            let mut waits = [0u32; 64];
            let mut n_wait = 0u32;
            hp.clear(); hu.clear(); hl.clear();

            // Duyet blob tuan tu, bo qua tap cham quen: ID luong = thu tu cac dong con lai
            let mut step = 0usize;
            let mut idx = 0usize;
            while step < n {
                let (z, cls, cond, rec, bi) = blob.row(idx);
                idx += 1;
                if is_reserve(cond, rec) { continue; }
                if cond == 1 && !switched {
                    switched = true;
                    ba_before = eval_reserve(&blob, &head.clone(), &q, &bear_cls);
                    pool.for_each_cell(|c| {
                        if c.state == CellState::Replay && (c.id as usize) < n && s_cls[c.id as usize] & 0x80 == 0 && (c.label as usize) < 3 {
                            r_old[c.label as usize] += 1;
                        }
                    });
                }
                let t0 = Instant::now();
                let pred = head.predict(z, &q);
                let t1 = Instant::now();
                let _ = pool.push(z);
                deliver(pool, step, burst, n, s_cls);
                let t2 = Instant::now();
                let st = step;
                let mut ev = |e: LearnEvent, id: u32| {
                    if e == LearnEvent::First {
                        let w = st - arrive(id as usize, burst);
                        if w < 64 { waits[w] += 1; } else { waits[63] += 1; }
                        n_wait += 1;
                    }
                };
                lr_.step(pool, &mut head, &q, &mut rnd, &mut ev);
                let t3 = Instant::now();
                let lp = (t1 - t0).as_micros() as u32;
                let lu = (t3 - t2).as_micros() as u32;
                let ll = (t3 - t0).as_micros() as u32;
                hp.add(lp); hu.add(lu); hl.add(ll);
                if ll > DEADLINE_US { over += 1; }
                pred_fnv = fnv_byte(pred_fnv, pred);
                if cond == 1 && (bi as usize) < 8 {
                    tot[bi as usize] += 1;
                    if pred == cls { ok[bi as usize] += 1; }
                }
                step += 1;
            }
            let snap = head.clone();
            let ba_after = eval_reserve(&blob, &snap, &q, &bear_cls);
            let ba_after2 = eval_reserve(&blob, &snap, &q, &bear_cls);
            let head_fnv = snap.fnv32();
            let firsts_stream = lr_.firsts;
            let mut s = n;
            let mut guard = 0;
            while s < n + MAX_DELAY + 1 || (pool.count_state(CellState::Ready) > 0 && guard < 10_000) {
                deliver(pool, s, burst, n, s_cls);
                lr_.step(pool, &mut head, &q, &mut rnd, &mut |_, _| {});
                s += 1;
                guard += 1;
            }
            let ba_new = ba_bearing(&ok, &tot, &bear_cls, blob.n_names);
            let forget = if switched { ba_before - ba_after } else { 0.0 };
            let match_pct = if n > 0 { 100.0 * pool.matched as f64 / n as f64 } else { 0.0 };
            let wpct = |p: u32| -> u32 {
                if n_wait == 0 { return 0; }
                let k = ((p as u64 * n_wait as u64 + 99) / 100).max(1);
                let mut acc = 0u64;
                let mut w = 0;
                while w < 64 { acc += waits[w] as u64; if acc >= k { return w as u32; } w += 1; }
                63
            };
            println!("[T7][RUN] case={} set={} seed={} sched={} n_stream={} n_reserve={}", CASE, SET, seed, sched, n, n_res);
            println!("[T7][BA] ba_new={:.4} ba_truoc={:.4} ba_sau={:.4} ba_sau_lan2={:.4} forget={:.4}", ba_new, ba_before, ba_after, ba_after2, forget);
            println!("[T7][LABEL] match={:.4} firsts={} tail_firsts={} replays={} miss={} q_drops={} push_full={} q_left={} deferred={} credits_left={} budget_stops={} wait_p50={} wait_p95={}",
                match_pct, firsts_stream, lr_.firsts - firsts_stream, lr_.replays, pool.miss_labels, pool.q_drops, pool.push_full,
                pool.count_state(CellState::Ready), lr_.deferred, lr_.credits, lr_.budget_stops, wpct(50), wpct(95));
            println!("[T7][MEM] floor_blocks={} reclaim_r={} reclaim_p={} peak_p={} peak_q={} peak_r={} r_old_switch={:?}",
                pool.floor_blocks, pool.recovered_r, pool.recovered_p, pool.peak_p, pool.peak_q, pool.peak_r, r_old);
            println!("[T7][TIME] du_doan_p50={} du_doan_p95={} cap_nhat_p50={} cap_nhat_p95={} vong_p50={} vong_p95={} vong_p99={} vong_max={} qua_han={} qua_han_pct={:.4} tran_hist={} steps={}",
                hp.pct(50), hp.pct(95), hu.pct(50), hu.pct(95), hl.pct(50), hl.pct(95), hl.pct(99), hl.max, over,
                100.0 * over as f64 / n.max(1) as f64, hl.over_range, hl.n);
            println!("[T7][PARITY] pred_fnv={:08x} head_fnv={:08x}", pred_fnv, head_fnv);
            let mut bb = 0;
            while bb < blob.n_names {
                println!("[T7][BEAR] {} cls={} ok={} tot={}", blob.name(bb), bear_cls[bb], ok[bb], tot[bb]);
                bb += 1;
            }
            println!("[T7][RUN_DONE] case={} seed={} sched={}", CASE, seed, sched);
        }
    }
    let mut qa = bottom;
    while qa < top {
        if unsafe { core::ptr::read_volatile(qa as *const u32) } != PATTERN { break; }
        qa += 4;
    }
    println!("[T7][RAM] case={} peak_stack={} stack_region={} static_pool={} static_luong={} static_hist={}",
        CASE, stack_start - qa, stack_start - stack_end, core::mem::size_of::<Option<MemPool<K>>>(),
        MAX_ROWS, 3 * core::mem::size_of::<Hist>());
    let data = core::ptr::addr_of!(_data_end) as usize - core::ptr::addr_of!(_data_start) as usize;
    let bss = core::ptr::addr_of!(_bss_end) as usize - core::ptr::addr_of!(_bss_start) as usize;
    println!("[C2][RAM_TINH] data={} bss={} tinh_cong_stack_dinh={}", data, bss, data + bss + (stack_start - qa));
    println!("[T7][DONE] case={} set={}", CASE, SET);
    loop {}
}
