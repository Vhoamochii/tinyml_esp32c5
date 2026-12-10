//! T5 (de cuong M6): lich hoc dung chung PC va ESP32-C5.
//!
//! Hai lich, cung quy tac quyen on (de cuong phuong phap muc 3):
//! - Moi lan hoc dau tao 1 quyen on; quyen giu toi da `credit_cap` (= K).
//! - Xen ke (Interleaved): sau moi lan hoc dau, on 1 mau neu con quyen.
//! - Uu tien Q (QFirst): hoc het Q truoc, chi on khi Q rong.
//! - Neu R chua co mau du dieu kien, giu quyen cho lan sau (khong mat).
//! Ngan sach `budget` = so lan SGD toi da moi buoc (hoc dau + on), 0 = khong gioi han;
//! het ngan sach thi dung cap viec, mau con lai cho buoc sau.
//!
//! Ghi chu thuat toan: tach lich hoc khoi vong lap firmware de PC va bo chay
//! CUNG mot ham -> chung minh parity bang ma kiem tra thay vi doi chieu tay.
//! Su kien theo ID duoc day qua closure `ev` (khong alloc, hop no_std).

use crate::head_linear::{LinearHead, Quant};
use crate::mem_pool::MemPool;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LearnSched { Interleaved, QFirst }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LearnEvent { First, Replay }

#[derive(Clone, Copy, Debug)]
pub struct LearnCfg {
    pub sched: LearnSched,
    pub replay_on: bool,  // false: doi chung tat hoc lai (R van chiem o)
    pub frozen: bool,     // true: doi chung giu nguyen trong so, khong SGD
    pub budget: u32,      // so SGD toi da moi buoc; 0 = khong gioi han
    pub lr: f32,
    pub use_asm: bool,    // Case 3: chon mau on bang hop ngu RISC-V
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StepOut {
    pub firsts: u32,
    pub replays: u32,
}

pub struct Learner {
    pub cfg: LearnCfg,
    pub credits: u32,
    pub credit_cap: u32,
    pub firsts: u32,
    pub replays: u32,
    pub deferred: u32,       // quyen on sinh ra nhung khong dung duoc trong cung buoc
    pub budget_stops: u32,   // so buoc dung vi het ngan sach khi van con viec
    der_alpha: f32,          // T10 vong 2: > 0 bat DER++ (luu logit, on co chung cat)
}

impl Learner {
    pub const fn new(cfg: LearnCfg, credit_cap: u32) -> Self {
        Self { cfg, credits: 0, credit_cap, firsts: 0, replays: 0, deferred: 0, budget_stops: 0, der_alpha: 0.0 }
    }

    /// T10 vong 2: bat chung cat logit (DER++). alpha <= 0 hoac khong huu han -> tat.
    pub fn set_der(&mut self, alpha: f32) {
        self.der_alpha = if alpha.is_finite() && alpha > 0.0 { alpha } else { 0.0 };
    }

    #[inline(always)]
    fn room(&self, used: u32) -> bool {
        self.cfg.budget == 0 || used < self.cfg.budget
    }

    fn earn(&mut self) {
        if self.cfg.replay_on && self.credits < self.credit_cap { self.credits += 1; }
    }

    /// Mot lan on: tieu 1 quyen neu co mau du dieu kien. Tra true neu da on.
    fn try_replay<const K: usize>(
        &mut self, pool: &mut MemPool<K>, head: &mut LinearHead<3>, q: &Quant, rnd: &mut u32,
        ev: &mut dyn FnMut(LearnEvent, u32),
    ) -> bool {
        if !self.cfg.replay_on || self.credits == 0 { return false; }
        match pool.replay_draw_elig(rnd, self.cfg.use_asm) {
            Some(rc) => {
                if !self.cfg.frozen {
                    if self.der_alpha > 0.0 {
                        head.sgd_step_distill(rc.z, q, rc.label.max(0) as u8, self.cfg.lr, self.der_alpha, rc.logit);
                    } else {
                        head.sgd_step(rc.z, q, rc.label.max(0) as u8, self.cfg.lr);
                    }
                }
                self.credits -= 1;
                self.replays += 1;
                ev(LearnEvent::Replay, rc.id);
                true
            }
            None => false,
        }
    }

    /// Phuc vu mot buoc: hoc dau tu Q (FIFO theo tuoi) va on theo lich.
    pub fn step<const K: usize>(
        &mut self, pool: &mut MemPool<K>, head: &mut LinearHead<3>, q: &Quant, rnd: &mut u32,
        ev: &mut dyn FnMut(LearnEvent, u32),
    ) -> StepOut {
        let mut out = StepOut::default();
        let mut used = 0u32;
        let mut earned = 0u32;
        while self.room(used) {
            let mut c = match pool.pop_ready() { Some(c) => c, None => break };
            if !self.cfg.frozen {
                head.sgd_step(c.z, q, c.label.max(0) as u8, self.cfg.lr);
            }
            used += 1;
            out.firsts += 1;
            self.firsts += 1;
            ev(LearnEvent::First, c.id);
            if self.der_alpha > 0.0 {
                c.logit = head.scores(&LinearHead::<3>::dequant(c.z, q));
            }
            pool.promote_to_replay(c);
            let before = self.credits;
            self.earn();
            earned += self.credits - before;
            if self.cfg.sched == LearnSched::Interleaved && self.room(used) {
                if self.try_replay(pool, head, q, rnd, ev) {
                    used += 1;
                    out.replays += 1;
                }
            }
        }
        if self.cfg.sched == LearnSched::QFirst && pool.count_state(crate::mem_pool::CellState::Ready) == 0 {
            while self.room(used) {
                if !self.try_replay(pool, head, q, rnd, ev) { break; }
                used += 1;
                out.replays += 1;
            }
        }
        // Dem viec bi hoan: quyen moi sinh trong buoc nhung van con cuoi buoc
        let left_new = if self.credits < earned { self.credits } else { earned };
        self.deferred += left_new;
        let q_left = pool.count_state(crate::mem_pool::CellState::Ready);
        if !self.room(used) && (q_left > 0 || (self.cfg.replay_on && self.credits > 0)) {
            self.budget_stops += 1;
        }
        out
    }
}
