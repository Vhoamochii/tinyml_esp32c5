//! Test doc lap T9: hai luot nhan trung / Q day. In nhat ky theo ID + nguyen nhan.
use tinyol_core::label_cases::{run_label_case, JEvent, JKind};

fn collect(pass: u8) -> (Vec<JEvent>, tinyol_core::label_cases::CaseSummary) {
    let mut v = Vec::new();
    let s = run_label_case(pass, &mut |e| v.push(e));
    for e in &v {
        println!("[T9][PASS{}] step={} seq={} id={} ev={} val={}", pass, e.step, e.seq, e.id, e.kind.name(), e.val);
    }
    println!("[T9][PASS{}][SUM] firsts={} dup={} q_drops={} matched={} head_fnv={:08x}",
        pass, s.firsts, s.dup, s.q_drops, s.matched, s.head_fnv);
    (v, s)
}

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][T9][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{case}");
}

fn ids(v: &[JEvent], k: JKind) -> Vec<u16> { v.iter().filter(|e| e.kind == k).map(|e| e.id).collect() }

#[test]
fn pass_a_duplicate_labels() {
    let (v, s) = collect(0);
    rep("A_firsts_10", 10u32, s.firsts);
    rep("A_first_ids_once", (0..10).collect::<Vec<u16>>(), ids(&v, JKind::LearnFirst));
    rep("A_dup_learned_id3", vec![3u16], ids(&v, JKind::DupLearned));
    rep("A_dup_labeled_id8", vec![8u16], ids(&v, JKind::DupLabeled));
    rep("A_predicts_10", 10, ids(&v, JKind::Predict).len());
    // Bang 3: buoc 5 -> du doan ID 5 dung truoc nhan va hoc ID 3
    let s5: Vec<(JKind, u16)> = v.iter().filter(|e| e.step == 5).map(|e| (e.kind, e.id)).collect();
    rep("A_step5_order", vec![(JKind::Predict, 5), (JKind::LabelOk, 3), (JKind::LearnFirst, 3)], s5);
    rep("A_step11_learn_9", true, v.iter().any(|e| e.step == 11 && e.kind == JKind::LearnFirst && e.id == 9));
}

#[test]
fn pass_b_q_full() {
    let (v, s) = collect(1);
    rep("B_qfull_ids", vec![2u16, 3, 4], ids(&v, JKind::DropQFull));
    rep("B_firsts_7", 7u32, s.firsts);
    rep("B_learned_ids", vec![0u16, 1, 5, 6, 7, 8, 9], ids(&v, JKind::LearnFirst));
    rep("B_predict_all_10", 10, ids(&v, JKind::Predict).len());
    rep("B_matched_10", 10u32, s.matched);
    rep("B_qdrops_3", 3u32, s.q_drops);
}

#[test]
fn deterministic_rerun() {
    let a = run_label_case(0, &mut |_| {});
    let b = run_label_case(0, &mut |_| {});
    rep("D_same_summary", a, b);
}
