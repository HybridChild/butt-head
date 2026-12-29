/// The settings that tell a click, a double click and a hold apart.
///
/// [`Config::new()`] gives every setting its default value. To change a setting, chain the
/// method named after it. In a `static` a broken rule is a compile error, and any number of
/// buttons can share the result.
///
/// ```
/// use butt_head::Config;
///
/// static CONFIG: Config = Config::new().hold_delay_ms(800).max_click_count(2);
/// ```
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    pub(crate) click_timeout_ms: u32,
    pub(crate) hold_delay_ms: u32,
    /// At least 1, or a held button would have a hold due at every moment.
    pub(crate) hold_interval_ms: u32,
    /// At least 1. Unset it is 255, so that a count always fits a `u8`.
    pub(crate) max_click_count: u8,
}

impl Config {
    /// Creates a configuration with a click timeout of 200 ms, a hold delay of 500 ms, a
    /// hold interval of 250 ms and no maximum click count.
    #[expect(
        clippy::new_without_default,
        reason = "`Default::default()` is not const, so it could not build a `static`"
    )]
    pub const fn new() -> Self {
        Self {
            click_timeout_ms: 200,
            hold_delay_ms: 500,
            hold_interval_ms: 250,
            max_click_count: u8::MAX,
        }
    }

    /// Sets how long after a release another press still belongs to the same gesture.
    ///
    /// This is also how long a click is held back before it is reported, unless it
    /// reaches the [`max_click_count`](Self::max_click_count).
    pub const fn click_timeout_ms(mut self, ms: u32) -> Self {
        self.click_timeout_ms = ms;
        self
    }

    /// Sets how long a press lasts before it is a hold and no longer a click.
    pub const fn hold_delay_ms(mut self, ms: u32) -> Self {
        self.hold_delay_ms = ms;
        self
    }

    /// Sets the time from one [`Hold`](crate::Event::Hold) to the next while the button
    /// stays down.
    ///
    /// # Panics
    ///
    /// Panics if `ms` is 0. In a `static` that is a compile error:
    ///
    /// ```compile_fail
    /// static CONFIG: butt_head::Config = butt_head::Config::new().hold_interval_ms(0);
    /// ```
    pub const fn hold_interval_ms(mut self, ms: u32) -> Self {
        assert!(ms > 0, "the hold interval must be at least 1 ms");
        self.hold_interval_ms = ms;
        self
    }

    /// Sets the most clicks a gesture can have, so that reaching it reports the
    /// [`Click`](crate::Event::Click) without waiting for the click timeout.
    ///
    /// With 1 no click waits. With 2 a double click does not, but a single click still
    /// does, because a second one may follow.
    ///
    /// # Panics
    ///
    /// Panics if `count` is 0. In a `static` that is a compile error:
    ///
    /// ```compile_fail
    /// static CONFIG: butt_head::Config = butt_head::Config::new().max_click_count(0);
    /// ```
    pub const fn max_click_count(mut self, count: u8) -> Self {
        assert!(count > 0, "the maximum click count must be at least 1");
        self.max_click_count = count;
        self
    }
}
