// T10: kiem thu doc lap R kieu reservoir (Algorithm R) truoc khi tich hop vao protocol_v2.
// Log: [TEST][Reservoir][Case] expected=... actual=... PASS/FAIL

use tinyol_core::mem_pool::{CellState, EvictReason, MemPool};

const K: usize = 100;

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][Reservoir][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{}", case);
}

/// Day mot mau qua P -> Q -> hoc dau -> de nghi vao R. Tra ID va ket qua promote.
fn feed(p: &mut MemPool<K>, tag: i8) -> (u32, bool) {
    let id = p.push([tag; 16]).expect("push");
    p.on_label(id, 0).expect("nhan");
    let c = p.pop_ready().expect("pop");
    (id, p.promote_to_replay(c))
}

fn pool(seed: u32) -> MemPool<K> {
    let mut p = MemPool::<K>::with_policy(0, 20, false).unwrap();
    assert!(p.set_reservoir(seed));
    p
}

/// ID cua cac o R, sap tang (de so sanh tat dinh).
fn r_ids(p: &MemPool<K>) -> Vec<u32> {
    let mut v = Vec::new();
    p.for_each_cell(|c| if c.state == CellState::Replay { v.push(c.id) });
    v.sort();
    v
}

#[test]
fn happy_cap_and_counts() {
    let mut p = pool(42);
    let mut acc = 0u32;
    for _ in 0..1000 { if feed(&mut p, 1).1 { acc += 1; } }
    rep("happy_cap", 80usize, p.count_state(CellState::Replay));
    rep("happy_r_seen", 1000u32, p.r_seen);
    rep("happy_acc_plus_rej", 1000u32, acc + p.res_rejects);
    rep("happy_cap_value", 80usize, p.reservoir_cap());
}

#[test]
fn happy_old_samples_survive() {
    // 500 mau "cu" (ID < 500) roi 500 mau "moi": ky vong ~40/80 o R la mau cu.
    // FIFO (v2) se giu 0 mau cu. Trung binh qua 20 hat de on dinh thong ke.
    let mut tot = 0usize;
    for s in 1..=20u32 {
        let mut p = pool(s * 7919);
        for i in 0..1000 { feed(&mut p, if i < 500 { 1 } else { 2 }); }
        tot += r_ids(&p).iter().filter(|&&id| id < 500).count();
    }
    let mean = tot as f64 / 20.0;
    rep("happy_old_frac_in_30_50", true, (30.0..=50.0).contains(&mean));
    println!("[TEST][Reservoir][happy_old_mean] mean_old={:.2}/80", mean);
    let mut f = MemPool::<K>::with_policy(0, 20, false).unwrap();
    for i in 0..1000 { feed(&mut f, if i < 500 { 1 } else { 2 }); }
    rep("happy_fifo_keeps_no_old", 0usize, r_ids(&f).iter().filter(|&&id| id < 500).count());
}

#[test]
fn edge_setter_rules_and_determinism() {
    // T10 muc 14: chia cung b = 0 bi tu choi; b = 50 duoc nhan voi suc chua R = b
    let mut h0 = MemPool::<K>::with_policy(0, 20, true).unwrap();
    rep("edge_hard_b0_refused", false, h0.set_reservoir(1));
    let mut h = MemPool::<K>::with_policy(50, 20, true).unwrap();
    rep("edge_hard_b50_ok", true, h.set_reservoir(1));
    rep("edge_hard_cap_b", 50usize, h.reservoir_cap());
    for _ in 0..400 { feed(&mut h, 1); }
    rep("edge_hard_r_le_b", 50usize, h.count_state(CellState::Replay));
    let mut full_q = MemPool::<K>::with_policy(0, 0, false).unwrap();
    rep("edge_qcap_k_refused", false, full_q.set_reservoir(1));
    rep("edge_qcap_k_still_off", 0usize, full_q.reservoir_cap());
    let mut z = pool(0);
    for _ in 0..300 { feed(&mut z, 1); }
    rep("edge_seed0_runs", 80usize, z.count_state(CellState::Replay));
    let (mut a, mut b) = (pool(43), pool(43));
    for _ in 0..500 { feed(&mut a, 1); feed(&mut b, 1); }
    rep("edge_same_seed_same_r", r_ids(&a), r_ids(&b));
    let mut c = pool(44);
    for _ in 0..500 { feed(&mut c, 1); }
    rep("edge_other_seed_differs", true, r_ids(&a) != r_ids(&c));
}

#[test]
fn error_journal_reasons() {
    let mut p = pool(42);
    for _ in 0..200 { feed(&mut p, 1); }
    let j = p.drop_journal();
    rep("error_reject_logged", p.res_rejects > 0, j.iter().any(|e| e.1 == EvictReason::ResReject));
    rep("error_replace_logged", true, j.iter().any(|e| e.1 == EvictReason::ResReplace));
    rep("error_no_fifo_reclaim", 0u32, p.recovered_r);
}
