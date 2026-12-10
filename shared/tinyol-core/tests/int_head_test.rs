// T10 vong 6: kiem thu doc lap nhan so nguyen va head INT8 (muc 16) truoc khi tich hop.
// Log: [TEST][IntHead][Case] expected=... actual=... PASS/FAIL

use tinyol_core::head_int::{I8State, MlpQ3Packed, MlpQ3i};
use tinyol_core::head_linear::{Head, Quant, N_FEATURES};
use tinyol_core::head_mlp::MlpHead;
use tinyol_core::head_quant::MlpI8Sr;
use tinyol_core::int_kernels::{dot16_rust, sr_row16_rust, Row16, D_MAX};

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][IntHead][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{}", case);
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    fn i8(&mut self) -> i8 { (self.next() >> 24) as u8 as i8 }
    fn f(&mut self) -> f32 { (self.next() >> 8) as f32 / 16_777_216.0 - 0.5 }
}

fn q() -> Quant { let mut q = Quant::identity(); for s in q.scale.iter_mut() { *s = 4.0 / 127.0; } q }

fn mlp(seed: u32) -> MlpHead<16> {
    let mut r = Rng(seed);
    let mut m = MlpHead::<16>::zeros();
    for j in 0..16 { for i in 0..N_FEATURES { m.w1[j][i] = r.f(); } m.b1[j] = 0.1 * r.f(); }
    for c in 0..3 { for j in 0..16 { m.w2[c][j] = r.f(); } m.b2[c] = 0.1 * r.f(); }
    m
}

fn zv(r: &mut Rng) -> [i8; N_FEATURES] { let mut z = [0i8; N_FEATURES]; for v in z.iter_mut() { *v = r.i8(); } z }

#[test]
fn happy_dot16_matches_i64() {
    let mut r = Rng(7);
    let ok = (0..10_000).all(|_| {
        let (a, b) = (Row16(zv(&mut r)), Row16(zv(&mut r)));
        dot16_rust(&a, &b) as i64 == (0..16).map(|i| a.0[i] as i64 * b.0[i] as i64).sum::<i64>()
    });
    rep("dot16_10000", true, ok);
    rep("dot16_max", 16 * 128 * 128, dot16_rust(&Row16([-128; 16]), &Row16([-128; 16])));
}

#[test]
fn happy_sr_row_matches_float_floor() {
    // Voi d nguyen boi 2^-16 va z nho, floor((d*z*2^16 + u) / 2^16) tinh dung bang so thuc f64
    let mut r = Rng(11);
    let mut bad = 0;
    for _ in 0..2000 {
        let mut qr = Row16(zv(&mut r));
        let z = Row16(zv(&mut r));
        let d = (r.next() as i32) >> 12;
        let mut st = r.next() | 1;
        let mut st2 = st;
        let before = qr;
        sr_row16_rust(&mut qr, &z, d, &mut st);
        for i in 0..16 {
            st2 ^= st2 << 13; st2 ^= st2 >> 17; st2 ^= st2 << 5;
            let t = (d as f64 * z.0[i] as f64 + (st2 >> 16) as f64) / 65536.0;
            let v = (before.0[i] as f64 + t.floor()).clamp(-127.0, 127.0) as i8;
            if v != qr.0[i] { bad += 1; }
        }
    }
    rep("sr_row_vs_f64", 0, bad);
}

#[test]
fn edge_sr_clamp_and_zero_d() {
    let mut qr = Row16([127; 16]);
    let mut st = 99u32;
    let sat = sr_row16_rust(&mut qr, &Row16([127; 16]), D_MAX, &mut st);
    rep("sr_clamp_hi_sat", 16u32, sat);
    rep("sr_clamp_hi_val", Row16([127; 16]), qr);
    let mut qn = Row16([-128; 16]);
    let sat = sr_row16_rust(&mut qn, &Row16([1; 16]), 0, &mut st);
    rep("sr_minus128_clamped", (16u32, Row16([-127; 16])), (sat, qn));
    let mut q0 = Row16([5; 16]);
    sr_row16_rust(&mut q0, &Row16([100; 16]), 0, &mut st);
    rep("sr_d0_no_change", Row16([5; 16]), q0);
}

