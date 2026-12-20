//! The kernel's dates and its Clock port, through the crate's public API (E01). No command reaches these yet: every
//! date a later command reads, writes or prints goes through these types, and `pinax today` (E38) prints a Clock's
//! today. A date is brain's `YYYY-MM-DD` (`DATE_RE` and `date.fromisoformat`); a local date-time is brain's naive
//! local `datetime`, to the second.

use pinax_kernel::clock::Clock;
use pinax_kernel::date::{Cadence, Date, LocalDateTime};

/// The date `text` names; the test fails when it names none.
#[track_caller]
fn ymd(text: &str) -> Date {
    text.parse().unwrap_or_else(|e| panic!("{text:?} is a date: {e}"))
}

/// The local date-time `YYYY-MM-DD HH:MM:SS` names; the test fails when it names none.
#[track_caller]
fn local(text: &str) -> LocalDateTime {
    let (date, time) = text.split_once(' ').expect("YYYY-MM-DD HH:MM:SS");
    let part = |i: usize| time[i..i + 2].parse().expect("a two-digit number");
    LocalDateTime::new(ymd(date), part(0), part(3), part(6)).unwrap_or_else(|e| panic!("{text:?} exists: {e}"))
}

#[test]
fn a_date_is_read_from_yyyy_mm_dd_and_written_back_the_same() {
    for text in ["2030-01-02", "2026-01-15", "2028-02-29", "2000-02-29", "1999-12-31", "0001-01-01", "9999-12-31"] {
        assert_eq!(ymd(text).to_string(), text);
    }
    let d = ymd("2030-01-02");
    assert_eq!((d.year(), d.month(), d.day()), (2030, 1, 2));
}

#[test]
fn anything_but_a_calendar_date_in_yyyy_mm_dd_is_refused() {
    for text in [
        "",
        "soon",
        "2030-13-01",
        "2030-00-10",
        "2030-01-00",
        "2030-01-32",
        "2030-04-31",
        "2030-02-29",
        "1900-02-29",
        "0000-01-01",
        "2030-1-02",
        "2030-01-2",
        "30-01-02",
        "12030-01-02",
        "+2030-01-02",
        "20300102",
        "2030/01/02",
        " 2030-01-02",
        "2030-01-02 ",
        "2030-01-02\n",
        "2030-01-02T08:00",
    ] {
        assert!(text.parse::<Date>().is_err(), "{text:?} was read as a date");
    }
}

#[test]
fn a_date_built_from_numbers_must_exist() {
    assert_eq!(Date::new(2030, 1, 2).expect("2030-01-02 exists"), ymd("2030-01-02"));
    assert_eq!(Date::new(2028, 2, 29).expect("2028 is a leap year"), ymd("2028-02-29"));
    for (y, m, d) in [(2030, 2, 29), (2030, 13, 1), (2030, 0, 1), (2030, 1, 0), (2030, 4, 31)] {
        assert!(Date::new(y, m, d).is_err(), "{y}-{m}-{d} was built");
    }
}

#[test]
fn dates_order_by_the_calendar() {
    let mut dates = ["2030-10-01", "2030-01-02", "2029-12-31", "2030-01-01", "2030-02-01"].map(ymd);
    dates.sort();
    assert_eq!(dates.map(|d| d.to_string()), ["2029-12-31", "2030-01-01", "2030-01-02", "2030-02-01", "2030-10-01"]);
    assert!(ymd("2029-12-31") < ymd("2030-01-01"));
}

#[test]
fn a_local_date_time_holds_its_date_and_its_time_of_day() {
    let t = LocalDateTime::new(ymd("2030-01-02"), 8, 5, 7).expect("08:05:07 exists");
    assert_eq!(t.date(), ymd("2030-01-02"));
    assert_eq!((t.hour(), t.minute(), t.second()), (8, 5, 7));
    let first = local("2030-01-02 00:00:00");
    assert_eq!((first.date(), first.hour(), first.minute(), first.second()), (ymd("2030-01-02"), 0, 0, 0));
    let last = local("2030-01-02 23:59:59");
    assert_eq!((last.date(), last.hour(), last.minute(), last.second()), (ymd("2030-01-02"), 23, 59, 59));
}

#[test]
fn a_time_of_day_that_does_not_exist_is_refused() {
    for (h, m, s) in [(24, 0, 0), (25, 0, 0), (0, 60, 0), (0, 0, 60), (23, 59, 60)] {
        assert!(LocalDateTime::new(ymd("2030-01-02"), h, m, s).is_err(), "{h}:{m}:{s} was built");
    }
}

#[test]
fn local_date_times_order_by_date_then_time_of_day() {
    assert!(local("2030-01-01 23:59:59") < local("2030-01-02 00:00:00"));
    assert!(local("2030-01-02 08:00:00") < local("2030-01-02 08:00:01"));
    assert!(local("2030-01-02 09:00:00") < local("2030-01-02 10:00:00"));
    assert_eq!(local("2030-01-02 08:05:07"), local("2030-01-02 08:05:07"));
}

