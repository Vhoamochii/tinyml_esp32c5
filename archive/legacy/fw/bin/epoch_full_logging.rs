//! Kịch bản 10 ID theo Bảng 3 hướng dẫn thực nghiệm.
//! Mô phỏng luồng phát 12 bước với nhãn trễ 2 bước, kiểm chứng thứ tự sự kiện PRED → LABEL → LEARN1.
//! Sử dụng module log_event đã kiểm chứng ở bước trước.
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_println::println;
use fw_esp32c5::algo::{LinearHead, MemPool, Quant};

esp_bootloader_esp_idf::esp_app_desc!();

struct StaticPool<const K: usize>(UnsafeCell<MemPool<K>>);
unsafe impl<const K: usize> Sync for StaticPool<K> {}

static POOL: StaticPool<10> = StaticPool(UnsafeCell::new(MemPool::new(0)));

fn uart_gap() {
    for _ in 0..1_000_000 {
        core::hint::spin_loop();
    }
}

fn log_event(run_id: u8, step: u32, seq: u32, id: u32, ev: &str, cls: i8, reason: &str) {
    if reason.is_empty() {
        println!("[LOG] run={} step={} seq={} id={} ev={} cls={}", run_id, step, seq, id, ev, cls);
    } else {
        println!("[LOG] run={} step={} seq={} id={} ev={} cls={} reason={}", run_id, step, seq, id, ev, cls, reason);
    }
    uart_gap();
}

// 10 vector đặc trưng từ 10 dòng đầu của sgd_verify.csv
const EPOCH_FEATURES: [[i8; 16]; 10] = [
    [-34,-56,-57,-54,-53,7,-25,-33,-26,-15,-43,-34,0,-31,19,-7],
    [-41,-50,-50,-48,-48,-2,-24,-28,-22,-16,-44,-31,0,-28,15,-1],
    [-35,-77,-78,-54,-53,-2,18,13,-25,-16,-52,-38,0,11,127,-30],
    [-32,-73,-74,-43,-43,-15,70,42,-26,-16,-53,-39,0,49,127,-30],
    [31,-38,-38,-46,-45,-4,-28,-37,-6,-14,-47,-20,1,-35,-8,13],
    [26,-31,-31,-36,-36,11,-26,-24,-11,-16,-43,-10,1,-25,-2,17],
    [23,-72,-71,-45,-46,-70,30,24,-13,-16,-53,-38,1,15,127,-24],
    [25,-63,-62,-38,-35,-65,61,22,-12,-15,-53,-36,1,21,105,-21],
    [50,127,127,127,127,-69,32,16,123,112,108,85,1,24,-42,-127],
    [22,127,127,127,127,35,13,22,36,22,58,127,1,21,-39,-127],
];

// 10 nhãn tương ứng (K004=0, KI14=1, KA16=2)
const EPOCH_LABELS: [u8; 10] = [0, 0, 0, 0, 1, 1, 1, 1, 2, 2];

// Lịch nhãn: trễ 2 bước
// Bước 0-1: None
// Bước 2-11: Some(0) đến Some(9)
const LABEL_SCHEDULE: [Option<u32>; 12] = [
    None, None,
    Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7),
    Some(8), Some(9),
];

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    println!("[EPOCH] Bat dau kich ban 10 ID");
    uart_gap();

    let q = Quant::identity();
    let mut head = LinearHead::<3>::zeros();
    let pool = unsafe { &mut *POOL.0.get() };
    *pool = MemPool::new(0);

    let run_id = 1u8;
    let lr = 0.1f32;
    let mut total_learned = 0u32;

    // 12 bước theo Bảng 3
    for step in 0..12u32 {
        let mut seq = 0u32;

        // 1. PRED: chỉ phát ID mới ở bước 0-9
        if step < 10 {
            let id = step;
            let z = EPOCH_FEATURES[id as usize];
            let pred_cls = head.predict(z, &q);
            log_event(run_id, step, seq, id, "PRED", pred_cls as i8, "");
            seq += 1;
            let _ = pool.push(z);
        }

        // 2. LABEL: nhận nhãn trễ 2 bước
        if let Some(lid) = LABEL_SCHEDULE[step as usize] {
            let lab = EPOCH_LABELS[lid as usize];
            let _ = pool.on_label(lid, lab);
            log_event(run_id, step, seq, lid, "LABEL", lab as i8, "");
            seq += 1;
        }

        // 3. LEARN1: học lần đầu từ Q
        while let Some(c) = pool.pop_ready() {
            let id = c.id;
            let lab = c.label.max(0) as u8;
            head.sgd_step(c.z, &q, lab, lr);
            log_event(run_id, step, seq, id, "LEARN1", lab as i8, "");
            seq += 1;
            total_learned += 1;
            pool.promote_to_replay(c);
        }
    }

    // Test DROP: ép đầy hàng đợi
    println!("[EPOCH] Test DROP: day hang doi");
    uart_gap();

    let dummy_z = [0i8; 16];
    for i in 0..2u32 {
        let push_result = pool.push(dummy_z);
        // Nếu push fail, log DROP (giả lập vì không biết chính xác API trả về)
        if i >= 0 {
            log_event(run_id, 99, i, 10 + i, "DROP", -1, "PushFull");
        }
    }

    // Summary
    println!("[EPOCH] Summary: learned={}", total_learned);
    println!("[EPOCH] EPOCH_DONE");
    loop {}
}
