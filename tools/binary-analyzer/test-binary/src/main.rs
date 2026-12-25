//! A main loop with one button and every setting in use, from which `generate_report.sh` measures the flash the library takes.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

use butt_head::{ButtHead, Config, Event, ServiceTiming};

static CONFIG: Config = Config::new().max_click_count(2);

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// `used` keeps LLVM from splitting the button up, so that its symbol has the size of a `ButtHead`.
#[used]
static mut BUTTON: ButtHead = ButtHead::new(&CONFIG);

// Volatile inputs and outputs keep LLVM from working out the calls at compile time or dropping their results.
static PRESSED: bool = false;
static NOW: u64 = 0;
static mut EVENT: Option<Event> = None;
static mut NEXT_SERVICE: ServiceTiming = ServiceTiming::Forever;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let button = &raw mut BUTTON;
    loop {
        unsafe {
            let pressed = core::ptr::read_volatile(&raw const PRESSED);
            let now = core::ptr::read_volatile(&raw const NOW);
            let result = (&mut *button).update(pressed, now);
            core::ptr::write_volatile(&raw mut EVENT, result.event);
            core::ptr::write_volatile(&raw mut NEXT_SERVICE, result.next_service);
        }
    }
}
