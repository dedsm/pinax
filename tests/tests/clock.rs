//! `pinax today` and the clock the binary runs on (E38): the fixed clock PINAX_NOW names, or the system clock.
//!
//! PINAX_NOW is `YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]]`: a date alone means 12:00 local, a date and time without an
//! offset is local time as given, and one with an offset or `Z` is converted to local time in the zone TZ names.
//! While it is in force stderr says `pinax: clock overridden`, once. Anything else is refused with what was expected
//! (brain.py's `_clock` and `cmd_today`, test_fast_clock's binary cases). An empty PINAX_NOW is no override, as
//! brain's `if raw_now:` reads it.
//!
//! The time zones are POSIX TZ strings, so no answer depends on the machine's zone files: `<+14>-14` is fourteen
//! hours east of UTC, `<-12>12` twelve hours west, and Central European Time changes to +02:00 in summer.
//!
//! No test reads the real clock: a run on the system clock is checked for the shape of what it prints, never the
//! date.

use pinax_spec::{Run, Sandbox};

/// Fourteen hours east of UTC.
const EAST: &str = "<+14>-14";

/// Twelve hours west of UTC.
const WEST: &str = "<-12>12";

/// Central European Time: +01:00, and +02:00 from the last Sunday of March to the last Sunday of October.
const CET: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

/// What stderr says while the fixed clock is in force.
const OVERRIDDEN: &str = "pinax: clock overridden";

/// The grammar a refused PINAX_NOW is told to follow.
const GRAMMAR: &str = "YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]]";

/// `pinax today` with PINAX_NOW=`now` in the zone `tz`, which must succeed.
#[track_caller]
fn today(now: &str, tz: &str) -> Run {
    Sandbox::new().at(now).in_zone(tz).pinax(&["today"]).ok()
}

/// The run announced the fixed clock on stderr exactly once, on a line of its own.
#[track_caller]
fn announced_once(run: &Run) {
    let lines = run.stderr.lines().filter(|l| l.starts_with(OVERRIDDEN)).count();
    assert_eq!(lines, 1, "expected one line starting {OVERRIDDEN:?} on stderr:\n{}", run.stderr);
    assert_eq!(run.stderr.matches("clock overridden").count(), 1, "stderr:\n{}", run.stderr);
}

/// What the run printed is one date, `YYYY-MM-DD` and a newline, and nothing else.
#[track_caller]
fn prints_a_date(run: &Run) {
    let b = run.stdout.as_bytes();
    let shape = b.len() == 11
        && b[10] == b'\n'
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, c)| matches!(i, 4 | 7 | 10) || c.is_ascii_digit());
    assert!(shape, "expected one YYYY-MM-DD line on stdout, got {:?}\nstderr:\n{}", run.stdout, run.stderr);
}

#[test]
fn today_prints_the_date_of_the_fixed_clock_and_announces_it() {
    let run = today("2030-01-02T08:00", "UTC");
    assert_eq!(run.stdout, "2030-01-02\n");
    announced_once(&run);
}

#[test]
fn the_harness_clock_is_the_default_instant() {
    // DEFAULT_NOW ends in `Z`: brain's `fromisoformat` accepts it, and so does Pinax.
    let run = Sandbox::new().pinax(&["today"]).ok();
    assert_eq!(run.stdout, "2026-01-15\n");
    announced_once(&run);
}

#[test]
fn a_date_alone_is_that_local_date_in_every_zone() {
    // 12:00 local: never read as midnight or noon UTC, which would move the date in a zone far from UTC.
    for tz in ["UTC", EAST, WEST, CET] {
        let run = today("2030-01-02", tz);
        assert_eq!(run.stdout, "2030-01-02\n", "PINAX_NOW=2030-01-02 in TZ={tz}");
        announced_once(&run);
    }
}

#[test]
fn a_date_and_time_without_an_offset_is_local_time_as_given() {
    for (now, tz) in [
        ("2030-01-02T23:59", EAST),
        ("2030-01-02T00:00", WEST),
        ("2030-01-02T23:59:59", WEST),
        ("2030-01-02T00:01", EAST),
    ] {
        let run = today(now, tz);
        assert_eq!(run.stdout, "2030-01-02\n", "PINAX_NOW={now} in TZ={tz}");
    }
}

