#![no_std]
#![no_main]

//! T6/T7 - Case 1 (Rust tren bo + Python tren PC phat luong qua UART0).
//!
//! Cung thuat toan va cau hinh khoa voi Case 3 (protocol_v2), chi khac:
//!   - PC phat cua so va nhan theo lich (nhan that chi nam o PC);
//!   - chon mau on bang Rust (use_asm = false).
//! Giao thuc dong lenh (ASCII, ket thuc '\n'):
//!   R <seed>                  -> dat lai vung nho, head = W0, Learner; tra "K"
//!   C                         -> moc doi toc do: cham BA cu truoc (ngoai do gio); tra "c"
//!   W z0..z15 [id lab]*       -> mot buoc: du doan, push, nhan (ID tang dan), hoc; tra "P <lop>"
//!   E                         -> moc "sau" o buoc phat cuoi, truoc xa Q; tra "e"
//!   T [id lab]*               -> buoc xa hang (khong co cua so); tra "A <so mau con trong Q>"
//!   F                         -> in tong ket luot "[T7][...]" roi "[T7][RUN_DONE]"
//!   X                         -> in RAM dinh va "[T7][DONE]"
//! Dong ho tren bo bat dau SAU khi phan tich xong dong W, dung TRUOC khi gui "P":
//! do rieng phan tinh, PC do rieng thoi gian khu hoi co UART (de cuong muc 6).
//! UART0: RX = GPIO12, TX mac dinh (cau hinh da xac nhan o uart_sandbox), khong dung
//! esp-println de tranh hai driver cung ghi UART0.

use core::cell::UnsafeCell;
use core::fmt::Write as _;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::Instant;
use esp_hal::uart::{Config, Uart};
use fw_esp32c5::algo::{CellState, LearnCfg, LearnEvent, LearnSched, Learner, LinearHead, MemPool, MlpHead, Quant};
#[allow(unused_imports)]
use fw_esp32c5::algo::Head;
use fw_esp32c5::bench::{ba_bearing, fnv_byte, is_reserve, Blob, FmtBuf, Hist};

esp_bootloader_esp_idf::esp_app_desc!();

#[cfg(not(feature = "cfgset"))]
const BLOB: &[u8] = include_bytes!("../../data/stream.bin");
#[cfg(feature = "cfgset")]
const BLOB: &[u8] = include_bytes!("../../data/stream_config.bin");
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

const CASE: u8 = 1;
const K: usize = 100;
const R_PCT: u32 = 0;
const Q_CAP: usize = 20;
const BUDGET: u32 = 4;
const LR: f32 = 0.05;
const DEADLINE_US: u32 = 16_000;
const LINE_MAX: usize = 256;
const RING: usize = 256;
const PATTERN: u32 = 0xDEAD_BEEF;

unsafe extern "C" {
    static _stack_start: u8;
    static _stack_end: u8;
    static __stack_chk_guard: u32;
}

struct Stat<T>(UnsafeCell<T>);
unsafe impl<T> Sync for Stat<T> {}
static POOL: Stat<Option<MemPool<K>>> = Stat(UnsafeCell::new(None));
static HP: Stat<Hist> = Stat(UnsafeCell::new(Hist::new()));
static HU: Stat<Hist> = Stat(UnsafeCell::new(Hist::new()));
static HL: Stat<Hist> = Stat(UnsafeCell::new(Hist::new()));

type U<'a> = Uart<'a, esp_hal::Blocking>;

/// Ghi het b: Uart::write chi day vao FIFO TX (128 byte) va tra so byte da ghi,
/// nen phai lap toi khi het; loi phan cung thi dung de khong treo vong.
fn send(u: &mut U, mut b: &[u8]) {
    while !b.is_empty() {
        match u.write(b) {
            Ok(n) => b = &b[n..],
            Err(_) => break,
        }
    }
    let _ = u.flush();
}

