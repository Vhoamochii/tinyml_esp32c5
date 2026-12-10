//! Hang muc B (de cuong 1 muc 3.3; tai lieu 3 muc 4.2-4.3; tai lieu 4 muc 5; D16): phan tich tren PC.
//!
//! Dung:  cargo run --release --bin b_analysis -- detail      (4 fold V1/V2/V3/C)
//!        cargo run --release --bin b_analysis -- prule       (quy tac P = lambda * d, vung nho chiu ap luc)
//!        B_ALLOW_TEST=yes cargo run --release --bin b_analysis -- detail test
//!            (CHI sau t7b-lock, cung cau hinh khoa v3.0.0; mac dinh tu choi tap kiem thu)
//!
//! detail: M4b (MLP16 + R reservoir, san mem, K=100, Q=20, ngan sach 4, lr 0.05) voi head Q0 FP32 va Q3i
//!   (Case 3/3r), 5 hat giong x 2 lich nhan. Ghi results/b_{per_bearing,confusion,rtrace,recovery}[_test].csv.
//! prule: chia cung P+Q <= K-b voi P_muc = ceil(lambda * (d + 1)), lambda = so nhan yeu cau moi buoc (= 1),
//!   d = do tre nhan quan sat (P95 = 8, trung binh = 4); so voi san mem (M4b) o K = 100, 48, 24, 16.
//! Log prefix [B][...].

use pc_sim::head_linear::Quant;
use pc_sim::protocol_v2::{run_v2, LabelSched, V2Cfg, V2Result};
use pc_sim::stream_runner::{load_csv, load_quant, Row};
use std::fmt::Write as _;
use tinyol_core::head_int::{MlpQ3Packed, MlpQ3i};
use tinyol_core::head_linear::Head;
use tinyol_core::head_mlp::MlpHead;
use tinyol_core::learner::{LearnCfg, LearnSched};

const SEEDS: [u32; 5] = [42, 43, 44, 45, 46];
const SCHEDS: [(LabelSched, &str); 2] = [(LabelSched::Spread, "roi"), (LabelSched::Burst, "dot")];
const Q_CAP: usize = 20;

fn learn() -> LearnCfg {
    LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: 4, lr: 0.05, use_asm: false }
}

fn w0(path: &str) -> MlpHead<16> {
    MlpHead::<16>::from_le_bytes(&std::fs::read(path).unwrap_or_else(|_| panic!("[B][ERROR] thieu {path}")))
        .expect("[B][ERROR] W0 MLP16 hong")
}

/// Bo du lieu: (ten fold, csv, W0). Tap kiem thu chi khi duoc phep ro rang.
fn folds(test: bool) -> Vec<(&'static str, &'static str, &'static str)> {
    if test {
        if std::env::var("B_ALLOW_TEST").as_deref() != Ok("yes") {
            eprintln!("[B][STOP] tap kiem thu bi khoa: can B_ALLOW_TEST=yes (chi sau t7b-lock, cong bo D18)");
            std::process::exit(2);
        }
        return vec![("test", "fixtures/features_paderborn.csv", "fixtures_folds/C/mlp16_w0.bin")];
    }
    vec![("V1", "fixtures_folds/V1/features.csv", "fixtures_folds/V1/mlp16_w0.bin"),
         ("V2", "fixtures_folds/V2/features.csv", "fixtures_folds/V2/mlp16_w0.bin"),
         ("V3", "fixtures_folds/V3/features.csv", "fixtures_folds/V3/mlp16_w0.bin"),
         ("C", "fixtures_val/features_val.csv", "fixtures_folds/C/mlp16_w0.bin")]
}

#[derive(Default)]
struct Out { pb: String, cm: String, rt: String, rec: String }

