//! Logs every event of the user button, and sleeps on the timing hint in between.

#![no_std]
#![no_main]

use butt_head::{ButtHead, Config, Event, ServiceTiming};
use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, with_timeout};
use stm32f0_embassy::{Board, millis};

static CONFIG: Config = Config::new();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut board = Board::init();
    let mut button = ButtHead::new(&CONFIG);

    info!("Press the user button");

    loop {
        let pressed = board.user_button.is_pressed();
        let result = button.update(pressed, millis());

        if let Some(event) = result.event {
            info!("{}", event);
            match event {
                Event::Press => board.led.set_high(),
                Event::Release { .. } => board.led.set_low(),
                _ => {}
            }
        }

        // Sleep until the button changes, or until the hint says that something else is due.
        let change = board.user_button.wait_for_change(pressed);
        match result.next_service {
            ServiceTiming::Immediate => {}
            ServiceTiming::Delay(ms) => {
                let _ = with_timeout(Duration::from_millis(ms.get().into()), change).await;
            }
            ServiceTiming::Forever => change.await,
        }
    }
}
