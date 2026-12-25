#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Recognizes the clicks, multi-clicks and holds of a button in embedded systems.
//!
//! Pass whether the button is down, and the time, to [`ButtHead::update()`]. It returns the
//! [`Event`] that the two add up to, if any, and a [`ServiceTiming`] that says how long the
//! device can sleep unless the button changes. A [`Config`] sets how long a hold and the
//! pause between two clicks take.
//!
//! ```
//! use butt_head::{ButtHead, Config, Event};
//!
//! static CONFIG: Config = Config::new();
//!
//! let mut button = ButtHead::new(&CONFIG);
//! assert_eq!(button.update(true, 0).event, Some(Event::Press));
//! assert_eq!(button.update(false, 80).event, Some(Event::Release { duration_ms: 80 }));
//! // No second press within 300 ms, so it was a single click.
//! assert_eq!(button.update(false, 380).event, Some(Event::Click { count: 1 }));
//! ```
//!
//! The library reads no clock and no pin. `now` is a `u64` clock reading in milliseconds, and
//! every duration is a `u32` of milliseconds.
//!
//! The [feature guide](https://github.com/HybridChild/butt-head/blob/main/docs/FEATURES.md)
//! shows how to use it, and the
//! [design document](https://github.com/HybridChild/butt-head/blob/main/docs/DESIGN.md) gives
//! the reasons behind it.

mod butt_head;
mod config;
mod event;
mod service_timing;

pub use butt_head::{ButtHead, UpdateResult};
pub use config::Config;
pub use event::Event;
pub use service_timing::ServiceTiming;
