use core::num::NonZeroU32;

use crate::{Config, Event, ServiceTiming};

/// What a call to [`ButtHead::update()`] found.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct UpdateResult {
    /// What happened, if anything did.
    pub event: Option<Event>,
    /// When to call `update()` again.
    pub next_service: ServiceTiming,
}

/// Recognizes the clicks and holds of one button.
///
/// The button must not bounce: each bounce would count as a press.
///
/// It is not `Copy`, so that `update()` cannot be called on a copy by accident, which would
/// leave the original unaware that the button changed.
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ButtHead {
    state: State,
    config: &'static Config,
}

/// What the button is doing, with the times and counts that belong to it.
///
/// A time is the lower 32 bits of a clock reading. Only the differences between them are
/// used, and those come out right across a wrap of either width.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
enum State {
    /// Up, with nothing to report.
    Idle,
    /// Down.
    Pressed {
        pressed_at: u32,
        /// When the last hold was due, or `pressed_at` before the first one.
        waiting_since: u32,
        clicks_before: u8,
        /// The level of the next hold, which is 0 for as long as the press can be a click.
        next_level: u8,
    },
    /// Up after a click, which is reported once no other can follow.
    Clicked { released_at: u32, count: u8 },
}

impl ButtHead {
    /// Creates a button that is up.
    pub const fn new(config: &'static Config) -> Self {
        Self {
            state: State::Idle,
            config,
        }
    }

    /// Returns what the button did, and when to call again.
    ///
    /// `pressed` is whether the button is down, which for one that pulls its pin low is
    /// `pin.is_low()`. `now` is a clock reading in milliseconds, from any starting point.
    ///
    /// A call reports at most one event. If something was due before the button changed, the
    /// call reports that and leaves the change to the next one, which `next_service` asks for
    /// at once.
    #[must_use = "a dropped event is lost, and nothing reports it again"]
    pub fn update(&mut self, pressed: bool, now: u64) -> UpdateResult {
        let now = now as u32;
        let event = self
            .take_due(now)
            .or_else(|| self.take_change(pressed, now));

        UpdateResult {
            event,
            next_service: self.next_service(pressed, now),
        }
    }

    /// Drops a click that has not been reported yet, and returns whether there was one.
    ///
    /// Call it on the [`Event::Release`] of a press that turned out to mean something else,
    /// such as one that was part of a combination of buttons. The clicks before it in the
    /// same gesture are dropped too.
    pub fn cancel_pending_click(&mut self) -> bool {
        let pending = matches!(self.state, State::Clicked { .. });
        if pending {
            self.state = State::Idle;
        }
        pending
    }

    /// What the state waits for besides a change of the button: since when, and for how many
    /// milliseconds.
    fn wait(&self) -> Option<(u32, u32)> {
        match self.state {
            State::Idle => None,
            State::Pressed {
                waiting_since,
                next_level,
                ..
            } => Some((
                waiting_since,
                if next_level == 0 {
                    self.config.hold_delay_ms
                } else {
                    self.config.hold_interval_ms
                },
            )),
            State::Clicked { released_at, count } => Some((
                released_at,
                if count < self.config.max_click_count {
                    self.config.click_timeout_ms
                } else {
                    0
                },
            )),
        }
    }

    /// Reports the hold or the click that is due at `now`, if one is.
    fn take_due(&mut self, now: u32) -> Option<Event> {
        let (since, wait_ms) = self.wait()?;
        let late_ms = now.wrapping_sub(since).checked_sub(wait_ms)?;

        match &mut self.state {
            State::Idle => None,
            State::Pressed {
                waiting_since,
                clicks_before,
                next_level,
                ..
            } => {
                let level = *next_level;
                *next_level = level.saturating_add(1);
                // The remainder skips the holds that a late call missed.
                let late_ms = remainder(late_ms, self.config.hold_interval_ms);
                *waiting_since = now.wrapping_sub(late_ms);
                Some(Event::Hold {
                    clicks_before: *clicks_before,
                    level,
                })
            }
            State::Clicked { count, .. } => {
                let count = *count;
                self.state = State::Idle;
                Some(Event::Click { count })
            }
        }
    }

    /// Reports the press or the release if the button has changed.
    fn take_change(&mut self, pressed: bool, now: u32) -> Option<Event> {
        match self.state {
            State::Pressed {
                pressed_at,
                clicks_before,
                next_level,
                ..
            } if !pressed => {
                self.state = if next_level == 0 {
                    // Cannot overflow: a gesture at the maximum click count takes no more
                    // presses, so `clicks_before` is below it.
                    State::Clicked {
                        released_at: now,
                        count: clicks_before + 1,
                    }
                } else {
                    State::Idle
                };
                Some(Event::Release {
                    duration_ms: now.wrapping_sub(pressed_at),
                })
            }
            State::Idle if pressed => Some(self.press(0, now)),
            State::Clicked { count, .. } if pressed => Some(self.press(count, now)),
            _ => None,
        }
    }

    fn press(&mut self, clicks_before: u8, now: u32) -> Event {
        self.state = State::Pressed {
            pressed_at: now,
            waiting_since: now,
            clicks_before,
            next_level: 0,
        };
        Event::Press
    }

    fn next_service(&self, pressed: bool, now: u32) -> ServiceTiming {
        if pressed != matches!(self.state, State::Pressed { .. }) {
            return ServiceTiming::Immediate;
        }
        match self.wait() {
            None => ServiceTiming::Forever,
            Some((since, wait_ms)) => {
                let remaining_ms = wait_ms.saturating_sub(now.wrapping_sub(since));
                NonZeroU32::new(remaining_ms).map_or(ServiceTiming::Immediate, ServiceTiming::Delay)
            }
        }
    }
}

/// `value % divisor`, by long division in base 2.
///
/// Never use `%` here: thumbv6m has no divide instruction, so it links a 420-byte routine.
fn remainder(mut value: u32, divisor: u32) -> u32 {
    for shift in (0..u32::BITS).rev() {
        // Then `divisor << shift` is at most `value`, so it does not overflow.
        if value >> shift >= divisor {
            value -= divisor << shift;
        }
    }
    value
}
