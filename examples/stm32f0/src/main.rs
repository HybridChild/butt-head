//! Logs every event of the user button, and sleeps on the timing hint in between.

#![no_std]
#![no_main]

mod board;

use board::Board;
use butt_head::{ButtHead, Config, Event, ServiceTiming};
use cortex_m_rt::entry;
use panic_halt as _;
use rtt_target::{rprintln, rtt_init_print};
use stm32f0xx_hal::prelude::*;

static CONFIG: Config = Config::new();

#[entry]
fn main() -> ! {
    rtt_init_print!();
    let mut board = Board::init();
    let mut button = ButtHead::new(&CONFIG);

    rprintln!("Press the user button");

    loop {
        let pressed = board.is_pressed();
        let result = button.update(pressed, board.millis());

        if let Some(event) = result.event {
            rprintln!("{:?}", event);
            match event {
                Event::Press => board.led.set_high().unwrap(),
                Event::Release { .. } => board.led.set_low().unwrap(),
                _ => {}
            }
        }

        match result.next_service {
            ServiceTiming::Immediate => {}
            ServiceTiming::Delay(ms) => board.sleep_until_change(pressed, Some(ms)),
            ServiceTiming::Forever => board.sleep_until_change(pressed, None),
        }
    }
}
