# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-25

### Breaking

- **Time is a `u64` of milliseconds**, passed as `now`, and durations are `u32` milliseconds with names in `_ms`. `TimeInstant` and `TimeDuration` are removed, and so are the type parameters of `ButtHead`, `Config`, `Event`, `ServiceTiming` and `UpdateResult`.

  ```rust
  // Before, with two traits implemented for MyInstant and MyDuration
  let mut button = ButtHead::<MyInstant>::new(&CONFIG);
  let result = button.update(pressed, MyInstant::now());
  // After
  let mut button = ButtHead::new(&CONFIG);
  let result = button.update(pressed, millis());
  ```

- **`update()` takes whether the button is pressed** instead of its pin level, and `Config::active_low` is removed.

  ```rust
  // Before, with `active_low: true`
  button.update(pin.is_high(), now);
  // After
  button.update(pin.is_low(), now);
  ```

- **`ButtHead::press_instant()` and the `at` of `Event::Press` are removed.** Both returned the `now` of the call that reported the press, so keep that where you need it.

  ```rust
  // Before
  Some(Event::Press { at }) => pressed_at = at,
  // After
  Some(Event::Press) => pressed_at = now,
  ```

- **`ButtHead::is_pressed()` and `ButtHead::pressed_duration()` are removed.** An application that passes the state of the button and the time already has both. For a combination of buttons, set the time on `Event::Press` and clear it on `Event::Release`:

  ```rust
  // Before
  let together = other.pressed_duration(now).is_some_and(|held| held.as_millis() <= 50);
  // After, with a `pressed_at: Option<u64>` for each button
  let together = other_pressed_at.is_some_and(|at| now - at <= 50);
  ```

- **`Event::Release` no longer has `click_follows`.** It was also `true` for a click that went on to be part of a hold, for which no `Click` is reported. `cancel_pending_click()` returns whether there was a click to cancel.

- **`Config` is built with `const fn`s** instead of a struct literal, and its fields are private. It starts from the defaults: a click timeout of 300 ms, a hold delay of 500 ms, a hold interval of 200 ms and no maximum click count. A `hold_interval_ms` or `max_click_count` of 0 panics, which in a `static` is a compile error.

  ```rust
  // Before
  static CONFIG: Config<MyDuration> = Config {
      active_low: true,
      click_timeout: MyDuration::from_millis(300),
      hold_delay: MyDuration::from_millis(800),
      hold_interval: MyDuration::from_millis(200),
      max_click_count: Some(2),
  };
  // After
  static CONFIG: Config = Config::new().hold_delay_ms(800).max_click_count(2);
  ```

- **`ServiceTiming::Idle` is `ServiceTiming::Forever`, and `Delay` holds a `NonZeroU32`** of milliseconds. The hint says when to call again and not what the button is doing, and a delay of 0 is always `Immediate`.

  ```rust
  // Before
  ServiceTiming::Delay(duration) => sleep(duration),
  ServiceTiming::Idle => wait_for_pin(),
  // After
  ServiceTiming::Delay(ms) => sleep_ms(ms.get()),
  ServiceTiming::Forever => wait_for_pin(),
  ```

### Added

- `ServiceTiming` implements `Ord`, with the most urgent hint first. `a.min(b)` still picks the more urgent of two hints, and the `min()` of an iterator now picks the most urgent of many.
- `ButtHead::new` is a `const fn`, so a button can be a `static`.
- `ButtHead` and `Config` derive `Debug`, and `ButtHead` implements `defmt::Format` with the `defmt` feature.
- `rust-version` in `Cargo.toml`: the crate needs Rust 1.85 or later.
- [docs/FEATURES.md](docs/FEATURES.md), a guide to every feature with recipes for debouncing and for combinations of buttons, and [docs/DESIGN.md](docs/DESIGN.md) with the reasons behind the design.

### Changed

- `update()` is `#[must_use]`, because the event in a dropped result is lost.
- Without a `max_click_count`, a gesture ends at 255 clicks. The count used to stop there while the gesture went on.
- The main loop in `tools/binary-analyzer` takes 557 B of flash on a Cortex-M0+ instead of 1105 B, and 541 B on a Cortex-M4F instead of 569 B. A button takes 16 B of RAM on both.

### Fixed

- What a button does no longer depends on how late `update()` is called. Whatever was due before the button changed is reported first, with a `next_service` of `Immediate`, and the next call reports the change:
  - Two clicks further apart than the click timeout are two clicks, not a double click, even with no call in between.
  - A press longer than the hold delay is a hold, not a click, even with no call before the release.
  - With a `max_click_count`, a press on the very next call after a release no longer swallows the click or takes the count past the maximum.
- A `Hold` that is reported late no longer delays the ones after it.
- Holds that a late call missed are skipped instead of being reported in a burst.
- A `hold_interval` of 0 used to report a `Hold` on every call. It is now rejected.

## [0.2.0] - 2026-02-23

- **`ServiceTiming::Idle` is `ServiceTiming::Forever`, and `Delay` holds a `NonZeroU32`** of milliseconds. The hint says when to call again and not what the button is doing, and a delay of 0 is always `Immediate`.

  ```rust
  // Before
  ServiceTiming::Delay(duration) => sleep(duration),
  ServiceTiming::Idle => wait_for_pin(),
  // After
  ServiceTiming::Delay(ms) => sleep_ms(ms.get()),
  ServiceTiming::Forever => wait_for_pin(),
  ```

