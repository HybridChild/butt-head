# Features

**butt-head** turns the state of a button into the clicks and holds that the person pressing it meant. This guide introduces its features one at a time, each building on the ones before it. For complete programs, see the [examples](../examples/README.md).

A `ButtHead` follows one button. Each time you call `update()` with whether the button is down and what time it is, it returns the `Event` that this adds up to, if any, and a hint for when to call again. A `Config` holds the settings, and is usually a `static` in flash that all buttons share.

## Table of Contents

**Recognizing gestures**

- [Reading a Button](#reading-a-button)
- [Time](#time)
- [Clicks](#clicks)
- [Holds](#holds)
- [Clicks Before a Hold](#clicks-before-a-hold)
- [Settings](#settings)

**Calling `update()`**

- [Sleeping on the Timing Hint](#sleeping-on-the-timing-hint)
- [Late Calls](#late-calls)

**In practice**

- [Debouncing](#debouncing)
- [Several Buttons](#several-buttons)
- [Combinations of Buttons](#combinations-of-buttons)
- [A Button Held at Startup](#a-button-held-at-startup)
- [Logging with defmt](#logging-with-defmt)

## Reading a Button

```rust
use butt_head::{ButtHead, Config, Event};

static CONFIG: Config = Config::new();

let mut button = ButtHead::new(&CONFIG);

loop {
    let result = button.update(pin.is_low(), millis());

    match result.event {
        Some(Event::Press) => led_on(),
        Some(Event::Release { .. }) => led_off(),
        Some(Event::Click { count: 1 }) => next_track(),
        Some(Event::Click { count: 2 }) => previous_track(),
        Some(Event::Hold { level: 0, .. }) => power_off(),
        _ => {}
    }
}
```

The first argument is whether the button is down. That is `pin.is_low()` for a button between the pin and ground, which needs a pull-up, and `pin.is_high()` for one between the pin and the supply.

| Event | Reported |
|-------|----------|
| `Press` | when the button goes down |
| `Release { duration_ms }` | when it comes up, with how long it was down |
| `Click { count }` | when it has been [clicked](#clicks) and the wait for another click is over |
| `Hold { clicks_before, level }` | when it has been down long enough to be a [hold](#holds), and then again and again until it comes up |

`Press` and `Release` come for every press, whatever it turns out to be. Use them for momentary actions, such as an LED that is lit or a tone that sounds while the button is down, and `Click` and `Hold` for everything else.

## Time

The library reads no clock. `now` is a `u64` clock reading in milliseconds, which the examples here get from a function called `millis()`:

| Platform | `now` |
|----------|-------|
| Embassy | `Instant::now().as_millis()` |
| SysTick | a counter that its interrupt increments once per millisecond |
| A 32-bit timer that ticks once per millisecond | its count, cast to `u64` |

The clock can start anywhere. A 32-bit millisecond counter wraps every 49.7 days, and a gesture that is under way when it does comes out right.

- **Do not divide a 32-bit microsecond counter by 1000.** Its milliseconds jump from 4,294,967 back to 0 every 71.6 minutes, and a gesture under way at that moment ends early: a press turns into a hold, or half a double click into a click. Extend the counter to 64 bits first.

## Clicks

A click is a press that is released before it becomes a hold. Clicks that follow each other closely belong to one gesture, which is reported as a single `Click` with their `count`. A double click is one `Click { count: 2 }`, with no `Click { count: 1 }` before it.

That takes some waiting. After a release, another press may still follow, so the click is reported when the click timeout has passed without one. Here the second press comes 150 ms after the first release, which is within the timeout, and after the second release 300 ms pass without another press:

```text
  button   ███████___________███████__________________________________
  time     0      100        250    350                  650
  event    Press  Release    Press  Release              Click { count: 2 }
```

An application that only uses single clicks can do without the wait. `max_click_count` sets the most clicks a gesture can have, and the click that reaches it is reported at once:

```rust
static NO_WAITING: Config = Config::new().max_click_count(1);
```

| `max_click_count` | A single click is reported | A double click is reported |
|-------------------|----------------------------|----------------------------|
| not set | after the click timeout | after the click timeout |
| 1 | at once | at once, as two single clicks |
| 2 | after the click timeout | at once |

"At once" is the call right after the one that returned the `Release`.

## Holds

A press that lasts for the hold delay is a hold, and no `Click` follows it. The `Hold` is reported while the button is still down, and repeats at the hold interval until it comes up. `level` is 0 for the first one and goes up by one each time.

To start something once per hold, match on `level: 0`. To keep changing a value for as long as the button is down, use every `Hold`, and the level to speed up:

```rust
match button.update(pin.is_low(), millis()).event {
    Some(Event::Click { .. }) => volume += 1,
    Some(Event::Hold { level: 0..5, .. }) => volume += 1,
    Some(Event::Hold { .. }) => volume += 5,
    _ => {}
}
```

To act on how long the button was down when it comes up, use the `Release` instead:

```rust
match button.update(pin.is_low(), millis()).event {
    Some(Event::Release { duration_ms: 5000.. }) => factory_reset(),
    _ => {}
}
```

`level` stops at 255, which takes 51 seconds with the default interval.

## Clicks Before a Hold

When the last press of a gesture is a hold, the clicks before it are in `clicks_before`. A click and then a hold is a gesture of its own, for example to dim a lamp in the other direction:

```rust
match button.update(pin.is_low(), millis()).event {
    Some(Event::Click { .. }) => toggle_lamp(),
    Some(Event::Hold { clicks_before: 0, .. }) => brightness += 5,
    Some(Event::Hold { clicks_before: 1, .. }) => brightness -= 5,
    _ => {}
}
```

- These clicks are only reported with the hold. In the example, clicking and holding does not toggle the lamp.
- With `Some(Event::Hold { level: 0, .. })` and no `clicks_before`, a hold after a click counts as a hold like any other.
- A gesture that has reached the `max_click_count` is over, so with a maximum of 1 `clicks_before` is always 0.

## Settings

`Config::new()` holds the defaults. Chain a method for each setting that should differ:

```rust
static CONFIG: Config = Config::new().hold_delay_ms(800).max_click_count(2);
```

| Method | Default | Lower | Higher |
|--------|---------|-------|--------|
| `click_timeout_ms` | 300 | clicks are reported sooner, but a slow double click becomes two clicks | slow double clicks are recognized, but every click waits longer |
| `hold_delay_ms` | 500 | holds start sooner, but a slow click becomes a hold | slow clicks are recognized, but holds start later |
| `hold_interval_ms` | 200 | holds repeat faster | holds repeat more slowly |
| `max_click_count` | not set | [the last click is reported without waiting](#clicks) | |

`hold_interval_ms` and `max_click_count` have to be at least 1. In a `static`, a 0 does not compile:

```text
error[E0080]: evaluation panicked: the maximum click count must be at least 1
 --> src/main.rs:3:25
  |
3 | static CONFIG: Config = Config::new().max_click_count(0);
  |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ evaluation of `CONFIG` failed inside this call
```

## Sleeping on the Timing Hint

`next_service` says when to call `update()` again if the button does not change, so the device can sleep until then:

```rust
let pressed = pin.is_low();
let result = button.update(pressed, millis());

match result.next_service {
    ServiceTiming::Immediate => {}
    ServiceTiming::Delay(ms) => {
        sleep_until_change_or(pressed, ms.get()); // Until the button changes, or `ms` have passed
    }
    ServiceTiming::Forever => sleep_until_change(pressed),
}
```

| Hint | Meaning |
|------|---------|
| `Immediate` | Another event is due already. Call again without sleeping. |
| `Delay(ms)` | Nothing is due for `ms` milliseconds, which is a `NonZeroU32`. |
| `Forever` | Nothing is due until the button changes. |

**The pin has to end the sleep as well.** The hint does not know when somebody presses the button, so a device that sleeps for the hint alone notices a change late, or misses a quick press altogether.

**Wait for a level, not for an edge.** The button can change after you read the pin and before the sleep begins. An edge in between is over by the time you wait for the next one, so the change goes unnoticed. Waiting for the level that differs from the one you passed ends the sleep at once instead. With Embassy:

```rust
let change = async {
    if pressed {
        pin.wait_for_high().await
    } else {
        pin.wait_for_low().await
    }
};
match result.next_service {
    ServiceTiming::Immediate => {}
    ServiceTiming::Delay(ms) => {
        let _ = with_timeout(Duration::from_millis(ms.get().into()), change).await;
    }
    ServiceTiming::Forever => change.await,
}
```

An application that polls can ignore the hint. It should poll often enough to see the shortest press, such as every 10 ms: a press that begins and ends between two calls leaves no trace.

## Late Calls

An application that is busy can call late. The library goes by the times it is given, not by when it is called, so a gesture comes out right as long as each change of the button is passed with the time at which it happened. Whatever was due before that time is reported first, and the change after it:

```rust
button.update(true, 0);    // Press
button.update(false, 600); // Hold, because the button was down for more than 500 ms
button.update(false, 600); // Release { duration_ms: 600 }
```

The second call reports the older event with `Immediate` as its hint, and the third finds that the button has changed. When the button has not changed, pass the current time, however late the call is.

If the application reads the pin itself, a change counts from the call that first sees it. That is good enough when it is never busy for more than a few milliseconds. After a longer time the gesture can come out wrong: a click of 100 ms whose release is first seen after 600 ms is reported as a hold.

**To be busy for longer, record each change when it happens.** Let an interrupt on both edges of the pin put the state of the button and the time into a queue, such as the `spsc::Queue` of [heapless](https://docs.rs/heapless):

```rust
let _ = changes.enqueue((pin.is_low(), millis()));
```

The main loop then passes on the changes, oldest first, and the current time once there are none left:

```rust
loop {
    let now = millis(); // Before looking into the queue
    let (is_down, time) = changes.dequeue().unwrap_or((pressed, now));
    pressed = is_down;

    loop {
        let result = button.update(pressed, time);

        match result.event {
            Some(Event::Click { .. }) => next_track(),
            Some(Event::Hold { level: 0, .. }) => power_off(),
            _ => {}
        }

        if !matches!(result.next_service, ServiceTiming::Immediate) {
            break;
        }
    }
}
```

- **Times must not go backwards.** A change that is passed after a later time gives wrong events. That is why the loop reads the clock before the queue: a change that arrives in between is then never older than `now`.
- **Repeat a change while the hint is `Immediate`.** The inner loop does that, so that an event that was due before the change does not take its place.
- **Make the queue long enough** for every change that can happen while the application is busy. A change that does not fit is lost.

Holds that were due while no call came are skipped. A button held from 0 and next looked at after 2000 ms reports one `Hold` with `level: 0`, and the next at 2100 ms, where it would have come anyway.

## Debouncing

The contacts of a button bounce: for a few milliseconds after they close or open, the pin goes back and forth. Each bounce looks like a press, so one click is reported as several. If that happens, the button needs a capacitor or one of these recipes. 10 ms is enough for most switches, and the datasheet gives the bounce time of yours.

**When sleeping on the hint**, let the contacts settle after each change before reading the pin again. Here `sleep_until_change_or()` returns whether it was the button that ended the sleep:

```rust
match result.next_service {
    ServiceTiming::Immediate => {}
    ServiceTiming::Delay(ms) => {
        if sleep_until_change_or(pressed, ms.get()) {
            sleep_ms(10);
        }
    }
    ServiceTiming::Forever => {
        sleep_until_change(pressed);
        sleep_ms(10);
    }
}
```

Every press and release is then reported 10 ms late, which nobody notices.

**When polling**, believe a change once a number of readings in a row agree. Here they are 8 readings, 2 ms apart:

```rust
// Every 2 ms:
readings = readings << 1 | u8::from(pin.is_low());
match readings {
    0x00 => pressed = false,
    0xFF => pressed = true,
    _ => {} // Still bouncing
}
let result = button.update(pressed, millis());
```

## Several Buttons

Use one `ButtHead` per button. They can share a `Config`, and the hint for all of them is the `min` of theirs, because the hints are ordered by urgency:

```rust
let mut buttons = [const { ButtHead::new(&CONFIG) }; 3];

loop {
    let now = millis();
    let pressed = [pins[0].is_low(), pins[1].is_low(), pins[2].is_low()];
    let mut next_service = ServiceTiming::Forever;

    for (index, button) in buttons.iter_mut().enumerate() {
        let result = button.update(pressed[index], now);
        next_service = next_service.min(result.next_service);

        if let Some(Event::Click { .. }) = result.event {
            select_input(index);
        }
    }

    // Sleep until any of the pins changes, or for as long as `next_service` says
}
```

Read the time once and pass it to every button, so that they agree on what happened first. The `const` block fills the array, because a `ButtHead` is not `Copy`: a copy would report the same gesture a second time.

## Combinations of Buttons

Pressing two buttons together can be a gesture of its own. The application decides which presses belong together, from the time of each `Press`. What it needs from the library is that the two clicks are not reported as well, and `cancel_pending_click()` on the `Release` does that:

```rust
match buttons[this].update(pressed[this], now).event {
    Some(Event::Press) => {
        pressed_at[this] = Some(now);
        together |= pressed_at[other].is_some_and(|at| now - at <= 50);
    }
    Some(Event::Release { .. }) => {
        pressed_at[this] = None;
        if together && buttons[this].cancel_pending_click() && pressed_at[other].is_none() {
            both_clicked();
        }
        together &= pressed_at[other].is_some();
    }
    Some(Event::Click { .. }) => clicked(this),
    Some(Event::Hold { .. }) if !together => held(this),
    _ => {}
}
```

- `cancel_pending_click()` returns whether there was a click to cancel. It returns `false` after a hold, and once the click has been reported.
- It drops the whole gesture, so clicks just before the combination are not reported either.
- The hint returned with the `Release` still applies. The call it asks for finds nothing to report and returns `Forever`.

[`dual_button`](../examples/stm32f0-embassy/src/bin/dual_button.rs) is a complete program that also reports holding both buttons.

## A Button Held at Startup

A button that is down at the first `update()` reports a `Press` in that call, and a `Hold` when the hold delay has passed. This lets a device start in a different mode while a button is held.

If a button that is still down from switching the device on should do nothing, pass it as up until it has been up once:

```rust
let pressed = pin.is_low();
seen_up |= !pressed;
let result = button.update(pressed && seen_up, millis());
```

## Logging with defmt

With the `defmt` feature, every public type implements `defmt::Format`:

```toml
[dependencies]
butt-head = { version = "0.3", features = ["defmt"] }
```
