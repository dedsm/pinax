//! The clock adapter's FixedClock and local time zone, through the crate's public API (E01). The binary that reads
//! PINAX_NOW arrives in E38; until then these edges are reached only here.
//!
//! PINAX_NOW is `YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]]`: a date alone means 12:00 local (brain's TEST_TIME_OF_DAY), a
//! date and time without an offset is local time as given (brain keeps `fromisoformat`'s naive value), and one with
//! an offset or `Z` is converted to local time (brain's `astimezone().replace(tzinfo=None)`). Anything else is
//! refused with what was expected.
//!
//! The binary's local time zone is jiff's reading of TZ and TZDIR (`LocalZone::system`). The zones these tests use are
//! POSIX rules and TZif files the tests write into a TZDIR of their own (read with jiff's `TimeZoneDatabase::from_dir`),
//! under names no real zone database has, so no answer depends on the machine's zone data.

use std::fs;
use std::path::Path;

use jiff::tz::{TimeZone, TimeZoneDatabase};
use pinax_clock::fixed::FixedClock;
use pinax_clock::system::LocalZone;
use pinax_kernel::clock::Clock;
use pinax_kernel::date::{Date, LocalDateTime};

/// Central European Time as a POSIX TZ string: +01:00, and +02:00 from the last Sunday of March at 02:00 to the last
/// Sunday of October at 03:00 local.
const CET: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

/// The local date-time `YYYY-MM-DD HH:MM:SS` names.
#[track_caller]
fn local(text: &str) -> LocalDateTime {
    let (date, time) = text.split_once(' ').expect("YYYY-MM-DD HH:MM:SS");
    let date: Date = date.parse().unwrap_or_else(|e| panic!("{text:?} has a date: {e}"));
    let part = |i: usize| time[i..i + 2].parse().expect("a two-digit number");
    LocalDateTime::new(date, part(0), part(3), part(6)).unwrap_or_else(|e| panic!("{text:?} exists: {e}"))
}

/// The clock PINAX_NOW=`value` gives in `zone`; the test fails when the value is refused.
#[track_caller]
fn clock(value: &str, zone: &LocalZone) -> FixedClock {
    FixedClock::parse(value, zone).unwrap_or_else(|e| panic!("PINAX_NOW={value:?} is refused: {e}"))
}

/// Days from 1970-01-01 to `y-m-d` in the proleptic Gregorian calendar.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// The Unix time of 01:00 UTC on the last Sunday of `month` (a month of 31 days) in `year`: when Europe changes its
/// clocks.
fn last_sunday_0100_utc(year: i64, month: i64) -> i64 {
    let last = days_from_civil(year, month, 31);
    let sunday = last - (last + 4).rem_euclid(7);
    sunday * 86_400 + 3_600
}

/// A TZif version 2 file (RFC 8536): `types` as (UTC offset in seconds, daylight saving, abbreviation),
/// `transitions` as (Unix time, index into `types`), and the POSIX TZ string that holds after the last transition.
fn tzif(types: &[(i32, bool, &str)], transitions: &[(i64, u8)], footer: &str) -> Vec<u8> {
    let mut chars = Vec::new();
    let mut index = Vec::new();
    for (_, _, abbreviation) in types {
        index.push(chars.len() as u8);
        chars.extend_from_slice(abbreviation.as_bytes());
        chars.push(0);
    }
    let mut out = Vec::new();
    for wide in [false, true] {
        out.extend_from_slice(b"TZif2");
        out.extend_from_slice(&[0; 15]);
        for count in [0, 0, 0, transitions.len(), types.len(), chars.len()] {
            out.extend_from_slice(&(count as u32).to_be_bytes());
        }
        for (at, _) in transitions {
            if wide {
                out.extend_from_slice(&at.to_be_bytes());
            } else {
                out.extend_from_slice(&(*at as i32).to_be_bytes());
            }
        }
        out.extend(transitions.iter().map(|(_, to)| *to));
        for ((offset, dst, _), i) in types.iter().zip(&index) {
            out.extend_from_slice(&offset.to_be_bytes());
            out.push(u8::from(*dst));
            out.push(*i);
        }
        out.extend_from_slice(&chars);
    }
    out.extend_from_slice(format!("\n{footer}\n").as_bytes());
    out
}

/// Amsterdam's zone from 2026 to 2030, as tzdata writes it: CET, CEST through each summer, and the rule after.
fn amsterdam_tzif() -> Vec<u8> {
    let transitions: Vec<(i64, u8)> =
        (2026..=2030).flat_map(|y| [(last_sunday_0100_utc(y, 3), 1), (last_sunday_0100_utc(y, 10), 0)]).collect();
    tzif(&[(3_600, false, "CET"), (7_200, true, "CEST")], &transitions, CET)
}

