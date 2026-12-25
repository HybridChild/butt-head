/// Configuration for a `ButtHead` instance. Every duration is in milliseconds.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    /// Input polarity (true = pin low means pressed).
    pub active_low: bool,

    /// Maximum gap between clicks to count as multi-click.
    pub click_timeout_ms: u32,

    /// Time before the first Hold event fires.
    pub hold_delay_ms: u32,

    /// Time between subsequent Hold events while held.
    pub hold_interval_ms: u32,

    /// Maximum number of clicks to accumulate before emitting a `Click` event
    /// immediately (without waiting for the click timeout to expire).
    ///
    /// - `None` — unbounded; always wait for the click timeout.
    /// - `Some(1)` — emit `Click` on every release with no timeout wait.
    /// - `Some(n)` — emit immediately once the n-th click in a sequence lands.
    pub max_click_count: Option<u8>,
}
