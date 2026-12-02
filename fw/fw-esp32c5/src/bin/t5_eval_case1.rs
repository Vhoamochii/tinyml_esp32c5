#![no_std]
#![no_main]

//! Case 1: Rust + Python orchestration qua USB Serial JTAG (CDC-ACM).
//! Mot kenh duy nhat cho lenh vao, phan hoi ra va log tong ket.

use core::cell::UnsafeCell;
use core::fmt::Write as _;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::Instant;
use esp_hal::usb::usb_serial_jtag::UsbSerialJtag;
use fw_esp32c5::algo::{LinearHead, MemPool, Quant};

esp_bootloader_esp_idf::esp_app_desc!();

const BLOB: &[u8] = include_bytes!("../../data/stream.bin");
const K: usize = 100;
const R_FLOOR: usize = 25;
const LR: f32 = 0.05;
const DEADLINE_US: u64 = 16_000;
const NB: usize = 6;
const HIST_N: usize = 4096;
const PATTERN: u32 = 0xDEAD_BEEF;
const LINE_MAX: usize = 128;
const FMT_MAX: usize = 256;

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

// T1: FmtBuf - bo dem dinh dang khong alloc
struct FmtBuf {
    b: [u8; FMT_MAX],
    n: usize,
    overflow: bool,
}

impl FmtBuf {
    const fn new() -> Self {
        Self { b: [0; FMT_MAX], n: 0, overflow: false }
    }
    fn reset(&mut self) {
        self.n = 0;
        self.overflow = false;
    }
}

impl core::fmt::Write for FmtBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &c in s.as_bytes() {
            if self.n < self.b.len() {
                self.b[self.n] = c;
                self.n += 1;
            } else {
                self.overflow = true;
            }
        }
        Ok(())
    }
}

struct FmtCell(UnsafeCell<FmtBuf>);
unsafe impl Sync for FmtCell {}
static FMT: FmtCell = FmtCell(UnsafeCell::new(FmtBuf::new()));

fn emit(jtag: &mut UsbSerialJtag<'_, esp_hal::Blocking>, fb: &mut FmtBuf) {
    if fb.overflow {
        let _ = jtag.write(b"[T5][WARN] fmt_overflow\n");
    }
    let _ = jtag.write(&fb.b[..fb.n]);
    let _ = jtag.flush_tx();
    fb.reset();
}

fn read_line(jtag: &mut UsbSerialJtag<'_, esp_hal::Blocking>, buf: &mut [u8; LINE_MAX]) -> usize {
    let mut n = 0usize;
    loop {
        match jtag.read_byte() {
            Ok(b) => {
                if b == b'\n' || b == b'\r' {
                    if n > 0 {
                        if n < LINE_MAX { buf[n] = 0; }
                        return n;
                    }
                    continue;
                }
                if n < LINE_MAX { buf[n] = b; n += 1; }
            }
            Err(nb::Error::WouldBlock) => { core::hint::spin_loop(); }
            Err(nb::Error::Other(_)) => {}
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
    let mut jtag = UsbSerialJtag::new(peripherals.USB_DEVICE);
    let fb = unsafe { &mut *FMT.0.get() };

    let _ = write!(fb, "[T5][START] case=1 K={} r={} lr={}\n", K, R_FLOOR, LR);
    emit(&mut jtag, fb);
    let _ = write!(fb, "READY\n");
    emit(&mut jtag, fb);

    let n_rows = rd_u32(BLOB, 0) as usize;
    let mut off = 8usize;
    let mut i = 0;
    while i < 6 { let l = BLOB[off] as usize; off += 1 + l; i += 1; }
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

    // T7 + T8: trang thai buoc
    let mut t0 = Instant::now();
    let mut in_step = false;
    let mut last_pred: u8 = 0;
    let mut wait_us: u64 = 0;

    loop {
        let tw = Instant::now();
        let n = read_line(&mut jtag, &mut buf);
        wait_us += tw.elapsed().as_micros() as u64;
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
                in_step = false; last_pred = 0;
                for e in hist.iter_mut() { *e = 0; }
                let sname = if sched == 1 { "dot" } else { "roi" };
                let _ = write!(fb, "[T5][RUN] case=1 seed={} sched={}\n", seed, sname);
                emit(&mut jtag, fb);
                let _ = jtag.write(b"K\n");
                let _ = jtag.flush_tx();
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

                // T6: cham reserve NGOAI vung do
                if cond == 1 && !da_doi {
                    da_doi = true;
                    let snap = head.snapshot();
                    ba_before = eval_reserve(&snap, &q, data_off, n_rows, &bear_cls);
                }

                // T7 + T8: mo vung bam gio
                t0 = Instant::now();
                wait_us = 0;
                in_step = true;

                let pred = head.predict(z, &q);
                last_pred = pred;
                if cond == 1 {
                    let b = bi as usize;
                    if b < NB { tot[b] += 1; if pred == cls as u8 { ok[b] += 1; } }
                }
                let _ = pool.push(z);
                stream_id += 1;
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
            b'S' => {
                // T7 + T8: dong vung bam gio, tru thoi gian cho
                if in_step {
                    let us = (t0.elapsed().as_micros() as u64).saturating_sub(wait_us);
                    if us > max_us { max_us = us; }
                    if us > DEADLINE_US { over += 1; }
                    if (us as usize) < HIST_N { hist[us as usize] += 1; } else { hist_over += 1; }
                    n_step += 1;
                    in_step = false;
                }
                let mut out = [0u8; 8];
                out[0] = b'P'; out[1] = b' '; out[2] = b'0' + last_pred; out[3] = b'\n';
                let _ = jtag.write(&out[..4]);
                let _ = jtag.flush_tx();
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

                // T2: phat du 6 chi so
                let _ = write!(fb, "[T5][BA] ba_new={:.2} ba_truoc={:.2} ba_sau={:.2} ba_sau_lan2={:.2} forget={:.2}\n",
                    ba_new, ba_before, ba_after, ba_after2, forget);
                emit(&mut jtag, fb);

                let _ = write!(fb, "[T5][LABEL] match={:.2} learned={} replay={} miss={}\n",
                    match_pct, pool.learned_first, pool.replay_learns, pool.miss_labels);
                emit(&mut jtag, fb);

                let _ = write!(fb, "[T5][TIME] p50={} p95={} max={} over={} over_pct={:.4} hist_over={} steps={}\n",
                    hist_pct(hist, n_step, 50), hist_pct(hist, n_step, 95),
                    max_us, over, over_pct, hist_over, n_step);
                emit(&mut jtag, fb);

                let (np, nq, nr) = pool.snapshot_pqr();
                let _ = write!(fb, "[T5][PQR] p={} q={} r={} r_floor={} pushed={} drop_total={}\n",
                    np, nq, nr, pool.r_floor(), pool.pushed, pool.drop_total());
                emit(&mut jtag, fb);

                let _ = write!(fb, "[T5][RUN_DONE] case=1\n");
                emit(&mut jtag, fb);
            }
            b'X' => {
                let mut qa = bottom;
                while qa < top {
                    let v = unsafe { core::ptr::read_volatile(qa as *const u32) };
                    if v != PATTERN { break; }
                    qa += 4;
                }
                let _ = write!(fb, "[T5][RAM] peak_stack={} pool_static={}\n",
                    stack_start - qa, core::mem::size_of::<MemPool<K>>());
                emit(&mut jtag, fb);
                let _ = write!(fb, "[T5][DONE] case=1\n");
                emit(&mut jtag, fb);
                loop {}
            }
            _ => {}
        }
    }
}
