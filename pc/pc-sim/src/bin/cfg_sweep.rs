//! T1/T5: quet cau hinh tren 3 o chon cau hinh bang ban Rust tham chieu (protocol_v2).
//!
//! Dung: cargo run --release --bin cfg_sweep -- t1 [csv]   (quet r + doi chung)
//!       cargo run --release --bin cfg_sweep -- t5 <r_pct> [csv]   (so hai lich hoc)
//! Mac dinh csv = fixtures_val/features_val.csv. Ghi results/t1_*.csv hoac t5_*.csv.
//!
//! Co dinh theo de cuong: cung W0, lr, kieu luu INT8, suc chua Q, ngan sach moi buoc,
//! 5 hat giong, hai lich tra nhan (rai, dot). Moi luot bat dau bo nho rong.

use tinyol_core::head_mlp::MlpHead;
use tinyol_core::head_linear::Head as _;
use pc_sim::head_linear::LinearHead;
use pc_sim::protocol_v2::{run_v2, LabelSched, V2Cfg, V2Result};
use pc_sim::stream_runner::{load_csv, load_quant, Row};
use pc_sim::head_linear::Quant;
use std::fmt::Write as _;
use tinyol_core::learner::{LearnCfg, LearnSched};
use tinyol_core::mem_pool::MemPool;

const SEEDS: [u32; 5] = [42, 43, 44, 45, 46];
const LR: f32 = 0.05;
const Q_CAP: usize = 20;
const BUDGET: u32 = 4;
const DER_ALPHA: f32 = 0.5; // T10 vong 2: co dinh trong dang ky truoc, khong chinh
const W0: &str = "../../fw/fw-esp32c5/data/head_w0.bin";

