// T10 vong 3: kiem thu doc lap MlpHead<8> truoc tich hop (doi chieu Python pretrain_mlp.py).
// Log: [TEST][MLP][Case] expected=... actual=... PASS/FAIL

use tinyol_core::head_linear::{Head, Quant};
use tinyol_core::head_mlp::MlpHead;

const W0: &str = "fixtures_folds/C/mlp_w0.bin";
const PAR: &str = "fixtures/mlp_parity12.csv";

fn rep(case: &str, ok: bool, exp: &str, act: String) {
    println!("[TEST][MLP][{}] expected={} actual={} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{}", case);
}

fn q() -> Quant { Quant { scale: [4.0 / 127.0; 16], zero: [0; 16] } }

fn params(m: &MlpHead<8>) -> Vec<f32> {
    let mut v = Vec::new();
    for j in 0..8 { v.extend_from_slice(&m.w1[j]); }
    v.extend_from_slice(&m.b1);
    for c in 0..3 { v.extend_from_slice(&m.w2[c]); }
    v.extend_from_slice(&m.b2);
    v
}

#[test]
fn happy_parity_12_steps_vs_python() {
    let w0 = MlpHead::<8>::from_le_bytes(&std::fs::read(W0).unwrap()).expect("W0 MLP");
    let mut m = w0;
    let mut fin: Vec<f32> = Vec::new();
    for ln in std::fs::read_to_string(PAR).unwrap().lines().skip(1) {
        let f: Vec<&str> = ln.split(',').collect();
        if f[0] == "z" {
            let mut z = [0i8; 16];
            for k in 0..16 { z[k] = f[2 + k].parse().unwrap(); }
            m.sgd_step(z, &q(), f[1].parse().unwrap(), 0.05);
        } else {
            for s in &f[2..] { fin.push(f32::from_bits(s.parse().unwrap())); }
        }
    }
    let got = params(&m);
    let worst = got.iter().zip(&fin).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max);
    rep("happy_n_params", got.len() == fin.len() && got.len() == MlpHead::<8>::N_PARAMS, "163", format!("{}/{}", got.len(), fin.len()));
    rep("happy_parity12_max_err", worst < 1e-5, "<1e-5", format!("{worst:e}"));
    rep("happy_changed_from_w0", params(&w0) != got, "khac W0", format!("{}", params(&w0) != got));
}

#[test]
fn happy_predict_is_argmax_logits_and_alpha0() {
    let m = MlpHead::<8>::from_le_bytes(&std::fs::read(W0).unwrap()).unwrap();
    let z = [10i8, -20, 30, 5, 0, -7, 12, 40, -40, 3, 8, -1, 22, -9, 15, 1];
    let s = m.logits(z, &q());
    let am = (0..3).fold(0, |b, c| if s[c] > s[b] { c } else { b }) as u8;
    rep("happy_predict_argmax", m.predict(z, &q()) == am, &format!("{am}"), format!("{}", m.predict(z, &q())));
    let (mut a, mut b) = (m, m);
    a.sgd_step(z, &q(), 2, 0.05);
    b.sgd_step_distill(z, &q(), 2, 0.05, 0.0, [5.0, 5.0, 5.0]);
    rep("happy_alpha0_eq_sgd", a.fnv32() == b.fnv32(), "fnv bang", format!("{:08x}/{:08x}", a.fnv32(), b.fnv32()));
}

#[test]
fn edge_blob_rules() {
    rep("edge_short_blob", MlpHead::<8>::from_le_bytes(&[0u8; 651]).is_none(), "None", "None?".into());
    let mut b = std::fs::read(W0).unwrap();
    b[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
    rep("edge_nan_blob", MlpHead::<8>::from_le_bytes(&b).is_none(), "None", "None?".into());
    let z = MlpHead::<8>::zeros();
    rep("edge_zeros_predict0", z.predict([0; 16], &q()) == 0, "0", format!("{}", z.predict([0; 16], &q())));
}

#[test]
fn error_bad_label_no_update() {
    let mut m = MlpHead::<8>::from_le_bytes(&std::fs::read(W0).unwrap()).unwrap();
    let before = m.fnv32();
    let l = m.sgd_step([1; 16], &q(), 3, 0.05);
    rep("error_label3", l.is_nan() && m.fnv32() == before, "NaN,khong doi", format!("{l},{}", m.fnv32() == before));
}
