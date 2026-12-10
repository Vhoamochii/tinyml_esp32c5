//! Vung nho chung P/Q/R theo Bang 2 de cuong, co san r va thu ho co thu tu.
//! Co nhat ky ly do bo mau (drop_journal) de chan doan.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CellState { Free, Pending, Ready, Replay }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DropReason { PoolFull }

/// Ly do mat mau, ghi kem ID vao nhat ky (de cuong muc 3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EvictReason { ReclaimR, ReclaimP, PushFull, PromoteNoSlot, QFull, ResReject, ResReplace }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LabelError { NotFound, AlreadyLabeled, AlreadyLearned, EvictedMiss, QFull }

#[derive(Clone, Copy)]
pub struct Cell {
    pub id: u32,
    pub label: i16,          // -1: chua co nhan
    pub z: [i8; 16],
    pub state: CellState,
    pub age: u64,            // thoi diem gan vao o gan nhat
    pub logit: [f32; 3],     // T10 vong 2 (DER++): logit luu sau lan hoc dau; 0 khi khong dung
    pub tier: u8,            // T10 vong 4: 0 = ngan han (STM) / thuong, 1 = dai han (LTM)
}

const EMPTY: Cell = Cell { id: 0, label: -1, z: [0; 16], state: CellState::Free, age: 0, logit: [0.0; 3], tier: 0 };

pub struct MemPool<const K: usize> {
    cells: [Cell; K],
    r_floor: usize,          // r: so mau R toi thieu duoc bao ve
    clock: u64,
    next_id: u32,
    pub pushed: u32,
    pub matched: u32,
    pub miss_labels: u32,    // nhan ve sau khi o bi thu hoi (ghep truot)
    pub learned_first: u32,
    pub replay_learns: u32,
    pub recovered_p: u32,
    pub recovered_r: u32,
    pub dup_labels: u32,
    last_replayed: u32,      // ID vua hoc luot lien truoc (bo qua khi quay so)
    // Nhat ky (ID, ly do) — giu 64 su kien dau, dem tong bang drop_total.
    // Khong alloc, phu hop no_std; kich thuoc Cell khong doi nen ram_proxy giu nguyen.
    drop_log: [(u32, EvictReason); 64],
    drop_len: usize,
    drop_total: u32,
    // T1/T5/T9: chinh sach va bo dem tham do. new() dat gia tri trung hanh vi cu
    // (q_cap = K, sàn mem) nen cac oracle cu giu nguyen bit-for-bit.
    q_cap: usize,            // suc chua Q; Q day -> loai ID, giai phong o
    hard: bool,              // chia cung: R <= b, P+Q <= K-b, khong muon o
    pub floor_blocks: u32,   // so lan thu hoi muon lay R nhung R <= b (san co tac dung)
    pub q_drops: u32,        // so mau da ghep nhung bi loai vi Q day
    pub push_full: u32,      // so lan push bi tu choi (het o cho P)
    pub peak_p: u32,
    pub peak_q: u32,
    pub peak_r: u32,
    // T10 (v3): R kieu reservoir (Vitter Algorithm R). res_cap = 0 -> tat (hanh vi v2).
    res_cap: usize,          // suc chua R = K - q_cap
    res_rng: u32,            // xorshift32 rieng cua vung nho (PC va bo cung chuoi)
    pub r_seen: u32,         // so mau da hoc dau va duoc de nghi vao R
    pub res_rejects: u32,    // so mau khong duoc nhan vao R (xac suat res_cap / r_seen)
    stm_cap: usize,          // T10 vong 4: > 0 bat bo nho hai tang (STM FIFO + LTM reservoir)
}

impl<const K: usize> MemPool<K> {
    pub const fn new(r_floor: usize) -> Self {
        Self {
            cells: [EMPTY; K], r_floor, clock: 0, next_id: 0,
            pushed: 0, matched: 0, miss_labels: 0, learned_first: 0,
            replay_learns: 0, recovered_p: 0, recovered_r: 0, dup_labels: 0,
            last_replayed: u32::MAX,
            drop_log: [(0, EvictReason::PushFull); 64], drop_len: 0, drop_total: 0,
            q_cap: K, hard: false, floor_blocks: 0, q_drops: 0, push_full: 0,
            peak_p: 0, peak_q: 0, peak_r: 0,
            res_cap: 0, res_rng: 0, r_seen: 0, res_rejects: 0, stm_cap: 0,
        }
    }

