# binary-analyzer

Measures the flash that a main loop with one button and every setting in use takes on two ARM Cortex-M targets: the Cortex-M0+ (`thumbv6m-none-eabi`), which has neither a divide instruction nor 64-bit arithmetic, and the Cortex-M4F (`thumbv7em-none-eabihf`).

```bash
cargo install cargo-binutils && rustup component add llvm-tools   # once
./generate_report.sh
```

The script builds `test-binary/` for both targets, installing them if needed, and writes the flash size, the size of a `ButtHead` and a `Config`, and the largest symbols to `reports/binary_report.md`. The test binary has no runtime and no HAL, so what it measures is the library, the configuration and the call.
