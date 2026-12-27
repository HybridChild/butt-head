use core::num::NonZeroU32;

/// When to call [`ButtHead::update()`](crate::ButtHead::update) again if the button does not
/// change.
///
/// A change of the button needs a call whatever the hint says, so an application that sleeps
/// has to be woken by the pin as well.
///
/// The variants are in order of urgency, from `Immediate` over `Delay(1)` and `Delay(2)` to
/// `Forever`, so an application with several buttons takes the `min()` of their hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ServiceTiming {
    /// Another event is due already, so call again without sleeping.
    Immediate,
    /// Nothing is due for this many milliseconds.
    ///
    /// Never zero, which is `Immediate`: a timer set to zero may never go off.
    Delay(NonZeroU32),
    /// Nothing is due until the button changes.
    Forever,
}
