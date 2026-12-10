//! Test doc lap protocol_v2 (truoc khi dung cho T1/T5/T7).
use pc_sim::head_linear::{LinearHead, Quant};
use pc_sim::protocol_v2::{run_v2, LabelSched, V2Cfg};
use pc_sim::stream_runner::{load_csv, load_quant, Row};
use tinyol_core::learner::{LearnCfg, LearnSched};

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][ProtoV2][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{case}");
}

fn setup() -> (Vec<Row>, Quant, LinearHead<3>) {
    let rows = load_csv("fixtures_val/features_val.csv");
    let q = load_quant("fixtures/feature_scales.csv");
    let w0 = LinearHead::from_le_bytes(&std::fs::read("../../fw/fw-esp32c5/data/head_w0.bin").unwrap()).unwrap();
    (rows, q, w0)
}

fn cfg(q_cap: usize, budget: u32, lab: LabelSched, asm: bool, sched: LearnSched) -> V2Cfg {
    V2Cfg { b: 0, q_cap, hard: false, lab, seed: 42, reservoir: false, der_alpha: 0.0, dual_stm: 0,
        learn: LearnCfg { sched, replay_on: true, frozen: false, budget, lr: 0.05, use_asm: asm } }
}

#[test]
fn happy_deterministic_and_inventory() {
    let (rows, q, w0) = setup();
    for (lab, qc, bud) in [(LabelSched::Spread, 20, 4), (LabelSched::Burst, 6, 1), (LabelSched::Burst, 20, 0)] {
        let c = cfg(qc, bud, lab, false, LearnSched::Interleaved);
        let a = run_v2::<100, _>(&rows, &q, &w0, &c, None);
        let b = run_v2::<100, _>(&rows, &q, &w0, &c, None);
        rep("H_det_pred_fnv", a.pred_fnv, b.pred_fnv);
        rep("H_det_head_fnv", a.head_fnv, b.head_fnv);
        rep("H_eval_twice_same", a.ba_after, a.ba_after2);
        // Kiem ke: nhan ve = n (khong trung) = ghep truot + ghep dung;
        // ghep dung = hoc dau (luong + xa hang) + mat o Q + con trong Q
        let matched = (a.match_pct * a.n_stream as f64 / 100.0).round() as u64;
        rep("H_labels_eq_miss_plus_matched", a.n_stream as u64, a.miss as u64 + matched);
        rep("H_matched_inventory", matched, (a.firsts + a.tail_firsts + a.q_drops) as u64 + a.q_left_end as u64);
        println!("[TEST][ProtoV2][info] lab={:?} q={} U={} ba_new={:.2} forget={:.2} firsts={} tail={} q_drops={} wait_p95={}",
            lab, qc, bud, a.ba_new, a.forget, a.firsts, a.tail_firsts, a.q_drops, a.wait_p95);
    }
}

#[test]
fn happy_rust_eq_asm() {
    let (rows, q, w0) = setup();
    let a = run_v2::<100, _>(&rows, &q, &w0, &cfg(20, 4, LabelSched::Burst, false, LearnSched::QFirst), None);
    let b = run_v2::<100, _>(&rows, &q, &w0, &cfg(20, 4, LabelSched::Burst, true, LearnSched::QFirst), None);
    rep("H_asm_pred_fnv", a.pred_fnv, b.pred_fnv);
    rep("H_asm_head_fnv", a.head_fnv, b.head_fnv);
}

#[test]
fn edge_no_n09_and_small_k() {
    let (rows, q, w0) = setup();
    let n15: Vec<Row> = rows.into_iter().filter(|r| r.cond == "N15_M07_F10").collect();
    let r = run_v2::<12, _>(&n15, &q, &w0, &cfg(6, 4, LabelSched::Spread, false, LearnSched::Interleaved), None);
    rep("E_no_switch_forget0", 0.0, r.forget);
    rep("E_no_n09_ba_new0", 0.0, r.ba_new);
    rep("E_peak_total_le_K", true, (r.peak_p + r.peak_q) as usize <= 12);
}

#[test]
#[should_panic(expected = "cau hinh vung nho khong hop le")]
fn error_hard_c_gt_k_minus_b() {
    let (rows, q, w0) = setup();
    let mut c = cfg(20, 4, LabelSched::Spread, false, LearnSched::Interleaved);
    c.hard = true;
    c.b = 90; // C=20 > K-b=10
    println!("[TEST][ProtoV2][error_hard] expected=panic actual=panic PASS");
    let _ = run_v2::<100, _>(&rows, &q, &w0, &c, None);
}
