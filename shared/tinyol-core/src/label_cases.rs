//! T9 (de cuong M9): hai luot kiem tra ghep nhan dung chung PC va bo.
//!
//! Luot A (nhan trung): 10 ID qua hai epoch, moi nhan tre 2 buoc (Bang 3), gui
//! lai nhan cua ID 3 sau khi da hoc va nhan cua ID 8 lan hai khi con o Q. Ky vong: 10
//! hoc dau, moi ID dung mot lan, hai su kien trung duoc ghi va khong tao hoc dau.
//! Luot B (Q day): suc chua Q = 2, ngan sach 1 SGD/buoc, nhan ID 0-4 ve cung
//! buoc 5. Ky vong: ID 0,1 vao Q, ID 2,3,4 bi loai ly do QFull; du doan cua
//! moi ID van duoc ghi; ID 5-9 hoc binh thuong.
//!
//! Moi su kien day ra closure theo thu tu (buoc, so thu tu trong buoc) de bo in
//! ra UART, PC in ra terminal; hai log phai trung tung dong.

use crate::epoch_fixture::{EPOCH_FEATURES, EPOCH_LABELS};
use crate::head_linear::{LinearHead, Quant};
use crate::learner::{LearnCfg, LearnEvent, LearnSched, Learner};
use crate::mem_pool::{LabelError, MemPool};

pub const N_ID: usize = 10;
pub const K_CASE: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JKind { Predict, LabelOk, DupLabeled, DupLearned, DropQFull, Miss, DropPush, LearnFirst, LearnReplay }

impl JKind {
    pub fn name(&self) -> &'static str {
        match self {
            JKind::Predict => "predict",
            JKind::LabelOk => "label_ok",
            JKind::DupLabeled => "dup_labeled",
            JKind::DupLearned => "dup_learned",
            JKind::DropQFull => "drop_qfull",
            JKind::Miss => "miss_evicted",
            JKind::DropPush => "drop_pushfull",
            JKind::LearnFirst => "learn_first",
            JKind::LearnReplay => "learn_replay",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JEvent { pub step: u16, pub seq: u16, pub id: u16, pub kind: JKind, pub val: i16 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaseSummary { pub firsts: u32, pub dup: u32, pub q_drops: u32, pub matched: u32, pub head_fnv: u32 }

/// Nhan that cua 10 ID lay tu bo du lieu phep thu epoch (3 lop).
fn label_of(id: usize) -> u8 { EPOCH_LABELS[id % N_ID] }

/// Su kien nhan (buoc, ID). Luot A: tre 2 + hai nhan trung. Luot B: dot buoc 5.
fn events_a(out: &mut [(u16, u16); 16]) -> usize {
    let mut k = 0;
    let mut id = 0;
    while id < N_ID {
        out[k] = ((id + 2) as u16, id as u16);
        k += 1;
        id += 1;
    }
    out[k] = (7, 3); k += 1;   // ID 3 da hoc o buoc 5 -> dup_learned
    out[k] = (10, 8); k += 1;  // ID 8 lan hai cung buoc 10, con o Q -> dup_labeled
    k
}

fn events_b(out: &mut [(u16, u16); 16]) -> usize {
    let mut k = 0;
    let mut id = 0;
    while id < 5 { out[k] = (5, id as u16); k += 1; id += 1; }
    while id < N_ID { out[k] = ((id + 2) as u16, id as u16); k += 1; id += 1; }
    k
}

/// pass: 0 = luot A (nhan trung), 1 = luot B (Q day).
pub fn run_label_case(pass: u8, emit: &mut dyn FnMut(JEvent)) -> CaseSummary {
    let (q_cap, budget) = if pass == 0 { (K_CASE, 0) } else { (2, 1) };
    let mut ev = [(0u16, 0u16); 16];
    let n_ev = if pass == 0 { events_a(&mut ev) } else { events_b(&mut ev) };
    // Sap theo (buoc, ID) de nhieu nhan cung buoc xu ly ID tang dan
    let mut i = 1;
    while i < n_ev {
        let mut j = i;
        while j > 0 && ev[j - 1] > ev[j] { ev.swap(j - 1, j); j -= 1; }
        i += 1;
    }
    let mut pool = MemPool::<K_CASE>::with_policy(0, q_cap, false).unwrap_or(MemPool::new(0));
    let mut head = LinearHead::<3>::zeros();
    let q = Quant::identity();
    let cfg = LearnCfg { sched: LearnSched::Interleaved, replay_on: false, frozen: false, budget, lr: 0.1, use_asm: false };
    let mut l = Learner::new(cfg, K_CASE as u32);
    let mut rnd = 1u32;
    let mut e = 0usize;
    let last_step = 12u16;
    let mut step = 0u16;
    while step <= last_step {
        let mut seq = 0u16;
        if (step as usize) < N_ID {
            let id = step as usize;
            let z = EPOCH_FEATURES[id];
            let p = head.predict(z, &q);
            emit(JEvent { step, seq, id: id as u16, kind: JKind::Predict, val: p as i16 });
            seq += 1;
            if pool.push(z).is_err() {
                emit(JEvent { step, seq, id: id as u16, kind: JKind::DropPush, val: -1 });
                seq += 1;
            }
        }
        while e < n_ev && ev[e].0 == step {
            let id = ev[e].1;
            let lab = label_of(id as usize);
            let kind = match pool.on_label(id as u32, lab) {
                Ok(()) => JKind::LabelOk,
                Err(LabelError::AlreadyLabeled) => JKind::DupLabeled,
                Err(LabelError::AlreadyLearned) => JKind::DupLearned,
                Err(LabelError::QFull) => JKind::DropQFull,
                Err(_) => JKind::Miss,
            };
            emit(JEvent { step, seq, id, kind, val: lab as i16 });
            seq += 1;
            e += 1;
        }
        let mut cb = |k: LearnEvent, id: u32| {
            let kind = if k == LearnEvent::First { JKind::LearnFirst } else { JKind::LearnReplay };
            emit(JEvent { step, seq, id: id as u16, kind, val: -1 });
            seq += 1;
        };
        l.step(&mut pool, &mut head, &q, &mut rnd, &mut cb);
        step += 1;
    }
    CaseSummary { firsts: l.firsts, dup: pool.dup_labels, q_drops: pool.q_drops, matched: pool.matched, head_fnv: head.fnv32() }
}
