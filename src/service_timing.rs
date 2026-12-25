/// Indicates when `update()` should next be called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ServiceTiming {
    /// Call back as soon as possible.
    Immediate,

    /// Nothing will happen until at least this many milliseconds elapse.
    Delay(u32),

    /// Button is idle. Only call again when the input changes.
    Idle,
}

impl ServiceTiming {
    /// Returns the sooner of two service timings.
    pub fn min(self, other: Self) -> Self {
        match (self, other) {
            (ServiceTiming::Immediate, _) | (_, ServiceTiming::Immediate) => {
                ServiceTiming::Immediate
            }
            (ServiceTiming::Delay(a), ServiceTiming::Delay(b)) => ServiceTiming::Delay(a.min(b)),
            (ServiceTiming::Delay(d), ServiceTiming::Idle)
            | (ServiceTiming::Idle, ServiceTiming::Delay(d)) => ServiceTiming::Delay(d),
            (ServiceTiming::Idle, ServiceTiming::Idle) => ServiceTiming::Idle,
        }
    }
}
