//! The local time zone (jiff) and the system clock.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use pinax_kernel::clock::Clock;
use pinax_kernel::date::{Date, LocalDateTime, UtcOffset};

/// The time zone local time is read in.
#[derive(Clone, Debug)]
pub struct LocalZone {
    zone: TimeZone,
}

/// The system clock, read in a local time zone.
#[derive(Clone, Debug)]
pub struct SystemClock {
    zone: LocalZone,
    started: Instant,
}

impl LocalZone {
    /// Coordinated Universal Time.
    pub fn utc() -> LocalZone {
        LocalZone { zone: TimeZone::UTC }
    }

    /// The zone the process's TZ and TZDIR name, as the C library reads them (jiff's `TimeZone::try_system`). It never
    /// fails, as `tzset` never does: a zone that cannot be found or read is UTC.
    pub fn system() -> LocalZone {
        TimeZone::try_system().map_or_else(|_| LocalZone::utc(), LocalZone::from)
    }

    pub(crate) fn local(&self, instant: Timestamp) -> Option<LocalDateTime> {
        let dt = self.zone.to_datetime(instant);
        let date = Date::new(i32::from(dt.year()), dt.month().try_into().ok()?, dt.day().try_into().ok()?).ok()?;
        LocalDateTime::new(date, dt.hour().try_into().ok()?, dt.minute().try_into().ok()?, dt.second().try_into().ok()?)
            .ok()
    }
}

impl From<TimeZone> for LocalZone {
    fn from(zone: TimeZone) -> LocalZone {
        LocalZone { zone }
    }
}

impl LocalZone {
    /// How far the local date-time `local` is from UTC in this zone, as Python's `astimezone()` of a naive local time: a
    /// time a daylight saving change makes twice takes the earlier offset, one it skips the offset before the gap (jiff's
    /// `compatible`); a date-time jiff cannot hold is UTC.
    pub fn offset_of(&self, local: LocalDateTime) -> UtcOffset {
        let date = local.date();
        let civil = (|| {
            jiff::civil::DateTime::new(
                i16::try_from(date.year()).ok()?,
                i8::try_from(date.month()).ok()?,
                i8::try_from(date.day()).ok()?,
                i8::try_from(local.hour()).ok()?,
                i8::try_from(local.minute()).ok()?,
                i8::try_from(local.second()).ok()?,
                0,
            )
            .ok()
        })();
        civil
            .and_then(|dt| self.zone.to_ambiguous_timestamp(dt).compatible().ok())
            .and_then(|instant| UtcOffset::from_seconds(self.zone.to_offset(instant).seconds()))
            .unwrap_or(UtcOffset::UTC)
    }
}

impl SystemClock {
    pub fn new(zone: LocalZone) -> SystemClock {
        SystemClock { zone, started: Instant::now() }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> LocalDateTime {
        let seconds = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
            Err(before) => i64::try_from(before.duration().as_secs()).map_or(i64::MIN, |s| -s),
        };
        Timestamp::from_second(seconds)
            .ok()
            .and_then(|instant| self.zone.local(instant))
            .expect("the system clock reads a date between 0001 and 9999")
    }

    fn local_of(&self, seconds: i64) -> Option<LocalDateTime> {
        Timestamp::from_second(seconds).ok().and_then(|instant| self.zone.local(instant))
    }

    fn utc_offset(&self, at: LocalDateTime) -> UtcOffset {
        self.zone.offset_of(at)
    }

    fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
}
