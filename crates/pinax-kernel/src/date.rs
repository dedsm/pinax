//! Calendar dates and local date-times.
//!
//! A date is brain's `YYYY-MM-DD` (its `DATE_RE` and `date.fromisoformat`): a day of the proleptic Gregorian
//! calendar from 0001-01-01 to 9999-12-31, held as jiff's civil date, which does its arithmetic (D-003). A local
//! date-time is brain's naive local `datetime`, to the second: the time the person's clock shows, with no offset.

use std::fmt;
use std::str::FromStr;
use std::sync::LazyLock;

use jiff::Span;
use jiff::civil;
use regex::Regex;

/// A calendar date, written `YYYY-MM-DD`: a day of jiff's civil calendar (D-003), from 0001-01-01 to 9999-12-31.
///
/// Its ordering is the calendar's.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(civil::Date);

/// A local date and time of day, to the second, with no offset: the time the person's clock shows.
///
/// The fields are in order of significance, so the derived ordering is by date, then time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDateTime {
    date: Date,
    hour: u8,
    minute: u8,
    second: u8,
}

/// How far a local time is from UTC, in seconds east, less than a day either way: what Python's `astimezone()` gives
/// a naive local date-time (brain's `generated_at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcOffset {
    seconds: i32,
}

/// A date or a time of day that does not exist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateError {
    kind: DateErrorKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DateErrorKind {
    /// Text that is not `YYYY-MM-DD`.
    NotYyyyMmDd(String),
    /// A year, month and day the calendar has no day for.
    NoSuchDay { year: i32, month: u8, day: u8 },
    /// An hour, minute and second no day has.
    NoSuchTime { hour: u8, minute: u8, second: u8 },
}

impl Date {
    /// The last day a date may be: 9999-12-31.
    pub const MAX: Date = Date(civil::Date::constant(9999, 12, 31));

    /// The date `year-month-day`, refused when the calendar has no such day.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Date, DateError> {
        let no_such_day = || DateError { kind: DateErrorKind::NoSuchDay { year, month, day } };
        let y = i16::try_from(year).ok().filter(|y| (1..=9999).contains(y)).ok_or_else(no_such_day)?;
        let (Ok(m), Ok(d)) = (i8::try_from(month), i8::try_from(day)) else { return Err(no_such_day()) };
        civil::Date::new(y, m, d).map(Date).map_err(|_| no_such_day())
    }

    pub fn year(self) -> i32 {
        i32::from(self.0.year())
    }

    pub fn month(self) -> u8 {
        self.0.month().unsigned_abs()
    }

    pub fn day(self) -> u8 {
        self.0.day().unsigned_abs()
    }

    /// The date `days` after this one (before it, when negative): brain's `date + timedelta(days=n)`. None when that
    /// day is past either end of the calendar.
    pub fn add_days(self, days: i64) -> Option<Date> {
        let span = Span::new().try_days(days).ok()?;
        self.0.checked_add(span).ok().filter(|d| d.year() >= 1).map(Date)
    }

    /// The date `months` after this one (before it, when negative), the day clamped to that month's last day (Jan 31
    /// plus one month is Feb 28, or 29): jiff's month arithmetic, which clamps so (D-003). None past either end of the
    /// calendar.
    pub fn add_months(self, months: i64) -> Option<Date> {
        let span = Span::new().try_months(months).ok()?;
        self.0.checked_add(span).ok().filter(|d| d.year() >= 1).map(Date)
    }

    /// The date `cadence` after this one (brain's `_add_cadence`). None past the calendar's end.
    pub fn add_cadence(self, cadence: Cadence) -> Option<Date> {
        let n = i64::from(cadence.count);
        match cadence.unit {
            CadenceUnit::Days => self.add_days(n),
            CadenceUnit::Weeks => self.add_days(n * 7),
            CadenceUnit::Months => self.add_months(n),
        }
    }

    /// Its day of the week, Monday 0 to Sunday 6: Python's `date.weekday()`.
    pub fn weekday(self) -> u8 {
        // jiff's offset from Monday is 0 to 6.
        self.0.weekday().to_monday_zero_offset().unsigned_abs()
    }

    /// The days from `earlier` to this date, negative when `earlier` is the later one: brain's `(self - earlier).days`.
    pub fn days_since(self, earlier: Date) -> i64 {
        // A civil date's difference is in days by default, and every two dates' fits a span.
        let span = self.0.since(earlier.0).expect("the days between two dates fit a span");
        i64::from(span.get_days())
    }
}

/// How often something recurs: `Nd`, `Nw` or `Nm`, N at least 1 (a series' `cadence`, brain's `_add_cadence`). A
/// count of zero would never move a date on, so it is no cadence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cadence {
    count: u32,
    unit: CadenceUnit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CadenceUnit {
    Days,
    Weeks,
    Months,
}

/// A cadence as written: `Nd`, `Nw` or `Nm`, N at least 1 (brain's `_CADENCE_PAT`). The one grammar the field check,
/// the configuration's keys and the series state read.
pub const CADENCE: &str = r"[1-9]\d*[dwm]";

