//! T10 vong 6 (docs/T10_v3_dang_ky_truoc.md muc 16): head MLP 16->H->3 luu trong so INT8 that.
//!   MlpQ3Packed      (Case 1/2): so hoc Q3 (so thuc mem tren gia tri giai luong tu), trung bit voi
//!                    head_quant::MlpI8Sr nhung chi giu i8 + thang + bias (456 byte khi H = 16).
//!   MlpQ3i<ASM>      (Case 3r: ASM = false, Case 3: ASM = true): lop 1 tinh bang so nguyen
//!                    (K1 dot16 + K2 sr_row16 trong int_kernels), lop 2 nhu Q3.
//! Ca hai giu cung thu tu rut so ngau nhien: 16*H trong so lop 1 theo hang, roi 3*H trong so lop 2.

use crate::head_linear::{Head, LinearHead, Quant, N_FEATURES};
use crate::head_mlp::MlpHead;
use crate::head_quant::SR_SEED;
use crate::int_kernels::{dot16_asm, dot16_rust, sr_row16_asm, sr_row16_rust, Row16, D_MAX};

const C: usize = 3;

/// Trang thai INT8 dung chung: q1 theo hang can 4 byte, q2, thang co dinh, bias FP32, xorshift32.
#[derive(Clone, Copy)]
pub struct I8State<const H: usize> {
    pub q1: [Row16; H],
    pub q2: [[i8; H]; C],
    pub s1: [f32; H],
    pub s2: [f32; C],
    pub b1: [f32; H],
    pub b2: [f32; C],
    pub rng: u32,
    pub sat: u32,
}

fn max_abs(row: &[f32]) -> f32 {
    row.iter().fold(0.0f32, |a, &v| { let x = if v < 0.0 { -v } else { v }; if x > a { x } else { a } })
}

fn q_nearest(v: f32, s: f32) -> i8 {
    let q = libm::roundf(v / s);
    (if q > 127.0 { 127.0 } else if q < -127.0 { -127.0 } else { q }) as i8
}

impl<const H: usize> I8State<H> {
    /// Byte luu tru: trong so i8 + bias FP32 + thang FP32 (khong tinh rng/sat).
    pub const BYTES: usize = H * N_FEATURES + C * H + (H + C) * 4 + (H + C) * 4;

    /// Giong MlpI8Sr::from_fp32: thang moi hang = 2*max|w0|/127 (hang 0 -> 1/127), lam tron gan nhat.
    pub fn from_fp32(m: &MlpHead<H>) -> Self {
        let mut st = Self { q1: [Row16([0; 16]); H], q2: [[0; H]; C], s1: [0.0; H], s2: [0.0; C],
                            b1: m.b1, b2: m.b2, rng: SR_SEED, sat: 0 };
        for j in 0..H {
            let a = max_abs(&m.w1[j]);
            st.s1[j] = if a > 0.0 { 2.0 * a / 127.0 } else { 1.0 / 127.0 };
            for i in 0..N_FEATURES { st.q1[j].0[i] = q_nearest(m.w1[j][i], st.s1[j]); }
        }
        for c in 0..C {
            let a = max_abs(&m.w2[c]);
            st.s2[c] = if a > 0.0 { 2.0 * a / 127.0 } else { 1.0 / 127.0 };
            for j in 0..H { st.q2[c][j] = q_nearest(m.w2[c][j], st.s2[c]); }
        }
        st
    }

    #[inline(always)]
    fn w1(&self, j: usize, i: usize) -> f32 { self.q1[j].0[i] as f32 * self.s1[j] }
    #[inline(always)]
    fn w2(&self, c: usize, j: usize) -> f32 { self.q2[c][j] as f32 * self.s2[c] }

