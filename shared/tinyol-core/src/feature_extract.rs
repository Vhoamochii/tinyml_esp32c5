//! T4 (de cuong M8): trich 16 dac trung tu cua so rung 1024 mau tren bo.
//!
//! Ban Rust no_std cua `extract_features` (pc/data_loader_vibdata.py), giu dung
//! thu tu va cong thuc tung dac trung de ma INT8 khop PC:
//!   0 mean, 1 std, 2 rms, 3 peak, 4 peak-to-peak, 5 skew (lech, bias), 6 kurtosis
//!   Fisher (bias), 7 crest, 8-11 cong suat 4 dai [0,500) [500,1000) [1000,2000)
//!   [2000,4000) Hz, 12 rms/(mean+1e-7), 13 peak/(mean|x|+1e-7), 14 peak/(rms^2+1e-7),
//!   15 -sum(x^2 ln(x^2+1e-12)).
//! Lua chon so hoc (ESP32-C5 imac khong co FPU, moi phep thuc la phan mem):
//! - Thong ke tinh f64 (chi O(N)) de bam sat numpy.
//! - FFT radix-2 f32 (O(N log N), phan nang nhat); chi doc 64 bin dau vi dai
//!   cao nhat ket thuc o 4 kHz = bin 64 (62,5 Hz/bin).
//! - Ket qua ep ve f32 giong dtype=np.float32 cua bo nap, sau do chuan hoa f64,
//!   winsor +/-4 sigma, rint (lam tron chan) theo thang 4/127, chan +/-127.
//! Edge case: cua so chet (phuong sai < 1e-12, cung nguong bo nap) -> None.

use libm::{cos, log, rint, sin, sqrt};

pub const WIN: usize = 1024;
pub const FS: f64 = 64_000.0;
pub const N_FEAT: usize = 16;
const BANDS: [(f64, f64); 4] = [(0.0, 500.0), (500.0, 1000.0), (1000.0, 2000.0), (2000.0, 4000.0)];
const MAX_BIN: usize = 64;
const WINSOR: f64 = 4.0;
const QMAX: f64 = 127.0;

/// Bang he so xoay e^{-2*pi*i*k/N}, tinh f64 roi ep f32 (chinh xac hon tinh f32).
pub struct Twiddle { c: [f32; WIN / 2], s: [f32; WIN / 2] }

impl Twiddle {
    pub fn new() -> Self {
        let mut t = Twiddle { c: [0.0; WIN / 2], s: [0.0; WIN / 2] };
        let mut k = 0;
        while k < WIN / 2 {
            let a = -2.0 * core::f64::consts::PI * k as f64 / WIN as f64;
            t.c[k] = cos(a) as f32;
            t.s[k] = sin(a) as f32;
            k += 1;
        }
        t
    }
}

/// Chuan hoa da khoa tu train N15 (mean, std moi chieu).
#[derive(Clone, Copy)]
pub struct Norm { pub mean: [f64; N_FEAT], pub std: [f64; N_FEAT] }

impl Norm {
    /// Blob 16 mean f64 + 16 std f64 LE. Sai do dai, std <= 0 hoac khong huu han -> None.
    pub fn from_le_bytes(b: &[u8]) -> Option<Self> {
        if b.len() != 2 * N_FEAT * 8 { return None; }
        let mut n = Norm { mean: [0.0; N_FEAT], std: [0.0; N_FEAT] };
        let rd = |k: usize| {
            let mut a = [0u8; 8];
            a.copy_from_slice(&b[8 * k..8 * k + 8]);
            f64::from_le_bytes(a)
        };
        let mut i = 0;
        while i < N_FEAT {
            n.mean[i] = rd(i);
            n.std[i] = rd(N_FEAT + i);
            if !n.mean[i].is_finite() || !n.std[i].is_finite() || n.std[i] <= 0.0 { return None; }
            i += 1;
        }
        Some(n)
    }
}

fn bit_reverse(re: &mut [f32; WIN], im: &mut [f32; WIN]) {
    let mut j = 0usize;
    let mut i = 1usize;
    while i < WIN {
        let mut bit = WIN >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j |= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
        i += 1;
    }
}

