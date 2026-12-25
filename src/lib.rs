//! `no_std` button input processing for embedded systems.
//!
//! Transforms clean boolean pin states into gesture events — clicks, multi-clicks,
//! and holds — through a configurable state machine. Pure logic: no I/O, no HAL,
//! no interrupts required.
//!
//! The library never reads a clock: `now` is a `u64` clock reading in milliseconds, and
//! every duration is a `u32` of milliseconds.

#![no_std]

mod event;
pub use event::Event;

mod service_timing;
pub use service_timing::ServiceTiming;

mod config;
pub use config::Config;

mod state_machine;

mod butt_head;
pub use butt_head::{ButtHead, UpdateResult};
