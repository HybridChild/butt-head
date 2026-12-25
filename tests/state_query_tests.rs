mod common;

use common::new_button;

// --- is_pressed ---

#[test]
fn is_pressed_false_initially() {
    let button = new_button();
    assert!(!button.is_pressed());
}

#[test]
fn is_pressed_true_after_press() {
    let mut button = new_button();
    button.update(true, 0);
    assert!(button.is_pressed());
}

#[test]
fn is_pressed_false_after_release() {
    let mut button = new_button();
    button.update(true, 0);
    button.update(false, 100);
    assert!(!button.is_pressed());
}

// --- pressed_duration ---

#[test]
fn pressed_duration_none_when_idle() {
    let button = new_button();
    assert_eq!(button.pressed_duration_ms(0), None);
}

#[test]
fn pressed_duration_some_after_press() {
    let mut button = new_button();
    button.update(true, 0);
    assert_eq!(button.pressed_duration_ms(200), Some(200));
}

#[test]
fn pressed_duration_none_after_release() {
    let mut button = new_button();
    button.update(true, 0);
    button.update(false, 100);
    assert_eq!(button.pressed_duration_ms(200), None);
}

// --- press_instant ---

#[test]
fn press_instant_none_initially() {
    let button = new_button();
    assert_eq!(button.press_instant(), None);
}

#[test]
fn press_instant_some_after_press() {
    let mut button = new_button();
    button.update(true, 42);
    assert_eq!(button.press_instant(), Some(42));
}

#[test]
fn press_instant_none_after_release() {
    let mut button = new_button();
    button.update(true, 0);
    button.update(false, 100);
    assert_eq!(button.press_instant(), None);
}
