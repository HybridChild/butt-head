/// Something the button did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Event {
    /// The button went down.
    Press,
    /// The button came up.
    Release {
        /// How long it was down, in milliseconds.
        duration_ms: u32,
    },
    /// The button was clicked, and no other click can follow in the same gesture.
    ///
    /// That is certain at the click timeout after the last release, or at once when the
    /// clicks reach the [`max_click_count`](crate::Config::max_click_count).
    Click {
        /// How many clicks there were, so a double click is one `Click` with a count of 2.
        count: u8,
    },
    /// The button has been down for the hold delay, or for another hold interval since then.
    ///
    /// A press that was a hold is not a click, so no [`Click`](Self::Click) follows it.
    Hold {
        /// How many clicks came before the press in the same gesture. They are only reported
        /// here.
        clicks_before: u8,
        /// 0 for the first hold of a press, and one more for each after it, up to 255.
        level: u8,
    },
}
