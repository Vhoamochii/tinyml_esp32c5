// T10 vong 5: kiem thu doc lap ba bien the luong tu head (muc 15) truoc khi tich hop vao protocol_v2.
// Log: [TEST][QuantHead][Case] expected=... actual=... PASS/FAIL

use tinyol_core::head_linear::{Head, Quant, N_FEATURES};
use tinyol_core::head_mlp::MlpHead;
use tinyol_core::head_quant::{round_f16, MlpF16, MlpI8Master, MlpI8Sr};

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][QuantHead][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{}", case);
}

fn q() -> Quant {
    let mut q = Quant::identity();
    for s in q.scale.iter_mut() { *s = 4.0 / 127.0; }
    q
}

/// MLP16 tat dinh tu xorshift (khong can W0 that)
fn mlp() -> MlpHead<16> {
    let mut m = MlpHead::<16>::zeros();
    let mut x = 12345u32;
    let mut r = || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; (x >> 8) as f32 / 16_777_216.0 - 0.5 };
    for j in 0..16 { for i in 0..N_FEATURES { m.w1[j][i] = r(); } m.b1[j] = 0.1 * r(); }
    for c in 0..3 { for j in 0..16 { m.w2[c][j] = r(); } m.b2[c] = 0.1 * r(); }
    m
}

fn z(k: i32) -> [i8; N_FEATURES] {
    let mut v = [0i8; N_FEATURES];
    for i in 0..N_FEATURES { v[i] = (((i as i32 * 37 + k * 11) % 255) - 127) as i8; }
    v
}

fn all_params(m: &MlpHead<16>) -> Vec<f32> {
    let mut v: Vec<f32> = m.w1.iter().flatten().copied().collect();
    v.extend(m.b1); v.extend(m.w2.iter().flatten().copied()); v.extend(m.b2);
    v
}

#[test]
fn happy_round_f16_values() {
    rep("f16_one", 1.0f32, round_f16(1.0));
    rep("f16_tie_to_even_down", 1.0f32, round_f16(1.0 + 2f32.powi(-11)));
    rep("f16_tie_to_even_up", 1.0 + 2f32.powi(-9), round_f16(1.0 + 3.0 * 2f32.powi(-11)));
    rep("f16_point1", 0.0999755859375f32, round_f16(0.1));
    rep("f16_neg_symmetric", -0.0999755859375f32, round_f16(-0.1));
    rep("f16_max", 65504.0f32, round_f16(65504.0));
}

#[test]
fn edge_round_f16_limits() {
    rep("f16_overflow_inf", f32::INFINITY, round_f16(70000.0));
    rep("f16_subnormal_to_zero", 0.0f32, round_f16(1e-8));
    rep("f16_subnormal_min", 2f32.powi(-24), round_f16(3e-8));
    rep("f16_nan_kept", true, round_f16(f32::NAN).is_nan());
    rep("f16_idempotent", true, (0..1000).all(|i| { let x = (i as f32 - 500.0) * 0.0137; round_f16(round_f16(x)) == round_f16(x) }));
}

#[test]
fn happy_f16_head_stays_on_grid() {
    let mut h = MlpF16::from_fp32(mlp());
    for k in 0..50 { h.sgd_step(z(k), &q(), (k % 3) as u8, 0.05); }
    rep("f16_grid_after_50", true, all_params(&h.0).iter().all(|&v| round_f16(v) == v && v.is_finite()));
    rep("f16_bytes", 646usize, MlpF16::<16>::BYTES);
}

#[test]
fn happy_i8_master_view_on_grid() {
    let mut h = MlpI8Master::from_fp32(mlp());
    for k in 0..50 { h.sgd_step(z(k), &q(), (k % 3) as u8, 0.05); }
    let on_grid = h.view.w1.iter().all(|row| {
        let s = row.iter().fold(0f32, |a, v| a.max(v.abs())) / 127.0;
        row.iter().all(|&v| ((v / s) - (v / s).round()).abs() < 1e-3)
    });
    rep("i8m_view_on_grid", true, on_grid);
    rep("i8m_master_differs", true, all_params(&h.master) != all_params(&h.view));
    rep("i8m_bias_fp32_shared", h.master.b1, h.view.b1);
    rep("i8m_bytes", 1672usize, MlpI8Master::<16>::BYTES);
}

#[test]
fn happy_i8_sr_grid_and_determinism() {
    let mut a = MlpI8Sr::from_fp32(mlp());
    let mut b = a;
    for k in 0..200 { a.sgd_step(z(k), &q(), (k % 3) as u8, 0.05); b.sgd_step(z(k), &q(), (k % 3) as u8, 0.05); }
    let on_grid = (0..16).all(|j| a.w.w1[j].iter().all(|&v| { let t = v / a.s1[j]; (t - t.round()).abs() < 1e-3 && t.abs() <= 127.0 + 1e-3 }));
    rep("i8sr_on_grid", true, on_grid);
    rep("i8sr_same_seed_same_fnv", a.fnv32(), b.fnv32());
    rep("i8sr_bytes", 456usize, MlpI8Sr::<16>::BYTES);
    println!("[TEST][QuantHead][i8sr_sat] sat={}", a.sat);
}

#[test]
fn edge_zero_row_and_lr0() {
    let mut m = mlp();
    m.w1[3] = [0.0; N_FEATURES];
    let sr = MlpI8Sr::from_fp32(m);
    rep("i8sr_zero_row_scale", 1.0f32 / 127.0, sr.s1[3]);
    let mut im = MlpI8Master::from_fp32(m);
    rep("i8m_zero_row_finite", true, im.view.w1[3].iter().all(|v| *v == 0.0));
    let before = im.fnv32();
    im.sgd_step(z(1), &q(), 1, 0.0);
    rep("i8m_lr0_unchanged", before, im.fnv32());
}

#[test]
fn error_bad_label_no_update() {
    let q = q();
    let mut f = MlpF16::from_fp32(mlp());
    let mut m = MlpI8Master::from_fp32(mlp());
    let mut s = MlpI8Sr::from_fp32(mlp());
    let (bf, bm, bs, rng) = (f.fnv32(), m.fnv32(), s.fnv32(), s.rng);
    rep("f16_bad_label_nan", true, f.sgd_step(z(0), &q, 3, 0.05).is_nan());
    rep("i8m_bad_label_nan", true, m.sgd_step(z(0), &q, 3, 0.05).is_nan());
    rep("i8sr_bad_label_nan", true, s.sgd_step(z(0), &q, 3, 0.05).is_nan());
    rep("bad_label_unchanged", (bf, bm, bs, rng), (f.fnv32(), m.fnv32(), s.fnv32(), s.rng));
}
