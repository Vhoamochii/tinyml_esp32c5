//! Bo gia Case 1 tren host: noi dung giao thuc dong lenh cua firmware t7_case1
//! qua stdin/stdout, dung chung tinyol-core. Muc dich: kiem thu doc lap script
//! pc/pc_case1_v2.py (khong can phan cung) va doi chieu pred_fnv/head_fnv voi
//! ban tham chieu protocol_v2 truoc khi cam bo.
//! Dung: case1_board_sim <csv_cham_quen>  (CSV dac trung, chi lay dong N15 rec>=17)

use pc_sim::head_linear::{LinearHead, Quant};
use pc_sim::protocol_v2::{ba_bearing, fnv_byte, is_reserve};
use pc_sim::stream_runner::load_csv;
use std::io::{BufRead, Write};
use tinyol_core::learner::{LearnCfg, LearnEvent, LearnSched, Learner};
use tinyol_core::mem_pool::{CellState, MemPool};

const K: usize = 100;
const RING: usize = 256;

fn ints(s: &str) -> Vec<i64> { s.split_whitespace().skip(1).filter_map(|t| t.parse().ok()).collect() }

fn main() {
    let csv = std::env::args().nth(1).unwrap_or("fixtures_val/features_val.csv".into());
    let rows = load_csv(&csv);
    let reserve: Vec<_> = rows.iter().filter(|r| is_reserve(r)).collect();
    let mut names: Vec<String> = Vec::new();
    for r in &rows { if !names.contains(&r.bearing) { names.push(r.bearing.clone()); } }
    let mut q = Quant::identity();
    for s in q.scale.iter_mut() { *s = 4.0f32 / 127.0f32; }
    let w0 = LinearHead::<3>::from_le_bytes(&std::fs::read("../../fw/fw-esp32c5/data/head_w0.bin").unwrap()).unwrap();
    let eval = |h: &LinearHead<3>| {
        let mut v: Vec<(u8, u32, u32)> = names.iter().map(|_| (0, 0, 0)).collect();
        for r in &reserve {
            let bi = names.iter().position(|x| *x == r.bearing).unwrap();
            v[bi].0 = r.cls;
            v[bi].2 += 1;
            if h.predict(r.z, &q) == r.cls { v[bi].1 += 1; }
        }
        ba_bearing(&v)
    };
    let lcfg = LearnCfg { sched: LearnSched::Interleaved, replay_on: true, frozen: false, budget: 4, lr: 0.05, use_asm: false };
    let mut pool = MemPool::<K>::with_policy(0, 20, false).unwrap();
    let mut head = w0.snapshot();
    let mut l = Learner::new(lcfg, K as u32);
    let (mut rnd, mut seed, mut step) = (42u32, 42u32, 0u32);
    let (mut ba_b, mut ba_a, mut hf, mut f_s, mut pf) = (0.0, 0.0, 0u32, 0u32, 0x811C_9DC5u32);
    let mut switched = false;
    let mut ring = [0u32; RING];
    let mut waits: Vec<u64> = Vec::new();
    let stdout = std::io::stdout();
    let mut o = stdout.lock();
    writeln!(o, "[T7][START] case=1 sim=host\nREADY").unwrap();
    o.flush().unwrap();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let t = line.trim();
        if t.is_empty() { continue; }
        let v = ints(t);
        let mut labels = |pool: &mut MemPool<K>, from: usize, step: u32, ring: &mut [u32; RING]| {
            let mut i = from;
            while i + 1 < v.len() {
                if pool.on_label(v[i] as u32, v[i + 1] as u8).is_ok() { ring[v[i] as usize % RING] = step; }
                i += 2;
            }
        };
        match t.as_bytes()[0] {
            b'R' => {
                seed = v.first().copied().unwrap_or(42) as u32;
                pool = MemPool::<K>::with_policy(0, 20, false).unwrap();
                head = w0.snapshot();
                l = Learner::new(lcfg, K as u32);
                rnd = seed; step = 0; switched = false; pf = 0x811C_9DC5; waits.clear();
                writeln!(o, "K").unwrap();
            }
            b'C' => { switched = true; ba_b = eval(&head.snapshot()); writeln!(o, "c").unwrap(); }
            b'W' => {
                let mut z = [0i8; 16];
                for j in 0..16 { z[j] = v[j] as i8; }
                let p = head.predict(z, &q);
                let _ = pool.push(z);
                labels(&mut pool, 16, step, &mut ring);
                let st = step;
                l.step(&mut pool, &mut head, &q, &mut rnd, &mut |e, id| {
                    if e == LearnEvent::First { waits.push((st - ring[id as usize % RING]) as u64); }
                });
                pf = fnv_byte(pf, p);
                step += 1;
                writeln!(o, "P {}", p).unwrap();
            }
            b'E' => { let s = head.snapshot(); ba_a = eval(&s); hf = s.fnv32(); f_s = l.firsts; writeln!(o, "e").unwrap(); }
            b'T' => {
                labels(&mut pool, 0, step, &mut ring);
                l.step(&mut pool, &mut head, &q, &mut rnd, &mut |_, _| {});
                step += 1;
                writeln!(o, "A {}", pool.count_state(CellState::Ready)).unwrap();
            }
            b'F' => {
                waits.sort_unstable();
                let pc = |p: usize| if waits.is_empty() { 0 } else { waits[((p * waits.len() + 99) / 100).max(1) - 1] };
                writeln!(o, "[T7][BA] ba_truoc={:.4} ba_sau={:.4} ba_sau_lan2={:.4} forget={:.4}", ba_b, ba_a, ba_a,
                    if switched { ba_b - ba_a } else { 0.0 }).unwrap();
                writeln!(o, "[T7][LABEL] match={:.4} firsts={} tail_firsts={} replays={} miss={} q_drops={} wait_p50={} wait_p95={}",
                    100.0 * pool.matched as f64 / step.max(1) as f64, f_s, l.firsts - f_s, l.replays, pool.miss_labels, pool.q_drops, pc(50), pc(95)).unwrap();
                writeln!(o, "[T7][PARITY] pred_fnv={:08x} head_fnv={:08x}\n[T7][RUN_DONE] case=1 seed={}", pf, hf, seed).unwrap();
            }
            b'X' => { writeln!(o, "[T7][DONE] case=1").unwrap(); o.flush().unwrap(); break; }
            _ => writeln!(o, "?").unwrap(),
        }
        o.flush().unwrap();
    }
}
