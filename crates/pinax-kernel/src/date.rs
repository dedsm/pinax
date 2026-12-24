use std::fmt;
use std::str::FromStr;
use std::sync::LazyLock;

use jiff::Span;
use jiff::civil;
use regex::Regex;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(civil::Date);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDateTime {
    date: Date,
    hour: u8,
    minute: u8,
    second: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcOffset {
    seconds: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateError {
    kind: DateErrorKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DateErrorKind {
    NotYyyyMmDd(String),
    NoSuchDay { year: i32, month: u8, day: u8 },
    NoSuchTime { hour: u8, minute: u8, second: u8 },
}

impl Date {
    pub const MAX: Date = Date(civil::Date::constant(9999, 12, 31));

    pub fn new(year: i32, month: u8, day: u8) -> Result<Date, DateError> {
        let no_such_day = || DateError { kind: DateErrorKind::NoSuchDay { year, month, day } };
        let y = i16::try_from(year).ok().filter(|y| (1..=9999).contains(y)).ok_or_else(no_such_day)?;
        let (Ok(m), Ok(d)) = (i8::try_from(month), i8::try_from(day)) else { return Err(no_such_day()) };
        civil::Date::new(y, m, d).map(Date).map_err(|_| no_such_day())
    }

    pub fn given(text: &str, today: Date) -> Result<Date, DateError> {
        if text == "today" { Ok(today) } else { text.parse() }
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

    pub fn add_days(self, days: i64) -> Option<Date> {
        let span = Span::new().try_days(days).ok()?;
        self.0.checked_add(span).ok().filter(|d| d.year() >= 1).map(Date)
    }

    pub fn add_months(self, months: i64) -> Option<Date> {
        let span = Span::new().try_months(months).ok()?;
        self.0.checked_add(span).ok().filter(|d| d.year() >= 1).map(Date)
    }

    pub fn add_cadence(self, cadence: Cadence) -> Option<Date> {
        let n = i64::from(cadence.count);
        match cadence.unit {
            CadenceUnit::Days => self.add_days(n),
            CadenceUnit::Weeks => self.add_days(n * 7),
            CadenceUnit::Months => self.add_months(n),
        }
    }

    pub fn worded(self) -> String {
        self.0.strftime("%-d %B").to_string()
    }

    pub fn weekday_name(self) -> String {
        self.0.strftime("%A").to_string()
    }

    pub fn weekday(self) -> u8 {
        self.0.weekday().to_monday_zero_offset().unsigned_abs()
    }

    pub fn days_since(self, earlier: Date) -> i64 {
        let span = self.0.since(earlier.0).expect("the days between two dates fit a span");
        i64::from(span.get_days())
    }
}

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

pub const CADENCE: &str = r"[1-9]\d*[dwm]";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CadenceError(String);

impl fmt::Display for CadenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "'{}' is not a cadence (Nd, Nw or Nm, N at least 1)", self.0)
    }
}

pub fn in_words(count: usize) -> String {
    const IN_WORDS: [&str; 10] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    count.checked_sub(1).and_then(|at| IN_WORDS.get(at)).map_or_else(|| count.to_string(), |word| (*word).to_owned())
}

impl Cadence {
    pub fn worded(self) -> String {
        let (one, many) = match self.unit {
            CadenceUnit::Days => ("day", "days"),
            CadenceUnit::Weeks => ("week", "weeks"),
            CadenceUnit::Months => ("month", "months"),
        };
        match self.count {
            1 => format!("every {one}"),
            count => format!("every {} {many}", in_words(count as usize)),
        }
    }

    pub fn times(self, k: u32) -> Option<Cadence> {
        Some(Cadence { count: self.count.checked_mul(k)?, unit: self.unit })
    }
}

impl FromStr for Cadence {
    type Err = CadenceError;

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

impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Date({self})")
    }
}

fn decimal(digits: &[u8]) -> Option<u32> {
    digits.iter().try_fold(0u32, |n, &b| b.is_ascii_digit().then(|| n * 10 + u32::from(b - b'0')))
}

impl FromStr for Date {
    type Err = DateError;

    fn from_str(s: &str) -> Result<Date, DateError> {
        let not_a_date = || DateError { kind: DateErrorKind::NotYyyyMmDd(s.to_owned()) };
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return Err(not_a_date());
        }
        let (Some(year), Some(month), Some(day)) = (decimal(&b[0..4]), decimal(&b[5..7]), decimal(&b[8..10])) else {
            return Err(not_a_date());
        };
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
    pub const UTC: UtcOffset = UtcOffset { seconds: 0 };

    pub fn from_seconds(seconds: i32) -> Option<UtcOffset> {
        (seconds.unsigned_abs() < 86_400).then_some(UtcOffset { seconds })
    }

    pub fn seconds(self) -> i32 {
        self.seconds
    }
}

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
