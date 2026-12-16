//! Calendar dates and local date-times.
//!
//! A date is brain's `YYYY-MM-DD` (its `DATE_RE` and `date.fromisoformat`): a day of the proleptic Gregorian
//! calendar from 0001-01-01 to 9999-12-31. A local date-time is brain's naive local `datetime`, to the second: the
//! time the person's clock shows, with no offset.

use std::fmt;
use std::str::FromStr;

/// A calendar date, written `YYYY-MM-DD`.
///
/// The fields are in calendar order, so the derived ordering is the calendar's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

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

/// Whether `year` has a 29 February.
fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// The number of days in `month` (1–12) of `year`.
fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// The date `year-month-day`, refused when the calendar has no such day.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Date, DateError> {
        let no_such_day = || DateError { kind: DateErrorKind::NoSuchDay { year, month, day } };
        let y = u16::try_from(year).ok().filter(|y| (1..=9999).contains(y)).ok_or_else(no_such_day)?;
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(y, month) {
            return Err(no_such_day());
        }
        Ok(Date { year: y, month, day })
    }

    pub fn year(self) -> i32 {
        i32::from(self.year)
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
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
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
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