fn emit(o: &mut Out, key: &str, r: &V2Result) {
    let n09 = r.per_bearing.iter().map(|x| x.3 as usize).sum::<usize>();
    for (phase, v) in [("moi_N09", &r.per_bearing), ("quen_truoc", &r.pb_before), ("quen_sau", &r.pb_after)] {
        for (b, c, ok, tot) in v.iter().filter(|x| x.3 > 0) {
            let _ = writeln!(o.pb, "{key},{phase},{b},{c},{ok},{tot},{:.4}", 100.0 * *ok as f64 / *tot as f64);
        }
    }
    for (phase, m) in [("truoc", &r.conf_before), ("sau", &r.conf_after)] {
        for t in 0..3 { for p in 0..3 { let _ = writeln!(o.cm, "{key},{phase},{t},{p},{}", m[t][p]); } }
    }
    for (s, c) in &r.r_old_trace { let _ = writeln!(o.rt, "{key},{s},{c}"); }
    let f = |x: Option<usize>| x.map(|v| v.to_string()).unwrap_or_else(|| "NA".into());
    let ro = r.r_old_at_switch; // ngan cach ';' de khong vo cot CSV
    let _ = writeln!(o.rec, "{key},{:.4},{:.4},{:.4},{:.4},{},{},{},{};{};{},{:08x}", r.ba_before, r.ba_after, r.forget, r.ba_new,
        f(r.recovery_first), f(r.recovery_sus), n09, ro[0], ro[1], ro[2], r.pred_fnv);
}

fn detail(test: bool, q: &Quant) {
    let mut o = Out::default();
    let hdr = "fold,head,seed,sched";
    o.pb = format!("{hdr},phase,bearing,cls,ok,tot,recall\n");
    o.cm = format!("{hdr},phase,true,pred,count\n");
    o.rt = format!("{hdr},n09_seen,r_old_n15\n");
    o.rec = format!("{hdr},ba_before,ba_after,forget,ba_new,recovery_first,recovery_sus,n09_total,r_old_at_switch,pred_fnv\n");
    for (fold, csv, wp) in folds(test) {
        let rows: Vec<Row> = load_csv(csv);
        let m16 = w0(wp);
        let (q3i, q3p) = (MlpQ3i::<16, false>::from_fp32(&m16), MlpQ3Packed::from_fp32(&m16));
        // Tap kiem thu: chi hai head da khoa v3.0.0 (Q3 Case 1/2, Q3i Case 3/3r); pred_fnv doi chieu expect T7b
        let heads: &[&str] = if test { &["Q3p_packed", "Q3i_int"] } else { &["Q0_fp32", "Q3i_int"] };
        for &head in heads {
            for &seed in SEEDS.iter() {
                for (lab, sname) in SCHEDS {
                    let cfg = V2Cfg { b: 0, q_cap: Q_CAP, hard: false, learn: learn(), lab, seed, reservoir: true, der_alpha: 0.0, dual_stm: 0 };
                    let r = match head {
                        "Q0_fp32" => run_v2::<100, _>(&rows, q, &m16, &cfg, None),
                        "Q3p_packed" => run_v2::<100, _>(&rows, q, &q3p, &cfg, None),
                        _ => run_v2::<100, _>(&rows, q, &q3i, &cfg, None),
                    };
                    println!("[B][DETAIL] fold={fold} head={head} seed={seed} sched={sname} ba_new={:.4} forget={:.4} phuc_hoi={:?}/{:?} r_old@doi={:?} pred_fnv={:08x}",
                        r.ba_new, r.forget, r.recovery_first, r.recovery_sus, r.r_old_at_switch, r.pred_fnv);
                    emit(&mut o, &format!("{fold},{head},{seed},{sname}"), &r);
                }
            }
        }
    }
    let sfx = if test { "_test" } else { "" };
    std::fs::create_dir_all("results").unwrap();
    for (name, body) in [("per_bearing", &o.pb), ("confusion", &o.cm), ("rtrace", &o.rt), ("recovery", &o.rec)] {
        let p = format!("results/b_{name}{sfx}.csv");
        std::fs::write(&p, body).unwrap();
        println!("[B][WRITE] {p} dong={}", body.lines().count() - 1);
    }
}

fn run_k<const K: usize, H: Head>(rows: &[Row], q: &Quant, h: &H, cfg: &V2Cfg) -> V2Result { run_v2::<K, _>(rows, q, h, cfg, None) }

