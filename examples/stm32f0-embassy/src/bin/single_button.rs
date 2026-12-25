#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_time::{Duration, Instant, with_timeout};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    EXTI4_15 => exti::InterruptHandler<interrupt::typelevel::EXTI4_15>;
});

use butt_head::{ButtHead, Config, Event, ServiceTiming};

// --- Config ---

static CONFIG: Config = Config {
    active_low: true,
    click_timeout_ms: 120,
    hold_delay_ms: 500,
    hold_interval_ms: 300,
    max_click_count: None,
};

// --- Main ---

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    info!("=== butt-head stm32f0-embassy example ===");

    // PA5 — onboard LED (active high)
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low);

    // PC13 — user button (active low, internal pull-up).
    // ExtiInput lets us sleep until a pin edge rather than polling.
    let mut button = ExtiInput::new(p.PC13, p.EXTI13, Pull::Up, Irqs);

    let mut butt_head = ButtHead::new(&CONFIG);

    info!("Ready — press the user button (PC13)");

    loop {
        let result = butt_head.update(button.is_high(), Instant::now().as_millis());

        if let Some(event) = result.event {
            info!("{:?}", event);

            match event {
                Event::Press { .. } => led.set_high(),
                Event::Release { .. } => led.set_low(),
                _ => {}
            }
        }

        // Use ServiceTiming to sleep exactly as long as needed.
        //
        // Delay: sleep until the next ButtHead deadline, but wake early
        //        if the button changes state (so edges are never missed).
        // Idle:  no deadline pending — sleep until the button changes state.
        // Immediate: call update() again without yielding.
        match result.next_service {
            ServiceTiming::Immediate => {}
            ServiceTiming::Delay(ms) => {
                let _ = with_timeout(Duration::from_millis(ms.into()), button.wait_for_any_edge())
                    .await;
            }
            ServiceTiming::Idle => {
                button.wait_for_any_edge().await;
            }
        }
    }
}
