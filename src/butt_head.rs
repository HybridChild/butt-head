use crate::config::Config;
use crate::event::Event;
use crate::service_timing::ServiceTiming;
use crate::state_machine::{Edge, StateMachine, elapsed_ms};

/// The result of a single `update()` call.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct UpdateResult {
    /// The event produced by this update, if any.
    pub event: Option<Event>,
    /// When to call `update()` again. See [`ServiceTiming`].
    pub next_service: ServiceTiming,
}

/// Button input processor.
///
/// Expects clean, debounced input. If your button is subject to mechanical
/// bounce, debounce the signal before passing it to `update()`.
pub struct ButtHead {
    prev_input: bool,
    state_machine: StateMachine,
}

impl ButtHead {
    /// Creates a new `ButtHead` instance with the given configuration.
    pub fn new(config: &'static Config) -> Self {
        Self {
            prev_input: false,
            state_machine: StateMachine::new(config),
        }
    }

    /// Returns `true` if the button is currently physically pressed.
    pub fn is_pressed(&self) -> bool {
        self.prev_input
    }

    /// Returns the instant at which the button was last pressed, or `None` if
    /// the button is not currently pressed.
    pub fn press_instant(&self) -> Option<u64> {
        self.state_machine.pressed_at()
    }

    /// Returns for how many milliseconds the button has been continuously held, or
    /// `None` if it is not currently pressed.
    pub fn pressed_duration_ms(&self, now: u64) -> Option<u32> {
        self.state_machine
            .pressed_at()
            .map(|at| elapsed_ms(at, now))
    }

    /// Cancels the pending `Click` event when the state machine is in
    /// `WaitForMultiClick`. Returns `true` if cancelled, `false` if the state
    /// machine was not waiting for a click (nothing to cancel).
    ///
    /// Call this from an `Event::Release { click_follows: true, .. }` handler
    /// to suppress the upcoming `Click` (e.g. when the release was part of a
    /// multi-button combo gesture). The state machine returns to `Idle` and no
    /// `Click` event will fire.
    pub fn cancel_pending_click(&mut self) -> bool {
        self.state_machine.cancel_pending_click()
    }

    /// Advances the state machine.
    ///
    /// `pressed` is whether the button is down, which for a button that pulls its
    /// pin low is `pin.is_low()`. `now` is the clock reading in milliseconds, and any value is accepted. Returns the resulting event and the
    /// recommended time for the next call.
    pub fn update(&mut self, pressed: bool, now: u64) -> UpdateResult {
        let edge = if pressed != self.prev_input {
            self.prev_input = pressed;
            Some(if pressed { Edge::Press } else { Edge::Release })
        } else {
            None
        };

        let (event, next_service) = self.state_machine.update(edge, now);

        UpdateResult {
            event,
            next_service,
        }
    }
}
