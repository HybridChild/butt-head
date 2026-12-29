mod common;

use butt_head::{ButtHead, Config, Event, ServiceTiming};
use common::{CONFIG, events, new_button};

static MAX_1: Config = Config::new().max_click_count(1);
static MAX_2: Config = Config::new().max_click_count(2);

/// `count` clicks of 50 ms, 50 ms apart, from `start` on.
fn clicks(start: u64, count: u64) -> Vec<(bool, u64)> {
    (0..count)
        .flat_map(|n| [(true, start + 100 * n), (false, start + 100 * n + 50)])
        .collect()
}

/// The clicks reported while `calls` are made.
fn reported_clicks(button: &mut ButtHead, calls: &[(bool, u64)]) -> Vec<(u64, u8)> {
    events(button, calls)
        .into_iter()
        .filter_map(|(now, event)| match event {
            Event::Click { count } => Some((now, count)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_click_is_reported_once_no_other_press_can_follow() {
    let calls = [(true, 0), (false, 100), (false, 299), (false, 300)];
    assert_eq!(
        events(&mut new_button(), &calls),
        [
            (0, Event::Press),
            (100, Event::Release { duration_ms: 100 }),
            (300, Event::Click { count: 1 }),
        ]
    );
}

#[test]
fn clicks_in_a_row_are_reported_as_one_click_with_their_count() {
    for count in 1..=5 {
        let mut calls = clicks(0, count);
        calls.push((false, 5000));
        assert_eq!(
            reported_clicks(&mut new_button(), &calls),
            [(5000, count as u8)]
        );
    }
}

#[test]
fn a_press_just_before_the_click_timeout_is_part_of_the_gesture() {
    let calls = [(true, 0), (false, 100), (true, 299), (false, 400)];
    let mut button = new_button();
    assert_eq!(reported_clicks(&mut button, &calls), []);
    // The timeout starts over at the second release.
    assert_eq!(
        reported_clicks(&mut button, &[(false, 599), (false, 600)]),
        [(600, 2)]
    );
}

#[test]
fn a_press_at_the_click_timeout_starts_a_new_gesture() {
    let calls = [(true, 0), (false, 100), (true, 300), (true, 300)];
    assert_eq!(
        events(&mut new_button(), &calls)[2..],
        [(300, Event::Click { count: 1 }), (300, Event::Press)]
    );
}

#[test]
fn a_press_just_short_of_the_hold_delay_is_a_click() {
    let calls = [(true, 0), (false, 499), (false, 699)];
    assert_eq!(reported_clicks(&mut new_button(), &calls), [(699, 1)]);
}

#[test]
fn a_button_that_is_down_at_the_first_call_is_pressed_from_then_on() {
    let hold = Event::Hold {
        clicks_before: 0,
        level: 0,
    };
    assert_eq!(
        events(
            &mut new_button(),
            &[(true, 9000), (true, 9499), (true, 9500)]
        ),
        [(9000, Event::Press), (9500, hold)]
    );
}

#[test]
fn a_gesture_without_a_maximum_click_count_ends_at_255_clicks() {
    let mut calls = clicks(0, 255);
    calls.push((false, 25_450));
    calls.extend(clicks(25_500, 2));
    calls.push((false, 30_000));
    assert_eq!(
        reported_clicks(&mut new_button(), &calls),
        [(25_450, 255), (30_000, 2)]
    );
}

#[test]
fn a_gesture_comes_out_the_same_while_the_clock_wraps() {
    // A double click, then a click and a hold of 1100 ms.
    let calls = [
        (true, 0),
        (false, 100),
        (true, 200),
        (false, 300),
        (false, 500),
        (true, 700),
        (false, 800),
        (true, 900),
        (true, 1400),
        (true, 1650),
        (true, 1900),
        (false, 2000),
    ];
    let without_times = |clock: &dyn Fn(u64) -> u64| {
        let calls = calls.map(|(pressed, now)| (pressed, clock(now)));
        let events = events(&mut new_button(), &calls).into_iter();
        events.map(|(_, event)| event).collect::<Vec<_>>()
    };

    let expected = without_times(&|now| now);
    assert_eq!(expected.len(), 12);
    for before_wrap in (0..2100).step_by(50) {
        let wide = |now: u64| now.wrapping_sub(before_wrap);
        assert_eq!(without_times(&wide), expected);

        // A 32-bit counter cast to `u64`.
        let narrow = |now: u64| u64::from(wide(now) as u32);
        assert_eq!(without_times(&narrow), expected);
    }
}

#[test]
fn a_clock_that_steps_back_ends_the_wait() {
    let mut button = new_button();
    let calls = [(true, 1000), (false, 1100), (false, 1099)];
    assert_eq!(reported_clicks(&mut button, &calls), [(1099, 1)]);
}

#[test]
fn a_maximum_click_count_of_1_reports_every_click_at_once() {
    let mut button = ButtHead::new(&MAX_1);
    assert_eq!(
        reported_clicks(&mut button, &[(true, 0), (false, 100), (false, 100)]),
        [(100, 1)]
    );
}

#[test]
fn a_maximum_click_count_of_2_reports_a_double_click_at_once() {
    let mut calls = clicks(0, 2);
    calls.push((false, 150));
    assert_eq!(
        reported_clicks(&mut ButtHead::new(&MAX_2), &calls),
        [(150, 2)]
    );
}

#[test]
fn a_click_below_the_maximum_click_count_waits_for_the_click_timeout() {
    let calls = [(true, 0), (false, 100), (false, 299), (false, 300)];
    assert_eq!(
        reported_clicks(&mut ButtHead::new(&MAX_2), &calls),
        [(300, 1)]
    );
}

#[test]
fn a_cancelled_click_is_not_reported() {
    for config in [&CONFIG, &MAX_1] {
        let mut button = ButtHead::new(config);
        events(&mut button, &[(true, 0), (false, 100)]);

        assert!(button.cancel_pending_click());

        let result = button.update(false, 5000);
        assert_eq!(result.event, None);
        assert_eq!(result.next_service, ServiceTiming::Forever);
    }
}

#[test]
fn a_cancelled_gesture_does_not_count_towards_the_next_click() {
    let mut button = new_button();
    events(&mut button, &clicks(0, 2));

    assert!(button.cancel_pending_click());

    let mut calls = clicks(200, 1);
    calls.push((false, 1000));
    assert_eq!(reported_clicks(&mut button, &calls), [(1000, 1)]);
}

#[test]
fn there_is_only_a_click_to_cancel_between_its_release_and_its_report() {
    let mut button = new_button();
    assert!(!button.cancel_pending_click());

    events(&mut button, &[(true, 0)]);
    assert!(!button.cancel_pending_click());

    events(&mut button, &[(false, 100), (false, 300)]);
    assert!(!button.cancel_pending_click());

    // A hold has no click.
    events(&mut button, &[(true, 1000), (true, 1500), (false, 1600)]);
    assert!(!button.cancel_pending_click());
}
