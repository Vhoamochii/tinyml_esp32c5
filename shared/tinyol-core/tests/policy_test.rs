//! Test doc lap T1/T5/T9: san b = floor(rK), chia cung, tran Q, lich hoc, quyen on.
//! Nhom: happy (H*), edge (E*), error (X*). Log: [TEST][Policy][Case] ... PASS/FAIL.
use tinyol_core::head_linear::{LinearHead, Quant, N_FEATURES};
use tinyol_core::learner::{LearnCfg, LearnEvent, LearnSched, Learner};
use tinyol_core::mem_pool::{CellState, EvictReason, LabelError, MemPool};

fn z(v: i8) -> [i8; N_FEATURES] { [v; N_FEATURES] }

fn rep<T: core::fmt::Debug + PartialEq>(case: &str, exp: T, act: T) {
    let ok = exp == act;
    println!("[TEST][Policy][{}] expected={:?} actual={:?} {}", case, exp, act, if ok { "PASS" } else { "FAIL" });
    assert!(ok, "{case}");
}

fn cfg(sched: LearnSched, budget: u32) -> LearnCfg {
    LearnCfg { sched, replay_on: true, frozen: false, budget, lr: 0.05, use_asm: false }
}

#[test]
fn h1_floor_from_pct() {
    rep("H1_b_K100", (0, 25, 50), (MemPool::<100>::floor_from_pct(0), MemPool::<100>::floor_from_pct(25), MemPool::<100>::floor_from_pct(50)));
    rep("H1_b_K7_floor", 1, MemPool::<7>::floor_from_pct(25)); // 1.75 -> 1
    rep("E1_b_over100", 7, MemPool::<7>::floor_from_pct(250));
}

/// Che do lam day K: K=6, khong tra nhan -> P chiem het, R bi ep xuong san.
#[test]
fn h2_soft_floor_binds_when_full() {
    let mut p = MemPool::<6>::with_policy(2, 0, false).unwrap();
    // 4 mau hoc xong vao R
    for i in 0..4 { p.push(z(i)).unwrap(); p.on_label(i as u32, 0).unwrap(); }
    while let Some(c) = p.pop_ready() { p.promote_to_replay(c); }
    rep("H2_R_after_learn", 4, p.count_state(CellState::Replay));
    // Day P: 2 o trong roi thu hoi R den khi R = b = 2, sau do phai lay P
    for i in 0..6 { let _ = p.push(z(10 + i)); }
    rep("H2_R_at_floor", 2, p.count_state(CellState::Replay));
    rep("H2_floor_blocks", 2u32, p.floor_blocks);
    rep("H2_peak_r", 4u32, p.peak_r);
}

#[test]
fn h3_hard_split_caps() {
    let mut p = MemPool::<6>::with_policy(2, 4, true).unwrap();
    for i in 0..4 { p.push(z(i)).unwrap(); p.on_label(i as u32, 1).unwrap(); }
    // Q day 4 -> push thu 5 khong co cho (P+Q = K-b = 4 deu la Q)
    rep("H3_push5_rejected", true, p.push(z(4)).is_err());
    rep("H3_push_full_count", 1u32, p.push_full);
    rep("H3_q_full_push", 4, p.count_state(CellState::Ready));
    while let Some(c) = p.pop_ready() { p.promote_to_replay(c); }
    rep("H3_R_le_b", 2, p.count_state(CellState::Replay));
    rep("H3_reclaimR_journal", true, p.drop_journal().iter().any(|e| e.1 == EvictReason::ReclaimR));
}

#[test]
fn h4_q_cap_drop_logged() {
    let mut p = MemPool::<10>::with_policy(0, 2, false).unwrap();
    for i in 0..3 { p.push(z(i)).unwrap(); }
    rep("H4_l0", Ok(()), p.on_label(0, 0));
    rep("H4_l1", Ok(()), p.on_label(1, 1));
    rep("H4_l2_qfull", Err(LabelError::QFull), p.on_label(2, 2));
    rep("H4_matched", 3u32, p.matched);
    rep("H4_q_drops", 1u32, p.q_drops);
    rep("H4_journal", vec![(2u32, EvictReason::QFull)], p.drop_journal().to_vec());
    rep("H4_cell_freed", 0, p.count_state(CellState::Pending));
}

