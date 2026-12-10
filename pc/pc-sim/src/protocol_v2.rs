//! Giao thuc v2 (T1/T5/T9/T7): ban Rust tham chieu cho firmware Case 1/3.
//!
//! Moi buoc (de cuong phuong phap muc 2): du doan -> push P -> nhan den han theo
//! ID tang dan -> Learner.step (lich + ngan sach). Ban ghi N15 17-20 la tap cham
//! quen, nam ngoai luong va ngoai P/Q/R. BA cu "truoc" chup ngay truoc cua so N09
//! dau tien; "sau" chup o buoc phat cuoi, TRUOC khi xa not Q (de cuong muc 4);
//! phan hoc them luc xa hang bao rieng (tail_firsts).
//!
//! Parity PC-bo: pred_fnv (FNV-1a tren day lop du doan theo ID) va head_fnv
//! (bit FP32 cua W,b tai moc "sau") phai trung voi log cua bo.

use crate::head_linear::{Head, Quant};
use crate::mem_pool::{CellState, MemPool};
use crate::stream_runner::{RollingBa, Row, SUSTAIN_W};
use tinyol_core::learner::{LearnCfg, LearnEvent, Learner};

pub const MAX_DELAY: usize = 8;

/// Lich tra nhan: rai/dot theo nhom 9 (luong chinh) hoac tre co dinh d buoc (phep thu 10 ID).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelSched { Spread, Burst, Fixed(usize) }

