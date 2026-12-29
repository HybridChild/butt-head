mod common;

use butt_head::Event;
use common::{events, new_button};

fn hold(clicks_before: u8, level: u8) -> Event {
    Event::Hold {
        clicks_before,
        level,
    }
}

#[test]
fn a_press_becomes_a_hold_at_the_hold_delay_and_repeats_at_the_hold_interval() {
    let calls = [
        (true, 0),
        (true, 499),
        (true, 500),
        (true, 749),
        (true, 750),
        (true, 999),
        (true, 1000),
    ];
    assert_eq!(
        events(&mut new_button(), &calls),
        [
            (0, Event::Press),
            (500, hold(0, 0)),
            (750, hold(0, 1)),
            (1000, hold(0, 2)),
        ]
    );
}

#[test]
fn a_hold_is_not_a_click() {
    let calls = [
        (true, 0),
        (true, 500),
        (false, 600),
        (false, 900),
        (false, 5000),
    ];
    assert_eq!(
        events(&mut new_button(), &calls),
        [
            (0, Event::Press),
            (500, hold(0, 0)),
            (600, Event::Release { duration_ms: 600 }),
        ]
    );
}

#[test]
fn a_hold_after_clicks_reports_them_instead_of_a_click() {
    // Two clicks, then a hold, and enough time after it for a click to be reported.
    let calls = [
        (true, 0),
        (false, 50),
        (true, 100),
        (false, 150),
        (true, 200),
        (true, 700),
        (true, 950),
        (false, 1000),
        (false, 5000),
    ];
    assert_eq!(
        events(&mut new_button(), &calls)[4..],
        [
            (200, Event::Press),
            (700, hold(2, 0)),
            (950, hold(2, 1)),
            (1000, Event::Release { duration_ms: 800 }),
        ]
    );
}

#[test]
fn a_press_right_after_a_hold_starts_a_new_gesture() {
    let mut button = new_button();
    events(&mut button, &[(true, 0), (true, 500), (false, 600)]);

    let calls = [(true, 650), (true, 1150), (true, 1400)];
    assert_eq!(
        events(&mut button, &calls),
        [(650, Event::Press), (1150, hold(0, 0)), (1400, hold(0, 1))]
    );
}

#[test]
fn the_level_of_a_hold_stops_at_255() {
    let mut calls = vec![(true, 0)];
    calls.extend((0..300).map(|n| (true, 500 + 250 * n)));

    let expected = (0..300).map(|n| hold(0, n.min(255) as u8));
    let reported = events(&mut new_button(), &calls);
    assert!(reported[1..].iter().map(|&(_, event)| event).eq(expected));
}

#[test]
fn the_duration_of_a_press_starts_over_after_2_to_the_32_milliseconds() {
    let release = (1 << 32) + 100;
    let calls = [(true, 0), (true, release), (false, release)];
    assert_eq!(
        events(&mut new_button(), &calls)[1..],
        [(release, Event::Release { duration_ms: 100 })]
    );
}
