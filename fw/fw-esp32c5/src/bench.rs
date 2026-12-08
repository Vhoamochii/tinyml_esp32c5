//! Tien ich do dac dung chung cho cac binary T4/T7/T9 (khong phu thuoc esp-hal).
//!
//! - Blob: doc luong phat dinh dang 20 byte/dong (make_stream_manifest.py).
//! - Hist: histogram theo micro giay, phan vi theo phan tu thu ceil(p*n/100)
//!   (cung quy uoc voi protocol_v2 tren PC).
//! - FmtBuf: dinh dang so thuc khong can alloc, dung khi khong co esp-println.

use core::fmt;

/// Dong luong phat: z, lop, dieu kien (0=N15, 1=N09), ban ghi, chi so o.
pub struct Blob<'a> { pub raw: &'a [u8], pub n_rows: usize, pub n_names: usize, pub data_off: usize,
    pub name_start: [usize; 8], pub name_len: [usize; 8] }

impl<'a> Blob<'a> {
    /// Edge case: blob ngan, qua 8 ten o, hoac do dai khong khop so dong -> None.
    pub fn parse(raw: &'a [u8]) -> Option<Self> {
        if raw.len() < 8 { return None; }
        let rd = |o: usize| u32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]) as usize;
        let n_rows = rd(0);
        let n_names = rd(4);
        if n_names > 8 { return None; }
        let mut b = Blob { raw, n_rows, n_names, data_off: 0, name_start: [0; 8], name_len: [0; 8] };
        let mut off = 8usize;
        let mut i = 0;
        while i < n_names {
            if off >= raw.len() { return None; }
            let l = raw[off] as usize;
            off += 1;
            b.name_start[i] = off;
            b.name_len[i] = l;
            off += l;
            i += 1;
        }
        if raw.len() != off + 20 * n_rows { return None; }
        b.data_off = off;
        Some(b)
    }

    #[inline(always)]
    pub fn row(&self, i: usize) -> ([i8; 16], u8, u8, u8, u8) {
        let p = self.data_off + i * 20;
        let mut z = [0i8; 16];
        let mut j = 0;
        while j < 16 { z[j] = self.raw[p + j] as i8; j += 1; }
        (z, self.raw[p + 16], self.raw[p + 17], self.raw[p + 18], self.raw[p + 19])
    }

    pub fn name(&self, b: usize) -> &str {
        if b >= self.n_names { return "?"; }
        core::str::from_utf8(&self.raw[self.name_start[b]..self.name_start[b] + self.name_len[b]]).unwrap_or("?")
    }
}

/// Ban ghi N15 17-20: tap cham quen, ngoai luong.
#[inline(always)]
pub fn is_reserve(cond: u8, rec: u8) -> bool { cond == 0 && rec >= 17 }

pub const HIST_N: usize = 4096;

/// Histogram micro giay; gia tri >= HIST_N dem rieng (tran) va max giu chinh xac.
pub struct Hist { pub bins: [u32; HIST_N], pub n: u32, pub over_range: u32, pub max: u32 }

impl Hist {
    pub const fn new() -> Self { Self { bins: [0; HIST_N], n: 0, over_range: 0, max: 0 } }
    pub fn clear(&mut self) { for b in self.bins.iter_mut() { *b = 0; } self.n = 0; self.over_range = 0; self.max = 0; }
    pub fn add(&mut self, us: u32) {
        self.n += 1;
        if us > self.max { self.max = us; }
        if (us as usize) < HIST_N { self.bins[us as usize] += 1; } else { self.over_range += 1; }
    }
    /// Phan tu thu ceil(p*n/100) cua day sap tang. Rong -> 0; roi vao vung tran -> HIST_N.
    pub fn pct(&self, p: u32) -> u32 {
        if self.n == 0 { return 0; }
        let k = ((p as u64 * self.n as u64 + 99) / 100).max(1);
        let mut acc = 0u64;
        let mut us = 0;
        while us < HIST_N {
            acc += self.bins[us] as u64;
            if acc >= k { return us as u32; }
            us += 1;
        }
        HIST_N as u32
    }
}

/// Bo dem dinh dang co dinh; tran thi cat (khong panic).
pub struct FmtBuf<const N: usize> { pub buf: [u8; N], pub len: usize }

impl<const N: usize> FmtBuf<N> {
    pub const fn new() -> Self { Self { buf: [0; N], len: 0 } }
    pub fn clear(&mut self) { self.len = 0; }
    pub fn as_bytes(&self) -> &[u8] { &self.buf[..self.len] }
}

impl<const N: usize> fmt::Write for FmtBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for &b in s.as_bytes() {
            if self.len < N { self.buf[self.len] = b; self.len += 1; }
        }
        Ok(())
    }
}

/// FNV-1a mot byte (cung cong thuc voi protocol_v2::fnv_byte).
#[inline(always)]
pub fn fnv_byte(h: u32, b: u8) -> u32 { (h ^ b as u32).wrapping_mul(0x0100_0193) }

/// BA: recall tung o -> trung binh trong lop -> trung binh deu cac lop co mat.
pub fn ba_bearing(ok: &[u32; 8], tot: &[u32; 8], cls: &[u8; 8], nb: usize) -> f64 {
    let mut s = [0f64; 3];
    let mut n = [0u32; 3];
    let mut b = 0;
    while b < nb {
        let c = cls[b] as usize;
        if tot[b] > 0 && c < 3 { s[c] += ok[b] as f64 / tot[b] as f64; n[c] += 1; }
        b += 1;
    }
    let mut acc = 0.0;
    let mut k = 0;
    let mut c = 0;
    while c < 3 { if n[c] > 0 { acc += s[c] / n[c] as f64; k += 1; } c += 1; }
    if k > 0 { 100.0 * acc / k as f64 } else { 0.0 }
}
