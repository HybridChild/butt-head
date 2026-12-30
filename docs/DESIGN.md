# Design

**butt-head** turns the state of a button and the time into gesture events: clicks, multi-clicks and holds. It is a `no_std` crate with no heap and no `unsafe`.

This document explains why the crate works the way it does, for anyone who wants to change it or judge whether it fits. A reason that concerns a single declaration is in that declaration's rustdoc.

Part 1 starts from the problem and works out the mechanism that solves it. Part 2 gives the decisions involved in building that mechanism as a Rust crate for small microcontrollers.

## Contents

- [Part 1: The mechanism](#part-1-the-mechanism)
  - [The problem](#the-problem)
  - [What a button waits for](#what-a-button-waits-for)
  - [The timing hint](#the-timing-hint)
  - [When a call is late](#when-a-call-is-late)
  - [Non-goals](#non-goals)
- [Part 2: The decisions](#part-2-the-decisions)
  - [Priorities](#priorities)
  - [Time](#time)
  - [State](#state)
  - [Events](#events)
  - [The hint](#the-hint)
  - [Configuration](#configuration)

## Part 1: The mechanism

### The problem

Reading a button looks like one line of code: check whether the pin is low. That tells an application whether the button is down, but not what the person is doing with it:

- **A click cannot be told from the start of a double click.** When the button comes up, another press may still follow. The only way to know is to wait and see.
- **A press can turn into a hold.** The button is down in both cases, and nothing on the pin changes at the moment it has been down long enough.
- **The device wants to sleep in between.** An application that sleeps until the pin changes misses the two moments above, because the pin changes at neither of them.
- **The device is sometimes busy.** If it looks at the button late, a hold can already be over, and the second of two separate clicks can look like the second half of a double click.

What a press means depends on time as well as on the pin, and an application that handles only the pin gets all four wrong. **butt-head** follows both.

### What a button waits for

At any moment a button is in one of three states. Each waits for the button to change, and the last two also for a deadline:

| State | The button is | A change is | The deadline means |
|-------|---------------|-------------|--------------------|
| Idle | up, with nothing to report | a press | - |
| Pressed | down | a release | the press is a hold, or the hold repeats |
| Clicked | up after a click | another press of the same gesture | the wait for another press is over, so the gesture is a click |

The application passes whether the button is down, and the time, to `update()`. That takes the button from one state to the next, and returns each step as an event, with a hint that says how far away the deadline is. Here is a double click, with the default timing. All times are in milliseconds:

```text
  button   ███████___________███████___________________________
  time     0      100        250    350           550
  event    Press  Release    Press  Release       Click, count 2
  hint     500    200        500    200           Forever
```

And here is a hold:

```text
  button   █████████████████████████████████████████████████████████████_______
  time     0                                   500               750    850
  event    Press                               Hold              Hold   Release
  hint     500                                 250               250    Forever
```

A press that has become a hold is not a click any more, so its release ends the gesture. If clicks came before it, the hold carries their number, which makes click-and-hold a gesture of its own.

### The timing hint

The hint is what lets the device sleep. Nothing happens before it has passed unless the button changes, so an application that sleeps until either of the two finds every event at the same millisecond as one that polls all the time.

### When a call is late

A device that is writing to flash or updating a display cannot call at the deadline. The gesture must not turn into another one because of that, so one rule covers every call: **what was due before the button changed is reported before the change.**

Here the call at 300 ms never came, and a press is what wakes the device:

```text
  button   ███████________________________________________________________________████████______________
  time     0      100            300                                              1000
  due                            Click
  call     Press  Release        (none)                                           Click, and in the next call Press
```

The call at 1000 ms finds two things: the click that was due at 300 ms, and the press. If it took the press first, the two clicks would become a double click. In the same way, a release that is found before the hold that was due would turn a long press into a click.

A call reports one event, so it returns the click and leaves the press where it is. The hint asks for another call at once, and since the state still says that the button is up, that call finds the press.

**Holds that a late call missed are skipped.** The call reports one hold, and the next comes when it would have come anyway. Reporting all of them would make a jump that should have moved step by step. The level counts the holds that were reported, so the first one always has level 0, and an application that starts something there never misses it.

The rule makes up for a late call, but not for a wrong time. The library takes a change to have happened at the time passed with it, so an application that notices a press or release late has to pass the time at which it happened, not the current time. Otherwise a short click that is noticed late can look like a hold.

### Non-goals

**A feature belongs in butt-head only if moving it into the application would lose something.** Clicks, holds and the hint pass, because the application would have to keep the same state and the same deadlines to work any of them out. These do not pass, and belong to the application:

- **Reading the pin and the clock.** Both go in as plain values, so a host test runs exactly the code the device runs. Which level means that the button is down is part of reading the pin: a button that pulls its pin low passes `pin.is_low()`.
- **Debouncing.** How long the contacts bounce depends on the switch and its circuit, and filtering the pin before the call loses nothing. [FEATURES.md](FEATURES.md#debouncing) has a recipe for an application that sleeps and one for an application that polls.
- **Combinations of buttons.** Which buttons belong together, and what pressing them together means, is different in every application. The time of each press is all it takes to decide, and the application has that. The one thing it cannot do from outside is to stop a click that has not been reported yet, so there is [`cancel_pending_click()`](FEATURES.md#combinations-of-buttons).
- **Questions about the button**, such as whether it is down, since when and for how long. The application passed both in, or learned them from the events.

## Part 2: The decisions

### Priorities

When two good properties pull against each other, the higher one wins. Where that has a price, the entry names it.

1. **The device does what the person pressing the button expects.** A double click is never two single clicks, a hold is never a click, and neither depends on how late a call is, as long as each change of the button is passed with the time at which it happened. The price is that a click is reported only once the wait for another is over.
2. **The crate has as few concepts as a button needs.** There is one call, with four events and three hints. The price is that the application debounces, and combines buttons, itself.
3. **A broken setting fails to compile, and nothing after it can fail.** The [configuration](#configuration) is checked where it is built, and `update()` has a defined result for every input.
4. **The cost of `update()` is bounded, and it links no division.** A call that comes an hour late takes about as long as a punctual one, as measured on an [RP2040](../reports/rp2040_benchmarks.md) and an [RP2350](../reports/rp2350_benchmarks.md). The price is that a call reports at most one event, so two that are due take two calls.
5. **Flash and RAM are spent on the properties above.** They are measured in [`reports/`](../reports/binary_report.md), never estimated.

### Time

**A clock reading is a `u64` of milliseconds, passed in as `now`, and a duration is a `u32` of milliseconds.** The library holds no clock, so a button can live in a `static`, a test passes plain numbers, and one reading serves every button in a pass of the main loop. Milliseconds are finer than any finger, and the names of all durations end in `_ms`, so nothing has to be wrapped in a type of its own.

**A button keeps the lower 32 bits of each reading.** Only the difference between two readings matters, and in 32 bits that is right for 49.7 days. This has two consequences:

- A button takes [12 bytes of RAM](../reports/binary_report.md) on a 32-bit target.
- A 32-bit millisecond counter cast to `u64` wraps every 49.7 days, and a gesture that is under way comes out right.

**A clock that steps back ends the wait.** The difference wraps to nearly 49.7 days, so the click or the hold that was pending is reported at once. Every difference has a defined result, and no value of `now` can make a call panic.

**Never make time generic.** A trait for instants and durations looks portable, but every comparison is in milliseconds, so it only adds a conversion. It would put a type parameter on every type in the crate, and each application would have to wrap its platform's time types to implement the trait for them. A `const fn` cannot call a trait method either, so no configuration that converts its durations could be a `static`.

### State

**One enum holds everything that changes.** Each state carries only the times and counts that mean something in it, so none can be stale. Whether the button was down at the last call is not stored beside it, because the state says so. That is also what makes a change that was left for the next call come up again by itself.

**One function says what a state waits for.** `wait()` returns since when and for how long. Whether something is due, how late the call is and what the hint says all follow from those two numbers, so they cannot contradict each other.

### Events

**`Press` and `Release` come at once, and `Click` when it is certain.** A momentary control has to follow the button position, while an action has to wait until it is clear which one was meant.

**Never report a click before it is certain.** Reporting a single click at once and correcting it to a double click later would feel faster, but the application would already have acted on the first. An application that has no double click sets a `max_click_count` of 1, and then its clicks are certain at once.

**A gesture without a maximum click count ends at 255 clicks.** Not setting one is the same as setting 255, so the count always fits a `u8` and there is no second case to handle.

**A hold repeats**, because the application would otherwise need a timer of its own to keep changing a value while the button is down. One that acts once matches on level 0.

### The hint

**The hint is a schedule, not a status.** `ServiceTiming` only says when to call again. What the button is doing is told by the events. The variants are ordered by urgency, so an application with several buttons takes the `min()` of their hints.

**`Immediate` is not a delay of 0.** On some hardware a timer that is set to 0 never goes off, and the device would sleep through the event. `Delay` therefore holds a `NonZeroU32`. The price is a third case in every application.

### Configuration

**The configuration is a `&'static Config`.** It sits in flash and any number of buttons share it, so a button holds only the reference and its state.

**Only building a configuration can fail.** Each setting is checked where it is given, which in a `static` is at compile time, and it cannot change afterwards. `ButtHead::new` is therefore `const` and infallible, so a button can itself be a `static`.

**A chain of methods, not a struct literal.** Three of the settings are durations, and a method for each keeps them from being swapped. A configuration names only the settings that differ from the defaults, which suit most devices: 200 ms between clicks, 500 ms to a hold and 250 ms between repeats.