    fn uniform(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// Lam tron ngau nhien so thuc v ve luoi q*s (giong MlpI8Sr::sr_row).
    fn sr(&mut self, v: f32, s: f32) -> i8 {
        let u = self.uniform();
        let mut q = libm::floorf(v / s + u);
        if q > 127.0 { q = 127.0; self.sat += 1; } else if q < -127.0 { q = -127.0; self.sat += 1; }
        q as i8
    }

    /// Lop 2 + softmax + gradient (dung chung hai bien the). Tra (s, g, gh) hoac None khi nhan sai.
    fn head2(&self, a: &[f32; H], h: &[f32; H], label: u8, alpha: f32, t: [f32; C])
        -> Option<([f32; C], [f32; C], [f32; H], f32)> {
        if (label as usize) >= C { return None; }
        let s = self.layer2(h);
        let p = LinearHead::<C>::softmax(s);
        let loss = -libm::logf(p[label as usize]);
        let mut g = [0.0f32; C];
        for c in 0..C {
            let y = if c == label as usize { 1.0 } else { 0.0 };
            g[c] = (p[c] - y) + alpha * (s[c] - t[c]);
        }
        let mut gh = [0.0f32; H];
        for j in 0..H {
            if a[j] > 0.0 {
                let mut acc = 0.0f32;
                for c in 0..C { acc += self.w2(c, j) * g[c]; }
                gh[j] = acc;
            }
        }
        Some((s, g, gh, loss))
    }

    fn layer2(&self, h: &[f32; H]) -> [f32; C] {
        let mut s = [0.0f32; C];
        for c in 0..C {
            let mut acc = self.b2[c];
            for j in 0..H { acc += self.w2(c, j) * h[j]; }
            s[c] = acc;
        }
        s
    }

    /// Cap nhat lop 2 bang so thuc (gia tri chua lam tron) va bias; tra W2 moi de lam tron sau lop 1.
    fn update2_bias(&mut self, h: &[f32; H], g: &[f32; C], gh: &[f32; H], lr: f32) -> [[f32; H]; C] {
        let mut w2n = [[0.0f32; H]; C];
        for c in 0..C {
            for j in 0..H { w2n[c][j] = self.w2(c, j) - lr * g[c] * h[j]; }
            self.b2[c] -= lr * g[c];
        }
        for j in 0..H { self.b1[j] -= lr * gh[j]; }
        w2n
    }

    fn sr_layer2(&mut self, w2n: &[[f32; H]; C]) {
        for c in 0..C { for j in 0..H { self.q2[c][j] = self.sr(w2n[c][j], self.s2[c]); } }
    }

    /// FNV-1a tren gia tri giai luong tu theo thu tu blob (trung MlpHead::fnv32 cua MlpI8Sr).
    pub fn fnv32(&self) -> u32 {
        let mut h: u32 = 0x811C_9DC5;
        let mut eat = |v: f32| { for b in v.to_bits().to_le_bytes() { h = (h ^ b as u32).wrapping_mul(0x0100_0193); } };
        for j in 0..H { for i in 0..N_FEATURES { eat(self.w1(j, i)); } }
        for j in 0..H { eat(self.b1[j]); }
        for c in 0..C { for j in 0..H { eat(self.w2(c, j)); } }
        for c in 0..C { eat(self.b2[c]); }
        h
    }
}

fn argmax(s: [f32; C]) -> u8 {
    let mut best = 0usize;
    for c in 1..C { if s[c] > s[best] { best = c; } }
    best as u8
}

// ---------------------------------------------------------------- Case 1/2: Q3 luu INT8 that
#[derive(Clone, Copy)]
pub struct MlpQ3Packed<const H: usize>(pub I8State<H>);

impl<const H: usize> MlpQ3Packed<H> {
    pub fn from_fp32(m: &MlpHead<H>) -> Self { Self(I8State::from_fp32(m)) }

    fn layer1(&self, z: &[f32; N_FEATURES]) -> ([f32; H], [f32; H]) {
        let mut a = [0.0f32; H];
        let mut h = [0.0f32; H];
        for j in 0..H {
            let mut acc = self.0.b1[j];
            for i in 0..N_FEATURES { acc += self.0.w1(j, i) * z[i]; }
            a[j] = acc;
            h[j] = if acc > 0.0 { acc } else { 0.0 };
        }
        (a, h)
    }

