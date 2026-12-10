#![no_std]
#![no_main]

//! Do RAM dinh theo stack watermark (de cuong Bang 4: static + heap + stack da dung).
//! Khong dung delta SP vi delta bo sot peak xay ra giua hai lan doc.
//! Fill pattern vung stack chua dung, chay workload nang nhat (pool day + train + replay),
//! sau do quet tu day len tim diem sau nhat tung bi ghi de.
//! Bin doc lap: khong sua main.rs / epoch_full_logging.rs / test_pqr_logging.rs.

use core::cell::UnsafeCell;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_println::println;
use fw_esp32c5::algo::{LinearHead, MemPool, Quant, EPOCH_FEATURES, EPOCH_LABELS};

esp_bootloader_esp_idf::esp_app_desc!();

// Symbol linker tu stack.x: _stack_end = day, _stack_start = dinh (SP ban dau).
// __stack_chk_guard nam o _stack_end + offset; TUYET DOI khong fill de len word nay
// vi esp-hal dat watchpoint tai do -> se panic neu bi ghi de.
// Edition 2024 bat buoc unsafe extern; addr_of! extern static la safe nen khong boc unsafe.
unsafe extern "C" {
    static _stack_start: u8;
    static _stack_end: u8;
    static __stack_chk_guard: u32;
}

struct StaticPool<const K: usize>(UnsafeCell<MemPool<K>>);
unsafe impl<const K: usize> Sync for StaticPool<K> {}

// K=100 theo config_lock.json (K_capacity=100). r_floor=25 (25%).
static POOL: StaticPool<100> = StaticPool(UnsafeCell::new(MemPool::new(0)));

const PATTERN: u32 = 0xDEAD_BEEF;
const K: usize = 100;
const LR: f32 = 0.1;

#[inline(always)]
fn read_sp() -> usize {
    let v: usize;
    unsafe { core::arch::asm!("mv {}, sp", out(reg) v, options(nomem, nostack, preserves_flags)) };
    v
}

fn uart_gap() {
    for _ in 0..1_000_000 {
        core::hint::spin_loop();
    }
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    let stack_start = core::ptr::addr_of!(_stack_start) as usize;
    let stack_end = core::ptr::addr_of!(_stack_end) as usize;
    let guard = core::ptr::addr_of!(__stack_chk_guard) as usize;

    // Vung fill an toan: tren guard 64B (tranh watchpoint), duoi SP hien tai 16B.
    let bottom = (guard + 64 + 3) & !3usize;
    let sp_now = read_sp();
    let top = (sp_now - 16) & !3usize;

    println!("[RAM][REGION] start={:#x} end={:#x} region={} guard={:#x}", stack_start, stack_end, stack_start - stack_end, guard);
    uart_gap();

    if bottom >= top {
        println!("[RAM][ERROR] vung fill rong bottom={:#x} top={:#x}", bottom, top);
        loop {}
    }

    // FILL: chi ghi vung duoi SP (chua dung), khong cham frame song.
    let mut p = bottom;
    while p < top {
        unsafe { core::ptr::write_volatile(p as *mut u32, PATTERN) };
        p += 4;
    }
    println!("[RAM][FILL] bottom={:#x} top={:#x} words={}", bottom, top, (top - bottom) / 4);
    uart_gap();

    // WORKLOAD: pool day + train + replay, co println trong vong de bat ca stack UART.
    let q = Quant::identity();
    let mut head = LinearHead::<3>::zeros();
    let pool = unsafe { &mut *POOL.0.get() };
    *pool = MemPool::new(25);
    let mut rnd: u32 = 0x9E37_79B9;

    for step in 0..200u32 {
        let z = EPOCH_FEATURES[(step % 10) as usize];
        let _pred = head.predict(z, &q);
        let _ = pool.push(z);
        if step >= 2 {
            let lid = step - 2;
            let lab = EPOCH_LABELS[(lid % 10) as usize];
            let _ = pool.on_label(lid, lab);
        }
        while let Some(c) = pool.pop_ready() {
            head.sgd_step(c.z, &q, c.label.max(0) as u8, LR);
            println!("[RAM][LEARN] id={} lab={}", c.id, c.label);
            uart_gap();
            pool.promote_to_replay(c);
            if let Some(rc) = pool.replay_draw(&mut rnd) {
                head.sgd_step(rc.z, &q, rc.label.max(0) as u8, LR);
            }
        }
    }
    println!("[RAM][WORKLOAD] pushed={} learned={} replay={} miss={}", pool.pushed, pool.learned_first, pool.replay_learns, pool.miss_labels);
    uart_gap();

    // SCAN: quet tu bottom len, word dau tien khac PATTERN = diem sau nhat tung cham.
    let mut qaddr = bottom;
    while qaddr < top {
        let v = unsafe { core::ptr::read_volatile(qaddr as *const u32) };
        if v != PATTERN {
            break;
        }
        qaddr += 4;
    }
    let peak_stack = stack_start - qaddr;
    let stack_remaining = qaddr - stack_end;

    println!("[RAM][PEAK] deepest={:#x} peak_stack={} stack_remaining={}", qaddr, peak_stack, stack_remaining);
    uart_gap();
    println!("[RAM][STATIC] pool_K{}={} head={} (static day du doc bang size -A sau build)", K, core::mem::size_of::<MemPool<K>>(), core::mem::size_of::<LinearHead<3>>());
    uart_gap();
    println!("[RAM][TOTAL] heap=0 RAM_dinh=static(.map)+peak_stack={} region={} remaining={}", peak_stack, stack_start - stack_end, stack_remaining);
    uart_gap();
    println!("[RAM][DONE]");
    loop {}
}
