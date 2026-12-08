//! Test doc lap T4: bo trich Rust (host) so voi Python tren 12 cua so tho.
use std::fs;
use tinyol_core::feature_extract::{extract, quantize, Norm, Twiddle, N_FEAT, WIN};

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][T4_extract][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{case}");
}

fn load() -> (Vec<(u8, [f32; WIN])>, Norm, Vec<Vec<String>>) {
    let b = fs::read("../../fw/fw-esp32c5/data/raw_seg.bin").unwrap();
    let n = u32::from_le_bytes(b[0..4].try_into().unwrap()) as usize;
    let l = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
    assert_eq!(l, WIN);
    let mut out = Vec::new();
    let mut o = 8;
    for _ in 0..n {
        let cls = b[o];
        o += 4;
        let mut x = [0f32; WIN];
        for i in 0..WIN { x[i] = f32::from_le_bytes(b[o + 4 * i..o + 4 * i + 4].try_into().unwrap()); }
        o += 4 * WIN;
        out.push((cls, x));
    }
    let nm = Norm::from_le_bytes(&fs::read("../../fw/fw-esp32c5/data/feat_norm.bin").unwrap()).unwrap();
    let csv = fs::read_to_string("fixtures/raw_seg_codes.csv").unwrap();
    let rows = csv.lines().skip(1).map(|l| l.split(',').map(|s| s.to_string()).collect()).collect();
    (out, nm, rows)
}

#[test]
fn happy_codes_match_python() {
    let (wins, nm, rows) = load();
    let tw = Twiddle::new();
    let mut code_ok = 0;
    let mut max_rel = 0f64;
    let mut worst = 0usize;
    for (k, (_, x)) in wins.iter().enumerate() {
        let f = extract(x, &tw).expect("cua so that khong duoc chet");
        let z = quantize(&f, &nm);
        let want: Vec<i8> = (0..N_FEAT).map(|i| rows[k][4 + 16 + i].parse::<i8>().unwrap()).collect();
        if z.to_vec() == want { code_ok += 1; } else { println!("[TEST][T4_extract][diff] win={k} rust={:?} py={:?}", z, want); }
        for i in 0..N_FEAT {
            let py: f64 = rows[k][4 + 32 + i].parse().unwrap();
            let rel = ((f[i] as f64) - py).abs() / (py.abs() + 1e-30);
            if rel > max_rel { max_rel = rel; worst = i; }
        }
    }
    println!("[TEST][T4_extract][info] max_rel_feat={:.3e} o_dac_trung={}", max_rel, worst);
    rep("H_codes_12_of_12", 12, code_ok);
    rep("H_feat_rel_lt_1e-4", true, max_rel < 1e-4);
}

#[test]
fn edge_dead_window_none() {
    let tw = Twiddle::new();
    rep("E_const_window", true, extract(&[0.25f32; WIN], &tw).is_none());
    let mut x = [0f32; WIN];
    x[0] = 1e-9; // phuong sai ~1e-21 < 1e-12
    rep("E_tiny_var", true, extract(&x, &tw).is_none());
}

#[test]
fn error_bad_norm_blob() {
    rep("X_norm_len", true, Norm::from_le_bytes(&[0u8; 100]).is_none());
    let mut b = vec![0u8; 256];
    for i in 0..16 { b[128 + 8 * i..136 + 8 * i].copy_from_slice(&1.0f64.to_le_bytes()); }
    b[128..136].copy_from_slice(&0.0f64.to_le_bytes()); // std = 0
    rep("X_norm_std0", true, Norm::from_le_bytes(&b).is_none());
}

#[test]
fn fft_impulse_flat_spectrum() {
    // Kiem chung FFT doc lap: xung don vi -> |X[k]|^2 = 1 moi bin -> dai 0 co 8 bin
    let tw = Twiddle::new();
    let mut x = [0f32; WIN];
    x[0] = 1.0;
    x[1] = -1.0; // tranh cua so chet do mean ~ 0
    let f = extract(&x, &tw).unwrap();
    // |1 - e^{-2pi i k/N}|^2 = 2 - 2cos(2pi k/N); tong k=0..7
    let want: f64 = (0..8).map(|k| 2.0 - 2.0 * (2.0 * std::f64::consts::PI * k as f64 / 1024.0).cos()).sum();
    let rel = ((f[8] as f64) - want).abs() / want;
    println!("[TEST][T4_extract][fft_band0] want={:.6e} got={:.6e} rel={:.2e}", want, f[8], rel);
    rep("H_fft_band0_rel_lt_1e-5", true, rel < 1e-5);
}

/// Gia tri ky vong cho firmware t4_extract_probe: du doan truoc cap nhat va
/// FNV trong so sau 12 buoc SGD tu W0 (lr 0.05, thang 4/127) tren ma bo tu trich.
#[test]
fn pc_expect_for_board() {
    use pc_sim::head_linear::{LinearHead, Quant};
    let (wins, nm, _) = load();
    let tw = Twiddle::new();
    let mut q = Quant::identity();
    for i in 0..N_FEAT { q.scale[i] = 4.0f32 / 127.0f32; }
    let mut h = LinearHead::<3>::from_le_bytes(&fs::read("../../fw/fw-esp32c5/data/head_w0.bin").unwrap()).unwrap();
    let mut preds = Vec::new();
    for (cls, x) in &wins {
        let z = quantize(&extract(x, &tw).unwrap(), &nm);
        preds.push(h.predict(z, &q));
        h.sgd_step(z, &q, *cls, 0.05);
    }
    println!("[T4][PC_EXPECT] preds={:?} head_fnv={:08x}", preds, h.fnv32());
}
