mod common;

use butt_head::{ButtHead, Config, ServiceTiming};
use common::{delay, new_button};

/// The hints of `update()` for each `(pressed, now)`.
fn hints<const N: usize>(button: &mut ButtHead, calls: [(bool, u64); N]) -> [ServiceTiming; N] {
    calls.map(|(pressed, now)| button.update(pressed, now).next_service)
}

#[test]
fn a_button_that_is_up_needs_no_call_until_it_is_pressed() {
    assert_eq!(
        hints(&mut new_button(), [(false, 0)]),
        [ServiceTiming::Forever]
    );
}

#[test]
fn while_the_button_is_down_the_hint_counts_down_to_the_next_hold() {
    let calls = [
        (true, 0),
        (true, 200),
        (true, 499),
        (true, 500),
        (true, 650),
        (false, 660),
    ];
    assert_eq!(
        hints(&mut new_button(), calls),
        [
            delay(500),
            delay(300),
            delay(1),
            delay(250),
            delay(100),
            ServiceTiming::Forever
        ]
    );
}

#[test]
fn after_a_click_the_hint_counts_down_to_its_report() {
    let calls = [(true, 0), (false, 100), (false, 200), (false, 300)];
    assert_eq!(
        hints(&mut new_button(), calls),
        [delay(500), delay(200), delay(100), ServiceTiming::Forever]
    );
}

#[test]
fn a_click_that_reaches_the_maximum_click_count_asks_for_a_call_at_once() {
    static MAX_1: Config = Config::new().max_click_count(1);
    assert_eq!(
        hints(&mut ButtHead::new(&MAX_1), [(true, 0), (false, 100)]),
        [delay(500), ServiceTiming::Immediate]
    );
}

#[test]
fn the_hint_for_several_buttons_is_the_min_of_theirs() {
    let by_urgency = [
        ServiceTiming::Immediate,
        delay(1),
        delay(2),
        delay(u32::MAX),
        ServiceTiming::Forever,
    ];
    for (n, &sooner) in by_urgency.iter().enumerate() {
        for &later in &by_urgency[n..] {
            assert_eq!(sooner.min(later), sooner);
            assert_eq!(later.min(sooner), sooner);
        }
    }
}
