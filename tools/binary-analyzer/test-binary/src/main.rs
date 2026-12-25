//! A main loop with one button and every setting in use, from which `generate_report.sh` measures the flash the library takes.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

use butt_head::{ButtHead, Config, Event, ServiceTiming, TimeDuration, TimeInstant};

#[derive(Copy, Clone, PartialEq)]
struct Millis(u64);

impl TimeDuration for Millis {
    const ZERO: Self = Millis(0);
    fn as_millis(&self) -> u64 {
        self.0
    }
    fn from_millis(millis: u64) -> Self {
        Millis(millis)
    }
    fn saturating_sub(self, other: Self) -> Self {
        Millis(self.0.saturating_sub(other.0))
    }
}

#[derive(Copy, Clone, PartialEq)]
struct Instant(u64);

impl TimeInstant for Instant {
    type Duration = Millis;
    fn duration_since(&self, earlier: Self) -> Millis {
        Millis(self.0.wrapping_sub(earlier.0))
    }
    fn checked_add(self, duration: Millis) -> Option<Self> {
        Some(Instant(self.0.wrapping_add(duration.0)))
    }
    fn checked_sub(self, duration: Millis) -> Option<Self> {
        Some(Instant(self.0.wrapping_sub(duration.0)))
    }
}

static CONFIG: Config<Millis> = Config {
    active_low: false,
    click_timeout: Millis(300),
    hold_delay: Millis(500),
    hold_interval: Millis(200),
    max_click_count: Some(2),
};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Volatile inputs and outputs keep LLVM from working out the calls at compile time or dropping their results.
static PRESSED: bool = false;
static NOW: u64 = 0;
static mut EVENT: Option<Event<Millis, Instant>> = None;
static mut NEXT_SERVICE: ServiceTiming<Millis> = ServiceTiming::Idle;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut button = ButtHead::<Instant>::new(&CONFIG);
    loop {
        unsafe {
            let pressed = core::ptr::read_volatile(&raw const PRESSED);
            let now = core::ptr::read_volatile(&raw const NOW);
            let result = button.update(pressed, Instant(now));
            core::ptr::write_volatile(&raw mut EVENT, result.event);
            core::ptr::write_volatile(&raw mut NEXT_SERVICE, result.next_service);
        }
    }
}
