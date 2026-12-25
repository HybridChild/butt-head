//! The parts of the NUCLEO-F072RB that the example uses: the user button, the LED, and a clock
//! that can wake the device.

use core::num::NonZeroU32;

use cortex_m::peripheral::NVIC;
use stm32f0xx_hal::gpio::gpioa::PA5;
use stm32f0xx_hal::gpio::gpioc::PC13;
use stm32f0xx_hal::gpio::{Input, Output, PullUp, PushPull};
use stm32f0xx_hal::pac::{EXTI, Interrupt, Peripherals, TIM2};
use stm32f0xx_hal::prelude::*;

pub struct Board {
    /// The on-board LED on PA5, lit while the pin is high.
    pub led: PA5<Output<PushPull>>,
    /// The user button on PC13. It pulls the pin low while pressed, and the board has a capacitor
    /// that debounces it.
    button: PC13<Input<PullUp>>,
    /// Counts milliseconds from boot on.
    timer: TIM2,
    exti: EXTI,
}

impl Board {
    /// Sets up the pins, the clock and the two interrupts that end a sleep.
    pub fn init() -> Self {
        // Interrupts stay disabled for good, so none needs a handler. One that becomes pending
        // still ends a `wfi`.
        cortex_m::interrupt::disable();

        let mut p = Peripherals::take().unwrap();
        p.RCC.apb1enr.modify(|_, w| w.tim2en().set_bit());
        p.RCC.apb2enr.modify(|_, w| w.syscfgen().set_bit());
        let mut rcc = p.RCC.configure().freeze(&mut p.FLASH);

        // TIM2 is 32 bits wide, so its count wraps after 49.7 days. `ButtHead` allows for that.
        let ticks_per_ms = rcc.clocks.pclk().0 / 1000;
        p.TIM2.psc.write(|w| w.psc().bits(ticks_per_ms as u16 - 1));
        p.TIM2.egr.write(|w| w.ug().set_bit()); // Loads the prescaler
        p.TIM2.cr1.modify(|_, w| w.cen().set_bit());

        // Line 13 is pending after either edge of PC13.
        p.SYSCFG.exticr4.modify(|_, w| w.exti13().pc13());
        p.EXTI.rtsr.modify(|_, w| w.tr13().set_bit());
        p.EXTI.ftsr.modify(|_, w| w.tr13().set_bit());
        p.EXTI.imr.modify(|_, w| w.mr13().set_bit());

        // Safe, because no interrupt runs a handler that shares anything with this code.
        unsafe {
            NVIC::unmask(Interrupt::EXTI4_15);
            NVIC::unmask(Interrupt::TIM2);
        }

        let gpioa = p.GPIOA.split(&mut rcc);
        let gpioc = p.GPIOC.split(&mut rcc);
        let (led, button) = cortex_m::interrupt::free(|cs| {
            (
                gpioa.pa5.into_push_pull_output(cs),
                gpioc.pc13.into_pull_up_input(cs),
            )
        });
        Self {
            led,
            button,
            timer: p.TIM2,
            exti: p.EXTI,
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.button.is_low().unwrap()
    }

    /// Milliseconds since boot.
    pub fn millis(&self) -> u64 {
        self.count().into()
    }

    fn count(&self) -> u32 {
        self.timer.cnt.read().bits()
    }

    /// Sleeps until the button is no longer as `pressed` says, or until `ms` have passed.
    pub fn sleep_until_change(&mut self, pressed: bool, ms: Option<NonZeroU32>) {
        let start = self.count();
        if let Some(ms) = ms {
            let wake = start.wrapping_add(ms.get());
            self.timer.ccr1.write(|w| unsafe { w.bits(wake) });
            self.timer.dier.write(|w| w.cc1ie().set_bit());
        }

        loop {
            // Clear what is pending before checking. Whatever happens after the check is then
            // pending again and ends the `wfi`, so nothing falls between the two.
            self.exti.pr.write(|w| w.pif13().set_bit());
            self.timer.sr.modify(|_, w| w.cc1if().clear_bit());
            NVIC::unpend(Interrupt::EXTI4_15);
            NVIC::unpend(Interrupt::TIM2);

            let passed = self.count().wrapping_sub(start);
            if self.is_pressed() != pressed || ms.is_some_and(|ms| passed >= ms.get()) {
                break;
            }
            cortex_m::asm::wfi();
        }
        self.timer.dier.write(|w| w.cc1ie().clear_bit());
    }
}
