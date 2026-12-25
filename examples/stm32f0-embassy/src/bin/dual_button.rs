//! Tells pressing two buttons together from pressing either one, in a single task.
//!
//! Each button has its own `ButtHead`. The application decides what counts as together, and
//! cancels the clicks that belong to a press of both.

#![no_std]
#![no_main]

use butt_head::{ButtHead, Config, Event, ServiceTiming};
use defmt::info;
use embassy_executor::Spawner;
use embassy_futures::select::select;
use embassy_time::{Duration, Timer, with_timeout};
use stm32f0_embassy::{Board, millis};

/// No gesture here has more than one click, so a click is reported without waiting.
static CONFIG: Config = Config::new().max_click_count(1);

const NAMES: [&str; 2] = ["user button", "external button"];

/// Two presses are together if they are at most this far apart.
const TOGETHER_MS: u64 = 50;

/// How long the contacts of the external button can bounce.
const SETTLE: Duration = Duration::from_millis(10);

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut board = Board::init();
    let mut buttons = [const { ButtHead::new(&CONFIG) }; 2];

    // When each button went down, for as long as it is down.
    let mut pressed_at = [None; 2];
    // Whether the buttons went down together. Stays set until both are up.
    let mut together = false;

    info!("Press the user button, the external button or both");

    loop {
        let now = millis();
        let pressed = [
            board.user_button.is_pressed(),
            board.external_button.is_pressed(),
        ];
        let mut next_service = ServiceTiming::Forever;

        for this in 0..2 {
            let other = 1 - this;
            let result = buttons[this].update(pressed[this], now);
            next_service = next_service.min(result.next_service);

            match result.event {
                Some(Event::Press) => {
                    pressed_at[this] = Some(now);
                    together |= pressed_at[other].is_some_and(|at| now - at <= TOGETHER_MS);
                }
                Some(Event::Release { .. }) => {
                    pressed_at[this] = None;
                    if together {
                        // A press that became a hold has no click to cancel.
                        let was_click = buttons[this].cancel_pending_click();
                        if pressed_at[other].is_none() {
                            together = false;
                            if was_click {
                                info!("both: click");
                            }
                        }
                    }
                }
                Some(Event::Click { .. }) => info!("{}: click", NAMES[this]),
                Some(Event::Hold { .. }) if !together => info!("{}: hold", NAMES[this]),
                // Both buttons report the hold, so the first one speaks for them.
                Some(Event::Hold { .. }) if this == 0 => info!("both: hold"),
                _ => {}
            }
        }

        // Sleep until either button changes, or until something is due on one of them.
        let change = select(
            board.user_button.wait_for_change(pressed[0]),
            board.external_button.wait_for_change(pressed[1]),
        );
        let changed = match next_service {
            ServiceTiming::Immediate => false,
            ServiceTiming::Delay(ms) => {
                with_timeout(Duration::from_millis(ms.get().into()), change)
                    .await
                    .is_ok()
            }
            ServiceTiming::Forever => {
                change.await;
                true
            }
        };
        if changed {
            Timer::after(SETTLE).await;
        }
    }
}
