# butt-head

A `no_std` Rust library that recognizes the clicks, multi-clicks and holds of a button in embedded systems.

[![Platform](https://img.shields.io/badge/platform-no__std-blue)](https://github.com/HybridChild/butt-head)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green)](https://github.com/HybridChild/butt-head)

## Overview

A pin tells you that a button is down. It does not tell you whether that is a click, the first half of a double click or the start of a hold, because all three begin the same way. **butt-head** works that out. The application calls `update()` with the state of the button and the time, and gets back what the person did:

| The person | The application gets |
|------------|----------------------|
| clicks | `Click { count: 1 }` |
| double-clicks | `Click { count: 2 }` |
| clicks *n* times in quick succession | `Click { count: n }` |
| holds the button down | `Hold { clicks_before: 0, level: 0 }`, then `level: 1`, `level: 2` and so on until it is released |
| clicks *n* times, then holds | `Hold { clicks_before: n, level: 0 }`, then `level: 1`, `level: 2` and so on until it is released |

However many clicks there are, they are reported as one event: a double click has no `Click { count: 1 }` before it. `Hold` repeats at a fixed interval, and `level` counts the repeats, so an application can act once per hold, keep changing a value, or change it in bigger steps the longer the button is held. There are also `Press` and `Release` events for momentary actions, such as an LED that is lit only while the button is down.

Each call also returns a hint that says how long the device can sleep if the button does not change, so it [does not have to poll](docs/FEATURES.md#sleeping-on-the-timing-hint).

The library goes by the times it is given, not by when it is called. A device that is sometimes busy can record each press and release when it happens, and [pass them on later](docs/FEATURES.md#late-calls).

The state of the button and the time go in as plain values, so there is no HAL to depend on, and gestures can be tested without hardware. Debouncing is [up to the application](docs/FEATURES.md#debouncing). [DESIGN.md](docs/DESIGN.md#non-goals) explains where the line is drawn.

## Quick Start

```toml
[dependencies]
butt-head = "0.3"
```

```rust
use butt_head::{ButtHead, Config, Event, ServiceTiming};

// Checked at compile time and stored in flash. These are the defaults.
static CONFIG: Config = Config::new()
    .click_timeout_ms(200)  // The longest pause between the clicks of a double click
    .hold_delay_ms(500)     // How long a press lasts before it is a hold
    .hold_interval_ms(250); // How often a hold repeats

let mut button = ButtHead::new(&CONFIG);

loop {
    // The button connects the pin to ground, and `millis()` is your clock
    let pressed = pin.is_low();
    let result = button.update(pressed, millis());

    match result.event {
        Some(Event::Click { count: 1 }) => next_track(),
        Some(Event::Click { count: 2 }) => previous_track(),
        Some(Event::Hold { level: 0, .. }) => power_off(),
        _ => {}
    }

    // Sleep until the button changes, or until something else is due
    match result.next_service {
        ServiceTiming::Immediate => {}
        ServiceTiming::Delay(ms) => {
            sleep_until_change_or(pressed, ms.get());
        }
        ServiceTiming::Forever => sleep_until_change(pressed),
    }
}
```

## Footprint and Speed

| | Size |
|-|------|
| Code in flash, Cortex-M0+ | 505 B |
| Code in flash, Cortex-M4F | 521 B |
| RAM per button | 12 B |

The code sizes are those of a whole main loop with one button, from the [binary report](reports/binary_report.md). Any number of buttons can share a configuration, which takes 16 B of flash.

| | Time |
|-|------|
| Slowest `update()`, Cortex-M0+ at 125 MHz | 5.1 µs |
| Slowest `update()`, Cortex-M33 at 150 MHz | 2.9 µs |

The slowest call is one that reports a `Hold`. The times are averages measured on an [RP2040](reports/rp2040_benchmarks.md) and an [RP2350](reports/rp2350_benchmarks.md), with the code optimized for size as in the table above. Optimized for speed, the same calls take about half as long.

## Documentation

- **[FEATURES.md](docs/FEATURES.md)** - Every feature with examples, from single clicks to combinations of buttons
- **[DESIGN.md](docs/DESIGN.md)** - How the library tells gestures apart, and the reasons behind the design
- **[API reference](https://docs.rs/butt-head)** - Every public type and method on docs.rs
- **[examples/](examples/README.md)** - Programs for a terminal and the NUCLEO-F072RB, bare metal and with Embassy

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