/// Writes `bytes` as the zone `name` under `tzdir`.
fn install(tzdir: &Path, name: &str, bytes: &[u8]) {
    let path = tzdir.join(name);
    fs::create_dir_all(path.parent().expect("a parent")).expect("the zone's directory");
    fs::write(path, bytes).expect("the zone file");
}

/// The zone `name` in the zone database at `tzdir`.
#[track_caller]
fn zone_in(tzdir: &Path, name: &str) -> LocalZone {
    let db = TimeZoneDatabase::from_dir(tzdir).unwrap_or_else(|e| panic!("TZDIR={} is read: {e}", tzdir.display()));
    LocalZone::from(db.get(name).unwrap_or_else(|e| panic!("{name} is in TZDIR={}: {e}", tzdir.display())))
}

/// A TZDIR holding Amsterdam's zone as `Test/Amsterdam`, and that zone read from it. The directory lives as long as
/// the first value.
fn amsterdam() -> (tempfile::TempDir, LocalZone) {
    let tzdir = tempfile::tempdir().expect("a TZDIR");
    install(tzdir.path(), "Test/Amsterdam", &amsterdam_tzif());
    let zone = zone_in(tzdir.path(), "Test/Amsterdam");
    (tzdir, zone)
}

#[test]
fn a_date_alone_is_noon_local_time() {
    let (_tzdir, ams) = amsterdam();
    for zone in [&LocalZone::utc(), &ams] {
        for (value, now) in [("2030-01-02", "2030-01-02 12:00:00"), ("2030-03-31", "2030-03-31 12:00:00")] {
            let c = clock(value, zone);
            assert_eq!(c.now(), local(now), "PINAX_NOW={value}");
            assert_eq!(c.today(), local(now).date(), "PINAX_NOW={value}");
        }
    }
}

#[test]
fn a_date_and_time_without_an_offset_is_local_time_as_given() {
    let (_tzdir, ams) = amsterdam();
    for zone in [&LocalZone::utc(), &ams] {
        for (value, now) in [
            ("2030-01-02T08:00", "2030-01-02 08:00:00"),
            ("2030-01-02T08:05:07", "2030-01-02 08:05:07"),
            ("2030-01-02T00:00", "2030-01-02 00:00:00"),
            ("2030-01-02T23:59:59", "2030-01-02 23:59:59"),
            ("2030-07-01T10:00", "2030-07-01 10:00:00"),
        ] {
            let c = clock(value, zone);
            assert_eq!(c.now(), local(now), "PINAX_NOW={value}");
            assert_eq!(c.today(), local(now).date(), "PINAX_NOW={value}");
        }
    }
}

#[test]
fn an_offset_or_z_is_converted_to_local_time() {
    let (_tzdir, ams) = amsterdam();
    let utc = LocalZone::utc();
    for (zone, value, now) in [
        // The harness's DEFAULT_NOW.
        (&utc, "2026-01-15T09:00:00Z", "2026-01-15 09:00:00"),
        (&ams, "2026-01-15T09:00:00Z", "2026-01-15 10:00:00"),
        (&utc, "2030-01-02T08:00Z", "2030-01-02 08:00:00"),
        (&utc, "2030-01-02T08:00:30+00:00", "2030-01-02 08:00:30"),
        (&utc, "2030-01-02T08:00+01:00", "2030-01-02 07:00:00"),
        (&ams, "2030-01-02T08:00+01:00", "2030-01-02 08:00:00"),
        (&ams, "2030-07-01T10:00Z", "2030-07-01 12:00:00"),
        (&ams, "2030-07-01T12:00+02:00", "2030-07-01 12:00:00"),
        // Across midnight: the date is local too.
        (&utc, "2030-01-02T23:30-05:00", "2030-01-03 04:30:00"),
        (&ams, "2030-01-02T23:30-05:00", "2030-01-03 05:30:00"),
        (&utc, "2030-01-02T00:15+05:30", "2030-01-01 18:45:00"),
        (&ams, "2030-01-01T23:30Z", "2030-01-02 00:30:00"),
    ] {
        let c = clock(value, zone);
        assert_eq!(c.now(), local(now), "PINAX_NOW={value}");
        assert_eq!(c.today(), local(now).date(), "PINAX_NOW={value}");
    }
}