#[test]
fn an_offset_is_converted_to_local_time() {
    let cases = [
        // (PINAX_NOW, TZ, the local date)
        ("2030-01-02T23:30:00-05:00", "UTC", "2030-01-03"),
        ("2030-01-03T01:00+02:00", "UTC", "2030-01-02"),
        ("2030-01-02T23:30Z", EAST, "2030-01-03"),
        ("2030-01-02T09:59Z", EAST, "2030-01-02"),
        ("2030-01-03T02:00:00+00:00", WEST, "2030-01-02"),
        ("2030-01-03T12:00Z", WEST, "2030-01-03"),
        ("2030-01-02T10:30+14:00", WEST, "2030-01-01"),
        // Central European Time: +01:00 in winter, +02:00 in summer.
        ("2030-01-01T23:30Z", CET, "2030-01-02"),
        ("2030-07-01T22:30Z", CET, "2030-07-02"),
        ("2030-07-01T21:30Z", CET, "2030-07-01"),
        ("2030-10-31T23:30Z", CET, "2030-11-01"),
    ];
    for (now, tz, date) in cases {
        let run = today(now, tz);
        assert_eq!(run.stdout, format!("{date}\n"), "PINAX_NOW={now} in TZ={tz}");
        announced_once(&run);
    }
}

#[test]
fn a_value_outside_the_grammar_is_refused_with_what_was_expected() {
    for value in [
        "yesterday",
        "2030-13-01",
        "2030-02-30",
        "2030-1-2",
        "2030-01-02T25:00",
        "2030-01-02T08",
        "2030-01-02T8:00",
        "2030-01-02T08:00+05",
        "2030-01-02T08:00 UTC",
        "02/01/2030",
    ] {
        let run = Sandbox::new().at(value).pinax(&["today"]).code(1);
        assert_eq!(run.stdout, "", "PINAX_NOW={value:?} printed a date");
        let said = format!("pinax: PINAX_NOW='{value}' is not an ISO date-time ({GRAMMAR})");
        assert!(run.stderr.contains(&said), "PINAX_NOW={value:?}: expected {said:?} on stderr:\n{}", run.stderr);
        assert!(!run.stderr.contains("clock overridden"), "PINAX_NOW={value:?}:\n{}", run.stderr);
    }
}

#[test]
fn without_pinax_now_today_reads_the_system_clock() {
    let run = Sandbox::new().without("PINAX_NOW").pinax(&["today"]).ok();
    prints_a_date(&run);
    assert!(!run.stderr.contains("clock overridden"), "stderr:\n{}", run.stderr);
}

#[test]
fn an_empty_pinax_now_is_no_override() {
    let run = Sandbox::new().with_env("PINAX_NOW", "").pinax(&["today"]).ok();
    prints_a_date(&run);
    assert!(!run.stderr.contains("clock overridden"), "stderr:\n{}", run.stderr);
}

#[test]
fn today_reads_no_store_and_writes_nothing() {
    let s = Sandbox::new();
    let run = s.pinax(&["today"]).ok();
    assert_eq!(run.stdout, "2026-01-15\n");
    assert!(!s.store().exists(), "today made the store");
    assert!(!s.default_store().exists(), "today made the default store");
}

#[test]
fn today_takes_no_argument() {
    for args in [&["today", "2030-01-02"][..], &["today", "--json"], &["today", "--bogus"]] {
        let run = Sandbox::new().pinax(args).code(2);
        assert_eq!(run.stdout, "", "pinax {args:?}");
    }
}

#[test]
fn an_unknown_command_or_flag_is_a_usage_error() {
    for args in [&["tomorrow"][..], &["--bogus", "today"], &[]] {
        let run = Sandbox::new().pinax(args).code(2);
        assert_eq!(run.stdout, "", "pinax {args:?}");
        assert!(!run.stderr.is_empty(), "pinax {args:?} said nothing on stderr");
    }
}