    /// T1: b = floor(r% * K / 100). Tinh bang so nguyen de PC va bo cho cung b.
    /// Edge case: r > 100 bi chan ve 100 (b = K).
    pub const fn floor_from_pct(r_pct: u32) -> usize {
        let r = if r_pct > 100 { 100 } else { r_pct as usize };
        (r * K) / 100
    }

    /// T1/T5: tao vung nho voi san b, suc chua Q va che do chia.
    /// q_cap = 0 hoac > K duoc chan ve K. Che do cung yeu cau q_cap <= K - b
    /// (de cuong: C <= K - b); vi pham -> tra None de tang tren bao loi.
    pub const fn with_policy(b: usize, q_cap: usize, hard: bool) -> Option<Self> {
        if b > K { return None; }
        let qc = if q_cap == 0 || q_cap > K { K } else { q_cap };
        if hard && qc > K - b { return None; }
        let mut s = Self::new(b);
        s.q_cap = qc;
        s.hard = hard;
        Some(s)
    }

    /// T10: bat reservoir cho R. Chi cho san mem va q_cap < K (can cho cho R);
    /// sai dieu kien -> false, khong doi trang thai. Hat 0 duoc doi de xorshift khong ket.
    pub fn set_reservoir(&mut self, seed: u32) -> bool {
        // T10 muc 14: chia cung -> R reservoir toi da b o (b = 0 -> tu choi, khong co R)
        if self.hard { if self.r_floor == 0 { return false; } self.res_cap = self.r_floor; }
        else if self.q_cap >= K { return false; }
        else { self.res_cap = K - self.q_cap; }
        self.res_rng = if seed == 0 { 0x9E37_79B9 } else { seed };
        true
    }
    pub fn reservoir_cap(&self) -> usize { self.res_cap }

    /// T10 vong 4: bo nho hai tang. R = STM (stm_cap o, FIFO) + LTM (K - q_cap - stm_cap o,
    /// reservoir tren cac mau roi STM). Sai dieu kien (chia cung, q_cap = K, stm_cap = 0
    /// hoac khong con o cho LTM) -> false, khong doi trang thai.
    pub fn set_dual(&mut self, seed: u32, stm_cap: usize) -> bool {
        if self.hard || self.q_cap >= K || stm_cap == 0 || stm_cap >= K - self.q_cap { return false; }
        self.stm_cap = stm_cap;
        self.res_cap = K - self.q_cap - stm_cap;
        self.res_rng = if seed == 0 { 0x9E37_79B9 } else { seed };
        true
    }
    pub fn count_tier(&self, tier: u8) -> usize {
        self.cells.iter().filter(|c| c.state == CellState::Replay && c.tier == tier).count()
    }

    pub fn q_cap(&self) -> usize { self.q_cap }
    pub fn is_hard(&self) -> bool { self.hard }

    fn note_drop(&mut self, id: u32, r: EvictReason) {
        self.drop_total += 1;
        if self.drop_len < 64 {
            self.drop_log[self.drop_len] = (id, r);
            self.drop_len += 1;
        }
    }

    /// 64 su kien bo mau dau tien theo dung thu tu; tong xem drop_total().
    pub fn drop_journal(&self) -> &[(u32, EvictReason)] { &self.drop_log[..self.drop_len] }
    pub fn drop_total(&self) -> u32 { self.drop_total }

    pub fn cell_size_bytes() -> usize { core::mem::size_of::<Cell>() }

    fn count(&self, st: CellState) -> usize {
        let mut n = 0;
        for c in self.cells.iter() {
            if c.state == st { n += 1; }
        }
        n
    }

    /// Thu tu thu ho (de cuong muc 3): o trong -> R cu nhat khi R > r -> P cho lau nhat.
    /// Q duoc bao ve, khong bao gio bi duoi.
    fn reclaim_one(&mut self) -> Option<usize> {
        let mut free: Option<usize> = None;
        let mut old_r: Option<usize> = None;
        let mut old_p: Option<usize> = None;
        let mut i = 0;
        while i < K {
            match self.cells[i].state {
                CellState::Free => { if free.is_none() { free = Some(i); } }
                CellState::Replay => {
                    if let Some(j) = old_r {
                        if self.cells[i].age < self.cells[j].age { old_r = Some(i); }
                    } else { old_r = Some(i); }
                }
                CellState::Pending => {
                    if let Some(j) = old_p {
                        if self.cells[i].age < self.cells[j].age { old_p = Some(i); }
                    } else { old_p = Some(i); }
                }
                CellState::Ready => {}
            }
            i += 1;
        }
        if self.hard { return self.reclaim_hard(free, old_p); }
        if let Some(j) = free { return Some(j); }
        if old_r.is_some() && self.count(CellState::Replay) <= self.r_floor {
            // San bao ve R co tac dung: phai lay P (hoac het o) thay vi R
            self.floor_blocks += 1;
        }
        if self.count(CellState::Replay) > self.r_floor {
            if let Some(j) = old_r {
                self.recovered_r += 1;
                self.note_drop(self.cells[j].id, EvictReason::ReclaimR);
                self.cells[j] = EMPTY;
                return Some(j);
            }
        }
        if let Some(j) = old_p {
            self.recovered_p += 1;
            self.note_drop(self.cells[j].id, EvictReason::ReclaimP);
            self.cells[j] = EMPTY;
            return Some(j);
        }
        None // chi con Q day -> PoolFull
    }

