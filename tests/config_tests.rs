mod common;

use butt_head::{ButtHead, Config, Event};
use common::events;
use std::sync::Mutex;

#[test]
#[should_panic(expected = "the hold interval must be at least 1 ms")]
fn a_hold_interval_of_0_is_rejected() {
    let _ = Config::new().hold_interval_ms(0);
}

#[test]
#[should_panic(expected = "the maximum click count must be at least 1")]
fn a_maximum_click_count_of_0_is_rejected() {
    let _ = Config::new().max_click_count(0);
}

#[test]
fn a_button_can_be_a_static() {
    static CONFIG: Config = Config::new();
    static BUTTON: Mutex<ButtHead> = Mutex::new(ButtHead::new(&CONFIG));

    let result = BUTTON.lock().unwrap().update(true, 0);

    assert_eq!(result.event, Some(Event::Press));
}

#[test]
fn every_duration_can_be_set() {
    static CONFIG: Config = Config::new()
        .click_timeout_ms(30)
        .hold_delay_ms(50)
        .hold_interval_ms(20);

    let calls = [
        (true, 0),
        (false, 10),
        (false, 40),
        (true, 100),
        (true, 150),
        (true, 170),
    ];
    let hold = |level| Event::Hold {
        clicks_before: 0,
        level,
    };
    assert_eq!(
        events(&mut ButtHead::new(&CONFIG), &calls)[2..],
        [
            (40, Event::Click { count: 1 }),
            (100, Event::Press),
            (150, hold(0)),
            (170, hold(1)),
        ]
    );
}

#[test]
fn a_duration_of_0_is_over_at_the_next_call() {
    static NO_TIMEOUT: Config = Config::new().click_timeout_ms(0);
    assert_eq!(
        events(
            &mut ButtHead::new(&NO_TIMEOUT),
            &[(true, 0), (false, 100), (true, 100)]
        )[2..],
        [(100, Event::Click { count: 1 })]
    );

    static NO_DELAY: Config = Config::new().hold_delay_ms(0);
    let hold = Event::Hold {
        clicks_before: 0,
        level: 0,
    };
    assert_eq!(
        events(&mut ButtHead::new(&NO_DELAY), &[(true, 0), (false, 0)])[1..],
        [(0, hold)]
    );
}
