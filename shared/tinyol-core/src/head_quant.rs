//! T10 vong 5: luong tu head M4b (docs/T10_v3_dang_ky_truoc.md muc 15).
//! Ba bien the boc MlpHead<H>, deu tinh bang FP32 (ESP32-C5 khong co FPU):
//!   MlpF16      (Q1): moi tham so la gia tri FP16; sau moi buoc SGD lam tron lai ve FP16.
//!   MlpI8Master (Q2): du doan/gradient dung trong so INT8 theo hang (STE), cap nhat vao ban FP32 chinh.
//!   MlpI8Sr     (Q3): trong so INT8 thang co dinh, khong ban chinh, lam tron ngau nhien sau moi buoc.
//! Bias: FP16 o Q1, FP32 o Q2/Q3. Dung chung PC va bo (no_std, khong alloc).

use crate::head_linear::{Head, Quant, N_FEATURES};
use crate::head_mlp::MlpHead;

const C: usize = 3;
/// Hat xorshift32 co dinh cho lam tron ngau nhien Q3 (dang ky truoc muc 15)
pub const SR_SEED: u32 = 0x2026_0510;

/// Lam tron nua ve chan cho so khong am.
fn round_half_even(q: f32) -> f32 {
    let f = libm::floorf(q);
    let d = q - f;
    if d > 0.5 || (d == 0.5 && libm::fmodf(f, 2.0) != 0.0) { f + 1.0 } else { f }
}

/// Lam tron f32 ve FP16 (IEEE binary16) gan nhat ve chan, tra ve f32 (moi gia tri FP16 bieu dien dung
/// trong f32). Tran (>= 65520) -> vo cung theo IEEE; NaN giu nguyen; duoi chuan theo luoi 2^-24.
pub fn round_f16(x: f32) -> f32 {
    let b = x.to_bits();
    let sign = b & 0x8000_0000;
    let ax = f32::from_bits(b & 0x7FFF_FFFF);
    if ax.is_nan() { return x; }
    if ax >= 65520.0 { return f32::from_bits(sign | 0x7F80_0000); }
    if ax < 6.103_515_6e-5 {
        // Vung duoi chuan FP16: nhan 2^24 la phep tinh dung (luy thua cua 2)
        let r = round_half_even(ax * 16_777_216.0) * (1.0 / 16_777_216.0);
        return f32::from_bits(sign | r.to_bits());
    }
    // Vung chuan: giu 10 bit mantissa, lam tron 13 bit thap ve chan (nho tran sang so mu la dung)
    let m = b & 0x7FFF_FFFF;
    let r = (m + 0x0FFF + ((m >> 13) & 1)) & !0x1FFF;
    f32::from_bits(sign | r)
}

/// Duyet moi tham so theo thu tu blob: W1, b1, W2, b2.
fn params_mut<const H: usize>(m: &mut MlpHead<H>) -> impl Iterator<Item = &mut f32> {
    m.w1.iter_mut().flatten().chain(m.b1.iter_mut()).chain(m.w2.iter_mut().flatten()).chain(m.b2.iter_mut())
}
fn params<const H: usize>(m: &MlpHead<H>) -> impl Iterator<Item = &f32> {
    m.w1.iter().flatten().chain(m.b1.iter()).chain(m.w2.iter().flatten()).chain(m.b2.iter())
}

fn max_abs(row: &[f32]) -> f32 {
    row.iter().fold(0.0f32, |a, &v| { let x = if v < 0.0 { -v } else { v }; if x > a { x } else { a } })
}

/// Luong tu mot hang ve luoi INT8 doi xung, lam tron gan nhat (lech khoi 0), kep +-127.
fn quant_row_nearest(row: &mut [f32], s: f32) {
    for v in row.iter_mut() {
        let q = libm::roundf(*v / s);
        let q = if q > 127.0 { 127.0 } else if q < -127.0 { -127.0 } else { q };
        *v = q * s + 0.0; // chuan hoa -0 thanh +0 (i8 khong luu duoc -0)
    }
}

// ---------------------------------------------------------------- Q1: FP16
#[derive(Clone, Copy)]
pub struct MlpF16<const H: usize>(pub MlpHead<H>);

impl<const H: usize> MlpF16<H> {
    pub const BYTES: usize = MlpHead::<H>::N_PARAMS * 2;
    pub fn from_fp32(m: MlpHead<H>) -> Self {
        let mut m = m;
        for v in params_mut(&mut m) { *v = round_f16(*v); }
        Self(m)
    }
    fn reround(&mut self) { for v in params_mut(&mut self.0) { *v = round_f16(*v); } }
}

impl<const H: usize> Head for MlpF16<H> {
    fn predict(&self, z: [i8; N_FEATURES], q: &Quant) -> u8 { self.0.predict(z, q) }
    fn sgd_step(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        let l = self.0.sgd_step(z, q, label, lr);
        self.reround();
        l
    }
    fn sgd_step_distill(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, t: [f32; C]) -> f32 {
        let l = self.0.sgd_step_distill(z, q, label, lr, alpha, t);
        self.reround();
        l
    }
    fn logits(&self, z: [i8; N_FEATURES], q: &Quant) -> [f32; C] { self.0.logits(z, q) }
    fn fnv32(&self) -> u32 { self.0.fnv32() }
}

// ---------------------------------------------------------------- Q2: INT8 + ban FP32 chinh
#[derive(Clone, Copy)]
pub struct MlpI8Master<const H: usize> {
    pub master: MlpHead<H>,
    pub view: MlpHead<H>,
}

