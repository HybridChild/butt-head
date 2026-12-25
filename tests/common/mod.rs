use butt_head::{ButtHead, Config};

pub static CONFIG: Config = Config {
    active_low: false,
    click_timeout_ms: 300,
    hold_delay_ms: 500,
    hold_interval_ms: 200,
    max_click_count: None,
};

pub fn new_button() -> ButtHead {
    ButtHead::new(&CONFIG)
}
