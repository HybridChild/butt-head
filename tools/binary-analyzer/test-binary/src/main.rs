//! A main loop with one button and every setting in use, from which `generate_report.sh` measures the flash the library takes.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

use butt_head::{ButtHead, Config, Event, ServiceTiming};

static CONFIG: Config = Config {
    active_low: false,
    click_timeout_ms: 300,
    hold_delay_ms: 500,
    hold_interval_ms: 200,
    max_click_count: Some(2),
};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Volatile inputs and outputs keep LLVM from working out the calls at compile time or dropping their results.
static PRESSED: bool = false;
static NOW: u64 = 0;
static mut EVENT: Option<Event> = None;
static mut NEXT_SERVICE: ServiceTiming = ServiceTiming::Idle;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut button = ButtHead::new(&CONFIG);
    loop {
        unsafe {
            let pressed = core::ptr::read_volatile(&raw const PRESSED);
            let now = core::ptr::read_volatile(&raw const NOW);
            let result = button.update(pressed, now);
            core::ptr::write_volatile(&raw mut EVENT, result.event);
            core::ptr::write_volatile(&raw mut NEXT_SERVICE, result.next_service);
        }
    }
}
