//! T10 vong 3 (tiny deep learning): MLP 16 -> H -> 3, ReLU, FP32, hoc tren thiet bi
//! bang SGD lan truyen nguoc qua ca hai lop. Dung chung PC va ESP32-C5 (no_std, khong alloc).
//!
//! Thu tu tinh mot buoc (giong ban tham chieu Python diag_capacity.py / pretrain_mlp.py):
//!   z = dequant(z_i8); a = W1 z + b1; h = relu(a); s = W2 h + b2; p = softmax(s)
//!   g = (p - y) [+ alpha (s - t) khi chung cat]
//!   gh_j = (sum_c W2[c][j] g_c) * [a_j > 0]   (dung W2 TRUOC khi cap nhat)
//!   W2 -= lr g h^T; b2 -= lr g; W1 -= lr gh z^T; b1 -= lr gh
//! Blob W0: f32 little-endian W1[H][16], b1[H], W2[3][H], b2[3].

use crate::head_linear::{Head, LinearHead, Quant, N_FEATURES};

const C: usize = 3;

#[derive(Clone, Copy)]
pub struct MlpHead<const H: usize> {
    pub w1: [[f32; N_FEATURES]; H],
    pub b1: [f32; H],
    pub w2: [[f32; H]; C],
    pub b2: [f32; C],
}

impl<const H: usize> MlpHead<H> {
    pub const N_PARAMS: usize = H * N_FEATURES + H + C * H + C;

    pub const fn zeros() -> Self {
        Self { w1: [[0.0; N_FEATURES]; H], b1: [0.0; H], w2: [[0.0; H]; C], b2: [0.0; C] }
    }

    /// Lan truyen xuoi: tra (a truoc ReLU, h sau ReLU, s logit).
    fn forward(&self, z: &[f32; N_FEATURES]) -> ([f32; H], [f32; H], [f32; C]) {
        let mut a = [0.0f32; H];
        let mut h = [0.0f32; H];
        let mut j = 0;
        while j < H {
            let mut acc = self.b1[j];
            let mut i = 0;
            while i < N_FEATURES { acc += self.w1[j][i] * z[i]; i += 1; }
            a[j] = acc;
            h[j] = if acc > 0.0 { acc } else { 0.0 };
            j += 1;
        }
        let mut s = [0.0f32; C];
        let mut c = 0;
        while c < C {
            let mut acc = self.b2[c];
            let mut j = 0;
            while j < H { acc += self.w2[c][j] * h[j]; j += 1; }
            s[c] = acc;
            c += 1;
        }
        (a, h, s)
    }

    /// Mot buoc SGD; alpha = 0 la CE thuan. Nhan ngoai [0, C) -> NaN, khong cap nhat.
    fn step(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32, alpha: f32, t: [f32; C]) -> f32 {
        if (label as usize) >= C { return f32::NAN; }
        let z = LinearHead::<C>::dequant(z_i8, q);
        let (a, h, s) = self.forward(&z);
        let p = LinearHead::<C>::softmax(s);
        let loss = -libm::logf(p[label as usize]);
        let mut g = [0.0f32; C];
        let mut c = 0;
        while c < C {
            let y = if c == label as usize { 1.0 } else { 0.0 };
            g[c] = (p[c] - y) + alpha * (s[c] - t[c]);
            c += 1;
        }
        let mut gh = [0.0f32; H];
        let mut j = 0;
        while j < H {
            if a[j] > 0.0 {
                let mut acc = 0.0f32;
                let mut c = 0;
                while c < C { acc += self.w2[c][j] * g[c]; c += 1; }
                gh[j] = acc;
            }
            j += 1;
        }
        let mut c = 0;
        while c < C {
            let mut j = 0;
            while j < H { self.w2[c][j] -= lr * g[c] * h[j]; j += 1; }
            self.b2[c] -= lr * g[c];
            c += 1;
        }
        let mut j = 0;
        while j < H {
            let mut i = 0;
            while i < N_FEATURES { self.w1[j][i] -= lr * gh[j] * z[i]; i += 1; }
            self.b1[j] -= lr * gh[j];
            j += 1;
        }
        loss
    }

    /// Nap W0 tu blob f32 LE (thu tu o dau file). Sai do dai / khong huu han -> None.
    pub fn from_le_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != Self::N_PARAMS * 4 { return None; }
        let mut m = Self::zeros();
        let mut k = 0usize;
        let mut rd = || -> Option<f32> {
            let v = f32::from_le_bytes([bytes[k], bytes[k + 1], bytes[k + 2], bytes[k + 3]]);
            k += 4;
            if v.is_finite() { Some(v) } else { None }
        };
        for j in 0..H { for i in 0..N_FEATURES { m.w1[j][i] = rd()?; } }
        for j in 0..H { m.b1[j] = rd()?; }
        for c in 0..C { for j in 0..H { m.w2[c][j] = rd()?; } }
        for c in 0..C { m.b2[c] = rd()?; }
        Some(m)
    }
}

impl<const H: usize> Head for MlpHead<H> {
    fn predict(&self, z_i8: [i8; N_FEATURES], q: &Quant) -> u8 {
        let s = self.logits(z_i8, q);
        let mut best = 0usize;
        let mut c = 1;
        while c < C { if s[c] > s[best] { best = c; } c += 1; }
        best as u8
    }
    fn sgd_step(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        self.step(z_i8, q, label, lr, 0.0, [0.0; C])
    }
    fn sgd_step_distill(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32,
                        alpha: f32, target: [f32; C]) -> f32 {
        self.step(z_i8, q, label, lr, alpha, target)
    }
    fn logits(&self, z_i8: [i8; N_FEATURES], q: &Quant) -> [f32; C] {
        self.forward(&LinearHead::<C>::dequant(z_i8, q)).2
    }
    /// FNV-1a tren bit f32 theo thu tu blob (doi chieu PC-bo nhu LinearHead::fnv32).
    fn fnv32(&self) -> u32 {
        let mut h: u32 = 0x811C_9DC5;
        let mut eat = |v: f32| { for b in v.to_bits().to_le_bytes() { h = (h ^ b as u32).wrapping_mul(0x0100_0193); } };
        for j in 0..H { for i in 0..N_FEATURES { eat(self.w1[j][i]); } }
        for j in 0..H { eat(self.b1[j]); }
        for c in 0..C { for j in 0..H { eat(self.w2[c][j]); } }
        for c in 0..C { eat(self.b2[c]); }
        h
    }
}