/// Doc mot dong; bo qua loi phan cung RX; dong qua dai bi cat (khong tran bo dem).
fn read_line(u: &mut U, buf: &mut [u8; LINE_MAX]) -> usize {
    let mut n = 0usize;
    let mut byte = [0u8; 1];
    loop {
        match u.read(&mut byte) {
            Ok(1) => {
                let b = byte[0];
                if b == b'\n' || b == b'\r' {
                    if n > 0 { return n; }
                } else if n < LINE_MAX {
                    buf[n] = b;
                    n += 1;
                }
            }
            _ => {}
        }
    }
}

/// So nguyen co dau tiep theo; tra (gia tri, vi tri moi, co_so).
fn next_int(s: &[u8], mut i: usize) -> (i64, usize, bool) {
    while i < s.len() && s[i] == b' ' { i += 1; }
    let neg = i < s.len() && s[i] == b'-';
    if neg { i += 1; }
    let st = i;
    let mut v: i64 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        v = v.saturating_mul(10).saturating_add((s[i] - b'0') as i64);
        i += 1;
    }
    (if neg { -v } else { v }, i, i > st)
}

/// Doc cac cap (id, nhan) con lai cua dong va giao cho vung nho theo thu tu PC gui.
fn apply_labels(pool: &mut MemPool<K>, s: &[u8], mut i: usize, step: u32, ring: &mut [u32; RING]) {
    loop {
        let (id, j, ok1) = next_int(s, i);
        if !ok1 { break; }
        let (lab, k, ok2) = next_int(s, j);
        if !ok2 || id < 0 || !(0..3).contains(&lab) { break; } // dong hong: dung tai day
        if pool.on_label(id as u32, lab as u8).is_ok() { ring[id as usize % RING] = step; }
        i = k;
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
    let p = esp_hal::init(config);
    let Ok(uart) = Uart::new(p.UART0, Config::default()) else { loop {} };
    let mut u = uart.with_rx(p.GPIO12);
    let mut out: FmtBuf<320> = FmtBuf::new();

    let (Some(blob), Some(w0)) = (Blob::parse(BLOB), load_w0(W0)) else {
        send(&mut u, b"[T7][ERROR] blob hoac W0 hong\n");
        loop {}
    };
    let mut q = Quant::identity();
    for s in q.scale.iter_mut() { *s = 4.0f32 / 127.0f32; }
    let mut bear_cls = [0u8; 8];
    let mut i = 0;
    while i < blob.n_rows {
        let (_z, cls, _c, _r, bi) = blob.row(i);
        if (bi as usize) < 8 { bear_cls[bi as usize] = cls; }
        i += 1;
    }
    let b_floor = MemPool::<K>::floor_from_pct(R_PCT);
    let _ = write!(out, "[T7][START] case={} K={} r={}% b={} q_cap={} budget={} lr={} sched=xen_ke asm=false head={} w0_fnv={:08x}\nREADY\n",
        CASE, K, R_PCT, b_floor, Q_CAP, BUDGET, LR, HEAD_NAME, w0.fnv32());
    send(&mut u, out.as_bytes());

    let stack_start = core::ptr::addr_of!(_stack_start) as usize;
    let stack_end = core::ptr::addr_of!(_stack_end) as usize;
    let bottom = (core::ptr::addr_of!(__stack_chk_guard) as usize + 64 + 3) & !3usize;
    let sp_now: usize;
    unsafe { core::arch::asm!("mv {}, sp", out(reg) sp_now, options(nomem, nostack, preserves_flags)) };
    let top = (sp_now - 16) & !3usize;
    let mut pp = bottom;
    while pp < top { unsafe { core::ptr::write_volatile(pp as *mut u32, PATTERN) }; pp += 4; }

    let pool_slot = unsafe { &mut *POOL.0.get() };
    let (hp, hu, hl) = unsafe { (&mut *HP.0.get(), &mut *HU.0.get(), &mut *HL.0.get()) };
    let lcfg = LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: BUDGET, lr: LR, use_asm: false };
    *pool_slot = new_pool(b_floor, 42);
    let mut head = w0.clone();
    let mut lrn = Learner::new(lcfg, K as u32);
    let mut rnd: u32 = 42;
    let mut seed: u32 = 42;
    let mut step: u32 = 0;
    let mut switch_id: u32 = u32::MAX;
    let mut ba_before = 0.0f64;
    let mut ba_after = 0.0f64;
    let mut ba_after2 = 0.0f64;
    let mut head_fnv = 0u32;
    let mut firsts_stream = 0u32;
    let mut r_old = [0u32; 3];
    let mut over = 0u32;
    let mut pred_fnv = 0x811C_9DC5u32;
    let mut ring = [0u32; RING];
    let mut waits = [0u32; 64];
    let mut n_wait = 0u32;
    let mut buf = [0u8; LINE_MAX];

    loop {
        let n = read_line(&mut u, &mut buf);
        let line = &buf[..n];
        let Some(pool) = pool_slot.as_mut() else { send(&mut u, b"[T7][ERROR] vung nho\n"); loop {} };
        match line[0] {
            b'R' => {
                let (s, _, ok) = next_int(line, 1);
                seed = if ok && s > 0 { s as u32 } else { 42 };
                *pool_slot = new_pool(b_floor, seed);
                head = w0.clone();
                lrn = Learner::new(lcfg, K as u32);
                rnd = seed;
                step = 0; switch_id = u32::MAX; ba_before = 0.0; ba_after = 0.0; ba_after2 = 0.0;
                head_fnv = 0; firsts_stream = 0; r_old = [0; 3]; over = 0; pred_fnv = 0x811C_9DC5;
                ring = [0; RING]; waits = [0; 64]; n_wait = 0;
                hp.clear(); hu.clear(); hl.clear();
                send(&mut u, b"K\n");
            }
            b'C' => {
                switch_id = step;
                ba_before = eval_reserve(&blob, &head.clone(), &q, &bear_cls);
                pool.for_each_cell(|c| {
                    if c.state == CellState::Replay && c.id < switch_id && (c.label as usize) < 3 { r_old[c.label as usize] += 1; }
                });
                send(&mut u, b"c\n");
            }
            b'W' => {
                let mut z = [0i8; 16];
                let mut k = 1usize;
                let mut good = true;
                let mut j = 0;
                while j < 16 {
                    let (v, nk, ok) = next_int(line, k);
                    if !ok || !(-128..=127).contains(&v) { good = false; break; }
                    z[j] = v as i8;
                    k = nk;
                    j += 1;
                }
                if !good { send(&mut u, b"P E\n"); continue; }
                let t0 = Instant::now();
                let pred = head.predict(z, &q);
                let t1 = Instant::now();
                let _ = pool.push(z);
                apply_labels(pool, line, k, step, &mut ring);
                let t2 = Instant::now();
                let st = step;
                let mut ev = |e: LearnEvent, id: u32| {
                    if e == LearnEvent::First {
                        let w = st.saturating_sub(ring[id as usize % RING]) as usize;
                        waits[w.min(63)] += 1;
                        n_wait += 1;
                    }
                };
                lrn.step(pool, &mut head, &q, &mut rnd, &mut ev);
                let t3 = Instant::now();
                let ll = (t3 - t0).as_micros() as u32;
                hp.add((t1 - t0).as_micros() as u32);
                hu.add((t3 - t2).as_micros() as u32);
                hl.add(ll);
                if ll > DEADLINE_US { over += 1; }
                pred_fnv = fnv_byte(pred_fnv, pred);
                step += 1;
                let r = [b'P', b' ', b'0' + pred, b'\n'];
                send(&mut u, &r);
            }
            b'E' => {
                let snap = head.clone();
                ba_after = eval_reserve(&blob, &snap, &q, &bear_cls);
                ba_after2 = eval_reserve(&blob, &snap, &q, &bear_cls);
                head_fnv = snap.fnv32();
                firsts_stream = lrn.firsts;
                send(&mut u, b"e\n");
            }
            b'T' => {
                apply_labels(pool, line, 1, step, &mut ring);
                lrn.step(pool, &mut head, &q, &mut rnd, &mut |_, _| {});
                step += 1;
                out.clear();
                let _ = write!(out, "A {}\n", pool.count_state(CellState::Ready));
                send(&mut u, out.as_bytes());
            }
            b'F' => {
                let n_w = hl.n.max(1);
                let forget = if switch_id != u32::MAX { ba_before - ba_after } else { 0.0 };
                let wpct = |p: u32| -> u32 {
                    if n_wait == 0 { return 0; }
                    let k = ((p as u64 * n_wait as u64 + 99) / 100).max(1);
                    let mut acc = 0u64;
                    let mut w = 0;
                    while w < 64 { acc += waits[w] as u64; if acc >= k { return w as u32; } w += 1; }
                    63
                };
                out.clear();
                let _ = write!(out, "[T7][BA] ba_truoc={:.4} ba_sau={:.4} ba_sau_lan2={:.4} forget={:.4}\n", ba_before, ba_after, ba_after2, forget);
                send(&mut u, out.as_bytes());
                out.clear();
                let _ = write!(out, "[T7][LABEL] match={:.4} firsts={} tail_firsts={} replays={} miss={} q_drops={} push_full={} q_left={} deferred={} credits_left={} budget_stops={} wait_p50={} wait_p95={}\n",
                    100.0 * pool.matched as f64 / n_w as f64, firsts_stream, lrn.firsts - firsts_stream, lrn.replays, pool.miss_labels,
                    pool.q_drops, pool.push_full, pool.count_state(CellState::Ready), lrn.deferred, lrn.credits, lrn.budget_stops, wpct(50), wpct(95));
                send(&mut u, out.as_bytes());
                out.clear();
                let _ = write!(out, "[T7][MEM] floor_blocks={} reclaim_r={} reclaim_p={} peak_p={} peak_q={} peak_r={} r_old_switch={:?}\n",
                    pool.floor_blocks, pool.recovered_r, pool.recovered_p, pool.peak_p, pool.peak_q, pool.peak_r, r_old);
                send(&mut u, out.as_bytes());
                out.clear();
                let _ = write!(out, "[T7][TIME] du_doan_p50={} du_doan_p95={} cap_nhat_p50={} cap_nhat_p95={} vong_p50={} vong_p95={} vong_p99={} vong_max={} qua_han={} qua_han_pct={:.4} tran_hist={} steps={}\n",
                    hp.pct(50), hp.pct(95), hu.pct(50), hu.pct(95), hl.pct(50), hl.pct(95), hl.pct(99), hl.max, over,
                    100.0 * over as f64 / n_w as f64, hl.over_range, hl.n);
                send(&mut u, out.as_bytes());
                out.clear();
                let _ = write!(out, "[T7][PARITY] pred_fnv={:08x} head_fnv={:08x}\n[T7][RUN_DONE] case={} seed={}\n", pred_fnv, head_fnv, CASE, seed);
                send(&mut u, out.as_bytes());
            }
            b'X' => {
                let mut qa = bottom;
                while qa < top {
                    if unsafe { core::ptr::read_volatile(qa as *const u32) } != PATTERN { break; }
                    qa += 4;
                }
                out.clear();
                let _ = write!(out, "[T7][RAM] case={} peak_stack={} stack_region={} static_pool={} static_hist={}\n[T7][DONE] case={}\n",
                    CASE, stack_start - qa, stack_start - stack_end, core::mem::size_of::<Option<MemPool<K>>>(),
                    3 * core::mem::size_of::<Hist>(), CASE);
                send(&mut u, out.as_bytes());
            }
            _ => send(&mut u, b"?\n"),
        }
    }
}