    /// Chia cung: vung P+Q toi da K-b o. Con cho trong vung -> o trong;
    /// het cho -> thay P cho lau nhat; chi con Q -> PoolFull. Khong bao gio lay R.
    fn reclaim_hard(&mut self, free: Option<usize>, old_p: Option<usize>) -> Option<usize> {
        let pq = self.count(CellState::Pending) + self.count(CellState::Ready);
        if pq < K - self.r_floor {
            if let Some(j) = free { return Some(j); }
        }
        if let Some(j) = old_p {
            self.recovered_p += 1;
            self.note_drop(self.cells[j].id, EvictReason::ReclaimP);
            self.cells[j] = EMPTY;
            return Some(j);
        }
        None
    }

    /// Cap nhat dinh P/Q/R (de cuong 4.3: anh chup bo nho). O(K), goi sau moi thay doi.
    fn note_peaks(&mut self) {
        let (p, q, r) = self.snapshot_pqr();
        if p as u32 > self.peak_p { self.peak_p = p as u32; }
        if q as u32 > self.peak_q { self.peak_q = q as u32; }
        if r as u32 > self.peak_r { self.peak_r = r as u32; }
    }

    pub fn push(&mut self, z: [i8; 16]) -> Result<u32, DropReason> {
        self.clock += 1;
        let id = self.next_id;
        let slot = match self.reclaim_one() {
            Some(j) => j,
            None => {
                self.note_drop(id, EvictReason::PushFull);
                self.push_full += 1;
                // ID van tang: ID luong khop thu tu phat tren PC du mau bi tu choi
                // (chi ap dung che do moi; che do cu giu next_id de oracle khong doi)
                if self.q_cap != K || self.hard { self.next_id += 1; }
                return Err(DropReason::PoolFull);
            }
        };
        self.cells[slot] = Cell { id, label: -1, z, state: CellState::Pending, age: self.clock, logit: [0.0; 3], tier: 0 };
        self.next_id += 1;
        self.pushed += 1;
        self.note_peaks();
        Ok(id)
    }

    pub fn on_label(&mut self, id: u32, label: u8) -> Result<(), LabelError> {
        let mut found: Option<usize> = None;
        let mut i = 0;
        while i < K {
            if self.cells[i].id == id && self.cells[i].state != CellState::Free {
                found = Some(i);
                break;
            }
            i += 1;
        }
        match found {
            None => {
                self.miss_labels += 1;
                Err(LabelError::EvictedMiss)
            }
            Some(j) => match self.cells[j].state {
                CellState::Pending => {
                    self.matched += 1;
                    if self.count(CellState::Ready) >= self.q_cap {
                        // Q day: nhan da ghep dung nhung mau bi loai truoc khi hoc
                        self.q_drops += 1;
                        self.note_drop(id, EvictReason::QFull);
                        self.cells[j] = EMPTY;
                        return Err(LabelError::QFull);
                    }
                    self.cells[j].label = label as i16;
                    self.cells[j].state = CellState::Ready;
                    self.note_peaks();
                    Ok(())
                }
                CellState::Ready => { self.dup_labels += 1; Err(LabelError::AlreadyLabeled) }
                CellState::Replay => { self.dup_labels += 1; Err(LabelError::AlreadyLearned) }
                CellState::Free => unreachable!(),
            },
        }
    }

    /// Lay mau co age nho nhat o Q (FIFO that, khong theo vi tri vong).
    pub fn pop_ready(&mut self) -> Option<Cell> {
        let mut best: Option<usize> = None;
        let mut i = 0;
        while i < K {
            if self.cells[i].state == CellState::Ready {
                if let Some(j) = best {
                    if self.cells[i].age < self.cells[j].age { best = Some(i); }
                } else { best = Some(i); }
            }
            i += 1;
        }
        let j = best?;
        let c = self.cells[j];
        self.cells[j] = EMPTY;
        self.learned_first += 1;
        Some(c)
    }

