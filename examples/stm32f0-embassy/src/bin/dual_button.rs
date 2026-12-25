//! Dual-button example for NUCLEO-F072RB.
//!
//! Each button runs in its own embassy task and reports events to a shared
//! `input_handler_task` via a channel.  Presses that occur within 50 ms of
//! each other are treated as a simultaneous "both" press.
//!
//! Wiring
//! ------
//!  - Button A : PC13  — on-board user button (active low, internal pull-up)
//!  - Button B : PA0   — Arduino header A0; connect a button between PA0 and GND

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::Pull;
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_time::{Duration, Instant, Timer, with_timeout};
use {defmt_rtt as _, panic_probe as _};

use butt_head::{ButtHead, Config, Event, ServiceTiming};

// ---------------------------------------------------------------------------
// InputEvent
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, defmt::Format)]
enum InputEvent {
    AClick,
    BClick,
    /// Fired once when both buttons are pressed within the combo window.
    BothClick,
    AHold,
    BHold,
    /// Fired on every hold interval while both buttons remain pressed.
    BothHold,
}

// ---------------------------------------------------------------------------
// Channel and combo-detection statics
// ---------------------------------------------------------------------------

static INPUT_CHANNEL: Channel<CriticalSectionRawMutex, InputEvent, 8> = Channel::new();

// Lower 32 bits of the time of the most recent press in milliseconds, or
// u32::MAX as a sentinel meaning "not pressed".  Written on Press, cleared on
// Release.  AtomicU64 is unavailable on Cortex-M0.
static BUTTON_A_PRESS_MS: AtomicU32 = AtomicU32::new(u32::MAX);
static BUTTON_B_PRESS_MS: AtomicU32 = AtomicU32::new(u32::MAX);

// Set by whichever task detects the combo (presses second within the window).
// Cleared when both buttons have been released.
static COMBINED: AtomicBool = AtomicBool::new(false);

// Two presses within this window are treated as simultaneous.
const COMBO_WINDOW_MS: u32 = 50;

// Settling time for button B (external, no hardware debounce).
// After any edge the task sleeps this long before reading the pin again.
const DEBOUNCE_B: Duration = Duration::from_millis(10);

// ---------------------------------------------------------------------------
// Button config
// ---------------------------------------------------------------------------

static BUTTON_CONFIG: Config = Config {
    click_timeout_ms: 120,
    hold_delay_ms: 500,
    hold_interval_ms: 300,
    max_click_count: Some(1),
};

// ---------------------------------------------------------------------------
// Interrupt bindings
// ---------------------------------------------------------------------------

bind_interrupts!(struct Irqs {
    EXTI0_1  => exti::InterruptHandler<interrupt::typelevel::EXTI0_1>;
    EXTI4_15 => exti::InterruptHandler<interrupt::typelevel::EXTI4_15>;
});

// ---------------------------------------------------------------------------
// Tasks
// ---------------------------------------------------------------------------

/// Button A — PC13 (on-board user button, active low).
#[embassy_executor::task]
async fn button_a_task(mut button: ExtiInput<'static>) {
    let sender = INPUT_CHANNEL.sender();
    let mut bh: ButtHead = ButtHead::new(&BUTTON_CONFIG);

    loop {
        let now = Instant::now().as_millis();
        let result = bh.update(button.is_low(), now);

        match result.event {
            Some(Event::Press) => {
                let at = now as u32;
                BUTTON_A_PRESS_MS.store(at, Ordering::Relaxed);
                let other = BUTTON_B_PRESS_MS.load(Ordering::Relaxed);
                if other != u32::MAX && at.abs_diff(other) <= COMBO_WINDOW_MS {
                    COMBINED.store(true, Ordering::Relaxed);
                    sender.send(InputEvent::BothClick).await;
                }
            }
            Some(Event::Release { click_follows, .. }) => {
                if COMBINED.load(Ordering::Relaxed) && click_follows {
                    bh.cancel_pending_click();
                }
                BUTTON_A_PRESS_MS.store(u32::MAX, Ordering::Relaxed);
                if BUTTON_B_PRESS_MS.load(Ordering::Relaxed) == u32::MAX {
                    COMBINED.store(false, Ordering::Relaxed);
                }
            }
            Some(Event::Click { .. }) => sender.send(InputEvent::AClick).await,
            Some(Event::Hold { .. }) => {
                // Button A is responsible for emitting BothHold so that
                // button B's task can simply skip it and avoid duplicates.
                if COMBINED.load(Ordering::Relaxed) {
                    sender.send(InputEvent::BothHold).await;
                } else {
                    sender.send(InputEvent::AHold).await;
                }
            }
            None => {}
        }

        match result.next_service {
            ServiceTiming::Immediate => {}
            ServiceTiming::Idle => button.wait_for_any_edge().await,
            ServiceTiming::Delay(ms) => {
                let _ = with_timeout(Duration::from_millis(ms.into()), button.wait_for_any_edge())
                    .await;
            }
        }
    }
}

