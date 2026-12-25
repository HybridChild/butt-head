# Design

**butt-head** turns the state of a button into what the person pressing it meant: a click, a double click or a hold. It is a `no_std` crate with no heap and no `unsafe`.

This document explains why the crate works the way it does, for anyone who wants to change it or judge whether it fits. A reason that concerns a single declaration is in that declaration's rustdoc.

Part 1 starts from the problem and works out the mechanism that solves it. Part 2 gives the decisions involved in building that mechanism as a Rust crate for small microcontrollers.

## Contents

- [Part 1: The mechanism](#part-1-the-mechanism)
  - [The problem](#the-problem)
  - [Waiting for an edge or a deadline](#waiting-for-an-edge-or-a-deadline)
  - [The timing hint](#the-timing-hint)
  - [Non-goals](#non-goals)
- [Part 2: The decisions](#part-2-the-decisions)
  - [Priorities](#priorities)
  - [Time](#time)
  - [Events](#events)
  - [Configuration](#configuration)

## Part 1: The mechanism

### The problem

Reading a button looks like one line of code: check whether the pin is low. That tells an application whether the button is down, but not what the person is doing with it:

- **A click cannot be told from the start of a double click.** When the button comes up, a second press may still follow. The only way to know is to wait and see.
- **A press can turn into a hold.** The button is down in both cases, and nothing on the pin changes at the moment a press has lasted long enough to be a hold.
- **The device wants to sleep in between.** Nearly all of a button's life is spent waiting, but an application that sleeps until the pin changes misses the two moments above, because the pin does not change at either of them.

All three come from the same thing: what a press means depends on time as well as on the pin.

### Waiting for an edge or a deadline

At any moment, a button is in one of three states, and each waits for the pin to change, for a deadline to pass, or for whichever comes first:

| State | The button is | An edge means | The deadline means |
|-------|---------------|---------------|--------------------|
| Idle | up, with nothing to report | a press | there is none |
| Pressed | down | a release | a hold, and then the next one |
| Waiting | up after a click | another press of the same gesture | the clicks are over |

The application passes the pin and the time to `update()`, which moves the button from state to state and reports each move as an event. Here is a double click, and then a press that is held, with a click timeout of 300 ms, a hold delay of 500 ms and a hold interval of 200 ms:

```text
  button  ____████████______████████_____________________
  time        0      100    250    350            650
  event     Press  Release Press  Release        Click, count 2
  wait       500     300    500    300            until pressed

  button  ____███████████████████████████████████________
  time        0                  500      700    800
  event     Press               Hold 0   Hold 1  Release
  wait       500                 200      200    until pressed
```

A press that was reported as a hold is not a click as well, so its release ends the gesture. A press that follows a click and turns into a hold reports the clicks before it with the hold, which gives an application click-and-hold as a gesture of its own.

### The timing hint

The last line of each diagram is what lets the device sleep. Every call to `update()` returns how long nothing will happen unless the pin changes, so the application can sleep until the pin changes or that time has passed.

### Non-goals

**A feature belongs in butt-head only if moving it into the application would lose something.** Recognizing clicks and holds passes, because both need the time of the last edge and what came before it. These do not pass, and belong to the application:

- **Reading the pin and keeping time.** Whether the button is pressed goes in as a `bool` and the time as a number, so a host test runs exactly the code the device runs. Which pin level means pressed is part of reading the pin: a button that pulls its pin low passes `pin.is_low()`.
- **Debouncing.** How long contacts bounce is a property of the switch and its circuit, and filtering them before the call loses nothing.
- **Gestures over several buttons.** Which buttons form a pair, and what pressing both means, is different in every application. `cancel_pending_click()` is the one thing the application cannot do from outside.

## Part 2: The decisions

### Priorities

When two good properties pull against each other, the higher one wins. Where that has a price, the entry names it.

1. **The device does what the person pressing the button expects.** The price is that a click is reported late, once a second press can no longer follow.
2. **The crate has as few concepts as a button needs.** The price is that the application debounces, and combines buttons, itself.
3. **A broken setting fails to compile, and nothing after it can fail.** The configuration is checked where it is built, and `update()` returns an event and a hint in every state.
4. **The cost of `update()` is bounded and low on the smallest target.** The price is that a call reports at most one event.
5. **Flash and RAM are spent on the properties above.**

### Time

**A clock reading is a `u64` of milliseconds, passed in as `now`, and a duration is a `u32` of milliseconds.** The library holds no clock, so a test passes plain numbers, and one reading can serve every button in the same pass of the main loop. Milliseconds are far finer than a finger, and the `_ms` names say which unit a number is in.

**Clock arithmetic wraps**, so no value of `now` can make a call panic.

**Never make time generic.** A trait for instants and durations looks portable, but every comparison is in milliseconds, so the trait only adds a conversion. It would put a type parameter on every type in the crate, and make each application wrap its platform's time types, because it owns neither them nor the trait.

### Events

**A press and a release are reported at once, and a click once it is certain.** An application that lights an LED while the button is down can act on the first two, and one that only wants clicks can ignore them.

**A cap on the clicks makes the last one certain sooner.** With `max_click_count` at 1, no second click can follow, so the click is reported without waiting for the timeout.

**A hold repeats.** The first event starts a long press, and the ones after it drive a value that keeps changing while the button is down, such as a volume.

### Configuration

**The configuration is a `&'static Config`.** It sits in flash and any number of buttons share it, so a button holds only the reference and its runtime state.

**Only building a configuration can fail.** Its settings are checked where they are given, which in a `static` is at compile time, and it cannot change afterwards. `ButtHead::new` is therefore `const` and infallible, so a button can itself be a `static`.

**A chain of methods, not a struct literal.** Three of the settings are durations of the same type, and a method for each keeps them from being swapped. A configuration names only the settings that differ from the defaults.
