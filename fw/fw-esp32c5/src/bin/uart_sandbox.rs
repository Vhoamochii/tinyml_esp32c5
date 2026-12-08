#![no_std]
#![no_main]

//! Sandbox UART0 cho esp-hal 1.2.2.
//! Muc dich: chung minh khoi tao + write + read tren /dev/ttyUSB0.
//! Bien the A: khong gan chan, dung IO_MUX ma bootloader da cau hinh.
//! Khong dung esp-println de tranh hai driver cung nam UART0.

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::uart::{Config, Uart};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // API da xac nhan: new(uart, config) -> Result; write(&[u8]); read(&mut [u8]).
    let mut uart = Uart::new(peripherals.UART0, Config::default()).unwrap()
        .with_rx(peripherals.GPIO12);

    let _ = uart.write(b"[SANDBOX] HELLO UART0\n");

    let mut buf = [0u8; 1];
    let mut line = [0u8; 64];
    let mut n = 0usize;
    let mut err_reported = false;
    loop {
        match uart.read(&mut buf) {
            Ok(1) => {
                let b = buf[0];
                if b == b'\n' || b == b'\r' {
                    if n > 0 {
                        let _ = uart.write(b"[SANDBOX][ECHO] ");
                        let _ = uart.write(&line[..n]);
                        let _ = uart.write(b"\n");
                        n = 0;
                    }
                } else if n < line.len() {
                    line[n] = b;
                    n += 1;
                }
            }
            // Khong co du lieu: bo qua, khong in de tranh tran log.
            Ok(_) => {}
            Err(_) => {
                if !err_reported {
                    err_reported = true;
                    let _ = uart.write(b"[SANDBOX][RXERR]\n");
                }
            }
        }
    }
}