#[derive(Clone, Copy)]
struct Variant { name: &'static str, r_pct: u32, hard: bool, replay: bool, frozen: bool, sched: LearnSched, q_cap: usize, budget: u32 }

fn lcfg(v: &Variant) -> LearnCfg {
    LearnCfg { sched: v.sched, replay_on: v.replay, frozen: v.frozen, budget: v.budget, lr: LR, use_asm: false }
}

fn run_k<const K: usize>(rows: &[Row], q: &Quant, w0: &LinearHead<3>, v: &Variant, lab: LabelSched, seed: u32) -> Option<V2Result> {
    let b = MemPool::<K>::floor_from_pct(v.r_pct);
    let qc = v.q_cap.min(K);
    if v.hard && qc > K - b { return None; } // de cuong: C <= K - b, bo qua neu vi pham
    let cfg = V2Cfg { b, q_cap: qc, hard: v.hard, learn: lcfg(v), lab, seed, reservoir: false, der_alpha: 0.0, dual_stm: 0 };
    Some(run_v2::<K, _>(rows, q, w0, &cfg, None))
}

fn run_dyn(k: usize, rows: &[Row], q: &Quant, w0: &LinearHead<3>, v: &Variant, lab: LabelSched, seed: u32) -> Option<V2Result> {
    match k {
        100 => run_k::<100>(rows, q, w0, v, lab, seed),
        48 => run_k::<48>(rows, q, w0, v, lab, seed),
        24 => run_k::<24>(rows, q, w0, v, lab, seed),
        16 => run_k::<16>(rows, q, w0, v, lab, seed),
        12 => run_k::<12>(rows, q, w0, v, lab, seed),
        _ => panic!("K {k} chua duoc khoi tao trong run_dyn"),
    }
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    if v.is_empty() { return (0.0, 0.0); }
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let var = if v.len() > 1 { v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64 } else { 0.0 };
    (m, var.sqrt())
}

struct Agg { k: usize, v: Variant, sched: &'static str, ba: (f64, f64), fg: (f64, f64), runs: Vec<V2Result> }

fn sweep(rows: &[Row], q: &Quant, w0: &LinearHead<3>, ks: &[usize], vars: &[Variant], tag: &str) -> Vec<Agg> {
    let mut runs_csv = String::from("K,variant,r_pct,b,hard,replay,frozen,learn_sched,q_cap,budget,label_sched,seed,ba_new,ba_before,ba_after,ba_after2,forget,match_pct,firsts,tail_firsts,replays,deferred,credits_left,budget_stops,miss,q_drops,push_full,reclaim_p,reclaim_r,floor_blocks,peak_p,peak_q,peak_r,q_left_end,wait_p50,wait_p95,r_old_c0,r_old_c1,r_old_c2,pred_fnv,head_fnv\n");
    let mut out = Vec::new();
    for &k in ks {
        for v in vars {
            for (lab, sname) in [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")] {
                let mut rs = Vec::new();
                for &s in SEEDS.iter() {
                    let r = match run_dyn(k, rows, q, w0, v, lab, s) { Some(r) => r, None => continue };
                    assert!(r.ba_after == r.ba_after2, "cham lap hai lan phai trung");
                    let b = (v.r_pct as usize * k) / 100;
                    let _ = writeln!(runs_csv, "{},{},{},{},{},{},{},{:?},{},{},{},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:08x},{:08x}",
                        k, v.name, v.r_pct, b, v.hard, v.replay, v.frozen, v.sched, v.q_cap.min(k), v.budget, sname, s,
                        r.ba_new, r.ba_before, r.ba_after, r.ba_after2, r.forget, r.match_pct, r.firsts, r.tail_firsts, r.replays,
                        r.deferred, r.credits_left, r.budget_stops, r.miss, r.q_drops, r.push_full, r.reclaim_p, r.reclaim_r,
                        r.floor_blocks, r.peak_p, r.peak_q, r.peak_r, r.q_left_end, r.wait_p50, r.wait_p95,
                        r.r_old_at_switch[0], r.r_old_at_switch[1], r.r_old_at_switch[2], r.pred_fnv, r.head_fnv);
                    rs.push(r);
                }
                if rs.is_empty() {
                    println!("[{tag}][SKIP] K={k} {} {sname}: vi pham C <= K-b", v.name);
                    continue;
                }
                let ba = mean_sd(&rs.iter().map(|r| r.ba_new).collect::<Vec<_>>());
                let fg = mean_sd(&rs.iter().map(|r| r.forget).collect::<Vec<_>>());
                let r0 = &rs[0];
                println!("[{tag}][AGG] K={k:3} {:<14} r={:2}% b={:2} {sname} ba_new={:.2}+-{:.2} forget={:.2}+-{:.2} match={:.2} firsts={} q_drops={} miss={} floor_blocks={} reclaimR={} reclaimP={} peakP/Q/R={}/{}/{} wait_p95={} R_old@switch={:?}",
                    v.name, v.r_pct, (v.r_pct as usize * k) / 100, ba.0, ba.1, fg.0, fg.1, r0.match_pct, r0.firsts, r0.q_drops, r0.miss,
                    r0.floor_blocks, r0.reclaim_r, r0.reclaim_p, r0.peak_p, r0.peak_q, r0.peak_r, r0.wait_p95, r0.r_old_at_switch);
                out.push(Agg { k, v: *v, sched: sname, ba, fg, runs: rs });
            }
        }
    }
    std::fs::create_dir_all("results").unwrap();
    std::fs::write(format!("results/{}_runs.csv", tag.to_lowercase()), runs_csv).unwrap();
    out
}

/// Quy tac chon (de cuong muc 5): giu muc r co quen <= quen tai r=0 o CA HAI lich;
/// chon BA moi trung binh hai lich cao nhat; hoa (lam tron 0.01) -> quen thap hon -> r nho hon.
fn select(aggs: &[Agg], k: usize, hard: bool, tag: &str) {
    let fam: Vec<&Agg> = aggs.iter().filter(|a| a.k == k && a.v.hard == hard && a.v.replay && !a.v.frozen).collect();
    let fam_name = if hard { "chia_cung" } else { "san_mem" };
    let get = |r: u32, s: &str| fam.iter().find(|a| a.v.r_pct == r && a.sched == s).map(|a| (a.ba.0, a.fg.0));
    let base_soft = |s: &str| aggs.iter().find(|a| a.k == k && !a.v.hard && a.v.replay && !a.v.frozen && a.v.r_pct == 0 && a.sched == s).map(|a| a.fg.0);
    let mut cand: Vec<(u32, f64, f64, bool)> = Vec::new();
    for r in [0u32, 25, 50] {
        let (Some(a), Some(b)) = (get(r, "roi"), get(r, "dot")) else { continue };
        let (Some(f0r), Some(f0d)) = (base_soft("roi"), base_soft("dot")) else { continue };
        let ok = a.1 <= f0r + 1e-9 && b.1 <= f0d + 1e-9;
        let ba = (a.0 + b.0) / 2.0;
        let fg = (a.1 + b.1) / 2.0;
        println!("[{tag}][RULE] K={k} {fam_name} r={r}% ba_mean2={ba:.2} forget_mean2={fg:.2} quen<=moc_r0(roi {:.2}/dot {:.2})={}", f0r, f0d, ok);
        if ok { cand.push((r, (ba * 100.0).round() / 100.0, (fg * 100.0).round() / 100.0, ok)); }
    }
    cand.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap().then(x.2.partial_cmp(&y.2).unwrap()).then(x.0.cmp(&y.0)));
    match cand.first() {
        Some(c) => println!("[{tag}][SELECT] K={k} {fam_name} chon r={}% (ba_mean2={:.2}, forget_mean2={:.2})", c.0, c.1, c.2),
        None => println!("[{tag}][SELECT] K={k} {fam_name} khong muc nao dat quy tac"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("t1");
    let (csv, r_sel) = match mode {
        "expect" | "v3" | "v3mlp" | "v4" | "rsens" | "quant" => (args.get(2).cloned().unwrap_or("fixtures_val/features_val.csv".into()), 0),
        "t5" => (args.get(3).cloned().unwrap_or("fixtures_val/features_val.csv".into()),
                 args.get(2).and_then(|s| s.parse::<u32>().ok()).expect("t5 can r_pct")),
        _ => (args.get(2).cloned().unwrap_or("fixtures_val/features_val.csv".into()), 0),
    };
    let rows = load_csv(&csv);
    let q = load_quant("fixtures/feature_scales.csv");
    // T10: W0_PATH de doi W0 theo fold; RESERVOIR=1 cho expect cua firmware v3
    let w0_path = std::env::var("W0_PATH").unwrap_or_else(|_| W0.to_string());
    let res_on = std::env::var("RESERVOIR").map(|v| v == "1").unwrap_or(false);
    let der_a: f32 = std::env::var("DER_ALPHA").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let w0b = std::fs::read(&w0_path).expect("thieu W0 (T3 hoac fold)");
    let w0 = LinearHead::<3>::from_le_bytes(&w0b).expect("W0 hong");
    println!("[CFG][START] mode={mode} csv={csv} rows={} w0_fnv={:08x} lr={LR} q_cap={Q_CAP} budget={BUDGET} seeds={:?}",
        rows.len(), w0.fnv32(), SEEDS);
    let s_inter = LearnSched::Interleaved;
    match mode {
        "t1" => {
            let mk = |name, r_pct, hard, replay, frozen| Variant { name, r_pct, hard, replay, frozen, sched: s_inter, q_cap: Q_CAP, budget: BUDGET };
            let vars = [
                mk("san_mem", 0, false, true, false), mk("san_mem", 25, false, true, false), mk("san_mem", 50, false, true, false),
                mk("chia_cung", 25, true, true, false), mk("chia_cung", 50, true, true, false),
                mk("tat_hoc_lai", 0, false, false, false), mk("giu_nguyen", 0, false, false, true),
            ];
            let ks = [100usize, 48, 24, 16, 12];
            let aggs = sweep(&rows, &q, &w0, &ks, &vars, "T1");
            for &k in ks.iter() {
                select(&aggs, k, false, "T1");
                select(&aggs, k, true, "T1");
            }
            // Bang tom tat cho bao cao
            let mut t = String::from("K,variant,r_pct,b,label_sched,ba_new_mean,ba_new_sd,forget_mean,forget_sd,floor_blocks_seed42,reclaim_r_seed42,reclaim_p_seed42,peak_p,peak_q,peak_r\n");
            for a in &aggs {
                let r = &a.runs[0];
                let _ = writeln!(t, "{},{},{},{},{},{:.4},{:.4},{:.4},{:.4},{},{},{},{},{},{}", a.k, a.v.name, a.v.r_pct,
                    (a.v.r_pct as usize * a.k) / 100, a.sched, a.ba.0, a.ba.1, a.fg.0, a.fg.1, r.floor_blocks, r.reclaim_r, r.reclaim_p, r.peak_p, r.peak_q, r.peak_r);
            }
            std::fs::write("results/t1_summary.csv", t).unwrap();
        }
        "t5" => {
            let mk = |name, sched, q_cap| Variant { name, r_pct: r_sel, hard: false, replay: true, frozen: false, sched, q_cap, budget: BUDGET };
            let vars = [
                mk("xen_ke_Q20", LearnSched::Interleaved, Q_CAP), mk("uu_tien_Q_Q20", LearnSched::QFirst, Q_CAP),
                mk("xen_ke_Q6", LearnSched::Interleaved, 6), mk("uu_tien_Q_Q6", LearnSched::QFirst, 6),
            ];
            let aggs = sweep(&rows, &q, &w0, &[100], &vars, "T5");
            let mut t = String::from("variant,label_sched,ba_new_mean,ba_new_sd,forget_mean,forget_sd,match_pct,firsts_mean,q_drops_mean,replays_mean,credits_left_mean,deferred_mean,budget_stops_mean,wait_p50_mean,wait_p95_mean\n");
            for a in &aggs {
                let m = |f: &dyn Fn(&V2Result) -> f64| a.runs.iter().map(f).sum::<f64>() / a.runs.len() as f64;
                let _ = writeln!(t, "{},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.2},{:.2}", a.v.name, a.sched,
                    a.ba.0, a.ba.1, a.fg.0, a.fg.1, m(&|r| r.match_pct), m(&|r| r.firsts as f64), m(&|r| r.q_drops as f64),
                    m(&|r| r.replays as f64), m(&|r| r.credits_left as f64), m(&|r| r.deferred as f64), m(&|r| r.budget_stops as f64),
                    m(&|r| r.wait_p50 as f64), m(&|r| r.wait_p95 as f64));
                println!("[T5][TABLE] {:<14} {} ba={:.2}+-{:.2} forget={:.2}+-{:.2} firsts={:.0} q_drops={:.0} replays={:.0} credits_left={:.0} deferred={:.0} wait_p50={:.1} wait_p95={:.1}",
                    a.v.name, a.sched, a.ba.0, a.ba.1, a.fg.0, a.fg.1, m(&|r| r.firsts as f64), m(&|r| r.q_drops as f64),
                    m(&|r| r.replays as f64), m(&|r| r.credits_left as f64), m(&|r| r.deferred as f64), m(&|r| r.wait_p50 as f64), m(&|r| r.wait_p95 as f64));
            }
            std::fs::write("results/t5_summary.csv", t).unwrap();
        }
        "expect" => {
            // Gia tri ky vong cho firmware t7_case1/t7_case3 tren cung tap (cau hinh khoa T1/T5).
            // CHU Y: chi chay tren tap kiem thu trong luot T7 duy nhat (khoa truoc khi mo).
            for &seed in SEEDS.iter() {
                for (lab, sname) in [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")] {
                    let cfg = V2Cfg { b: 0, q_cap: Q_CAP, hard: false, lab, seed, reservoir: res_on, der_alpha: der_a, dual_stm: 0,
                        learn: LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: BUDGET, lr: LR, use_asm: false } };
                    // T10: HEAD=mlp16 -> W0 MLP16 tu MLP16_W0_PATH (firmware feature m4b)
                    // T10 vong 6: HEAD=q3 (Case 1/2, MlpQ3Packed) hoac q3i (Case 3/3r, MlpQ3i) tu cung W0 MLP16
                    let head = std::env::var("HEAD").unwrap_or_default();
                    let r = if head == "mlp16" || head == "q3" || head == "q3i" {
                        let m16 = MlpHead::<16>::from_le_bytes(&std::fs::read(std::env::var("MLP16_W0_PATH").expect("can MLP16_W0_PATH")).expect("doc W0"))
                            .expect("W0 MLP16 hong");
                        match head.as_str() {
                            "q3" => run_v2::<100, _>(&rows, &q, &tinyol_core::head_int::MlpQ3Packed::from_fp32(&m16), &cfg, None),
                            "q3i" => run_v2::<100, _>(&rows, &q, &tinyol_core::head_int::MlpQ3i::<16, false>::from_fp32(&m16), &cfg, None),
                            _ => run_v2::<100, _>(&rows, &q, &m16, &cfg, None),
                        }
                    } else { run_v2::<100, _>(&rows, &q, &w0, &cfg, None) };
                    println!("[EXPECT] seed={} sched={} ba_new={:.4} ba_truoc={:.4} ba_sau={:.4} forget={:.4} match={:.4} firsts={} tail_firsts={} replays={} q_drops={} miss={} wait_p50={} wait_p95={} pred_fnv={:08x} head_fnv={:08x}",
                        seed, sname, r.ba_new, r.ba_before, r.ba_after, r.forget, r.match_pct, r.firsts, r.tail_firsts, r.replays,
                        r.q_drops, r.miss, r.wait_p50, r.wait_p95, r.pred_fnv, r.head_fnv);
                }
            }
        }
        "v3" => {
            // T10: M0 (FIFO, v2) / M1 (reservoir) / tat hoc lai tren mot fold kiem dinh
            let fold = args.get(3).cloned().unwrap_or("?".into());
            for (meth, res, rep_on, da) in [("M0_fifo", false, true, 0.0f32), ("M1_reservoir", true, true, 0.0),
                                            ("M2_der", true, true, DER_ALPHA), ("tat_on", false, false, 0.0)] {
                for &seed in SEEDS.iter() {
                    for (lab, sname) in [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")] {
                        let cfg = V2Cfg { b: 0, q_cap: Q_CAP, hard: false, lab, seed, reservoir: res, der_alpha: da, dual_stm: 0,
                            learn: LearnCfg { sched: LearnSched::Interleaved, replay_on: rep_on, frozen: false, budget: BUDGET, lr: LR, use_asm: false } };
                        let r = run_v2::<100, _>(&rows, &q, &w0, &cfg, None);
                        println!("[V3] fold={} method={} seed={} sched={} ba_new={:.4} ba_truoc={:.4} ba_sau={:.4} forget={:.4} match={:.4} replays={} r_old={:?} pred_fnv={:08x} head_fnv={:08x}",
                            fold, meth, seed, sname, r.ba_new, r.ba_before, r.ba_after, r.forget, r.match_pct, r.replays,
                            r.r_old_at_switch, r.pred_fnv, r.head_fnv);
                    }
                }
            }
        }
        "v3mlp" => {
            // T10 vong 3: MLP 16-8-3 (M3a FIFO, M3b reservoir); W0 MLP tu MLP_W0_PATH
            let fold = args.get(3).cloned().unwrap_or("?".into());
            let mp = std::env::var("MLP_W0_PATH").expect("can MLP_W0_PATH");
            let m0 = MlpHead::<8>::from_le_bytes(&std::fs::read(&mp).expect("doc W0 MLP")).expect("W0 MLP hong");
            println!("[CFG][MLP] w0={mp} fnv={:08x}", m0.fnv32());
            for (meth, res) in [("M3a_mlp_fifo", false), ("M3b_mlp_res", true)] {
                for &seed in SEEDS.iter() {
                    for (lab, sname) in [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")] {
                        let cfg = V2Cfg { b: 0, q_cap: Q_CAP, hard: false, lab, seed, reservoir: res, der_alpha: 0.0, dual_stm: 0,
                            learn: LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: BUDGET, lr: LR, use_asm: false } };
                        let r = run_v2::<100, _>(&rows, &q, &m0, &cfg, None);
                        println!("[V3] fold={} method={} seed={} sched={} ba_new={:.4} ba_truoc={:.4} ba_sau={:.4} forget={:.4} match={:.4} replays={} r_old={:?} pred_fnv={:08x} head_fnv={:08x}",
                            fold, meth, seed, sname, r.ba_new, r.ba_before, r.ba_after, r.forget, r.match_pct, r.replays,
                            r.r_old_at_switch, r.pred_fnv, r.head_fnv);
                    }
                }
            }
        }
        "v4" => {
            // T10 vong 4: M4a MLP8 + bo nho hai tang (STM 40), M4b MLP16 + reservoir 80
            let fold = args.get(3).cloned().unwrap_or("?".into());
            let rd = |k: &str| std::fs::read(std::env::var(k).unwrap_or_else(|_| panic!("can {k}"))).expect("doc W0");
            let m8 = MlpHead::<8>::from_le_bytes(&rd("MLP_W0_PATH")).expect("W0 MLP8 hong");
            let m16 = MlpHead::<16>::from_le_bytes(&rd("MLP16_W0_PATH")).expect("W0 MLP16 hong");
            println!("[CFG][MLP] fnv8={:08x} fnv16={:08x}", m8.fnv32(), m16.fnv32());
            for meth in ["M4a_mlp8_dual", "M4b_mlp16_res"] {
                for &seed in SEEDS.iter() {
                    for (lab, sname) in [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")] {
                        let a = meth == "M4a_mlp8_dual";
                        let cfg = V2Cfg { b: 0, q_cap: Q_CAP, hard: false, lab, seed, reservoir: !a, der_alpha: 0.0,
                            dual_stm: if a { 40 } else { 0 },
                            learn: LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: BUDGET, lr: LR, use_asm: false } };
                        let r = if a { run_v2::<100, _>(&rows, &q, &m8, &cfg, None) } else { run_v2::<100, _>(&rows, &q, &m16, &cfg, None) };
                        println!("[V3] fold={} method={} seed={} sched={} ba_new={:.4} ba_truoc={:.4} ba_sau={:.4} forget={:.4} match={:.4} replays={} r_old={:?} pred_fnv={:08x} head_fnv={:08x}",
                            fold, meth, seed, sname, r.ba_new, r.ba_before, r.ba_after, r.forget, r.match_pct, r.replays,
                            r.r_old_at_switch, r.pred_fnv, r.head_fnv);
                    }
                }
            }
        }
        "rsens" => {
            // T10 muc 14: do nhay r voi chia cung cho M4b (MLP16 + reservoir); khong dung de chon
            let fold = args.get(3).cloned().unwrap_or("?".into());
            let m16 = MlpHead::<16>::from_le_bytes(&std::fs::read(std::env::var("MLP16_W0_PATH").expect("can MLP16_W0_PATH")).expect("doc W0"))
                .expect("W0 MLP16 hong");
            for (meth, r_pct, hard) in [("cung_r0", 0u32, true), ("cung_r25", 25, true), ("cung_r50", 50, true), ("mem_M4b", 0, false)] {
                let b = MemPool::<100>::floor_from_pct(r_pct);
                for &seed in SEEDS.iter() {
                    for (lab, sname) in [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")] {
                        let cfg = V2Cfg { b, q_cap: Q_CAP, hard, lab, seed, reservoir: !hard || b > 0, der_alpha: 0.0, dual_stm: 0,
                            learn: LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: BUDGET, lr: LR, use_asm: false } };
                        let r = run_v2::<100, _>(&rows, &q, &m16, &cfg, None);
                        println!("[RSENS] fold={} method={} r={} b={} seed={} sched={} ba_new={:.4} forget={:.4} ba_sau={:.4} match={:.4} replays={} floor_blocks={} reclaim_p={} miss={} peak_r={}",
                            fold, meth, r_pct, b, seed, sname, r.ba_new, r.forget, r.ba_after, r.match_pct, r.replays,
                            r.floor_blocks, r.reclaim_p, r.miss, r.peak_r);
                    }
                }
            }
        }
        "quant" => {
            // T10 vong 5 (muc 15): M4b voi head Q0 FP32 / Q1 FP16 / Q2 INT8+ban chinh / Q3 INT8 lam tron ngau nhien
            use tinyol_core::head_quant::{MlpF16, MlpI8Master, MlpI8Sr};
            let fold = args.get(3).cloned().unwrap_or("?".into());
            let m16 = MlpHead::<16>::from_le_bytes(&std::fs::read(std::env::var("MLP16_W0_PATH").expect("can MLP16_W0_PATH")).expect("doc W0"))
                .expect("W0 MLP16 hong");
            let (f16, i8m, i8s) = (MlpF16::from_fp32(m16), MlpI8Master::from_fp32(m16), MlpI8Sr::from_fp32(m16));
            // T10 vong 6 (muc 16): QUANT_SET=int -> Q0, Q3 (chay lai), Q3p (luu i8 that), Q3i (lop 1 so nguyen)
            let (q3p, q3i) = (tinyol_core::head_int::MlpQ3Packed::from_fp32(&m16), tinyol_core::head_int::MlpQ3i::<16, false>::from_fp32(&m16));
            let set: &[&str] = if std::env::var("QUANT_SET").map(|v| v == "int").unwrap_or(false) {
                &["Q0_fp32", "Q3_i8_sr", "Q3p_packed", "Q3i_int"] } else { &["Q0_fp32", "Q1_fp16", "Q2_i8_master", "Q3_i8_sr"] };
            for &meth in set {
                for &seed in SEEDS.iter() {
                    for (lab, sname) in [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")] {
                        let cfg = V2Cfg { b: 0, q_cap: Q_CAP, hard: false, lab, seed, reservoir: true, der_alpha: 0.0, dual_stm: 0,
                            learn: LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: BUDGET, lr: LR, use_asm: false } };
                        let r = match meth {
                            "Q0_fp32" => run_v2::<100, _>(&rows, &q, &m16, &cfg, None),
                            "Q1_fp16" => run_v2::<100, _>(&rows, &q, &f16, &cfg, None),
                            "Q2_i8_master" => run_v2::<100, _>(&rows, &q, &i8m, &cfg, None),
                            "Q3p_packed" => run_v2::<100, _>(&rows, &q, &q3p, &cfg, None),
                            "Q3i_int" => run_v2::<100, _>(&rows, &q, &q3i, &cfg, None),
                            _ => run_v2::<100, _>(&rows, &q, &i8s, &cfg, None),
                        };
                        let finite = r.ba_new.is_finite() && r.forget.is_finite();
                        println!("[QUANT] fold={} method={} seed={} sched={} ba_new={:.4} forget={:.4} ba_truoc={:.4} ba_sau={:.4} match={:.4} head_fnv={:08x} sat={} huu_han={}",
                            fold, meth, seed, sname, r.ba_new, r.forget, r.ba_before, r.ba_after, r.match_pct, r.head_fnv, r.head_diag, finite);
                    }
                }
            }
        }
        _ => { eprintln!("[CFG][ERROR] mode phai la t1, t5, expect, v3, v3mlp, v4, rsens hoac quant"); std::process::exit(2); }
    }
    println!("[CFG][DONE] mode={mode}");
}
