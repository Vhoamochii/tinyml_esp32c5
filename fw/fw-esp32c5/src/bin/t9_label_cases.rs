#![no_std]
#![no_main]

//! T9 tren bo: chay hai luot nhan trung / Q day bang CUNG ham tinyol-core voi PC
//! (label_cases::run_label_case) va in nhat ky theo ID cung dinh dang voi
//! logs/T9_label_cases_pc.txt de so tung dong:
//!   grep '^\[T9\]' log_bo.txt | diff - logs/T9_label_cases_pc.txt

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_println::println;
use fw_esp32c5::algo::run_label_case;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _p = esp_hal::init(config);
    println!("[T9B][START] hai luot: 0 = nhan trung, 1 = Q day (Q=2, ngan sach 1)");
    for pass in [0u8, 1u8] {
        let s = run_label_case(pass, &mut |e| {
            println!("[T9][PASS{}] step={} seq={} id={} ev={} val={}", pass, e.step, e.seq, e.id, e.kind.name(), e.val);
        });
        println!("[T9][PASS{}][SUM] firsts={} dup={} q_drops={} matched={} head_fnv={:08x}",
            pass, s.firsts, s.dup, s.q_drops, s.matched, s.head_fnv);
    }
    println!("[T9B][DONE]");
    loop {}
}