### Changed

- `update()` is `#[must_use]`, because a dropped result can be a lost event.
- A button takes 16 bytes of RAM on a 32-bit target.

### Fixed

- What a button does no longer depends on how late `update()` is called. Whatever was due before the button changed is reported first, with a `next_service` of `Immediate`, and the next call reports the change:
  - Two clicks further apart than the click timeout are two clicks, not a double click, even with no call in between.
  - A press longer than the hold delay is a hold, not a click, even with no call before the release.
  - With a `max_click_count`, a press on the very next call after a release no longer swallows the click or takes the count past the maximum.
- A `Hold` that is reported late no longer delays the ones after it.
- Holds that a late call missed are skipped instead of being reported in a burst.

### Added

- `ServiceTiming` is ordered by urgency, so the hint for several buttons is the `min` of theirs.
- `ButtHead::new` is a `const fn`, so a button can be a `static`.
- `ButtHead` and `Config` derive `Debug`.
- `ButtHead::press_instant()` — returns the `TimeInstant` at which the button was last pressed, or `None` if not currently pressed; enables multi-button combo detection
- `Event::Release::click_follows: bool` — `true` when a `Click` event will follow (click gesture), `false` when it ends a hold gesture
- `ButtHead::cancel_pending_click()` — cancels the pending `Click` event when the state machine is in `WaitForMultiClick`, transitioning back to `Idle`; call from an `Event::Release { click_follows: true }` handler to suppress a click that was part of a combo gesture
- `Event::Press { at: I }` — the press timestamp is now carried directly in the event, avoiding the need to call `press_instant()` immediately after handling a `Press` event

- **`ServiceTiming::Idle` is `ServiceTiming::Forever`, and `Delay` holds a `NonZeroU32`** of milliseconds. The hint says when to call again and not what the button is doing, and a delay of 0 is always `Immediate`.

  ```rust
  // Before
  ServiceTiming::Delay(duration) => sleep(duration),
  ServiceTiming::Idle => wait_for_pin(),
  // After
  ServiceTiming::Delay(ms) => sleep_ms(ms.get()),
  ServiceTiming::Forever => wait_for_pin(),
  ```

### Changed

- `Event<D>` is now `Event<D, I>` — the `Press` variant carries the press instant, so `I` is part of the event type; match arms that previously used `Event::Press` must now use `Event::Press { .. }` or `Event::Press { at }`
- `UpdateResult<D>` is now `UpdateResult<D, I>` to match the updated `Event` type
- `TimeInstant` now requires `PartialEq`

## [0.1.0] - 2026-02-21

Initial public release.

- **`ServiceTiming::Idle` is `ServiceTiming::Forever`, and `Delay` holds a `NonZeroU32`** of milliseconds. The hint says when to call again and not what the button is doing, and a delay of 0 is always `Immediate`.

  ```rust
  // Before
  ServiceTiming::Delay(duration) => sleep(duration),
  ServiceTiming::Idle => wait_for_pin(),
  // After
  ServiceTiming::Delay(ms) => sleep_ms(ms.get()),
  ServiceTiming::Forever => wait_for_pin(),
  ```

### Changed

- `update()` is `#[must_use]`, because a dropped result can be a lost event.
- A button takes 16 bytes of RAM on a 32-bit target.

### Fixed

- What a button does no longer depends on how late `update()` is called. Whatever was due before the button changed is reported first, with a `next_service` of `Immediate`, and the next call reports the change:
  - Two clicks further apart than the click timeout are two clicks, not a double click, even with no call in between.
  - A press longer than the hold delay is a hold, not a click, even with no call before the release.
  - With a `max_click_count`, a press on the very next call after a release no longer swallows the click or takes the count past the maximum.
- A `Hold` that is reported late no longer delays the ones after it.
- Holds that a late call missed are skipped instead of being reported in a burst.

### Added

- `ServiceTiming` is ordered by urgency, so the hint for several buttons is the `min` of theirs.
- `ButtHead::new` is a `const fn`, so a button can be a `static`.
- `ButtHead` and `Config` derive `Debug`.
- `ButtHead` state machine processing boolean pin states into gesture events
- `Event` enum: `Press`, `Release { duration }`, `Click { count }`, `Hold { clicks_before, level }`
- `Config` with `active_low`, `click_timeout`, `hold_delay`, `hold_interval`, `max_click_count`
- `max_click_count` — emit `Click` immediately when a click cap is reached, without waiting for `click_timeout`
- `ButtHead::is_pressed()` and `pressed_duration()` for multi-button combo support
- `ServiceTiming` scheduling hint (`Idle`, `Delay`, `Immediate`) for power-efficient firmware loops
- `TimeDuration` and `TimeInstant` traits for HAL-agnostic time integration
- Optional `defmt` feature for structured RTT logging
- `no_std` by default; verified on `thumbv6m-none-eabi` and `thumbv7em-none-eabihf`
- Examples: native (`std::time`), STM32 bare-metal (SysTick), STM32 Embassy

[Unreleased]: https://github.com/HybridChild/butt-head/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/HybridChild/butt-head/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/HybridChild/butt-head/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/HybridChild/butt-head/releases/tag/v0.1.0