impl<const H: usize> MlpI8Master<H> {
    /// Ban chinh FP32 + trong so INT8 (H*16 + 3*H byte) + thang moi hang (H + 3 so f32)
    pub const BYTES: usize = MlpHead::<H>::N_PARAMS * 4 + H * N_FEATURES + C * H + (H + C) * 4;

    /// Trong so dang dung: thang moi hang = max|w|/127 cua ban chinh; hang toan 0 giu nguyen 0.
    fn quantize(m: &MlpHead<H>) -> MlpHead<H> {
        let mut v = *m;
        for row in v.w1.iter_mut() { let s = max_abs(row) / 127.0; if s > 0.0 { quant_row_nearest(row, s); } }
        for row in v.w2.iter_mut() { let s = max_abs(row) / 127.0; if s > 0.0 { quant_row_nearest(row, s); } }
        v
    }
    pub fn from_fp32(m: MlpHead<H>) -> Self { Self { master: m, view: Self::quantize(&m) } }

    /// STE: buoc SGD tinh tren view; do thay doi cong vao ban chinh roi luong tu lai.
    fn apply(&mut self, t: &MlpHead<H>) {
        for ((mv, &tv), &vv) in params_mut(&mut self.master).zip(params(t)).zip(params(&self.view)) {
            *mv += tv - vv;
        }
        self.view = Self::quantize(&self.master);
    }
}

impl<const H: usize> Head for MlpI8Master<H> {
    fn predict(&self, z: [i8; N_FEATURES], q: &Quant) -> u8 { self.view.predict(z, q) }
    fn sgd_step(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        let mut t = self.view;
        let l = t.sgd_step(z, q, label, lr);
        if l.is_nan() { return l; }
        self.apply(&t);
        l
    }
    fn sgd_step_distill(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, tg: [f32; C]) -> f32 {
        let mut t = self.view;
        let l = t.sgd_step_distill(z, q, label, lr, alpha, tg);
        if l.is_nan() { return l; }
        self.apply(&t);
        l
    }
    fn logits(&self, z: [i8; N_FEATURES], q: &Quant) -> [f32; C] { self.view.logits(z, q) }
    fn fnv32(&self) -> u32 { self.view.fnv32() }
}

// ---------------------------------------------------------------- Q3: INT8 lam tron ngau nhien
#[derive(Clone, Copy)]
pub struct MlpI8Sr<const H: usize> {
    /// W1/W2 nam tren luoi q*s (|q| <= 127); bias FP32
    pub w: MlpHead<H>,
    pub s1: [f32; H],
    pub s2: [f32; C],
    pub rng: u32,
    /// So lan mot tham so bi kep o +-127
    pub sat: u32,
}

impl<const H: usize> MlpI8Sr<H> {
    /// Trong so INT8 + bias FP32 (H + 3) + thang moi hang (H + 3 so f32)
    pub const BYTES: usize = H * N_FEATURES + C * H + (H + C) * 4 + (H + C) * 4;

    /// Thang moi hang co dinh = 2*max|w0|/127 (du phong x2); hang toan 0 dung 1/127.
    pub fn from_fp32(m: MlpHead<H>) -> Self {
        let mut w = m;
        let mut s1 = [0.0f32; H];
        let mut s2 = [0.0f32; C];
        for (j, row) in w.w1.iter_mut().enumerate() {
            let a = max_abs(row);
            s1[j] = if a > 0.0 { 2.0 * a / 127.0 } else { 1.0 / 127.0 };
            quant_row_nearest(row, s1[j]);
        }
        for (c, row) in w.w2.iter_mut().enumerate() {
            let a = max_abs(row);
            s2[c] = if a > 0.0 { 2.0 * a / 127.0 } else { 1.0 / 127.0 };
            quant_row_nearest(row, s2[c]);
        }
        Self { w, s1, s2, rng: SR_SEED, sat: 0 }
    }

    /// So ngau nhien deu trong [0, 1) tu xorshift32 (24 bit cao).
    fn uniform(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    fn sr_row(&mut self, which: u8, r: usize) {
        let n = if which == 1 { N_FEATURES } else { H };
        let s = if which == 1 { self.s1[r] } else { self.s2[r] };
        for i in 0..n {
            let v = if which == 1 { self.w.w1[r][i] } else { self.w.w2[r][i] };
            let u = self.uniform();
            let mut q = libm::floorf(v / s + u);
            if q > 127.0 { q = 127.0; self.sat += 1; } else if q < -127.0 { q = -127.0; self.sat += 1; }
            let w = q * s + 0.0; // chuan hoa -0 thanh +0
            if which == 1 { self.w.w1[r][i] = w; } else { self.w.w2[r][i] = w; }
        }
    }

    /// Dua W1, W2 ve luoi INT8 sau mot buoc FP32 (bias giu FP32).
    fn requant(&mut self) {
        for j in 0..H { self.sr_row(1, j); }
        for c in 0..C { self.sr_row(2, c); }
    }
}

impl<const H: usize> Head for MlpI8Sr<H> {
    fn predict(&self, z: [i8; N_FEATURES], q: &Quant) -> u8 { self.w.predict(z, q) }
    fn sgd_step(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        let l = self.w.sgd_step(z, q, label, lr);
        if !l.is_nan() { self.requant(); }
        l
    }
    fn sgd_step_distill(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, t: [f32; C]) -> f32 {
        let l = self.w.sgd_step_distill(z, q, label, lr, alpha, t);
        if !l.is_nan() { self.requant(); }
        l
    }
    fn logits(&self, z: [i8; N_FEATURES], q: &Quant) -> [f32; C] { self.w.logits(z, q) }
    fn fnv32(&self) -> u32 { self.w.fnv32() }
    fn diag(&self) -> u32 { self.sat }
}
