# CLAUDE.md

**butt-head** is a `no_std` Rust library that recognizes the clicks, multi-clicks and holds of a button from whether it is down and what time it is.

## Where Things Are Explained

Each fact has one home. Correct it there rather than restating it elsewhere, this file included.

| Source | Holds | Read it before |
|--------|-------|----------------|
| [README.md](README.md) | What the crate is for, one complete example, headline numbers | |
| [docs/FEATURES.md](docs/FEATURES.md) | How the API is used, with recipes | writing example or user-facing code |
| [docs/DESIGN.md](docs/DESIGN.md) | The mechanism, the priorities, the non-goals, and the decisions with their prices | changing behavior, or assessing the crate |
| rustdoc | The contract of a single declaration, and the reason behind it | changing that declaration |
| `reports/` | Measured flash, RAM and cycles per `update()` | making a claim about size or speed |
| [CHANGELOG.md](CHANGELOG.md) | User-visible changes, under `[Unreleased]` until a release | finishing a user-visible change |

## Invariants of `src/`

DESIGN.md gives the reason for each.

- `no_std` with no heap and no `unsafe` (`#![forbid(unsafe_code)]`). The only dependency is the optional `defmt` feature, which derives `defmt::Format`.
- The library reads no clock and touches no hardware. `now` is a `u64` of milliseconds passed in, and durations are `u32` milliseconds with names in `_ms`.
- What was due before the button changed is reported before the change. A call that returns the older event leaves the change for the next one, and its hint is `Immediate`.
- What a button does depends on the time passed with each change, never on how late a due event is reported. Only repeated holds can be skipped, and the first hold of a press always has level 0.
- Everything that changes is in the `State` enum. Whether something is due, how late it is and what the hint says all come from `wait()`.
- Clock arithmetic wraps, on the lower 32 bits of each reading. No value of `now` can make a call panic.
- No division. thumbv6m has no instruction for it, so a `/` or `%` on values the compiler cannot see links a routine of about 420 bytes.
- A broken setting panics in a `const fn` of `Config`, which in a `static` is a compile error. `ButtHead::new()` and `update()` cannot fail.

## Writing Code Against the API

FEATURES.md is the reference. The mistakes most easily made:

- `update()` takes whether the button is down, so a button that pulls its pin low passes `pin.is_low()`.
- The hint only covers what happens without a change of the button. A device that sleeps on it also has to wake up when the pin changes.
- Wait for the level that differs from the one that was passed, not for an edge. An edge between reading the pin and starting to wait goes unnoticed.
- `Immediate` means another event is due, so call again before sleeping.
- A double click is one `Click { count: 2 }`. No `Click { count: 1 }` comes before it.
- Clicks before a hold are only reported in its `clicks_before`.
- `cancel_pending_click()` belongs on the `Release`. Later the click may have been reported already.
- Do not derive `now` from a 32-bit microsecond counter by dividing. It has to wrap at 2^32 ms or not at all.
- The library does not debounce.

## Testing

- Tests live in `tests/`, one file per area, and use the public API only. `src/` holds no `#[cfg(test)]`.
- A test's name is a sentence about what the button or the hint does. Most tests compare every event of a sequence of calls, through `events()` in `tests/common/mod.rs`.
- `tests/late_call_tests.rs` runs random presses through an application that wakes up late and through one that polls every millisecond, and compares their events with those of a punctual one. A change to the timing has to keep both properties.
- `tests/docs.rs` compiles every `rust` block of README.md and FEATURES.md. A name that a block leaves to the reader goes into its prelude.
- The `compile_fail` doctests on `Config` show that a broken setting does not compile. Its message is tested in `tests/config_tests.rs`.
- New behavior needs tests.

## Commands

`scripts/ci-local` runs what CI runs, and `scripts/ci-local clippy test` only the steps it names. Run it before committing.

```bash
cargo test
cargo clippy --all-targets --all-features -- -D warnings
scripts/format.sh                          # formats every crate in the repository
tools/binary-analyzer/generate_report.sh   # measures flash and RAM into reports/
tools/benchmark/run_benchmark.sh rp2040    # or rp2350: measures cycles on a connected board into reports/
```

The examples under `examples/` and the tools under `tools/` are separate crates.

## Documentation Standards

- Write each markdown paragraph as one line and let editors soft-wrap it. Wrap doc comments in the source.
- Document what exists, not what might or what used to.
- FEATURES.md reads from top to bottom: introduce a concept before relying on it, and explain how two features interact in the section of the later one.
- Take numbers from `reports/`.

## Terminology

- "button" for the physical one and the `ButtHead` that follows it; "down" and "up" for its state, "change" for going from one to the other
- "press" and "release" for the two changes; "click" for a press that ends before it is a hold; "hold" for one that lasts longer
- "gesture" for everything from the first press to the `Click`, or to the release of a hold
- "due" for an event whose time has come, whether or not a call has reported it
- "hint" for the `ServiceTiming` returned
- "butt-head" for the project