/// A Clock that always reads one local date-time: what a context's own tests hold.
struct Stopped(LocalDateTime);

impl Clock for Stopped {
    fn now(&self) -> LocalDateTime {
        self.0
    }
}

#[test]
fn a_clocks_today_is_the_date_of_its_now() {
    for (now, today) in [
        ("2030-01-02 12:00:00", "2030-01-02"),
        ("2030-01-02 00:00:00", "2030-01-02"),
        ("2030-01-02 23:59:59", "2030-01-02"),
        ("2029-12-31 23:59:59", "2029-12-31"),
    ] {
        let clock = Stopped(local(now));
        assert_eq!(clock.today(), ymd(today), "{now}");
        assert_eq!(clock.now(), local(now));
    }
}

#[test]
fn days_are_added_across_months_years_and_leap_days() {
    for (start, days, want) in [
        ("2026-12-09", 0, "2026-12-09"),
        ("2026-12-09", 3, "2026-12-12"),
        ("2026-12-09", 23, "2027-01-01"),
        ("2028-02-28", 1, "2028-02-29"),
        ("2027-02-28", 1, "2027-03-01"),
        ("2026-03-01", -1, "2026-02-28"),
        ("9999-12-30", 1, "9999-12-31"),
    ] {
        assert_eq!(ymd(start).add_days(days), Some(ymd(want)), "{start} + {days}");
    }
}

#[test]
fn a_sum_past_either_end_of_the_calendar_is_none() {
    assert_eq!(ymd("9999-12-31").add_days(1), None);
    assert_eq!(ymd("0001-01-01").add_days(-1), None);
    assert_eq!(ymd("2026-01-01").add_days(i64::MAX), None);
    assert_eq!(Date::MAX, ymd("9999-12-31"));
}

#[test]
fn the_days_since_a_date_are_negative_before_it() {
    assert_eq!(ymd("2026-12-09").days_since(ymd("2026-12-02")), 7);
    assert_eq!(ymd("2026-12-09").days_since(ymd("2026-12-09")), 0);
    assert_eq!(ymd("2026-12-09").days_since(ymd("2026-12-10")), -1);
    assert_eq!(ymd("2027-03-01").days_since(ymd("2026-03-01")), 365);
    assert_eq!(ymd("9999-12-31").days_since(ymd("0001-01-01")), 3_652_058);
}

// brain's test_cadence_arithmetic_clamps_to_the_month_end_and_refuses_a_bad_spec (test_fast_dates)
#[test]
fn cadence_arithmetic_clamps_to_the_month_end_and_refuses_a_bad_spec() {
    let date = |s: &str| s.parse::<Date>().expect("a date");
    let add = |d: &str, c: &str| date(d).add_cadence(c.parse::<Cadence>().expect("a cadence")).expect("a date");
    for (from, cadence, to) in [
        ("2026-12-02", "1w", "2026-12-09"),
        ("2026-12-02", "3d", "2026-12-05"),
        ("2026-12-30", "2w", "2027-01-13"),
        ("2026-01-31", "1m", "2026-02-28"),
        ("2024-01-31", "1m", "2024-02-29"),
        ("2026-03-31", "1m", "2026-04-30"),
        ("2026-11-30", "3m", "2027-02-28"),
        ("2026-05-15", "12m", "2027-05-15"),
    ] {
        assert_eq!(add(from, cadence), date(to), "{from} + {cadence}");
    }
    for bad in ["", "w", "0w", "0m", "01w", "1y", "weekly", "1.5w", "-1w", "1W"] {
        let refused = bad.parse::<Cadence>().expect_err(bad);
        assert_eq!(refused.to_string(), format!("'{bad}' is not a cadence (Nd, Nw or Nm, N at least 1)"));
    }
    assert_eq!(date("2026-01-31").add_months(-1), Some(date("2025-12-31")));
    assert_eq!(date("9999-12-01").add_cadence("1m".parse().expect("a cadence")), None);
}

// a review cycle's candidates, each counted from the anchor (brain's `_next_cycle_date`), never from the one before
#[test]
fn a_cadence_times_k_counts_from_its_start() {
    let date = |s: &str| s.parse::<Date>().expect("a date");
    let cadence: Cadence = "1m".parse().expect("a cadence");
    let start = date("2026-01-31");
    let each: Vec<Date> =
        (1..=3).map(|k| start.add_cadence(cadence.times(k).expect("fits")).expect("a date")).collect();
    assert_eq!(each, [date("2026-02-28"), date("2026-03-31"), date("2026-04-30")], "March is the 31st again");
    let stepped = start.add_cadence(cadence).and_then(|d| d.add_cadence(cadence)).expect("a date");
    assert_eq!(stepped, date("2026-03-28"), "one month at a time drags the day down");
    assert_eq!(cadence.times(0).and_then(|c| start.add_cadence(c)), Some(start));
    assert_eq!("4000000000d".parse::<Cadence>().ok().and_then(|c| c.times(2)), None, "a count that overflows");
}
