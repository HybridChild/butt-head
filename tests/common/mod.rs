use butt_head::{ButtHead, Config};

pub static CONFIG: Config = Config::new();

pub fn new_button() -> ButtHead {
    ButtHead::new(&CONFIG)
}
