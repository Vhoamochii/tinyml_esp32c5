// T10 vong 4: kiem thu doc lap bo nho hai tang (STM FIFO + LTM reservoir) truoc tich hop.
// Log: [TEST][Dual][Case] expected=... actual=... PASS/FAIL

use tinyol_core::mem_pool::{CellState, EvictReason, MemPool};

const K: usize = 100;

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][Dual][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{}", case);
}

fn feed(p: &mut MemPool<K>) -> u32 {
    let id = p.push([1; 16]).expect("push");
    p.on_label(id, 0).expect("nhan");
    let c = p.pop_ready().expect("pop");
    p.promote_to_replay(c);
    id
}

fn pool(seed: u32) -> MemPool<K> {
    let mut p = MemPool::<K>::with_policy(0, 20, false).unwrap();
    assert!(p.set_dual(seed, 40));
    p
}

fn ids(p: &MemPool<K>, tier: u8) -> Vec<u32> {
    let mut v = Vec::new();
    p.for_each_cell(|c| if c.state == CellState::Replay && c.tier == tier { v.push(c.id) });
    v.sort();
    v
}

#[test]
fn happy_caps_and_recent_stm() {
    let mut p = pool(42);
    for _ in 0..1000 { feed(&mut p); }
    rep("happy_stm_40", 40usize, p.count_tier(0));
    rep("happy_ltm_40", 40usize, p.count_tier(1));
    rep("happy_stm_is_last_40", (960u32..1000).collect::<Vec<_>>(), ids(&p, 0));
    rep("happy_r_seen_960", 960u32, p.r_seen);
    rep("happy_ltm_from_left_stm", true, ids(&p, 1).iter().all(|&i| i < 960));
}

#[test]
fn happy_old_survive_in_ltm() {
    // 500 mau cu roi 500 moi: 960 mau roi STM, 500 trong do la cu -> ky vong ~40*500/960 = 20.8 trong LTM.
    let mut tot = 0usize;
    for s in 1..=20u32 {
        let mut p = pool(s * 7919);
        for _ in 0..1000 { feed(&mut p); }
        tot += ids(&p, 1).iter().filter(|&&i| i < 500).count();
    }
    let mean = tot as f64 / 20.0;
    println!("[TEST][Dual][happy_old_mean] mean_old_ltm={mean:.2}/40 (ly thuyet 20.8)");
    rep("happy_old_in_15_27", true, (15.0..=27.0).contains(&mean));
}

#[test]
fn edge_setter_rules_and_determinism() {
    let mut h = MemPool::<K>::with_policy(50, 20, true).unwrap();
    rep("edge_hard", false, h.set_dual(1, 40));
    let mut a = MemPool::<K>::with_policy(0, 20, false).unwrap();
    rep("edge_stm0", false, a.set_dual(1, 0));
    rep("edge_stm_ge_80", false, a.set_dual(1, 80));
    let mut f = MemPool::<K>::with_policy(0, 0, false).unwrap();
    rep("edge_qcap_k", false, f.set_dual(1, 40));
    let (mut x, mut y) = (pool(43), pool(43));
    for _ in 0..500 { feed(&mut x); feed(&mut y); }
    rep("edge_same_seed", ids(&x, 1), ids(&y, 1));
    let mut z = pool(0);
    for _ in 0..300 { feed(&mut z); }
    rep("edge_seed0_ok", 80usize, z.count_tier(0) + z.count_tier(1));
}

#[test]
fn error_journal_and_no_fifo_reclaim() {
    let mut p = pool(42);
    for _ in 0..300 { feed(&mut p); }
    let j = p.drop_journal();
    rep("error_reject_logged", true, j.iter().any(|e| e.1 == EvictReason::ResReject));
    rep("error_replace_logged", true, j.iter().any(|e| e.1 == EvictReason::ResReplace));
    rep("error_no_reclaim_r", 0u32, p.recovered_r);
}
