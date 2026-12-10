//! Lop cuoi tuyen tinh C lop, softmax + cross-entropy, SGD mot buoc FP32.
//! Dac trung luu INT8; giai luong tu truoc buoc SGD (de cuong muc 3).
//! Softmax tru max de khong tran exp khi diem lon.
use libm::{expf, logf};

pub const N_FEATURES: usize = 16;

/// Thong so luong tu hoa: z_fp = (z_i8 - zero) * scale.
#[derive(Clone, Copy)]
pub struct Quant {
    pub scale: [f32; N_FEATURES],
    pub zero: [i8; N_FEATURES],
}

impl Quant {
    /// Gia dinh luong tu hoa doi xung (zero = 0, scale = 1).
    /// Gia tri that lay tu file hieu chuan cua anh (xem hoi 4).
    pub const fn identity() -> Self {
        Self { scale: [1.0f32; N_FEATURES], zero: [0i8; N_FEATURES] }
    }
}

#[derive(Clone, Copy)]
pub struct LinearHead<const C: usize> {
    pub w: [[f32; N_FEATURES]; C],
    pub b: [f32; C],
}

impl<const C: usize> LinearHead<C> {
    pub const fn zeros() -> Self {
        Self { w: [[0.0f32; N_FEATURES]; C], b: [0.0f32; C] }
    }

    pub fn dequant(z_i8: [i8; N_FEATURES], q: &Quant) -> [f32; N_FEATURES] {
        let mut z = [0.0f32; N_FEATURES];
        let mut i = 0;
        while i < N_FEATURES {
            z[i] = (z_i8[i] as f32 - q.zero[i] as f32) * q.scale[i];
            i += 1;
        }
        z
    }

    pub fn scores(&self, z: &[f32; N_FEATURES]) -> [f32; C] {
        let mut s = self.b;
        let mut c = 0;
        while c < C {
            let mut i = 0;
            while i < N_FEATURES {
                s[c] += self.w[c][i] * z[i];
                i += 1;
            }
            c += 1;
        }
        s
    }

    /// Softmax on dinh: tru max. Edge case hai diem bang nhau -> deu 1/C.
    pub fn softmax(scores: [f32; C]) -> [f32; C] {
        let mut m = scores[0];
        let mut c = 1;
        while c < C {
            if scores[c] > m { m = scores[c]; }
            c += 1;
        }
        let mut e = [0.0f32; C];
        let mut sum = 0.0f32;
        c = 0;
        while c < C {
            e[c] = expf(scores[c] - m);
            sum += e[c];
            c += 1;
        }
        c = 0;
        while c < C {
            e[c] /= sum;
            c += 1;
        }
        e
    }

    pub fn predict(&self, z_i8: [i8; N_FEATURES], q: &Quant) -> u8 {
        let z = Self::dequant(z_i8, q);
        let s = self.scores(&z);
        let mut best = 0usize;
        let mut c = 1;
        while c < C {
            if s[c] > s[best] { best = c; }
            c += 1;
        }
        best as u8
    }

    /// Mot buoc SGD, gradient theo logit = p - onehot(label).
    /// Error case: label >= C -> khong cap nhat, tra NaN lo ra o tang tren.
    pub fn sgd_step(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        if (label as usize) >= C {
            return f32::NAN;
        }
        let z = Self::dequant(z_i8, q);
        let p = Self::softmax(self.scores(&z));
        let loss = -logf(p[label as usize]);
        let mut c = 0;
        while c < C {
            let g = p[c] - if c == label as usize { 1.0 } else { 0.0 };
            self.b[c] -= lr * g;
            let mut i = 0;
            while i < N_FEATURES {
                self.w[c][i] -= lr * g * z[i];
                i += 1;
            }
            c += 1;
        }
        loss
    }

    /// T10 vong 2 (DER++): SGD tren CE(nhan) + (alpha/2)*||s - target||^2.
    /// Gradient theo s: (p - y) + alpha*(s - target). alpha = 0 trung sgd_step.
    pub fn sgd_step_distill(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32,
                            alpha: f32, target: [f32; C]) -> f32 {
        if (label as usize) >= C { return f32::NAN; }
        let z = Self::dequant(z_i8, q);
        let s = self.scores(&z);
        let p = Self::softmax(s);
        let loss = -logf(p[label as usize]);
        let mut c = 0;
        while c < C {
            let y = if c == label as usize { 1.0 } else { 0.0 };
            let g = (p[c] - y) + alpha * (s[c] - target[c]);
            self.b[c] -= lr * g;
            let mut i = 0;
            while i < N_FEATURES { self.w[c][i] -= lr * g * z[i]; i += 1; }
            c += 1;
        }
        loss
    }

