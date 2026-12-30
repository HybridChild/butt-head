//! The measurement that both chips run. Each crate sets up its clock and calls [`run`].

use core::hint::black_box;
use core::panic::PanicInfo;

use butt_head::{ButtHead, Config, Event, UpdateResult};
use cortex_m::{asm, peripheral::SYST, peripheral::syst::SystClkSource};
use cortex_m_semihosting::debug;
use rtt_target::rprintln;

static CONFIG: Config = Config::new();

/// One call to `update()`.
struct Step {
    /// The row of the report, or `None` for a call that only leads up to the next one.
    name: Option<&'static str>,
    pressed: bool,
    /// How long after the call before it, in milliseconds.
    after_ms: u64,
    /// What the call has to report, which shows that the row measures what its name says.
    event: Option<Event>,
}

const fn step(
    name: Option<&'static str>,
    pressed: bool,
    after_ms: u64,
    event: Option<Event>,
) -> Step {
    Step {
        name,
        pressed,
        after_ms,
        event,
    }
}

const FIRST_HOLD: Event = Event::Hold {
    clicks_before: 0,
    level: 0,
};
const SECOND_HOLD: Event = Event::Hold {
    clicks_before: 0,
    level: 1,
};
const HOUR_MS: u64 = 60 * 60 * 1000;

/// A click, then a hold. The last step leaves the button as the first one finds it.
const STEPS: [Step; 11] = [
    step(Some("No event, button up"), false, 10, None),
    step(Some("`Press`"), true, 10, Some(Event::Press)),
    step(Some("No event, button down"), true, 10, None),
    step(Some("`Release`"), false, 10, Some(Event::Release)),
    step(Some("No event, after a click"), false, 10, None),
    step(Some("`Click`"), false, 190, Some(Event::Click { count: 1 })),
    step(None, true, 10, Some(Event::Press)),
    step(Some("`Hold`"), true, 500, Some(FIRST_HOLD)),
    step(
        Some("`Hold`, an hour late"),
        true,
        HOUR_MS,
        Some(SECOND_HOLD),
    ),
    step(None, true, 10, None),
    step(
        Some("`Release` after a hold"),
        false,
        10,
        Some(Event::Release),
    ),
];

/// Rounds that are not measured, which bring the code into the flash cache.
const WARMUP_ROUNDS: u32 = 100;
const ROUNDS: u32 = 1000;

/// SysTick counts down over 24 bits.
const SYSTICK_MAX: u32 = 0x00FF_FFFF;

/// Measures every step and prints the table of the report.
pub fn run(mut syst: SYST, cpu_hz: u32) -> ! {
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(SYSTICK_MAX);
    syst.clear_current();
    syst.enable_counter();

    let overhead = (0..WARMUP_ROUNDS).map(|_| cycles(|| ()).0).min().unwrap();

    let mut button = ButtHead::new(&CONFIG);
    let mut now = 0;
    let mut total = [0; STEPS.len()];

    for round in 0..WARMUP_ROUNDS + ROUNDS {
        for (i, step) in STEPS.iter().enumerate() {
            now += step.after_ms;
            let (taken, result) = cycles(|| update(&mut button, step.pressed, now));
            assert_eq!(result.event, step.event, "step {i}");

            if round >= WARMUP_ROUNDS {
                total[i] += taken - overhead;
            }
        }
    }

    let mhz = cpu_hz / 1_000_000;
    rprintln!("| Call | Cycles | Time at {} MHz |", mhz);
    rprintln!("|------|--------|----------------|");
    for (i, step) in STEPS.iter().enumerate() {
        if let Some(name) = step.name {
            let average = (total[i] + ROUNDS / 2) / ROUNDS;
            let micros = average as f32 / mhz as f32;
            rprintln!("| {} | {} | {:.2} µs |", name, average, micros);
        }
    }

    exit(debug::EXIT_SUCCESS)
}

/// Kept out of line, so that every step runs the same code and pays for the call.
#[inline(never)]
fn update(button: &mut ButtHead, pressed: bool, now: u64) -> UpdateResult {
    button.update(pressed, now)
}

/// The cycles that `f` takes, plus those of reading the counter.
#[inline(always)]
fn cycles<T>(f: impl FnOnce() -> T) -> (u32, T) {
    // The barriers and `black_box` keep the compiler from moving work into or out of the measurement.
    asm::dmb();
    let start = SYST::get_current();
    asm::dmb();
    let result = black_box(f());
    asm::dmb();
    let end = SYST::get_current();
    (start.wrapping_sub(end) & SYSTICK_MAX, result)
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    rprintln!("{}", info);
    exit(debug::EXIT_FAILURE)
}

/// Ends `probe-rs run` with this status.
fn exit(status: debug::ExitStatus) -> ! {
    loop {
        debug::exit(status);
    }
}
