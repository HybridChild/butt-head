//! Board support for the NUCLEO-F072RB, shared by the examples.

#![no_std]

use defmt_rtt as _;
use panic_probe as _;

use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::mode::Async;
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_time::Instant;

bind_interrupts!(struct Irqs {
    EXTI0_1  => exti::InterruptHandler<interrupt::typelevel::EXTI0_1>;
    EXTI4_15 => exti::InterruptHandler<interrupt::typelevel::EXTI4_15>;
});

/// The parts of the board that the examples use.
pub struct Board {
    /// The on-board LED on PA5, lit while the pin is high.
    pub led: Output<'static>,
    /// The on-board user button on PC13. The board has a capacitor that debounces it.
    pub user_button: Button,
    /// A button between PA0 (Arduino A0) and GND, which bounces.
    pub external_button: Button,
}

impl Board {
    /// Sets up the pins and starts the clock behind [`millis()`].
    pub fn init() -> Self {
        let p = embassy_stm32::init(Default::default());
        Self {
            led: Output::new(p.PA5, Level::Low, Speed::Low),
            user_button: Button(ExtiInput::new(p.PC13, p.EXTI13, Pull::Up, Irqs)),
            external_button: Button(ExtiInput::new(p.PA0, p.EXTI0, Pull::Up, Irqs)),
        }
    }
}

/// A button that pulls its pin low while it is pressed.
pub struct Button(ExtiInput<'static, Async>);

impl Button {
    /// Whether the button is down.
    pub fn is_pressed(&self) -> bool {
        self.0.is_low()
    }

    /// Waits until the button is no longer as `pressed` says.
    ///
    /// This waits for a level and not for an edge, so a button that has changed since the pin
    /// was read ends the wait at once. Waiting for an edge would miss that change.
    pub async fn wait_for_change(&mut self, pressed: bool) {
        if pressed {
            self.0.wait_for_high().await;
        } else {
            self.0.wait_for_low().await;
        }
    }
}

/// Milliseconds since boot.
pub fn millis() -> u64 {
    Instant::now().as_millis()
}
