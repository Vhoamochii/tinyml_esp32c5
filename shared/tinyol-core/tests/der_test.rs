// T10 vong 2: kiem thu doc lap DER++ (chung cat logit) truoc tich hop.
// Log: [TEST][DER][Case] expected=... actual=... PASS/FAIL

use tinyol_core::head_linear::{LinearHead, Quant};

fn rep(case: &str, ok: bool, exp: &str, act: String) {
    println!("[TEST][DER][{}] expected={} actual={} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{}", case);
}

fn head() -> LinearHead<3> {
    let mut h = LinearHead::<3>::zeros();
    for c in 0..3 { for i in 0..16 { h.w[c][i] = 0.01 * ((c * 16 + i) as f32 - 20.0); } h.b[c] = 0.1 * c as f32; }
    h
}

fn z() -> [i8; 16] { let mut z = [0i8; 16]; for i in 0..16 { z[i] = (i as i8) * 7 - 50; } z }

fn diff(a: &LinearHead<3>, b: &LinearHead<3>) -> f32 {
    let mut m = 0f32;
    for c in 0..3 { m = m.max((a.b[c] - b.b[c]).abs()); for i in 0..16 { m = m.max((a.w[c][i] - b.w[c][i]).abs()); } }
    m
}

#[test]
fn happy_alpha0_equals_sgd() {
    let q = Quant { scale: [4.0 / 127.0; 16], zero: [0; 16] };
    let (mut a, mut b) = (head(), head());
    a.sgd_step(z(), &q, 1, 0.05);
    b.sgd_step_distill(z(), &q, 1, 0.05, 0.0, [9.0, -9.0, 3.0]);
    let d = diff(&a, &b);
    rep("happy_alpha0", d == 0.0, "0", format!("{d:e}"));
}

#[test]
fn happy_target_equal_scores_equals_sgd() {
    let q = Quant { scale: [4.0 / 127.0; 16], zero: [0; 16] };
    let (mut a, mut b) = (head(), head());
    let s = b.scores(&LinearHead::<3>::dequant(z(), &q));
    a.sgd_step(z(), &q, 2, 0.05);
    b.sgd_step_distill(z(), &q, 2, 0.05, 0.5, s);
    let d = diff(&a, &b);
    rep("happy_target_eq_s", d == 0.0, "0", format!("{d:e}"));
}

#[test]
fn happy_matches_manual_gradient() {
    // Doi chieu tay: g_c = (p_c - y_c) + alpha (s_c - t_c), cap nhat b_c -= lr g_c (ca lop dung va sai)
    let q = Quant { scale: [4.0 / 127.0; 16], zero: [0; 16] };
    let (lr, alpha, t, lab) = (0.05f32, 0.5f32, [0.3f32, -0.2, 1.0], 0u8);
    let h0 = head();
    let s = h0.scores(&LinearHead::<3>::dequant(z(), &q));
    let m = s.iter().cloned().fold(f32::MIN, f32::max);
    let e: Vec<f32> = s.iter().map(|v| (v - m).exp()).collect();
    let sum: f32 = e.iter().sum();
    let mut h = head();
    h.sgd_step_distill(z(), &q, lab, lr, alpha, t);
    let mut worst = 0f32;
    for c in 0..3 {
        let y = if c == lab as usize { 1.0 } else { 0.0 };
        let g = (e[c] / sum - y) + alpha * (s[c] - t[c]);
        worst = worst.max((h.b[c] - (h0.b[c] - lr * g)).abs());
    }
    rep("happy_manual_grad", worst < 1e-6, "<1e-6", format!("{worst:e}"));
}

#[test]
fn edge_pulls_toward_target() {
    // Nhieu buoc voi nhan trung lop co logit lon nhat: alpha > 0 giu logit gan dich hon alpha = 0
    let q = Quant { scale: [4.0 / 127.0; 16], zero: [0; 16] };
    let t = head().scores(&LinearHead::<3>::dequant(z(), &q));
    let (mut a, mut b) = (head(), head());
    for _ in 0..200 { a.sgd_step(z(), &q, 0, 0.05); b.sgd_step_distill(z(), &q, 0, 0.05, 0.5, t); }
    let dist = |h: &LinearHead<3>| { let s = h.scores(&LinearHead::<3>::dequant(z(), &q)); (0..3).map(|c| (s[c] - t[c]).powi(2)).sum::<f32>() };
    rep("edge_closer_to_target", dist(&b) < dist(&a), "der<sgd", format!("{:.4}<{:.4}", dist(&b), dist(&a)));
}

#[test]
fn error_bad_label() {
    let q = Quant { scale: [4.0 / 127.0; 16], zero: [0; 16] };
    let mut h = head();
    let l = h.sgd_step_distill(z(), &q, 7, 0.05, 0.5, [0.0; 3]);
    rep("error_label_nan_no_update", l.is_nan() && diff(&h, &head()) == 0.0, "NaN,0", format!("{l},{}", diff(&h, &head())));
}