    /// T3: nap W0/b0 tu blob f32 little-endian: W[C][16] theo hang roi b[C].
    /// Edge case: sai do dai hoac co gia tri khong huu han -> None (khong panic),
    /// tang tren tu quyet dinh dung hay bao loi.
    pub fn from_le_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != (C * N_FEATURES + C) * 4 {
            return None;
        }
        let mut h = Self::zeros();
        let mut k = 0usize;
        let rd = |k: usize| -> f32 {
            f32::from_le_bytes([bytes[4 * k], bytes[4 * k + 1], bytes[4 * k + 2], bytes[4 * k + 3]])
        };
        let mut c = 0;
        while c < C {
            let mut i = 0;
            while i < N_FEATURES {
                h.w[c][i] = rd(k);
                k += 1;
                i += 1;
            }
            c += 1;
        }
        c = 0;
        while c < C {
            h.b[c] = rd(k);
            k += 1;
            c += 1;
        }
        let mut c = 0;
        while c < C {
            if !h.b[c].is_finite() { return None; }
            let mut i = 0;
            while i < N_FEATURES {
                if !h.w[c][i].is_finite() { return None; }
                i += 1;
            }
            c += 1;
        }
        Some(h)
    }

    /// Ma kiem tra FNV-1a 32 bit tren bit FP32 cua W roi b: doi chieu PC-bo
    /// gon trong mot dong log thay vi in 51 so.
    pub fn fnv32(&self) -> u32 {
        let mut hsh: u32 = 0x811C_9DC5;
        let mut eat = |v: f32| {
            for byte in v.to_bits().to_le_bytes() {
                hsh ^= byte as u32;
                hsh = hsh.wrapping_mul(0x0100_0193);
            }
        };
        let mut c = 0;
        while c < C {
            let mut i = 0;
            while i < N_FEATURES { eat(self.w[c][i]); i += 1; }
            c += 1;
        }
        c = 0;
        while c < C { eat(self.b[c]); c += 1; }
        hsh
    }

    /// Sao chep trang thai phuc vu do quen (snapshot truoc/sau doi toc do).
    pub fn snapshot(&self) -> Self {
        Self { w: self.w, b: self.b }
    }
}

/// T10 vong 3: giao dien chung cho head tuyen tinh va MLP de Learner/protocol dung chung.
/// LinearHead<3> chi chuyen tiep sang phuong thuc san co -> hanh vi v2 giu nguyen bit.
pub trait Head: Clone {
    fn predict(&self, z_i8: [i8; N_FEATURES], q: &Quant) -> u8;
    fn sgd_step(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32;
    fn sgd_step_distill(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32,
                        alpha: f32, target: [f32; 3]) -> f32;
    fn logits(&self, z_i8: [i8; N_FEATURES], q: &Quant) -> [f32; 3];
    fn fnv32(&self) -> u32;
    /// Chan doan rieng cua head (T10 vong 5: Q3 tra so lan kep +-127); mac dinh 0
    fn diag(&self) -> u32 { 0 }
}

impl Head for LinearHead<3> {
    fn predict(&self, z_i8: [i8; N_FEATURES], q: &Quant) -> u8 { LinearHead::<3>::predict(self, z_i8, q) }
    fn sgd_step(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32) -> f32 {
        LinearHead::<3>::sgd_step(self, z_i8, q, label, lr)
    }
    fn sgd_step_distill(&mut self, z_i8: [i8; N_FEATURES], q: &Quant, label: u8, lr: f32,
                        alpha: f32, target: [f32; 3]) -> f32 {
        LinearHead::<3>::sgd_step_distill(self, z_i8, q, label, lr, alpha, target)
    }
    fn logits(&self, z_i8: [i8; N_FEATURES], q: &Quant) -> [f32; 3] { self.scores(&Self::dequant(z_i8, q)) }
    fn fnv32(&self) -> u32 { LinearHead::<3>::fnv32(self) }
}

/// Gia tri vang de cuong muc 4: C=2, W=b=0, mau (1,0) nhan 1, lr=0.1.
/// Ky vong w[1][0]=b[1]=+0.05, w[0][0]=b[0]=-0.05, con lai dung 0, tol 1e-6.
/// Dat lai 0 roi hoc 4 mau lap 200 luot -> phai dung 4/4.
pub fn run_head_golden() -> (bool, f32) {
    let mut head: LinearHead<2> = LinearHead::zeros();
    let q = Quant::identity();
    let mut z_i8 = [0i8; N_FEATURES];
    z_i8[0] = 1; // x1 = 1, x2 = 0, x1*x2 = 0
    head.sgd_step(z_i8, &q, 1, 0.1);
    let mut max_err = 0.0f32;
    let mut check = |got: f32, want: f32| {
        let e = (got - want).abs();
        if e > max_err { max_err = e; }
    };
    check(head.w[1][0], 0.05);
    check(head.b[1], 0.05);
    check(head.w[0][0], -0.05);
    check(head.b[0], -0.05);
    let mut c = 0;
    while c < 2 {
        let mut i = 1;
        while i < N_FEATURES {
            check(head.w[c][i], 0.0);
            i += 1;
        }
        c += 1;
    }

    let mut head2: LinearHead<2> = LinearHead::zeros();
    let data: [([i8; N_FEATURES], u8); 4] = [
        ({ let mut z = [0i8; N_FEATURES]; z }, 0),
        ({ let mut z = [0i8; N_FEATURES]; z[1] = 1; z }, 1),
        ({ let mut z = [0i8; N_FEATURES]; z[0] = 1; z }, 1),
        ({ let mut z = [0i8; N_FEATURES]; z[0] = 1; z[1] = 1; z[2] = 1; z }, 0),
    ];
    let mut epoch = 0;
    while epoch < 200 {
        for (z, y) in data.iter() {
            head2.sgd_step(*z, &q, *y, 0.1);
        }
        epoch += 1;
    }
    let mut correct = 0;
    for (z, y) in data.iter() {
        if head2.predict(*z, &q) == *y { correct += 1; }
    }
    (max_err <= 1e-6 && correct == 4, max_err)
}
