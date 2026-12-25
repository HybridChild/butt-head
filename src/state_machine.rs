use crate::{Config, Event, ServiceTiming};

/// Milliseconds from `since` to `now`, stopping at `u32::MAX`. The subtraction wraps, so no value of `now` can panic.
pub(crate) fn elapsed_ms(since: u64, now: u64) -> u32 {
    u32::try_from(now.wrapping_sub(since)).unwrap_or(u32::MAX)
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Edge {
    Press,
    Release,
}

#[derive(Debug, Clone, Copy)]
enum State {
    Idle,
    Pressed {
        pressed_at: u64,
        next_hold_at: u64,
        click_count: u8,
        hold_level: u8,
    },
    WaitForMultiClick {
        click_count: u8,
        released_at: u64,
    },
}

pub(crate) struct StateMachine {
    state: State,
    config: &'static Config,
}

impl StateMachine {
    pub fn new(config: &'static Config) -> Self {
        Self {
            state: State::Idle,
            config,
        }
    }

    /// Returns the instant the button was pressed if currently in the `Pressed`
    /// state, or `None` otherwise.
    pub fn pressed_at(&self) -> Option<u64> {
        match self.state {
            State::Pressed { pressed_at, .. } => Some(pressed_at),
            _ => None,
        }
    }

    /// Cancels a pending `Click` event by resetting from `WaitForMultiClick`
    /// back to `Idle`. Returns `true` if a pending click was cancelled, `false`
    /// if the state machine was not in `WaitForMultiClick`.
    ///
    /// Call this from an `Event::Release { click_follows: true, .. }` handler
    /// to suppress the upcoming `Click` (e.g. when the release was part of a
    /// multi-button combo gesture).
    pub fn cancel_pending_click(&mut self) -> bool {
        if matches!(self.state, State::WaitForMultiClick { .. }) {
            self.state = State::Idle;
            true
        } else {
            false
        }
    }

    pub fn update(&mut self, edge: Option<Edge>, now: u64) -> (Option<Event>, ServiceTiming) {
        match self.state {
            State::Idle => match edge {
                Some(Edge::Press) => {
                    let next_hold_at = now.wrapping_add(self.config.hold_delay_ms.into());
                    self.state = State::Pressed {
                        pressed_at: now,
                        next_hold_at,
                        click_count: 0,
                        hold_level: 0,
                    };
                    (
                        Some(Event::Press { at: now }),
                        ServiceTiming::Delay(self.config.hold_delay_ms),
                    )
                }
                _ => (None, ServiceTiming::Idle),
            },

            State::Pressed {
                pressed_at,
                next_hold_at,
                click_count,
                hold_level,
            } => match edge {
                Some(Edge::Release) => {
                    let duration_ms = elapsed_ms(pressed_at, now);
                    if hold_level > 0 {
                        // A hold was emitted — this is not a click.
                        self.state = State::Idle;
                        (
                            Some(Event::Release {
                                duration_ms,
                                click_follows: false,
                            }),
                            ServiceTiming::Idle,
                        )
                    } else {
                        let new_count = click_count.saturating_add(1);
                        let at_max = self
                            .config
                            .max_click_count
                            .is_some_and(|max| new_count >= max);
                        self.state = State::WaitForMultiClick {
                            click_count: new_count,
                            released_at: now,
                        };
                        // If we've hit the cap, call back immediately so the
                        // Click event is emitted without waiting for the timeout.
                        let timing = if at_max {
                            ServiceTiming::Immediate
                        } else {
                            ServiceTiming::Delay(self.config.click_timeout_ms)
                        };
                        (
                            Some(Event::Release {
                                duration_ms,
                                click_follows: true,
                            }),
                            timing,
                        )
                    }
                }
                _ => {
                    // No edge — check if the hold deadline has been reached.
                    let elapsed = now.wrapping_sub(pressed_at);
                    let hold_elapsed = next_hold_at.wrapping_sub(pressed_at);

                    if elapsed >= hold_elapsed {
                        let event = Event::Hold {
                            clicks_before: click_count,
                            level: hold_level,
                        };
                        let new_next_hold_at =
                            next_hold_at.wrapping_add(self.config.hold_interval_ms.into());
                        self.state = State::Pressed {
                            pressed_at,
                            next_hold_at: new_next_hold_at,
                            click_count,
                            hold_level: hold_level.saturating_add(1),
                        };
                        (
                            Some(event),
                            ServiceTiming::Delay(self.config.hold_interval_ms),
                        )
                    } else {
                        // Within `hold_delay_ms` or `hold_interval_ms`, so it fits a `u32`.
                        let remaining = (hold_elapsed - elapsed) as u32;
                        (None, ServiceTiming::Delay(remaining))
                    }
                }
            },

            State::WaitForMultiClick {
                click_count,
                released_at,
            } => match edge {
                Some(Edge::Press) => {
                    let next_hold_at = now.wrapping_add(self.config.hold_delay_ms.into());
                    self.state = State::Pressed {
                        pressed_at: now,
                        next_hold_at,
                        click_count,
                        hold_level: 0,
                    };
                    (
                        Some(Event::Press { at: now }),
                        ServiceTiming::Delay(self.config.hold_delay_ms),
                    )
                }
                _ => {
                    // Fire immediately if we've hit max_click_count.
                    let at_max = self
                        .config
                        .max_click_count
                        .is_some_and(|max| click_count >= max);
                    if at_max {
                        self.state = State::Idle;
                        return (
                            Some(Event::Click { count: click_count }),
                            ServiceTiming::Idle,
                        );
                    }

                    let elapsed = elapsed_ms(released_at, now);
                    if elapsed >= self.config.click_timeout_ms {
                        self.state = State::Idle;
                        (
                            Some(Event::Click { count: click_count }),
                            ServiceTiming::Idle,
                        )
                    } else {
                        let remaining = self.config.click_timeout_ms - elapsed;
                        (None, ServiceTiming::Delay(remaining))
                    }
                }
            },
        }
    }
}
