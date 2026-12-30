#![no_std]
#![no_main]

#[path = "../../harness.rs"]
mod harness;

use rp_pico::entry;
use rp_pico::hal::{Clock, clocks::init_clocks_and_plls, pac, watchdog::Watchdog};
use rtt_target::rtt_init_print;

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let core = pac::CorePeripherals::take().unwrap();
    let mut pac = pac::Peripherals::take().unwrap();

    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    let clocks = init_clocks_and_plls(
        rp_pico::XOSC_CRYSTAL_FREQ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    harness::run(core.SYST, clocks.system_clock.freq().to_Hz())
}