/// Text that is no cadence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CadenceError(String);

impl fmt::Display for CadenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "'{}' is not a cadence (Nd, Nw or Nm, N at least 1)", self.0)
    }
}

impl Cadence {
    /// `k` of it (`3m` times 2 is `6m`): none when the count overflows. A date `k` cadences after another is that
    /// many counted from it, never one cadence after another `k` times, so a month clamped to a short month does not
    /// drag the dates after it down (a review cycle's `anchor + k·cycle`).
    pub fn times(self, k: u32) -> Option<Cadence> {
        Some(Cadence { count: self.count.checked_mul(k)?, unit: self.unit })
    }
}

impl FromStr for Cadence {
    type Err = CadenceError;

    /// The whole text matching `CADENCE`: its count, then its unit.
    fn from_str(s: &str) -> Result<Cadence, CadenceError> {
        static WHOLE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(&format!("^(?:{CADENCE})$")).expect("a valid pattern"));
        let refused = || CadenceError(s.to_owned());
        if !WHOLE.is_match(s) {
            return Err(refused());
        }
        let (digits, unit) = s.split_at(s.len() - 1);
        let unit = match unit {
            "d" => CadenceUnit::Days,
            "w" => CadenceUnit::Weeks,
            _ => CadenceUnit::Months,
        };
        let count = digits.parse().map_err(|_| refused())?;
        Ok(Cadence { count, unit })
    }
}

/// `Date(YYYY-MM-DD)`.
impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Date({self})")
    }
}

/// The value of `digits` when every byte is an ASCII digit.
fn decimal(digits: &[u8]) -> Option<u32> {
    digits.iter().try_fold(0u32, |n, &b| b.is_ascii_digit().then(|| n * 10 + u32::from(b - b'0')))
}

impl FromStr for Date {
    type Err = DateError;

    /// Exactly `YYYY-MM-DD`, naming a day the calendar has.
    fn from_str(s: &str) -> Result<Date, DateError> {
        let not_a_date = || DateError { kind: DateErrorKind::NotYyyyMmDd(s.to_owned()) };
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return Err(not_a_date());
        }
        let (Some(year), Some(month), Some(day)) = (decimal(&b[0..4]), decimal(&b[5..7]), decimal(&b[8..10])) else {
            return Err(not_a_date());
        };
        // Four, two and two digits always fit.
        let (year, month, day) = (year as i32, month as u8, day as u8);
        Date::new(year, month, day)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year(), self.month(), self.day())
    }
}

impl LocalDateTime {
    /// `date` at `hour:minute:second`, refused when the time of day does not exist.
    pub fn new(date: Date, hour: u8, minute: u8, second: u8) -> Result<LocalDateTime, DateError> {
        if hour > 23 || minute > 59 || second > 59 {
            return Err(DateError { kind: DateErrorKind::NoSuchTime { hour, minute, second } });
        }
        Ok(LocalDateTime { date, hour, minute, second })
    }

    pub fn date(self) -> Date {
        self.date
    }

    pub fn hour(self) -> u8 {
        self.hour
    }

    pub fn minute(self) -> u8 {
        self.minute
    }

    pub fn second(self) -> u8 {
        self.second
    }
}

impl UtcOffset {
    /// UTC itself.
    pub const UTC: UtcOffset = UtcOffset { seconds: 0 };

    /// The offset `seconds` east of UTC, when it is less than a day either way.
    pub fn from_seconds(seconds: i32) -> Option<UtcOffset> {
        (seconds.unsigned_abs() < 86_400).then_some(UtcOffset { seconds })
    }

    /// Its seconds east of UTC.
    pub fn seconds(self) -> i32 {
        self.seconds
    }
}

/// `±HH:MM`, and `:SS` when it has seconds: Python's `isoformat` of an offset.
impl fmt::Display for UtcOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.seconds < 0 { '-' } else { '+' };
        let s = self.seconds.unsigned_abs();
        write!(f, "{sign}{:02}:{:02}", s / 3_600, s / 60 % 60)?;
        if !s.is_multiple_of(60) {
            write!(f, ":{:02}", s % 60)?;
        }
        Ok(())
    }
}

/// `YYYY-MM-DDTHH:MM:SS`: Python's `isoformat(timespec="seconds")` of a naive date-time.
impl fmt::Display for LocalDateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}T{:02}:{:02}:{:02}", self.date, self.hour, self.minute, self.second)
    }
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            DateErrorKind::NotYyyyMmDd(text) => write!(f, "expected a date as YYYY-MM-DD, not {text:?}"),
            DateErrorKind::NoSuchDay { year, month, day } => {
                write!(f, "no such date: {year:04}-{month:02}-{day:02}")
            }
            DateErrorKind::NoSuchTime { hour, minute, second } => {
                write!(f, "no such time of day: {hour:02}:{minute:02}:{second:02}")
            }
        }
    }
}

impl std::error::Error for DateError {}
