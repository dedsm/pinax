//! The fixed clock, parsed from a PINAX_NOW value.
//!
//! PINAX_NOW is `YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]]`. A date alone is 12:00 local (brain's TEST_TIME_OF_DAY); a date
//! and time without an offset is local time as given, kept even when it falls in a daylight saving gap or overlap
//! (brain keeps `fromisoformat`'s naive value); one with an offset or `Z` is converted to local time (brain's
//! `astimezone().replace(tzinfo=None)`).

use std::fmt;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;
use pinax_kernel::clock::Clock;
use pinax_kernel::date::{Date, LocalDateTime, UtcOffset};

use crate::system::LocalZone;

/// The grammar a PINAX_NOW value follows, as refusals name it.
const GRAMMAR: &str = "YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]]";

/// The time of day a date alone stands for.
const NOON: u8 = 12;

/// A clock that always reads the same local date and time.
#[derive(Clone, Debug)]
pub struct FixedClock {
    now: LocalDateTime,
    /// The zone its offsets are read in.
    zone: LocalZone,
    /// When it was made: the time elapsed is real, a fixed date and time being no stopped watch.
    started: Instant,
}

/// A PINAX_NOW value outside `YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NowError {
    value: String,
}

/// A two-digit field at the start of `s`, and what follows it.
fn two_digits(s: &str) -> Option<(u8, &str)> {
    let b = s.as_bytes();
    if b.len() < 2 || !b[0].is_ascii_digit() || !b[1].is_ascii_digit() {
        return None;
    }
    Some(((b[0] - b'0') * 10 + (b[1] - b'0'), &s[2..]))
}

/// `HH:MM[:SS]` at the start of `s`, and what follows it.
fn time_of_day(s: &str) -> Option<((u8, u8, u8), &str)> {
    let (hour, rest) = two_digits(s)?;
    let (minute, rest) = two_digits(rest.strip_prefix(':')?)?;
    match rest.strip_prefix(':') {
        Some(rest) => {
            let (second, rest) = two_digits(rest)?;
            Some(((hour, minute, second), rest))
        }
        None => Some(((hour, minute, 0), rest)),
    }
}

/// An offset `Z` or `±HH:MM` that is all of `s`, in seconds east of UTC.
fn offset(s: &str) -> Option<i32> {
    if s == "Z" {
        return Some(0);
    }
    let sign = match s.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let (hours, rest) = two_digits(&s[1..])?;
    let (minutes, rest) = two_digits(rest.strip_prefix(':')?)?;
    (rest.is_empty() && hours <= 23 && minutes <= 59)
        .then(|| sign * (i32::from(hours) * 3_600 + i32::from(minutes) * 60))
}

/// The local date-time `local` (taken at UTC offset `seconds`) is in `zone`.
fn convert(local: LocalDateTime, seconds: i32, zone: &LocalZone) -> Option<LocalDateTime> {
    let date = local.date();
    let naive = DateTime::new(
        i16::try_from(date.year()).ok()?,
        i8::try_from(date.month()).ok()?,
        i8::try_from(date.day()).ok()?,
        i8::try_from(local.hour()).ok()?,
        i8::try_from(local.minute()).ok()?,
        i8::try_from(local.second()).ok()?,
        0,
    )
    .ok()?;
    let instant = Offset::from_seconds(seconds).ok()?.to_timestamp(naive).ok()?;
    zone.local(instant)
}

impl FixedClock {
    /// The clock a PINAX_NOW value names: a date alone is 12:00 local; a date and time without an offset is local
    /// time as given; one with an offset or `Z` is converted to local time in `zone`.
    pub fn parse(value: &str, zone: &LocalZone) -> Result<FixedClock, NowError> {
        Self::read(value, zone)
            .map(|now| FixedClock { now, zone: zone.clone(), started: Instant::now() })
            .ok_or_else(|| NowError { value: value.to_owned() })
    }

    fn read(value: &str, zone: &LocalZone) -> Option<LocalDateTime> {
        let date: Date = value.get(..10)?.parse().ok()?;
        let rest = &value[10..];
        if rest.is_empty() {
            return LocalDateTime::new(date, NOON, 0, 0).ok();
        }
        let ((hour, minute, second), rest) = time_of_day(rest.strip_prefix('T')?)?;
        let local = LocalDateTime::new(date, hour, minute, second).ok()?;
        if rest.is_empty() {
            return Some(local);
        }
        convert(local, offset(rest)?, zone)
    }
}

impl Clock for FixedClock {
    fn now(&self) -> LocalDateTime {
        self.now
    }

    fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    fn local_of(&self, seconds: i64) -> Option<LocalDateTime> {
        Timestamp::from_second(seconds).ok().and_then(|instant| self.zone.local(instant))
    }

    fn utc_offset(&self, at: LocalDateTime) -> UtcOffset {
        self.zone.offset_of(at)
    }
}

impl fmt::Display for NowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // brain.py:439, renamed: `BRAIN_NOW={raw_now!r} is not an ISO date-time (YYYY-MM-DDTHH:MM)`, with the grammar
        // Pinax reads.
        write!(f, "PINAX_NOW={} is not an ISO date-time ({GRAMMAR})", py_repr(&self.value))
    }
}

/// A string as Python's `repr` writes it: single quotes, or double quotes when it holds a single quote and no double
/// one; backslashes, the chosen quote and control characters escaped.
fn py_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

impl std::error::Error for NowError {}