/// 9 nhan ve cung buoc, ngan sach 4: so sanh hai lich (giong mo phong de cuong).
#[test]
fn h5_schedules_with_budget() {
    let q = Quant::identity();
    let mut res = Vec::new();
    for sched in [LearnSched::Interleaved, LearnSched::QFirst] {
        let mut p = MemPool::<32>::with_policy(0, 9, false).unwrap();
        let mut h = LinearHead::<3>::zeros();
        let mut l = Learner::new(cfg(sched, 4), 32);
        let mut rnd = 7u32;
        // Moi san 2 mau trong R de co mau on
        for i in 0..2 { p.push(z(i)).unwrap(); p.on_label(i as u32, 0).unwrap(); }
        l.step(&mut p, &mut h, &q, &mut rnd, &mut |_, _| {});
        for i in 2..11 { p.push(z(i as i8)).unwrap(); }
        for i in 2..11 { p.on_label(i, 1).unwrap(); }
        let mut steps = 0;
        let mut log: Vec<(u32, LearnEvent, u32)> = Vec::new();
        while p.count_state(CellState::Ready) > 0 && steps < 20 {
            steps += 1;
            l.step(&mut p, &mut h, &q, &mut rnd, &mut |e, id| log.push((steps, e, id)));
        }
        let firsts_step1 = log.iter().filter(|e| e.0 == 1 && e.1 == LearnEvent::First).count();
        res.push((steps, firsts_step1, l.firsts, l.credits));
        println!("[TEST][Policy][H5_{:?}] steps_to_drain_Q={} firsts_step1={} firsts={} replays={} credits_left={} deferred={} budget_stops={}",
            sched, steps, firsts_step1, l.firsts, l.replays, l.credits, l.deferred, l.budget_stops);
    }
    // Xen ke: 2 hoc dau/buoc -> 5 buoc; uu tien Q: 4 hoc dau/buoc -> 3 buoc
    rep("H5_inter_steps", 5, res[0].0);
    rep("H5_qfirst_steps", 3, res[1].0);
    rep("H5_qfirst_more_firsts_step1", 4, res[1].1);
    rep("H5_same_total_firsts", res[0].2, res[1].2);
}

#[test]
fn e2_policy_guards() {
    rep("E2_b_gt_K", true, MemPool::<4>::with_policy(5, 0, false).is_none());
    rep("E2_hard_C_gt_K_minus_b", true, MemPool::<10>::with_policy(5, 6, true).is_none());
    rep("E2_qcap0_means_K", 10, MemPool::<10>::with_policy(0, 0, false).unwrap().q_cap());
}

/// R chi co dung ID vua on -> khong co mau du dieu kien, quyen duoc giu.
#[test]
fn e3_credit_kept_when_no_eligible() {
    let q = Quant::identity();
    let mut p = MemPool::<8>::with_policy(0, 0, false).unwrap();
    let mut h = LinearHead::<3>::zeros();
    let mut l = Learner::new(cfg(LearnSched::Interleaved, 0), 8);
    let mut rnd = 1u32;
    p.push(z(1)).unwrap();
    p.on_label(0, 2).unwrap();
    l.step(&mut p, &mut h, &q, &mut rnd, &mut |_, _| {});
    // Lan 1: R = {0} nhung 0 chua tung on -> on duoc
    rep("E3_first_replay", 1u32, l.replays);
    p.push(z(2)).unwrap();
    p.on_label(1, 2).unwrap();
    l.step(&mut p, &mut h, &q, &mut rnd, &mut |_, _| {});
    // R = {0,1}, 0 vua on -> chi con 1 du dieu kien
    rep("E3_second_replay", 2u32, l.replays);
    // Bo dat lai: R chi con ID vua on
    let mut p2 = MemPool::<4>::with_policy(0, 0, false).unwrap();
    p2.push(z(1)).unwrap(); p2.on_label(0, 0).unwrap();
    let c = p2.pop_ready().unwrap(); p2.promote_to_replay(c);
    let mut r2 = 3u32;
    rep("E3_draw_once", true, p2.replay_draw_elig(&mut r2, false).is_some());
    rep("E3_draw_only_last", true, p2.replay_draw_elig(&mut r2, false).is_none());
}