#[test]
fn the_fixed_clock_does_not_move() {
    let c = clock("2030-01-02T08:05:07", &LocalZone::utc());
    let first = c.now();
    assert_eq!(c.now(), first);
    assert_eq!(c.now(), first);
    assert_eq!(c.today(), first.date());
}

#[test]
fn the_time_elapsed_runs_under_the_fixed_clock_as_under_the_system_s() {
    // A time budget is measured against it: a fixed date and time is no stopped watch.
    let fixed = clock("2030-01-02T08:05:07", &LocalZone::utc());
    let system = pinax_clock::system::SystemClock::new(LocalZone::utc());
    for c in [&fixed as &dyn Clock, &system] {
        let first = c.elapsed();
        let mut spin = 0u64;
        while c.elapsed() == first {
            spin += 1;
            assert!(spin < 1_000_000_000, "the time elapsed never moved");
        }
        assert!(c.elapsed() > first);
    }
}

#[test]
fn an_instant_converts_to_local_time_across_daylight_saving_changes() {
    let (_tzdir, ams) = amsterdam();
    for (value, now) in [
        // Spring forward: 02:00 CET becomes 03:00 CEST at 01:00 UTC.
        ("2030-03-31T00:59:59Z", "2030-03-31 01:59:59"),
        ("2030-03-31T01:00Z", "2030-03-31 03:00:00"),
        ("2030-03-31T01:30Z", "2030-03-31 03:30:00"),
        ("2030-03-31T03:30+02:00", "2030-03-31 03:30:00"),
        // Fall back: 03:00 CEST becomes 02:00 CET at 01:00 UTC, so 02:30 happens twice.
        ("2030-10-27T00:30Z", "2030-10-27 02:30:00"),
        ("2030-10-27T01:30Z", "2030-10-27 02:30:00"),
        ("2030-10-27T02:00Z", "2030-10-27 03:00:00"),
    ] {
        assert_eq!(clock(value, &ams).now(), local(now), "PINAX_NOW={value}");
    }
}

#[test]
fn a_local_time_in_a_daylight_saving_gap_or_overlap_is_kept_as_given() {
    // 02:30 on 2030-03-31 never happens in Amsterdam and 02:30 on 2030-10-27 happens twice; brain keeps the naive
    // value it was given, so a fixed local time is neither moved nor refused.
    let (_tzdir, ams) = amsterdam();
    for (value, now) in [
        ("2030-03-31T02:30", "2030-03-31 02:30:00"),
        ("2030-03-31T02:00:00", "2030-03-31 02:00:00"),
        ("2030-10-27T02:30", "2030-10-27 02:30:00"),
    ] {
        let c = clock(value, &ams);
        assert_eq!(c.now(), local(now), "PINAX_NOW={value}");
        assert_eq!(c.today(), local(now).date(), "PINAX_NOW={value}");
    }
}

/// Set in the environment of this test binary when `the_system_zone_is_tz_read_in_tzdir` runs it again as its
/// child: the local times the child must read, summer's then winter's. The process's environment is the only way to
/// give jiff a TZ and a TZDIR, and changing this process's own is `unsafe`, which the workspace forbids.
const CHILD: &str = "PINAX_CLOCK_TEST_ZONE";