/// Button B — PA0 (Arduino A0, active low).
#[embassy_executor::task]
async fn button_b_task(mut button: ExtiInput<'static>) {
    let sender = INPUT_CHANNEL.sender();
    let mut bh: ButtHead = ButtHead::new(&BUTTON_CONFIG);

    loop {
        let now = Instant::now().as_millis();
        let result = bh.update(button.is_low(), now);

        match result.event {
            Some(Event::Press) => {
                let at = now as u32;
                BUTTON_B_PRESS_MS.store(at, Ordering::Relaxed);
                let other = BUTTON_A_PRESS_MS.load(Ordering::Relaxed);
                if other != u32::MAX && at.abs_diff(other) <= COMBO_WINDOW_MS {
                    COMBINED.store(true, Ordering::Relaxed);
                    sender.send(InputEvent::BothClick).await;
                }
            }
            Some(Event::Release { click_follows, .. }) => {
                if COMBINED.load(Ordering::Relaxed) && click_follows {
                    bh.cancel_pending_click();
                }
                BUTTON_B_PRESS_MS.store(u32::MAX, Ordering::Relaxed);
                if BUTTON_A_PRESS_MS.load(Ordering::Relaxed) == u32::MAX {
                    COMBINED.store(false, Ordering::Relaxed);
                }
            }
            Some(Event::Click { .. }) => sender.send(InputEvent::BClick).await,
            Some(Event::Hold { .. }) => {
                // Button A handles BothHold; button B skips it to avoid
                // duplicate events on the channel.
                if !COMBINED.load(Ordering::Relaxed) {
                    sender.send(InputEvent::BHold).await;
                }
            }
            None => {}
        }

        // After an edge wakes the task, wait for the pin to settle before the
        // next update() reads it.  Timeouts (hold intervals etc.) do not need
        // the debounce delay because no edge occurred.
        match result.next_service {
            ServiceTiming::Immediate => {}
            ServiceTiming::Idle => {
                button.wait_for_any_edge().await;
                Timer::after(DEBOUNCE_B).await;
            }
            ServiceTiming::Delay(ms) => {
                if with_timeout(Duration::from_millis(ms.into()), button.wait_for_any_edge())
                    .await
                    .is_ok()
                {
                    Timer::after(DEBOUNCE_B).await;
                }
            }
        }
    }
}

/// Receives InputEvents and logs them.  Replace with application logic.
#[embassy_executor::task]
async fn input_handler_task() {
    let receiver = INPUT_CHANNEL.receiver();
    loop {
        let event = receiver.receive().await;
        info!("input: {:?}", event);
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    info!("=== butt-head dual-button example ===");
    info!("Button A: PC13 (user button)");
    info!("Button B: PA0  (Arduino A0 — connect button between PA0 and GND)");

    // PC13 — on-board user button (active low, pull-up built in to NUCLEO).
    let button_a = ExtiInput::new(p.PC13, p.EXTI13, Pull::Up, Irqs);
    // PA0 — Arduino A0 header; drive low when pressed via an external button.
    let button_b = ExtiInput::new(p.PA0, p.EXTI0, Pull::Up, Irqs);

    spawner.spawn(button_a_task(button_a)).unwrap();
    spawner.spawn(button_b_task(button_b)).unwrap();
    spawner.spawn(input_handler_task()).unwrap();
}