impl LabelSched {
    pub fn max_delay(&self) -> usize {
        match self { LabelSched::Fixed(d) => *d, _ => MAX_DELAY }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct V2Cfg {
    pub b: usize,
    pub q_cap: usize,
    pub hard: bool,
    pub learn: LearnCfg,
    pub lab: LabelSched,
    pub seed: u32,
    pub reservoir: bool,   // T10 (v3): R kieu reservoir; false = v2 (FIFO)
    pub der_alpha: f32,    // T10 vong 2: > 0 bat chung cat logit DER++; 0 = tat
    pub dual_stm: usize,   // T10 vong 4: > 0 bat bo nho hai tang voi STM = dual_stm o; 0 = tat
}

#[derive(Clone, Debug, Default)]
pub struct V2Result {
    pub ba_new: f64,
    pub ba_before: f64,
    pub ba_after: f64,
    pub ba_after2: f64,
    pub forget: f64,
    pub match_pct: f64,
    pub n_stream: usize,
    pub n_reserve: usize,
    pub firsts: u32,
    pub tail_firsts: u32,
    pub replays: u32,
    pub deferred: u32,
    pub credits_left: u32,
    pub budget_stops: u32,
    pub miss: u32,
    pub q_drops: u32,
    pub push_full: u32,
    pub reclaim_p: u32,
    pub reclaim_r: u32,
    pub floor_blocks: u32,
    pub peak_p: u32,
    pub peak_q: u32,
    pub peak_r: u32,
    pub q_left_end: usize,
    pub wait_p50: u64,
    pub wait_p95: u64,
    pub pred_fnv: u32,
    pub head_fnv: u32,
    /// T10 vong 5: Head::diag() cua head cuoi luong (Q3: so lan kep +-127)
    pub head_diag: u32,
    pub per_bearing: Vec<(String, u8, u32, u32)>,
    pub r_old_at_switch: [u32; 3], // so o R chua mau N15 theo lop tai buoc doi toc do
    /// Hang muc B: tap cham quen truoc/sau doi toc do - ma tran nham lan [that][du doan] va (o, lop, dung, tong)
    pub conf_before: [[u32; 3]; 3],
    pub conf_after: [[u32; 3]; 3],
    pub pb_before: Vec<(String, u8, u32, u32)>,
    pub pb_after: Vec<(String, u8, u32, u32)>,
    /// Hang muc B: (so mau N09 da den, so o R con mau N15) moi TRACE_EVERY mau N09
    pub r_old_trace: Vec<(u32, u32)>,
    /// D16: so mau N09 den khi BA cua so truot ROLL_W lan dau >= ba_before; ben vung = SUSTAIN_W cua so lien tiep
    pub recovery_first: Option<usize>,
    pub recovery_sus: Option<usize>,
}

pub const TRACE_EVERY: usize = 250;

/// Hang muc B: chi tiet tap cham quen theo o va ma tran nham lan (khong doi trang thai head).
fn reserve_detail<Hd: Head>(reserve: &[&Row], names: &[String], head: &Hd, q: &Quant)
    -> (Vec<(String, u8, u32, u32)>, [[u32; 3]; 3]) {
    let mut v: Vec<(String, u8, u32, u32)> = names.iter().map(|n| (n.clone(), 0, 0, 0)).collect();
    let mut cm = [[0u32; 3]; 3];
    for r in reserve {
        let bi = names.iter().position(|n| *n == r.bearing).unwrap();
        let p = head.predict(r.z, q);
        v[bi].1 = r.cls;
        v[bi].3 += 1;
        if p == r.cls { v[bi].2 += 1; }
        if (r.cls as usize) < 3 && (p as usize) < 3 { cm[r.cls as usize][p as usize] += 1; }
    }
    (v, cm)
}

/// Buoc nhan ve cua ID (de cuong muc 5): nhom 9, vi tri j; rai tre j, dot tre 8-j.
#[inline]
pub fn arrive(id: usize, lab: LabelSched) -> usize {
    let j = id % 9;
    match lab {
        LabelSched::Spread => id + j,
        LabelSched::Burst => id + 8 - j,
        LabelSched::Fixed(d) => id + d,
    }
}

pub fn fnv_byte(h: u32, b: u8) -> u32 { (h ^ b as u32).wrapping_mul(0x0100_0193) }

pub fn is_reserve(r: &Row) -> bool { r.cond == "N15_M07_F10" && r.record >= 17 }

/// BA: recall tung o -> trung binh trong lop -> trung binh deu cac lop co mat.
pub fn ba_bearing(ok_tot: &[(u8, u32, u32)]) -> f64 {
    let mut s = [0f64; 3];
    let mut n = [0u32; 3];
    for &(c, ok, tot) in ok_tot {
        if tot > 0 && (c as usize) < 3 {
            s[c as usize] += ok as f64 / tot as f64;
            n[c as usize] += 1;
        }
    }
    let mut acc = 0.0;
    let mut k = 0;
    for c in 0..3 {
        if n[c] > 0 { acc += s[c] / n[c] as f64; k += 1; }
    }
    if k > 0 { 100.0 * acc / k as f64 } else { 0.0 }
}

fn eval_reserve<Hd: Head>(reserve: &[&Row], names: &[String], head: &Hd, q: &Quant) -> f64 {
    let mut v: Vec<(u8, u32, u32)> = names.iter().map(|_| (0u8, 0, 0)).collect();
    for r in reserve {
        let bi = names.iter().position(|n| *n == r.bearing).unwrap();
        v[bi].0 = r.cls;
        v[bi].2 += 1;
        if head.predict(r.z, q) == r.cls { v[bi].1 += 1; }
    }
    ba_bearing(&v)
}

fn pct(v: &mut Vec<u64>, p: usize) -> u64 {
    // Phan tu thu ceil(p*n/100) (1-based) cua day da sap (de cuong muc 4)
    if v.is_empty() { return 0; }
    v.sort_unstable();
    let k = (p * v.len() + 99) / 100;
    v[k.max(1) - 1]
}

/// Su kien theo ID cho nhat ky T9: (buoc, ID, loai, gia tri).
pub type Journal = Vec<(usize, u32, &'static str, i32)>;

pub fn run_v2<const K: usize, Hd: Head>(
    rows: &[Row], q: &Quant, w0: &Hd, cfg: &V2Cfg, mut journal: Option<&mut Journal>,
) -> V2Result {
    let reserve: Vec<&Row> = rows.iter().filter(|r| is_reserve(r)).collect();
    let stream: Vec<&Row> = rows.iter().filter(|r| !is_reserve(r)).collect();
    let mut names: Vec<String> = Vec::new();
    for r in rows { if !names.contains(&r.bearing) { names.push(r.bearing.clone()); } }

    let mut pool = MemPool::<K>::with_policy(cfg.b, cfg.q_cap, cfg.hard)
        .expect("cau hinh vung nho khong hop le (b > K hoac C > K-b)");
    // Hat rieng cho reservoir: tach khoi chuoi quay so hoc lai (cung cong thuc tren bo)
    if cfg.reservoir { assert!(pool.set_reservoir(cfg.seed ^ 0xA5A5_5A5A), "reservoir can san mem va q_cap < K"); }
    if cfg.dual_stm > 0 { assert!(pool.set_dual(cfg.seed ^ 0xA5A5_5A5A, cfg.dual_stm), "bo nho hai tang: cau hinh sai"); }
    let mut head = w0.clone();
    let mut learner = Learner::new(cfg.learn, K as u32);
    learner.set_der(cfg.der_alpha);
    let mut rnd = if cfg.seed == 0 { 0x9E37_79B9 } else { cfg.seed };
    let n = stream.len();
    let mut res = V2Result { n_stream: n, n_reserve: reserve.len(), ..Default::default() };

    let mut pb: Vec<(u8, u32, u32)> = names.iter().map(|_| (0u8, 0, 0)).collect();
    let mut label_step = vec![usize::MAX; n];
    let mut waits: Vec<u64> = Vec::new();
    let mut pred_fnv: u32 = 0x811C_9DC5;
    let mut switched = false;
    let (mut roll, mut n09, mut consec) = (RollingBa::new(), 0usize, 0usize);

    let deliver = |pool: &mut MemPool<K>, s: usize, label_step: &mut Vec<usize>,
                       journal: &mut Option<&mut Journal>| {
        let lo = s.saturating_sub(cfg.lab.max_delay());
        for id in lo..=s {
            if id < n && arrive(id, cfg.lab) == s {
                let r = pool.on_label(id as u32, stream[id].cls);
                if r.is_ok() { label_step[id] = s; }
                if let Some(j) = journal.as_deref_mut() {
                    let tag = match r {
                        Ok(()) => "label_ok",
                        Err(e) => match e {
                            tinyol_core::mem_pool::LabelError::QFull => "drop_qfull",
                            tinyol_core::mem_pool::LabelError::EvictedMiss => "miss_evicted",
                            tinyol_core::mem_pool::LabelError::AlreadyLabeled => "dup_labeled",
                            tinyol_core::mem_pool::LabelError::AlreadyLearned => "dup_learned",
                            tinyol_core::mem_pool::LabelError::NotFound => "not_found",
                        },
                    };
                    j.push((s, id as u32, tag, stream[id].cls as i32));
                }
            }
        }
    };

    for (step, row) in stream.iter().enumerate() {
        if row.cond == "N09_M07_F10" && !switched {
            switched = true;
            res.ba_before = eval_reserve(&reserve, &names, &head.clone(), q);
            (res.pb_before, res.conf_before) = reserve_detail(&reserve, &names, &head, q);
            pool.for_each_cell(|c| {
                if c.state == CellState::Replay && (c.id as usize) < n
                    && stream[c.id as usize].cond == "N15_M07_F10" && (c.label as usize) < 3 {
                    res.r_old_at_switch[c.label as usize] += 1;
                }
            });
        }
        let pred = head.predict(row.z, q);
        pred_fnv = fnv_byte(pred_fnv, pred);
        if let Some(j) = journal.as_deref_mut() { j.push((step, step as u32, "predict", pred as i32)); }
        if row.cond == "N09_M07_F10" {
            let bi = names.iter().position(|x| *x == row.bearing).unwrap();
            pb[bi].0 = row.cls;
            pb[bi].2 += 1;
            if pred == row.cls { pb[bi].1 += 1; }
            // Hang muc B: dem R con mau N15 (truoc push) va D16 phuc hoi theo cua so truot
            if n09 % TRACE_EVERY == 0 {
                let mut c = 0u32;
                pool.for_each_cell(|x| if x.state == CellState::Replay && (x.id as usize) < n
                    && stream[x.id as usize].cond == "N15_M07_F10" { c += 1; });
                res.r_old_trace.push((n09 as u32, c));
            }
            n09 += 1;
            roll.push(row.cls, pred == row.cls);
            if let Some(b) = roll.ba().filter(|_| roll.is_full()) {
                if b >= res.ba_before {
                    consec += 1;
                    res.recovery_first.get_or_insert(n09);
                    if consec >= SUSTAIN_W && res.recovery_sus.is_none() { res.recovery_sus = Some(n09); }
                } else { consec = 0; }
            }
        }
        if pool.push(row.z).is_err() {
            if let Some(j) = journal.as_deref_mut() { j.push((step, step as u32, "drop_pushfull", -1)); }
        }
        deliver(&mut pool, step, &mut label_step, &mut journal);
        let mut ev = |e: LearnEvent, id: u32| {
            if e == LearnEvent::First && (id as usize) < n && label_step[id as usize] != usize::MAX {
                waits.push((step - label_step[id as usize]) as u64);
            }
            if let Some(j) = journal.as_deref_mut() {
                j.push((step, id, if e == LearnEvent::First { "learn_first" } else { "learn_replay" }, -1));
            }
        };
        learner.step(&mut pool, &mut head, q, &mut rnd, &mut ev);
    }

    // Moc "sau": buoc phat cuoi, truoc khi xa not Q
    let snap = head.clone();
    res.ba_after = eval_reserve(&reserve, &names, &snap, q);
    res.ba_after2 = eval_reserve(&reserve, &names, &snap, q);
    (res.pb_after, res.conf_after) = reserve_detail(&reserve, &names, &snap, q);
    res.head_fnv = snap.fnv32();
    res.head_diag = snap.diag();
    res.forget = if switched { res.ba_before - res.ba_after } else { 0.0 };
    let firsts_stream = learner.firsts;

    // Xa hang: giao het nhan con cho, tiep tuc phuc vu Q (bao rieng)
    let mut s = n;
    let mut guard = 0;
    while s < n + cfg.lab.max_delay() + 1 || (pool.count_state(CellState::Ready) > 0 && guard < 10_000) {
        deliver(&mut pool, s, &mut label_step, &mut journal);
        let mut ev = |e: LearnEvent, id: u32| {
            if let Some(j) = journal.as_deref_mut() {
                j.push((s, id, if e == LearnEvent::First { "tail_first" } else { "tail_replay" }, -1));
            }
        };
        learner.step(&mut pool, &mut head, q, &mut rnd, &mut ev);
        s += 1;
        guard += 1;
    }

    res.ba_new = ba_bearing(&pb);
    res.per_bearing = names.iter().zip(pb.iter()).map(|(b, &(c, ok, tot))| (b.clone(), c, ok, tot)).collect();
    res.match_pct = if n > 0 { 100.0 * pool.matched as f64 / n as f64 } else { 0.0 };
    res.firsts = firsts_stream;
    res.tail_firsts = learner.firsts - firsts_stream;
    res.replays = learner.replays;
    res.deferred = learner.deferred;
    res.credits_left = learner.credits;
    res.budget_stops = learner.budget_stops;
    res.miss = pool.miss_labels;
    res.q_drops = pool.q_drops;
    res.push_full = pool.push_full;
    res.reclaim_p = pool.recovered_p;
    res.reclaim_r = pool.recovered_r;
    res.floor_blocks = pool.floor_blocks;
    res.peak_p = pool.peak_p;
    res.peak_q = pool.peak_q;
    res.peak_r = pool.peak_r;
    res.q_left_end = pool.count_state(CellState::Ready);
    res.wait_p50 = pct(&mut waits, 50);
    res.wait_p95 = pct(&mut waits, 95);
    res.pred_fnv = pred_fnv;
    res
}
