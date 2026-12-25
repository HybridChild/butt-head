//! What a button does must not depend on how punctually `update()` is called.

mod common;

use butt_head::{ButtHead, Config, Event, ServiceTiming};
use common::{CONFIG, delay, events, new_button};

static MAX_1: Config = Config::new().max_click_count(1);
static MAX_2: Config = Config::new().max_click_count(2);

#[test]
fn two_clicks_far_apart_are_not_a_double_click_even_with_no_call_in_between() {
    let calls = [
        (true, 0),
        (false, 100),
        (true, 1000),
        (true, 1000),
        (false, 1100),
        (false, 1400),
    ];
    assert_eq!(
        events(&mut new_button(), &calls),
        [
            (0, Event::Press),
            (100, Event::Release { duration_ms: 100 }),
            (1000, Event::Click { count: 1 }),
            (1000, Event::Press),
            (1100, Event::Release { duration_ms: 100 }),
            (1400, Event::Click { count: 1 }),
        ]
    );
}

#[test]
fn a_long_press_is_a_hold_even_with_no_call_before_the_release() {
    let calls = [(true, 0), (false, 600), (false, 600), (false, 900)];
    let hold = Event::Hold {
        clicks_before: 0,
        level: 0,
    };
    assert_eq!(
        events(&mut new_button(), &calls),
        [
            (0, Event::Press),
            (600, hold),
            (600, Event::Release { duration_ms: 600 }),
        ]
    );
}

#[test]
fn a_press_right_after_the_last_click_of_a_capped_gesture_starts_a_new_one() {
    let calls = [
        (true, 0),
        (false, 100),
        (true, 101),
        (true, 101),
        (false, 200),
        (false, 200),
    ];
    assert_eq!(
        events(&mut ButtHead::new(&MAX_1), &calls),
        [
            (0, Event::Press),
            (100, Event::Release { duration_ms: 100 }),
            (101, Event::Click { count: 1 }),
            (101, Event::Press),
            (200, Event::Release { duration_ms: 99 }),
            (200, Event::Click { count: 1 }),
        ]
    );
}

#[test]
fn a_call_that_finds_two_events_due_asks_to_be_called_again_at_once() {
    let mut button = new_button();
    events(&mut button, &[(true, 0)]);

    let hold = button.update(false, 600);
    assert!(matches!(hold.event, Some(Event::Hold { .. })));
    assert_eq!(hold.next_service, ServiceTiming::Immediate);

    let release = button.update(false, 600);
    assert_eq!(release.event, Some(Event::Release { duration_ms: 600 }));
    assert_eq!(release.next_service, ServiceTiming::Forever);
}

#[test]
fn however_late_a_hold_is_reported_the_next_one_comes_at_its_normal_time() {
    // Due every 200 ms from 500 ms on.
    for late in 0..2000 {
        let mut button = new_button();
        events(&mut button, &[(true, 0)]);

        let result = button.update(true, 500 + u64::from(late));
        assert!(matches!(result.event, Some(Event::Hold { level: 0, .. })));
        assert_eq!(result.next_service, delay(200 - late % 200));
    }
}

#[test]
fn holds_missed_by_a_late_call_are_skipped() {
    // Due at 500, 700, ..., 1900 and 2100.
    let calls = [
        (true, 0),
        (true, 2000),
        (true, 2001),
        (true, 2099),
        (true, 2100),
    ];
    let hold = |level| Event::Hold {
        clicks_before: 0,
        level,
    };
    assert_eq!(
        events(&mut new_button(), &calls),
        [(0, Event::Press), (2000, hold(0)), (2100, hold(1))]
    );
}

/// The numbers of a linear congruential generator, from 0 up to `below`.
struct Random(u32);

impl Random {
    fn next(&mut self, below: u32) -> u64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 8) % below).into()
    }
}

/// What an application does after a hint: return the time from which it calls again.
type Sleep<'a> = &'a mut dyn FnMut(u64, ServiceTiming) -> Option<u64>;

/// Runs an application that sleeps until the button changes or `sleep` ends, and returns its
/// events. A change always wakes it in time.
fn run(config: &'static Config, changes: &[u64], sleep: Sleep) -> Vec<(u64, Event)> {
    let mut button = ButtHead::new(config);
    let mut events = Vec::new();
    let mut now = 0;
    loop {
        // The button is up at first, and the changes alternate between down and up.
        let passed = changes.iter().filter(|&&at| at <= now).count();
        let result = button.update(passed % 2 == 1, now);
        events.extend(result.event.map(|event| (now, event)));

        let change = changes.get(passed).copied();
        let wake = sleep(now, result.next_service);
        now = match (wake, change) {
            (Some(wake), Some(change)) => wake.min(change),
            (Some(time), None) | (None, Some(time)) => time,
            (None, None) => return events,
        };
    }
}

/// Sleeps for exactly as long as the hint says.
fn punctual(now: u64, hint: ServiceTiming) -> Option<u64> {
    match hint {
        ServiceTiming::Immediate => Some(now),
        ServiceTiming::Delay(ms) => Some(now + u64::from(ms.get())),
        ServiceTiming::Forever => None,
    }
}

/// Runs `check` with each configuration and `runs` random sequences of 20 changes.
fn for_random_changes(runs: u32, mut check: impl FnMut(&'static Config, &[u64], &mut Random)) {
    let mut random = Random(1);
    for config in [&CONFIG, &MAX_1, &MAX_2] {
        for _ in 0..runs {
            let mut at = 0;
            let changes: Vec<_> = (0..20)
                .map(|_| {
                    at += 1 + random.next(1000);
                    at
                })
                .collect();
            check(config, &changes, &mut random);
        }
    }
}

#[test]
fn late_calls_report_the_same_events_as_punctual_ones_except_for_repeated_holds() {
    for_random_changes(500, |config, changes, random| {
        let without_repeats = |events: Vec<(u64, Event)>| {
            let events = events.into_iter().map(|(_, event)| event);
            events
                .filter(|event| !matches!(event, Event::Hold { level: 1.., .. }))
                .collect::<Vec<_>>()
        };
        let late = &mut |now, hint| match hint {
            ServiceTiming::Delay(_) => punctual(now, hint).map(|wake| wake + random.next(1000)),
            _ => punctual(now, hint),
        };
        assert_eq!(
            without_repeats(run(config, changes, late)),
            without_repeats(run(config, changes, &mut punctual)),
            "{config:?}, button changes at {changes:?}"
        );
    });
}

#[test]
fn sleeping_on_the_hint_reports_every_event_as_soon_as_polling_every_millisecond_does() {
    for_random_changes(20, |config, changes, _| {
        let end = changes.last().unwrap() + 1000;
        let poll = &mut |now, hint| match hint {
            ServiceTiming::Immediate => Some(now),
            _ => (now < end).then_some(now + 1),
        };
        assert_eq!(
            run(config, changes, &mut punctual),
            run(config, changes, poll),
            "{config:?}, button changes at {changes:?}"
        );
    });
}
