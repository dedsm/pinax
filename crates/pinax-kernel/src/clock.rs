//! The Clock port: the one way the domain learns the time.
//!
//! The clock adapter implements it from the system clock in the local time zone, or from the fixed value PINAX_NOW
//! names; a context's domain tests hold a `StoppedClock`.

use std::time::Duration;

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

    /// The local date-time of the instant `seconds` after the Unix epoch, in the clock's time zone (Python's
    /// `datetime.fromtimestamp`): when a file was modified, read as local time. A clock with no zone, as a domain
    /// test's, is in UTC. None for an instant whose date falls outside 0001–9999.
    fn local_of(&self, seconds: i64) -> Option<LocalDateTime> {
        let day = Date::new(1970, 1, 1).ok()?.add_days(seconds.div_euclid(86_400))?;
        let second = seconds.rem_euclid(86_400);
        let part = |n: i64| u8::try_from(n).ok();
        LocalDateTime::new(day, part(second / 3600)?, part(second / 60 % 60)?, part(second % 60)?).ok()
    }

    /// Today's date: the date of `now`.
    fn today(&self) -> Date {
        self.now().date()
    }

    /// How long the run has taken so far: the steady time since the clock was made, which a time budget is measured
    /// against (brain's `time.monotonic()`). The system clock and the fixed clock both give the real time elapsed, a
    /// fixed date and time being no stopped watch; a clock that does not run, as a domain test's, gives none.
    fn elapsed(&self) -> Duration {
        Duration::ZERO
    }
}

#[cfg(any(test, feature = "testing"))]
/// A clock stopped at one local date and time: the in-memory Clock a context's domain tests hold. The binary's
/// fixed clock, read from PINAX_NOW, is the clock adapter's `FixedClock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoppedClock(pub LocalDateTime);

#[cfg(any(test, feature = "testing"))]
impl StoppedClock {
    /// A clock stopped at `hour`:00 of `date` (`YYYY-MM-DD`), in UTC.
    pub fn on(date: &str, hour: u8) -> StoppedClock {
        let date = date.parse().expect("a test's date");
        StoppedClock(LocalDateTime::new(date, hour, 0, 0).expect("a test's hour"))
    }
}

#[cfg(any(test, feature = "testing"))]
impl Clock for StoppedClock {
    fn now(&self) -> LocalDateTime {
        self.0
    }
}