/// Rust va asm chon cung chuoi mau tren R lon.
#[test]
fn e4_elig_rust_vs_asm_same() {
    let mut a = MemPool::<64>::with_policy(0, 0, false).unwrap();
    for i in 0..40 { a.push(z(i)).unwrap(); a.on_label(i as u32, (i % 3) as u8).unwrap(); }
    while let Some(c) = a.pop_ready() { a.promote_to_replay(c); }
    let mut b = MemPool::<64>::with_policy(0, 0, false).unwrap();
    for i in 0..40 { b.push(z(i)).unwrap(); b.on_label(i as u32, (i % 3) as u8).unwrap(); }
    while let Some(c) = b.pop_ready() { b.promote_to_replay(c); }
    let (mut ra, mut rb) = (42u32, 42u32);
    let mut same = true;
    for _ in 0..500 {
        let x = a.replay_draw_elig(&mut ra, false).map(|c| c.id);
        let y = b.replay_draw_elig(&mut rb, true).map(|c| c.id);
        if x != y { same = false; }
    }
    rep("E4_rust_eq_asm_500", true, same);
}

#[test]
fn x1_duplicate_label_no_second_first_learn() {
    let q = Quant::identity();
    let mut p = MemPool::<8>::with_policy(0, 0, false).unwrap();
    let mut h = LinearHead::<3>::zeros();
    let mut l = Learner::new(cfg(LearnSched::Interleaved, 0), 8);
    let mut rnd = 5u32;
    p.push(z(1)).unwrap();
    p.on_label(0, 1).unwrap();
    rep("X1_dup_before_learn", Err(LabelError::AlreadyLabeled), p.on_label(0, 1));
    l.step(&mut p, &mut h, &q, &mut rnd, &mut |_, _| {});
    rep("X1_dup_after_learn", Err(LabelError::AlreadyLearned), p.on_label(0, 1));
    l.step(&mut p, &mut h, &q, &mut rnd, &mut |_, _| {});
    rep("X1_firsts_once", 1u32, l.firsts);
    rep("X1_dup_count", 2u32, p.dup_labels);
}

#[test]
fn x2_hard_b0_keeps_no_replay() {
    let mut p = MemPool::<4>::with_policy(0, 0, true).unwrap();
    p.push(z(1)).unwrap();
    p.on_label(0, 0).unwrap();
    let c = p.pop_ready().unwrap();
    rep("X2_promote_false", false, p.promote_to_replay(c));
    rep("X2_R_zero", 0, p.count_state(CellState::Replay));
    rep("X2_unknown_label", Err(LabelError::EvictedMiss), p.on_label(99, 0));
}

#[test]
fn x3_frozen_no_weight_change() {
    let q = Quant::identity();
    let mut p = MemPool::<4>::with_policy(0, 0, false).unwrap();
    let mut h = LinearHead::<3>::zeros();
    let mut c = cfg(LearnSched::QFirst, 0);
    c.frozen = true;
    let mut l = Learner::new(c, 4);
    let mut rnd = 9u32;
    p.push(z(3)).unwrap();
    p.on_label(0, 2).unwrap();
    l.step(&mut p, &mut h, &q, &mut rnd, &mut |_, _| {});
    rep("X3_frozen_fnv_eq_zero", LinearHead::<3>::zeros().fnv32(), h.fnv32());
    rep("X3_frozen_still_counts_first", 1u32, l.firsts);
}
