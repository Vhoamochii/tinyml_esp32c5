//! Test độc lập: Kiểm chứng định dạng logging P-Q-R theo Mục 4.3.
//! Mô phỏng kịch bản 10 ID với nhãn trễ, bao gồm tình huống hàng đợi đầy (DROP).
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

// Tang delay len 1 trieu de dam bao UART 115200 kip gui het 1 dong (~5ms)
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

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    println!("[TEST] Bat dau kiem thu logging P-Q-R");
    uart_gap();

    let q = Quant::identity();
    let mut head = LinearHead::<3>::zeros();
    let pool = unsafe { &mut *POOL.0.get() };
    *pool = MemPool::new(0);

    let run_id = 1u8;
    let mut step = 0u32;
    let lr = 0.1f32;
    let dummy_z = [0i8; 16];

    // Buoc 0
    let pred_cls = head.predict(dummy_z, &q);
    log_event(run_id, step, 0, 0, "PRED", pred_cls as i8, "");
    let _ = pool.push(dummy_z);

    // Buoc 1
    step = 1;
    let pred_cls = head.predict(dummy_z, &q);
    log_event(run_id, step, 0, 1, "PRED", pred_cls as i8, "");
    let _ = pool.push(dummy_z);

    // Buoc 2
    step = 2;
    let pred_cls = head.predict(dummy_z, &q);
    log_event(run_id, step, 0, 2, "PRED", pred_cls as i8, "");
    let _ = pool.push(dummy_z);
    
    let _ = pool.on_label(0, 0);
    log_event(run_id, step, 1, 0, "LABEL", 0, "");
    
    if let Some(c) = pool.pop_ready() {
        head.sgd_step(c.z, &q, c.label.max(0) as u8, lr);
        log_event(run_id, step, 2, c.id, "LEARN1", c.label as i8, "");
        pool.promote_to_replay(c);
    }

    // Test DROP
    println!("[TEST] Bat dau tinh huong DROP (hang doi day)");
    uart_gap();
    
    for i in 0..12 {
        let _ = pool.push(dummy_z);
        if i >= 10 { 
            log_event(run_id, 99, i - 10, i, "DROP", -1, "PushFull");
        }
    }

    println!("[TEST] TEST_DONE");
    loop {}
}