#[test]
fn happy_packed_bit_exact_with_q3() {
    let q = q();
    let m = mlp(2026);
    let mut a = MlpI8Sr::from_fp32(m);
    let mut b = MlpQ3Packed::from_fp32(&m);
    rep("packed_init_fnv", a.fnv32(), b.fnv32());
    let mut r = Rng(5);
    let mut same = 0;
    for k in 0..3000 {
        let z = zv(&mut r);
        let y = (k % 3) as u8;
        rep_silent(a.predict(z, &q) == b.predict(z, &q));
        a.sgd_step(z, &q, y, 0.05);
        b.sgd_step(z, &q, y, 0.05);
        if a.fnv32() == b.fnv32() { same += 1; }
    }
    rep("packed_fnv_3000_steps", 3000, same);
    rep("packed_sat_equal", a.sat, b.0.sat);
    rep("packed_bytes", 456usize, I8State::<16>::BYTES);
}

fn rep_silent(ok: bool) { assert!(ok, "predict lech"); }

#[test]
fn happy_q3i_close_to_q3_and_asm_flag_equal() {
    let q = q();
    let m = mlp(2027);
    let f = MlpQ3Packed::from_fp32(&m);
    let ir0 = MlpQ3i::<16, false>::from_fp32(&m);
    // Luc khoi tao: lop 1 so nguyen chi khac Q3 o sai so lam tron
    let mut r = Rng(9);
    let mut maxrel = 0f32;
    for _ in 0..1000 {
        let z = zv(&mut r);
        let (a, b) = (f.logits(z, &q), ir0.logits(z, &q));
        for c in 0..3 { maxrel = maxrel.max((a[c] - b[c]).abs() / a[c].abs().max(1e-3)); }
    }
    println!("[TEST][IntHead][q3i_logits_maxrel] {:e}", maxrel);
    rep("q3i_logits_rel_lt_1e-3", true, maxrel < 1e-3);
    // Mot buoc tu cung trang thai: moi trong so lop 1 lech toi da 1 LSB so voi Q3
    let (mut f1, mut i1) = (f, ir0);
    let z = zv(&mut r);
    f1.sgd_step(z, &q, 1, 0.05);
    i1.sgd_step(z, &q, 1, 0.05);
    let mut maxd = 0i32;
    let mut ndiff = 0;
    for j in 0..16 { for k in 0..16 {
        let d = (f1.0.q1[j].0[k] as i32 - i1.0.q1[j].0[k] as i32).abs();
        maxd = maxd.max(d); if d > 0 { ndiff += 1; }
    }}
    println!("[TEST][IntHead][q3i_one_step_diff] lech={}/256 max_lsb={}", ndiff, maxd);
    rep("q3i_one_step_max_1lsb", true, maxd <= 1);
    // Ban ASM = true (tren PC goi ban Rust) cho cung trang thai sau 3000 buoc
    let (mut ir, mut ia) = (ir0, MlpQ3i::<16, true>::from_fp32(&m));
    for k in 0..3000 {
        let z = zv(&mut r);
        ir.sgd_step(z, &q, (k % 3) as u8, 0.05);
        ia.sgd_step(z, &q, (k % 3) as u8, 0.05);
    }
    rep("q3i_rust_eq_asmflag_fnv", ir.fnv32(), ia.fnv32());
}

#[test]
fn error_bad_label_no_update() {
    let q = q();
    let m = mlp(1);
    let mut p = MlpQ3Packed::from_fp32(&m);
    let mut i = MlpQ3i::<16, false>::from_fp32(&m);
    let (fp, fi, rp, ri) = (p.fnv32(), i.fnv32(), p.0.rng, i.0.rng);
    rep("packed_bad_label_nan", true, p.sgd_step([1; 16], &q, 3, 0.05).is_nan());
    rep("q3i_bad_label_nan", true, i.sgd_step([1; 16], &q, 3, 0.05).is_nan());
    rep("bad_label_unchanged", (fp, fi, rp, ri), (p.fnv32(), i.fnv32(), p.0.rng, i.0.rng));
}