    /// Sau lan hoc dau: chuyen o sang R. Khong con o trong -> mat lan hoc lai, van tinh da hoc dau.
    pub fn promote_to_replay(&mut self, c: Cell) -> bool {
        self.clock += 1;
        if self.stm_cap > 0 { return self.promote_dual(c); }
        if self.res_cap > 0 { return self.promote_reservoir(c); }
        if self.hard { return self.promote_hard(c); }
        let mut i = 0;
        while i < K {
            if self.cells[i].state == CellState::Free {
                self.cells[i] = Cell { state: CellState::Replay, age: self.clock, ..c };
                return true;
            }
            i += 1;
        }
        self.note_drop(c.id, EvictReason::PromoteNoSlot);
        false
    }

    /// T10 vong 4: STM day -> mau STM cu nhat duoc de nghi vao LTM theo Algorithm R
    /// (n = so mau da roi STM); bi tu choi thi bo. Sau do mau moi vao o trong o STM.
    fn promote_dual(&mut self, c: Cell) -> bool {
        if self.count_tier(0) >= self.stm_cap {
            let mut o = usize::MAX;
            for i in 0..K {
                let x = &self.cells[i];
                if x.state == CellState::Replay && x.tier == 0 && (o == usize::MAX || x.age < self.cells[o].age) { o = i; }
            }
            self.r_seen += 1;
            if self.count_tier(1) < self.res_cap {
                self.cells[o].tier = 1;
            } else {
                let mut x = self.res_rng;
                x ^= x << 13; x ^= x >> 17; x ^= x << 5;
                self.res_rng = x;
                let j = (x % self.r_seen) as usize;
                if j < self.res_cap {
                    let t = (0..K).filter(|&i| self.cells[i].state == CellState::Replay && self.cells[i].tier == 1).nth(j).unwrap();
                    self.note_drop(self.cells[t].id, EvictReason::ResReplace);
                    self.cells[t] = EMPTY;
                    self.cells[o].tier = 1;
                } else {
                    self.res_rejects += 1;
                    self.note_drop(self.cells[o].id, EvictReason::ResReject);
                    self.cells[o] = EMPTY;
                }
            }
        }
        for i in 0..K {
            if self.cells[i].state == CellState::Free {
                self.cells[i] = Cell { state: CellState::Replay, age: self.clock, tier: 0, ..c };
                return true;
            }
        }
        self.note_drop(c.id, EvictReason::PromoteNoSlot);
        false
    }

    /// T10: Algorithm R. R chua day -> vao o trong; day -> j = rnd % r_seen,
    /// j < res_cap thi thay o R thu j (theo chi so o), nguoc lai bo mau.
    fn promote_reservoir(&mut self, c: Cell) -> bool {
        self.r_seen += 1;
        let n_r = self.count(CellState::Replay);
        let (want, slot) = if n_r < self.res_cap { (CellState::Free, 0) } else {
            let mut x = self.res_rng;
            x ^= x << 13; x ^= x >> 17; x ^= x << 5;
            self.res_rng = x;
            let j = (x % self.r_seen) as usize;
            if j >= self.res_cap {
                self.res_rejects += 1;
                self.note_drop(c.id, EvictReason::ResReject);
                return false;
            }
            (CellState::Replay, j)
        };
        let (mut i, mut k) = (0, 0);
        while i < K {
            if self.cells[i].state == want {
                if k == slot {
                    if want == CellState::Replay { self.note_drop(self.cells[i].id, EvictReason::ResReplace); }
                    self.cells[i] = Cell { state: CellState::Replay, age: self.clock, ..c };
                    return true;
                }
                k += 1;
            }
            i += 1;
        }
        self.note_drop(c.id, EvictReason::PromoteNoSlot);
        false
    }

    /// Chia cung: R toi da b o. R day -> thay mau R cu nhat (FIFO); b = 0 -> khong giu.
    fn promote_hard(&mut self, c: Cell) -> bool {
        if self.r_floor == 0 {
            self.note_drop(c.id, EvictReason::PromoteNoSlot);
            return false;
        }
        let mut free: Option<usize> = None;
        let mut old_r: Option<usize> = None;
        let mut n_r = 0usize;
        let mut i = 0;
        while i < K {
            match self.cells[i].state {
                CellState::Free => { if free.is_none() { free = Some(i); } }
                CellState::Replay => {
                    n_r += 1;
                    if let Some(j) = old_r {
                        if self.cells[i].age < self.cells[j].age { old_r = Some(i); }
                    } else { old_r = Some(i); }
                }
                _ => {}
            }
            i += 1;
        }
        let slot = if n_r < self.r_floor { free } else {
            old_r.map(|j| {
                self.recovered_r += 1;
                self.note_drop(self.cells[j].id, EvictReason::ReclaimR);
                j
            })
        };
        match slot {
            Some(j) => {
                self.cells[j] = Cell { state: CellState::Replay, age: self.clock, ..c };
                self.note_peaks();
                true
            }
            None => { self.note_drop(c.id, EvictReason::PromoteNoSlot); false }
        }
    }

