use butt_head::{ButtHead, Config, Event};
use std::sync::Mutex;

#[test]
#[should_panic(expected = "the hold interval must be at least 1 ms")]
fn a_hold_interval_of_zero_is_rejected() {
    let _ = Config::new().hold_interval_ms(0);
}

#[test]
#[should_panic(expected = "the maximum click count must be at least 1")]
fn a_maximum_click_count_of_zero_is_rejected() {
    let _ = Config::new().max_click_count(0);
}

#[test]
fn a_button_can_be_a_static() {
    static CONFIG: Config = Config::new();
    static BUTTON: Mutex<ButtHead> = Mutex::new(ButtHead::new(&CONFIG));

    let result = BUTTON.lock().unwrap().update(true, 0);

    assert_eq!(result.event, Some(Event::Press));
}
