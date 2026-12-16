//! The Clock port: the one way the domain learns the time.
//!
//! The clock adapter implements it from the system clock in the local time zone, or from the fixed value PINAX_NOW
//! names; a context's domain tests hold a `StoppedClock`.

use crate::date::{Date, LocalDateTime, UtcOffset};

/// The local date and time, from the system or from a fixed value.
pub trait Clock {
    /// The local date and time now.
    fn now(&self) -> LocalDateTime;

    /// How far the local date-time `at` is from UTC in the clock's time zone (Python's `astimezone()` of a naive
    /// local time). A clock with no zone, as a domain test's, is in UTC.
    fn utc_offset(&self, at: LocalDateTime) -> UtcOffset {
        let _ = at;
        UtcOffset::UTC
    }

    /// Today's date: the date of `now`.
    fn today(&self) -> Date {
        self.now().date()
    }
}

#[cfg(any(test, feature = "testing"))]
/// A clock stopped at one local date and time: the in-memory Clock a context's domain tests hold. The binary's
/// fixed clock, read from PINAX_NOW, is the clock adapter's `FixedClock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoppedClock(pub LocalDateTime);

#[cfg(any(test, feature = "testing"))]
impl Clock for StoppedClock {
    fn now(&self) -> LocalDateTime {
        self.0
    }
}
