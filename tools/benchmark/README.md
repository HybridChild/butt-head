# benchmark

Measures the CPU cycles that a call to `update()` takes on a Raspberry Pi Pico (RP2040, Cortex-M0+) and a Pico 2 (RP2350, Cortex-M33). What a call costs depends on what the button is doing, so each kind of call has its own row in the report.

Connect the board through a debug probe that [probe-rs](https://probe.rs) supports, such as the Raspberry Pi Debug Probe. The benchmark replaces the program on the board.

```bash
cargo install probe-rs-tools --locked                            # once
rustup target add thumbv6m-none-eabi thumbv8m.main-none-eabihf   # once
./run_benchmark.sh rp2040
./run_benchmark.sh rp2350
```

The script runs the benchmark twice, optimized for speed and for size, and writes both tables to `reports/rp2040_benchmarks.md` or `reports/rp2350_benchmarks.md`.

## What Is Measured

`harness.rs` takes one button through a click and a hold 1000 times, and reads the cycle counter of the core before and after each call. The cycles include calling the function and returning from it, but not reading the counter. The code runs from flash and is in the cache by then, so the first call after a long sleep can take longer.

Each call has to report the event that its row is named after. If one does not, the benchmark stops and the report stays as it was.