fn prule(q: &Quant) {
    let mut t = String::from("fold,K,policy,p_target,b,q_cap,seed,sched,ba_new,forget,match,miss,q_drops,push_full,reclaim_p,floor_blocks,peak_p,peak_r\n");
    for (fold, csv, wp) in folds(false) {
        let rows: Vec<Row> = load_csv(csv);
        let h = MlpQ3i::<16, false>::from_fp32(&w0(wp));
        for k in [100usize, 48, 24, 16] {
            let qc = (k / 5).max(2);
            // (ten, P muc tieu): mem = M4b khong gioi han P; P95 = lambda*(8+1); TB = lambda*(4+1)
            for (pol, pt) in [("san_mem_M4b", 0usize), ("P_lambda_d95", 9), ("P_lambda_dtb", 5)] {
                let (hard, b) = if pt == 0 { (false, 0) } else { (true, k - pt - qc) };
                for &seed in SEEDS.iter() {
                    for (lab, sname) in SCHEDS {
                        let cfg = V2Cfg { b, q_cap: qc, hard, learn: learn(), lab, seed, reservoir: true, der_alpha: 0.0, dual_stm: 0 };
                        let r = match k { 100 => run_k::<100, _>(&rows, q, &h, &cfg), 48 => run_k::<48, _>(&rows, q, &h, &cfg),
                                          24 => run_k::<24, _>(&rows, q, &h, &cfg), _ => run_k::<16, _>(&rows, q, &h, &cfg) };
                        let _ = writeln!(t, "{fold},{k},{pol},{pt},{b},{qc},{seed},{sname},{:.4},{:.4},{:.4},{},{},{},{},{},{},{}", r.ba_new, r.forget,
                            r.match_pct, r.miss, r.q_drops, r.push_full, r.reclaim_p, r.floor_blocks, r.peak_p, r.peak_r);
                    }
                }
                println!("[B][PRULE] fold={fold} K={k} {pol} P_muc={pt} b={b} q_cap={qc} xong");
            }
        }
    }
    std::fs::write("results/b_prule.csv", &t).unwrap();
    println!("[B][WRITE] results/b_prule.csv dong={}", t.lines().count() - 1);
}

/// T10 muc 17: A0 (M4b Q3i) va A1 (bo z0 mean, z12 rms/mean khi tien huan luyen va khi chay luong), 4 fold.
fn dcablate(q: &Quant) {
    let mut t = String::from("fold,variant,seed,sched,ba_new,forget,ba_before,ba_after,pred_fnv\n");
    for (fold, csv, wp) in folds(false) {
        let rows: Vec<Row> = load_csv(csv);
        let rows_dc: Vec<Row> = rows.iter().map(|r| {
            let mut z = r.z;
            z[0] = 0;
            z[12] = 0;
            Row { bearing: r.bearing.clone(), cls: r.cls, cond: r.cond.clone(), record: r.record, win: r.win, z }
        }).collect();
        let wdc = wp.replace("fixtures_folds/", "fixtures_folds_dc/");
        for (var, rr, w) in [("A0_day_du", &rows, wp.to_string()), ("A1_bo_DC", &rows_dc, wdc)] {
            let h = MlpQ3i::<16, false>::from_fp32(&w0(&w));
            for &seed in SEEDS.iter() {
                for (lab, sname) in SCHEDS {
                    let cfg = V2Cfg { b: 0, q_cap: Q_CAP, hard: false, learn: learn(), lab, seed, reservoir: true, der_alpha: 0.0, dual_stm: 0 };
                    let r = run_v2::<100, _>(rr, q, &h, &cfg, None);
                    println!("[B][DC] fold={fold} variant={var} seed={seed} sched={sname} ba_new={:.4} forget={:.4} pred_fnv={:08x}", r.ba_new, r.forget, r.pred_fnv);
                    let _ = writeln!(t, "{fold},{var},{seed},{sname},{:.4},{:.4},{:.4},{:.4},{:08x}", r.ba_new, r.forget, r.ba_before, r.ba_after, r.pred_fnv);
                }
            }
        }
    }
    std::fs::write("results/b_dcablate.csv", &t).unwrap();
    println!("[B][WRITE] results/b_dcablate.csv dong={}", t.lines().count() - 1);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let q = load_quant("fixtures/feature_scales.csv");
    match a.get(1).map(|s| s.as_str()) {
        Some("detail") => detail(a.get(2).map(|s| s == "test").unwrap_or(false), &q),
        Some("prule") => prule(&q),
        Some("dcablate") => dcablate(&q),
        _ => { eprintln!("[B][ERROR] mode: detail [test] | prule"); std::process::exit(2); }
    }
    println!("[B][DONE]");
}
