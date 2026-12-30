#![no_std]
#![no_main]

#[path = "../../harness.rs"]
mod harness;

use rp235x_hal::watchdog::Watchdog;
use rp235x_hal::{Clock, block::ImageDef, clocks::init_clocks_and_plls, entry, pac};
use rtt_target::rtt_init_print;

/// The chip only boots an image that has this block.
#[unsafe(link_section = ".start_block")]
#[used]
static IMAGE_DEF: ImageDef = ImageDef::secure_exe();

/// The crystal of the Pico 2.
const XOSC_CRYSTAL_FREQ: u32 = 12_000_000;

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let core = cortex_m::Peripherals::take().unwrap();
    let mut pac = pac::Peripherals::take().unwrap();

    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    let clocks = init_clocks_and_plls(
        XOSC_CRYSTAL_FREQ,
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
