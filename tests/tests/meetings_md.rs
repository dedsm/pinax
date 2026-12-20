//! `mocs/meetings.md`, the meetings directory `pinax reindex` keeps (E14 ST32; brain.py 3732–3770,
//! `_meetings_render`, and `cmd_reindex`'s line for it; test_fast_series' MeetingsMoc and test_slow_series' meet
//! commit, renamed by the glossary).
//!
//! Its generated region holds one line per series, by title: the series through an alias of its title, who it is
//! with, the cadence, the last held meeting and the next one (the earliest planned page, else the last plus the
//! cadence), and its status when it is not active. It depends on the pages alone, never on the date, so a committed
//! copy never goes stale overnight; a planned meeting makes it stale. The commit gate's staged reindex keeps the
//! committed copy current.

use pinax_spec::{Sandbox, fm, meeting_page, series_page};

/// The day the runs see.
const DAY: &str = "2026-12-09";

/// The 1:1 series with Pat.
const SID: &str = "n-0000a1";

/// The region's opening marker.
const BEGIN: &str = "<!-- BEGIN generated: run `pinax reindex` — hand edits here are overwritten -->";

/// The directory as the store's template ships it, its region empty.
fn template() -> String {
    directory("_(no series)_")
}

/// A clean store at `DAY` with now.md, the directory, Pat, the weekly 1:1 `SID` with Pat created on 2026-12-01, and one held
/// meeting of it on 2026-12-02.
fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    // reindex links the index's focus line to [[now]]: the store has it, so check judges the directory alone
    s.write("now.md", "# Now\n");
    s.write("mocs/meetings.md", &template());
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.meeting(SID, "2026-12-02");
    s
}

/// A planned meeting of `SID` on `date`.
fn planned(s: &Sandbox, date: &str) {
    let rel = format!("resources/{SID}/{date}-{SID}.md");
    s.write(&rel, &meeting_page(SID, date).replace("status: done", "status: planned"));
}

/// The directory's text with `lines` in its region: a moc page, as the store's template ships it.
fn directory(lines: &str) -> String {
    let head = fm("Meetings", "moc", "active", &["meetings"], "");
    format!("{head}\nDirectory of the recurring meetings.\n\n{BEGIN}\n\n{lines}\n\n<!-- END generated -->\n")
}

#[test]
fn the_directory_lists_each_series_and_nothing_else_does() {
    let s = store();
    s.person("sam-roe");
    s.write(
        "resources/n-0000b2.md",
        &fm("Old | [sync]", "resource", "archived", &["series"], "with:\n  - \"[[sam-roe]]\"\n  - \"[[pat-doe]]\"\n"),
    );
    let run = s.pinax(&["reindex"]).ok();
    assert_eq!(run.stdout, "reindexed index.md\nrefreshed mocs/meetings.md\n");
    let text = s.read("mocs/meetings.md");
    assert_eq!(
        text,
        directory(
            "- [[n-0000a1|1:1 with Pat]] — with [[pat-doe]] · 1w · last 2026-12-02 · next 2026-12-09\n- \
             [[n-0000b2|Old    sync]] — with [[sam-roe]], [[pat-doe]] · no cadence · last — · next — · archived"
        )
    );
    let index = s.read("index.md");
    assert!(!index.contains("n-0000a1") && !index.contains("n-0000b2"), "no series or meeting in the index: {index}");
    s.pinax_with_env(&["reindex"], "PINAX_NOW", "2027-03-03T09:00:00Z").ok();
    assert_eq!(s.read("mocs/meetings.md"), text, "the directory does not depend on the date");
    s.pinax(&["reindex", "--check"]).ok();
    s.pinax(&["check"]).ok();
}

#[test]
fn a_planned_meeting_makes_the_directory_stale_and_is_the_next_date() {
    let s = store();
    s.pinax(&["reindex"]).ok();
    s.pinax(&["reindex", "--check"]).ok();
    planned(&s, "2026-12-14");
    let run = s.pinax(&["reindex", "--check"]).code(1);
    assert_eq!(run.said(), ["pinax reindex --check: mocs/meetings.md stale (run `pinax reindex`)"]);
    s.pinax(&["reindex"]).ok();
    assert!(
        s.read("mocs/meetings.md").contains("— with [[pat-doe]] · 1w · last 2026-12-02 · next 2026-12-14\n"),
        "{}",
        s.read("mocs/meetings.md")
    );
}

#[test]
fn a_store_without_the_directory_or_its_region_gets_none() {
    let s = store();
    std::fs::remove_file(s.store().join("mocs/meetings.md")).expect("removed");
    assert_eq!(s.pinax(&["reindex"]).ok().stdout, "reindexed index.md\n");
    assert!(!s.store().join("mocs/meetings.md").exists(), "reindex makes no directory");
    s.write("mocs/meetings.md", "# Meetings\n\nTyped by hand.\n");
    assert_eq!(s.pinax(&["reindex"]).ok().stdout, "reindexed index.md\n");
    assert_eq!(s.read("mocs/meetings.md"), "# Meetings\n\nTyped by hand.\n");
    let empty = Sandbox::new().at(DAY);
    empty.clean_store();
    empty.write("mocs/meetings.md", &directory("stale"));
    empty.pinax(&["reindex"]).ok();
    assert_eq!(empty.read("mocs/meetings.md"), directory("_(no series)_"), "no series says so");
}

#[test]
fn switched_off_meetings_leave_the_directory_alone() {
    let s = store();
    s.write("pinax.toml", "[contexts]\nmeetings = \"off\"\n");
    assert_eq!(s.pinax(&["reindex"]).ok().stdout, "reindexed index.md\n");
    assert_eq!(s.read("mocs/meetings.md"), template());
}

#[test]
fn the_meet_commit_is_ordinary_and_the_hook_keeps_the_directory_current() {
    // brain's test_the_meet_commit_is_ordinary_and_the_hook_keeps_the_directory_current: the people, then the series
    // (N2), then the meeting `meet` writes, committed by its path alone
    let s = Sandbox::new().at(DAY);
    s.hooked_store();
    s.write("mocs/meetings.md", &template());
    s.person("pat-doe");
    s.commit_all("resources: 2 files");
    s.write(&format!("resources/{SID}.md"), &series_page("1:1 with Pat", &["pat-doe"], ""));
    s.commit_all("resources: 1 file");
    let rel = format!("resources/{SID}/{DAY}-{SID}.md");
    assert_eq!(s.pinax(&["meet", "pat-doe", "--date", DAY]).ok().stdout, format!("{rel}\n"));
    s.pinax(&["commit", &rel]).ok();
    let message = s.git(&["log", "-1", "--format=%B"]).ok().stdout;
    assert!(!message.contains("Pinax-Mechanical"), "{message}");
    let names = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
    assert!(names.lines().any(|n| n == "mocs/meetings.md"), "the hook staged the directory: {names}");
    let committed = s.git(&["show", "--textconv", "HEAD:mocs/meetings.md"]).ok().stdout;
    assert!(committed.contains("· last — · next 2026-12-09"), "{committed}");
    s.pinax(&["reindex", "--check"]).ok();
}