    /// Quay so deu trong R, bo qua ID vua hoc luot lien truoc (de cuong muc 5).
    pub fn replay_draw(&mut self, rnd: &mut u32) -> Option<Cell> {
        let n = self.count(CellState::Replay);
        if n == 0 { return None; }
        let mut k = *rnd;
        k ^= k << 13; k ^= k >> 17; k ^= k << 5;
        *rnd = k;
        let pick = (k as usize) % n;
        let mut seen = 0usize;
        let mut i = 0;
        while i < K {
            if self.cells[i].state == CellState::Replay {
                if seen == pick && self.cells[i].id != self.last_replayed {
                    self.replay_learns += 1;
                    self.last_replayed = self.cells[i].id;
                    return Some(self.cells[i]);
                }
                seen += 1;
            }
            i += 1;
        }
        None
    }

    pub fn replay_draw_asm(&mut self, rnd: &mut u32) -> Option<Cell> {
        let n = self.count(CellState::Replay);
        if n == 0 { return None; }
        let pick = crate::asm_replay::asm_select_index(n as u32, rnd) as usize;
        let mut seen = 0usize;
        let mut i = 0;
        while i < K {
            if self.cells[i].state == CellState::Replay {
                if seen == pick && self.cells[i].id != self.last_replayed {
                    self.replay_learns += 1;
                    self.last_replayed = self.cells[i].id;
                    return Some(self.cells[i]);
                }
                seen += 1;
            }
            i += 1;
        }
        None
    }
}

impl<const K: usize> MemPool<K> {
    /// T5: chon deu trong cac mau DU DIEU KIEN o R (bo ID vua on o luot lien truoc
    /// ra khoi tap ung vien, de cuong muc 5). Khac replay_draw cu: ban cu co the
    /// tra None khi trung ID vua on (mat luot); ban nay chi tra None khi tap rong,
    /// nen quyen on duoc giu lai cho lan sau. use_asm: dung asm_select_index (Case 3),
    /// cho cung chuoi so voi ban Rust (xorshift32 + remu) nen ket qua trung bit.
    pub fn replay_draw_elig(&mut self, rnd: &mut u32, use_asm: bool) -> Option<Cell> {
        let mut n = 0u32;
        let mut has_last = false;
        let mut i = 0;
        while i < K {
            if self.cells[i].state == CellState::Replay {
                n += 1;
                if self.cells[i].id == self.last_replayed { has_last = true; }
            }
            i += 1;
        }
        let e = n - if has_last { 1 } else { 0 };
        if e == 0 { return None; }
        let pick = if use_asm {
            crate::asm_replay::asm_select_index(e, rnd)
        } else {
            let mut k = *rnd;
            k ^= k << 13; k ^= k >> 17; k ^= k << 5;
            *rnd = k;
            k % e
        };
        let mut seen = 0u32;
        i = 0;
        while i < K {
            let c = self.cells[i];
            if c.state == CellState::Replay && c.id != self.last_replayed {
                if seen == pick {
                    self.replay_learns += 1;
                    self.last_replayed = c.id;
                    return Some(c);
                }
                seen += 1;
            }
            i += 1;
        }
        None
    }

    /// Doc chi doc: duyet moi o dang giu mau (bo qua o trong).
    /// Dung cho nhat ky P-Q-R, chan doan va test; khong doi trang thai.
    pub fn for_each_cell(&self, mut f: impl FnMut(&Cell)) {
        for c in self.cells.iter() {
            if c.state != CellState::Free { f(c); }
        }
    }
    /// So o theo trang thai (P/Q/R); cong khai de chup anh bo nho theo de cuong 4.3.
    pub fn count_state(&self, st: CellState) -> usize { self.count(st) }
    /// Anh chup (P, Q, R) tai thoi diem goi.
    pub fn snapshot_pqr(&self) -> (usize, usize, usize) {
        (self.count(CellState::Pending), self.count(CellState::Ready), self.count(CellState::Replay))
    }
    /// Nguong bao ve mau cu hien tai.
    pub fn r_floor(&self) -> usize { self.r_floor }
}