    fn step(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, t: [f32; C]) -> f32 {
        let z = LinearHead::<C>::dequant(z_i8, q);
        let (a, h) = self.layer1(&z);
        let Some((_s, g, gh, loss)) = self.0.head2(&a, &h, label, alpha, t) else { return f32::NAN };
        let w2n = self.0.update2_bias(&h, &g, &gh, lr);
        for j in 0..H {
            for i in 0..N_FEATURES {
                let v = self.0.w1(j, i) - lr * gh[j] * z[i];
                self.0.q1[j].0[i] = self.0.sr(v, self.0.s1[j]);
            }
        }
        self.0.sr_layer2(&w2n);
        loss
    }
}

impl<const H: usize> Head for MlpQ3Packed<H> {
    fn predict(&self, z: [i8; N_FEATURES], q: &Quant) -> u8 { argmax(self.logits(z, q)) }
    fn sgd_step(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        self.step(z, q, label, lr, 0.0, [0.0; C])
    }
    fn sgd_step_distill(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, t: [f32; C]) -> f32 {
        self.step(z, q, label, lr, alpha, t)
    }
    fn logits(&self, z: [i8; N_FEATURES], q: &Quant) -> [f32; C] {
        let (_a, h) = self.layer1(&LinearHead::<C>::dequant(z, q));
        self.0.layer2(&h)
    }
    fn fnv32(&self) -> u32 { self.0.fnv32() }
    fn diag(&self) -> u32 { self.0.sat }
}

// ---------------------------------------------------------------- Case 3r / 3: Q3i lop 1 so nguyen
#[derive(Clone, Copy)]
pub struct MlpQ3i<const H: usize, const ASM: bool>(pub I8State<H>);

impl<const H: usize, const ASM: bool> MlpQ3i<H, ASM> {
    pub fn from_fp32(m: &MlpHead<H>) -> Self { Self(I8State::from_fp32(m)) }

    /// Thang dac trung chung s_z; Q3i yeu cau luong tu doi xung, cung thang cho 16 dac trung.
    fn sz(q: &Quant) -> f32 {
        debug_assert!(q.zero.iter().all(|&v| v == 0) && q.scale.iter().all(|&v| v == q.scale[0]));
        q.scale[0]
    }

    fn layer1(&self, z: &Row16, sz: f32) -> ([f32; H], [f32; H]) {
        let mut a = [0.0f32; H];
        let mut h = [0.0f32; H];
        for j in 0..H {
            let acc = if ASM { dot16_asm(&self.0.q1[j], z) } else { dot16_rust(&self.0.q1[j], z) };
            let v = acc as f32 * (self.0.s1[j] * sz) + self.0.b1[j];
            a[j] = v;
            h[j] = if v > 0.0 { v } else { 0.0 };
        }
        (a, h)
    }

    fn step(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, t: [f32; C]) -> f32 {
        let sz = Self::sz(q);
        let z = Row16(z_i8);
        let (a, h) = self.layer1(&z, sz);
        let Some((_s, g, gh, loss)) = self.0.head2(&a, &h, label, alpha, t) else { return f32::NAN };
        let w2n = self.0.update2_bias(&h, &g, &gh, lr);
        for j in 0..H {
            let d = -(lr * gh[j] * sz) / self.0.s1[j];
            let df = libm::roundf(d * 65_536.0);
            let dq = if df > D_MAX as f32 { D_MAX } else if df < -(D_MAX as f32) { -D_MAX } else { df as i32 };
            let mut rng = self.0.rng;
            let s = if ASM { sr_row16_asm(&mut self.0.q1[j], &z, dq, &mut rng) }
                    else { sr_row16_rust(&mut self.0.q1[j], &z, dq, &mut rng) };
            self.0.rng = rng;
            self.0.sat += s;
        }
        self.0.sr_layer2(&w2n);
        loss
    }
}

impl<const H: usize, const ASM: bool> Head for MlpQ3i<H, ASM> {
    fn predict(&self, z: [i8; N_FEATURES], q: &Quant) -> u8 { argmax(self.logits(z, q)) }
    fn sgd_step(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        self.step(z, q, label, lr, 0.0, [0.0; C])
    }
    fn sgd_step_distill(&mut self, z: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, t: [f32; C]) -> f32 {
        self.step(z, q, label, lr, alpha, t)
    }
    fn logits(&self, z: [i8; N_FEATURES], q: &Quant) -> [f32; C] {
        let (_a, h) = self.layer1(&Row16(z), Self::sz(q));
        self.0.layer2(&h)
    }
    fn fnv32(&self) -> u32 { self.0.fnv32() }
    fn diag(&self) -> u32 { self.0.sat }
}
