//! Helpers shared by the test files.

#![allow(dead_code)] // Each test file uses only some of them

use core::num::NonZeroU32;

use butt_head::{ButtHead, Config, Event, ServiceTiming};

/// A click timeout of 200 ms, a hold delay of 500 ms, a hold interval of 250 ms and no
/// maximum click count.
pub static CONFIG: Config = Config::new();

pub fn new_button() -> ButtHead {
    ButtHead::new(&CONFIG)
}

/// Calls `update()` with each `(pressed, now)` and returns the events, each with the time of
/// the call that reported it.
pub fn events(button: &mut ButtHead, calls: &[(bool, u64)]) -> Vec<(u64, Event)> {
    calls
        .iter()
        .filter_map(|&(pressed, now)| Some((now, button.update(pressed, now).event?)))
        .collect()
}

/// A `ServiceTiming::Delay` of `ms` milliseconds, which must not be 0.
pub fn delay(ms: u32) -> ServiceTiming {
    ServiceTiming::Delay(NonZeroU32::new(ms).unwrap())
}
