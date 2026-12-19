//! The local time zone and the system clock.
//!
//! The date-time library is jiff: it reads TZif files (RFC 8536, the footer's POSIX rule included) and POSIX TZ
//! strings. Finding the zone is done here, the way the C library (and so brain's Python) finds it from TZ and TZDIR.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use pinax_kernel::clock::Clock;
use pinax_kernel::date::{Date, LocalDateTime, UtcOffset};

/// The zone directory when TZDIR is unset.
const SYSTEM_TZDIR: &str = "/usr/share/zoneinfo";

/// The zone when TZ is unset.
const SYSTEM_LOCALTIME: &str = "/etc/localtime";

/// The time zone local time is read in.
#[derive(Clone, Debug)]
pub struct LocalZone {
    zone: TimeZone,
}

/// A time zone that could not be read. It has no value: as the C library does, an unreadable zone is UTC.
#[derive(Debug)]
pub enum ZoneError {}

/// The system clock, read in a local time zone.
#[derive(Clone, Debug)]
pub struct SystemClock {
    zone: LocalZone,
    /// When it was made, which the time elapsed is measured from.
    started: Instant,
}

impl LocalZone {
    /// Coordinated Universal Time.
    pub fn utc() -> LocalZone {
        LocalZone { zone: TimeZone::UTC }
    }

    /// The zone the variables name, as the C library reads them: `tz` is TZ's value (a zone name looked up in
    /// `tzdir`, the same with a leading `:`, an absolute path to a TZif file, or a POSIX TZ string); `tzdir` is
    /// TZDIR's value (the system's zone directory when it is `None`).
    ///
    /// TZ unset reads `/etc/localtime`; TZ empty is UTC. A name with no zone file is read as a POSIX TZ string.
    /// Like the C library's `tzset` (and so brain's Python), it never fails: a zone file that cannot be read or is
    /// not TZif, and a value that is neither a zone file nor a POSIX TZ string, all mean UTC.
    pub fn from_tz(tz: Option<&str>, tzdir: Option<&Path>) -> Result<LocalZone, ZoneError> {
        let Some(tz) = tz else {
            return Ok(Self::tzif(Path::new(SYSTEM_LOCALTIME), "localtime").unwrap_or_else(LocalZone::utc));
        };
        let name = tz.strip_prefix(':').unwrap_or(tz);
        if name.is_empty() {
            return Ok(LocalZone::utc());
        }
        let path = if Path::new(name).is_absolute() {
            PathBuf::from(name)
        } else {
            tzdir.unwrap_or(Path::new(SYSTEM_TZDIR)).join(name)
        };
        if let Some(zone) = Self::tzif(&path, name) {
            return Ok(zone);
        }
        Ok(TimeZone::posix(name).map(|zone| LocalZone { zone }).unwrap_or_else(|_| LocalZone::utc()))
    }

    /// The zone the process's TZ and TZDIR name.
    pub fn from_env() -> Result<LocalZone, ZoneError> {
        let tz = std::env::var("TZ").ok();
        let tzdir = std::env::var_os("TZDIR").map(PathBuf::from);
        LocalZone::from_tz(tz.as_deref(), tzdir.as_deref())
    }

    /// The zone in the TZif file at `path`, or `None` when it cannot be read or is not TZif.
    fn tzif(path: &Path, name: &str) -> Option<LocalZone> {
        let bytes = std::fs::read(path).ok()?;
        TimeZone::tzif(name, &bytes).ok().map(|zone| LocalZone { zone })
    }

    /// The local date-time of `instant` in this zone, or `None` when its date falls outside 0001–9999.
    pub(crate) fn local(&self, instant: Timestamp) -> Option<LocalDateTime> {
        let dt = self.zone.to_datetime(instant);
        let date = Date::new(i32::from(dt.year()), dt.month().try_into().ok()?, dt.day().try_into().ok()?).ok()?;
        LocalDateTime::new(date, dt.hour().try_into().ok()?, dt.minute().try_into().ok()?, dt.second().try_into().ok()?)
            .ok()
    }
}

impl LocalZone {
    /// How far the local date-time `local` is from UTC in this zone: Python's `astimezone()` of a naive local time. A
    /// time a daylight saving change makes twice takes the earlier offset, one it skips the offset before the gap
    /// (jiff's `compatible`, as `mktime` reads it); a date-time jiff cannot hold is UTC.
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

impl fmt::Display for ZoneError {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

impl std::error::Error for ZoneError {}
