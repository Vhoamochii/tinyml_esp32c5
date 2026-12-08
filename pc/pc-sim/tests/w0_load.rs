//! T3: test doc lap nap W0 + doi chieu 12 buoc SGD Python-Rust tu W0.
//! Happy: blob that, 12 buoc khop dung sai 1e-6 + 1e-5|py|.
//! Edge: blob sai do dai -> None; blob rong -> None.
//! Error: blob chua NaN -> None.
use pc_sim::head_linear::{LinearHead, Quant, N_FEATURES};
use std::fs;

const BLOB: &str = "../../fw/fw-esp32c5/data/head_w0.bin";
const PARITY: &str = "fixtures/w0_parity12.csv";

fn quant() -> Quant {
    let mut q = Quant::identity();
    for i in 0..N_FEATURES { q.scale[i] = 4.0f32 / 127.0f32; }
    q
}

#[test]
fn w0_happy_parity12() {
    let b = fs::read(BLOB).expect("thieu head_w0.bin, chay pretrain_head.py");
    let mut h: LinearHead<3> = LinearHead::from_le_bytes(&b).expect("blob W0 khong hop le");
    // Scale Python = float32(4/127) tinh tu f64; Rust phai dung cung bit
    let q = quant();
    assert_eq!(q.scale[0].to_bits(), ((4.0f64 / 127.0f64) as f32).to_bits());
    let text = fs::read_to_string(PARITY).expect("thieu w0_parity12.csv");
    let mut want_w = [[0f32; N_FEATURES]; 3];
    let mut want_b = [0f32; 3];
    let mut steps = 0;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let v: Vec<i64> = f[3..].iter().map(|s| s.parse().unwrap()).collect();
        match f[0] {
            "z" => {
                let mut z = [0i8; N_FEATURES];
                for i in 0..N_FEATURES { z[i] = v[i] as i8; }
                h.sgd_step(z, &q, f[2].parse().unwrap(), 0.05);
                steps += 1;
            }
            "w" => {
                let c: usize = f[1].parse().unwrap();
                for i in 0..N_FEATURES { want_w[c][i] = f32::from_bits(v[i] as u32); }
            }
            "b" => { for c in 0..3 { want_b[c] = f32::from_bits(v[c] as u32); } }
            _ => panic!("dong la"),
        }
    }
    let mut max_err = 0f32;
    let mut n_bad = 0;
    let mut chk = |got: f32, py: f32| {
        let e = (got - py).abs();
        if e > max_err { max_err = e; }
        if !(got.is_finite() && e <= 1e-6 + 1e-5 * py.abs()) { n_bad += 1; }
    };
    for c in 0..3 {
        for i in 0..N_FEATURES { chk(h.w[c][i], want_w[c][i]); }
        chk(h.b[c], want_b[c]);
    }
    println!("[TEST][T3_W0][parity12] expected=n_bad=0,steps=12 actual=n_bad={} steps={} max_err={:.3e} fnv={:08x} {}",
        n_bad, steps, max_err, h.fnv32(), if n_bad == 0 && steps == 12 { "PASS" } else { "FAIL" });
    assert_eq!(steps, 12);
    assert_eq!(n_bad, 0);
}

#[test]
fn w0_edge_wrong_len() {
    let r1 = LinearHead::<3>::from_le_bytes(&[0u8; 200]).is_none();
    let r2 = LinearHead::<3>::from_le_bytes(&[]).is_none();
    println!("[TEST][T3_W0][edge_len] expected=None,None actual={},{} {}", r1, r2,
        if r1 && r2 { "PASS" } else { "FAIL" });
    assert!(r1 && r2);
}

#[test]
fn w0_error_nan() {
    let mut b = vec![0u8; 204];
    b[8..12].copy_from_slice(&f32::NAN.to_le_bytes());
    let r = LinearHead::<3>::from_le_bytes(&b).is_none();
    let z = LinearHead::<3>::from_le_bytes(&[0u8; 204]).map(|h| h.fnv32());
    println!("[TEST][T3_W0][error_nan] expected=None actual_none={} zero_blob_fnv={:?} {}", r, z,
        if r { "PASS" } else { "FAIL" });
    assert!(r);
}