/// The binary's zone (`LocalZone::system`, jiff's reading of TZ and TZDIR) for each TZ the glossary names: a zone
/// name looked up in TZDIR, with or without `:`, a path to a TZif file, a POSIX rule, empty for UTC, and a name with no
/// zone, which is UTC. Each is read in a child process of its own, with that TZ and TZDIR.
#[test]
fn the_system_zone_is_tz_read_in_tzdir() {
    if let Ok(expected) = std::env::var(CHILD) {
        let (summer, winter) = expected.split_once(' ').expect("two local times");
        let zone = LocalZone::system();
        assert_eq!(clock("2030-07-01T10:00Z", &zone).now(), local(&format!("2030-07-01 {summer}")));
        assert_eq!(clock("2030-01-02T10:00Z", &zone).now(), local(&format!("2030-01-02 {winter}")));
        return;
    }
    let tzdir = tempfile::tempdir().expect("a TZDIR");
    install(tzdir.path(), "Test/Amsterdam", &amsterdam_tzif());
    let other = tempfile::tempdir().expect("another TZDIR");
    // The same name in another TZDIR: a zone 05:30 ahead of UTC all year.
    install(other.path(), "Test/Amsterdam", &tzif(&[(19_800, false, "IST")], &[], "IST-5:30"));
    let file = tzdir.path().join("Test/Amsterdam");
    let file = file.to_str().expect("a UTF-8 path");
    let name = "the_system_zone_is_tz_read_in_tzdir";
    for (tz, dir, in_summer, in_winter) in [
        ("Test/Amsterdam", Some(tzdir.path()), "12:00:00", "11:00:00"),
        (":Test/Amsterdam", Some(tzdir.path()), "12:00:00", "11:00:00"),
        (file, None, "12:00:00", "11:00:00"),
        ("Test/Amsterdam", Some(other.path()), "15:30:00", "15:30:00"),
        (CET, Some(other.path()), "12:00:00", "11:00:00"),
        ("", Some(tzdir.path()), "10:00:00", "10:00:00"),
        ("Test/Nowhere", Some(tzdir.path()), "10:00:00", "10:00:00"),
    ] {
        let mut child = std::process::Command::new(std::env::current_exe().expect("this test binary"));
        child.args([name, "--exact", "--nocapture"]).env(CHILD, format!("{in_summer} {in_winter}")).env("TZ", tz);
        match dir {
            Some(dir) => child.env("TZDIR", dir),
            None => child.env_remove("TZDIR"),
        };
        let out = child.output().expect("this test binary runs");
        let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        // A filter that matched no test would pass too: the child must have run this one.
        assert!(out.status.success() && said.contains("1 passed"), "TZ={tz:?} TZDIR={dir:?}:\n{said}");
    }
}

#[test]
fn a_zone_from_a_tzdir_a_tzif_file_or_a_posix_rule_is_local_time() {
    let tzdir = tempfile::tempdir().expect("a TZDIR");
    install(tzdir.path(), "Test/Amsterdam", &amsterdam_tzif());
    let other = tempfile::tempdir().expect("another TZDIR");
    // The same name in another TZDIR: a zone 05:30 ahead of UTC all year.
    install(other.path(), "Test/Amsterdam", &tzif(&[(19_800, false, "IST")], &[], "IST-5:30"));
    let file = fs::read(tzdir.path().join("Test/Amsterdam")).expect("the zone file");
    let posix = |rule: &str| LocalZone::from(TimeZone::posix(rule).unwrap_or_else(|e| panic!("{rule} is read: {e}")));

    let summer = "2030-07-01T10:00Z";
    let winter = "2030-01-02T10:00Z";
    for (tz, zone, in_summer, in_winter) in [
        ("Test/Amsterdam", zone_in(tzdir.path(), "Test/Amsterdam"), "12:00:00", "11:00:00"),
        (
            "its TZif file",
            LocalZone::from(TimeZone::tzif("Test/Amsterdam", &file).expect("TZif")),
            "12:00:00",
            "11:00:00",
        ),
        ("Test/Amsterdam in another TZDIR", zone_in(other.path(), "Test/Amsterdam"), "15:30:00", "15:30:00"),
        (CET, posix(CET), "12:00:00", "11:00:00"),
        ("IST-5:30", posix("IST-5:30"), "15:30:00", "15:30:00"),
        // A TZDIR that holds no zone named UTC still has it.
        ("UTC", zone_in(tzdir.path(), "UTC"), "10:00:00", "10:00:00"),
    ] {
        assert_eq!(clock(summer, &zone).now(), local(&format!("2030-07-01 {in_summer}")), "TZ={tz} {summer}");
        assert_eq!(clock(winter, &zone).now(), local(&format!("2030-01-02 {in_winter}")), "TZ={tz} {winter}");
    }
}

#[test]
fn anything_else_is_refused_with_what_was_expected() {
    let utc = LocalZone::utc();
    for value in [
        "",
        "yesterday",
        "now",
        "2030-13-01",
        "2030-02-30",
        "2030-1-02",
        "20300102",
        "2030-01-02T25:00",
        "2030-01-02T24:00",
        "2030-01-02T08:60",
        "2030-01-02T08:00:60",
        "2030-01-02T08",
        "2030-01-02T8:00",
        "2030-01-02 08:00",
        "2030-01-02T08:00:00.5",
        "2030-01-02T08:00+0100",
        "2030-01-02T08:00+01",
        "2030-01-02Z",
        "2030-01-02T08:00Z ",
    ] {
        let Err(e) = FixedClock::parse(value, &utc) else { panic!("PINAX_NOW={value:?} was read") };
        let message = e.to_string();
        assert!(message.contains("YYYY-MM-DD"), "PINAX_NOW={value:?}: {message}");
        assert!(message.contains(value.trim()), "PINAX_NOW={value:?}: {message}");
    }
}
