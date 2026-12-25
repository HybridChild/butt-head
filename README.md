# butt-head

A `no_std` Rust library that recognizes the clicks, multi-clicks and holds of a button in embedded systems.

[![Platform](https://img.shields.io/badge/platform-no__std-blue)](https://github.com/HybridChild/butt-head)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green)](https://github.com/HybridChild/butt-head)

## Overview

A pin tells you that a button is down. It does not tell you whether that is a click, the first half of a double click or the start of a hold, because all three begin the same way. **butt-head** works that out from the state of the button and the time:

- **Clicks and multi-clicks**: a double click is one event, not two single clicks
- **Holds** that repeat for as long as the button is down
- **Clicks before a hold**, so that click-and-hold is a gesture of its own
- **A timing hint** with every call, so the device can sleep until something is due or the button changes
- **The same result when a call is late**: a device that was busy does not take a hold for a click

The state of the button and the time go in as plain values, so the library runs on any microcontroller and in a host test. It does not read the pin or the clock, and it does not debounce; [FEATURES.md](docs/FEATURES.md#debouncing) has two recipes for that. [DESIGN.md](docs/DESIGN.md#non-goals) explains where the line is drawn.

## Quick Start

```toml
[dependencies]
butt-head = "0.3"
```

```rust
use butt_head::{ButtHead, Config, Event, ServiceTiming};

// Checked at compile time and stored in flash. These are the defaults.
static CONFIG: Config = Config::new()
    .click_timeout_ms(300)  // The longest pause between the clicks of a double click
    .hold_delay_ms(500)     // How long a press lasts before it is a hold
    .hold_interval_ms(200); // How often a hold repeats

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

## Footprint

| | Size |
|-|------|
| Code in flash, Cortex-M0+ | 557 B |
| Code in flash, Cortex-M4F | 541 B |
| RAM per button | 16 B |

The code sizes are those of a whole main loop with one button, from the [binary report](reports/binary_report.md). Any number of buttons can share a configuration, which takes 16 B of flash.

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
