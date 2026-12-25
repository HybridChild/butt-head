# Examples

Each directory is a separate crate. Run an example from its directory with `cargo run --release`. The ones for the NUCLEO-F072RB need [probe-rs](https://probe.rs), and log over the board's own debug probe.

| Example | Runs on | Shows |
|---------|---------|-------|
| [`native`](native/) | A terminal with mouse support | The library with no hardware: the left mouse button is the button |
| [`stm32f0`](stm32f0/) | NUCLEO-F072RB, bare metal | Sleeping on the timing hint with a hardware timer and a pin interrupt |
| [`stm32f0-embassy`](stm32f0-embassy/), `--bin single_button` | NUCLEO-F072RB, Embassy | Sleeping on the timing hint with `with_timeout` |
| [`stm32f0-embassy`](stm32f0-embassy/), `--bin dual_button` | NUCLEO-F072RB, Embassy | Two buttons in one task, where pressing both is a gesture of its own, and debouncing |

All of them use the on-board user button (PC13) except `native`. `dual_button` needs a second button between PA0 (Arduino header A0) and GND. The firmware turns on the internal pull-up, so it takes no resistor.