/// FFT phuc radix-2 tai cho (DIT), N = 1024.
fn fft(re: &mut [f32; WIN], im: &mut [f32; WIN], tw: &Twiddle) {
    bit_reverse(re, im);
    let mut len = 2;
    while len <= WIN {
        let half = len / 2;
        let step = WIN / len;
        let mut i = 0;
        while i < WIN {
            let mut j = 0;
            while j < half {
                let wr = tw.c[j * step];
                let wi = tw.s[j * step];
                let a = i + j;
                let b = a + half;
                let xr = re[b] * wr - im[b] * wi;
                let xi = re[b] * wi + im[b] * wr;
                re[b] = re[a] - xr;
                im[b] = im[a] - xi;
                re[a] += xr;
                im[a] += xi;
                j += 1;
            }
            i += len;
        }
        len <<= 1;
    }
}

/// Trich 16 dac trung (ep f32). None neu cua so chet.
pub fn extract(x: &[f32; WIN], tw: &Twiddle) -> Option<[f32; N_FEAT]> {
    let n = WIN as f64;
    let mut sum = 0.0f64;
    let mut sum_abs = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut mx = f64::NEG_INFINITY;
    let mut mn = f64::INFINITY;
    let mut i = 0;
    while i < WIN {
        let v = x[i] as f64;
        sum += v;
        sum_abs += if v < 0.0 { -v } else { v };
        sum_sq += v * v;
        if v > mx { mx = v; }
        if v < mn { mn = v; }
        i += 1;
    }
    let mean = sum / n;
    let (mut m2, mut m3, mut m4, mut ent) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    i = 0;
    while i < WIN {
        let v = x[i] as f64;
        let d = v - mean;
        let d2 = d * d;
        m2 += d2;
        m3 += d2 * d;
        m4 += d2 * d2;
        let s = v * v;
        ent += s * log(s + 1e-12);
        i += 1;
    }
    m2 /= n;
    m3 /= n;
    m4 /= n;
    if m2 < 1e-12 { return None; }
    let std = sqrt(m2);
    let rms = sqrt(sum_sq / n);
    let peak = if -mn > mx { -mn } else { mx };

    let mut re = [0.0f32; WIN];
    let mut im = [0.0f32; WIN];
    i = 0;
    while i < WIN { re[i] = x[i]; i += 1; }
    fft(&mut re, &mut im, tw);
    let mut band = [0.0f64; 4];
    let mut k = 0;
    while k < MAX_BIN {
        let f = k as f64 * FS / n;
        let p = (re[k] as f64) * (re[k] as f64) + (im[k] as f64) * (im[k] as f64);
        let mut bi = 0;
        while bi < 4 {
            if f >= BANDS[bi].0 && f < BANDS[bi].1 { band[bi] += p; }
            bi += 1;
        }
        k += 1;
    }
    let f = [
        mean, std, rms, peak, mx - mn, m3 / (m2 * sqrt(m2)), m4 / (m2 * m2) - 3.0, peak / (rms + 1e-7),
        band[0], band[1], band[2], band[3],
        rms / (mean + 1e-7), peak / (sum_abs / n + 1e-7), peak / (rms * rms + 1e-7), -ent,
    ];
    let mut out = [0.0f32; N_FEAT];
    i = 0;
    while i < N_FEAT { out[i] = f[i] as f32; i += 1; }
    Some(out)
}

/// Chuan hoa -> winsor +/-4 -> rint theo thang 4/127 -> chan +/-127 -> INT8.
pub fn quantize(f: &[f32; N_FEAT], nm: &Norm) -> [i8; N_FEAT] {
    let scale = WINSOR / QMAX;
    let mut z = [0i8; N_FEAT];
    let mut i = 0;
    while i < N_FEAT {
        let mut s = (f[i] as f64 - nm.mean[i]) / nm.std[i];
        if !s.is_finite() { s = 0.0; } // phong ve: khong de NaN lan vao ma INT8
        if s > WINSOR { s = WINSOR; }
        if s < -WINSOR { s = -WINSOR; }
        let mut q = rint(s / scale);
        if q > QMAX { q = QMAX; }
        if q < -QMAX { q = -QMAX; }
        z[i] = q as i8;
        i += 1;
    }
    z
}
