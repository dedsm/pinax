//! `pinax log [MSG] [--for P]` and `pinax rotate-log [--threshold --keep --force]` (E56): brain.py's `cmd_log`,
//! `_log_insert`, `_append_log_entry`, `_recent_log`, `_archived_log`, `_log_entry_groups`, `cmd_rotate_log` and
//! `msg_rotate_log` (the log cases of test_fast_encryption and test_slow_encryption, the rotate cases of
//! test_slow_activity and test_fast_commit_msg's rotate line, renamed).
//!
//! `log MSG` puts `- <today> — MSG` above log.md's first entry (newest first), making log.md with its header when it
//! is not there, and prints the entry. `log --for P` prints the entries of log.md that link to P (by its stem or by
//! its path) and those of the yearly archives under log-archive/ that link to its stem, newest first, each once; or
//! `(no log entries for <stem>)`. `rotate-log` moves the entries past the newest `--keep` (150) out of log.md when it
//! is longer than `--threshold` (400) lines, or always with `--force`; while the entries it keeps still run past the
//! threshold it keeps fewer, never fewer than 20. An entry moves with its continuation lines (blank or indented) into
//! log-archive/<its year>.md, above what the archive already holds; trailing free text stays in log.md. It prints
//! what it moved and the `pinax commit -m` line that commits it, and commits nothing itself.

use pinax_spec::{Run, Sandbox, fm};

/// The instant every run here is at.
const NOW: &str = "2026-12-09T12:00:00Z";

/// log.md's header, as `log` writes it on a store without one.
const HEADER: &str = "# Log\n\nAppend-only activity log. Newest first.\n\n";

/// A new archive's header for `year`, as `rotate-log` writes it.
fn archive_header(year: &str) -> String {
    format!("# Log archive {year}\n\nRotated out of log.md by `pinax rotate-log`. Newest first.\n\n")
}

/// What a locked store says to any of these verbs.
const LOCKED: &str = "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)";

/// A store with project-x and areas/home, at `NOW`.
fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    s.write("areas/home.md", &fm("Home", "area", "active", &[], ""));
    s
}

/// `pinax log <args>`.
fn log(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["log"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// `pinax rotate-log <args>`.
fn rotate(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["rotate-log"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// `n` dated entries, newest first, from 2026-12-08 down a day each, `text <i>` each, with `extra` continuation
/// lines after each.
fn entries(n: usize, extra: &[&str]) -> String {
    let mut out = String::new();
    for i in 0..n {
        out.push_str(&format!("- {} — text {i}\n", day_before("2026-12-08", i)));
        for line in extra {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The date `back` days before `from` (YYYY-MM-DD), counting the calendar's months and leap years.
fn day_before(from: &str, back: usize) -> String {
    let (mut y, mut m, mut d): (i32, u32, u32) =
        (from[..4].parse().unwrap(), from[5..7].parse().unwrap(), from[8..].parse().unwrap());
    for _ in 0..back {
        if d > 1 {
            d -= 1;
        } else {
            if m > 1 {
                m -= 1;
            } else {
                m = 12;
                y -= 1;
            }
            let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
            d = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1];
        }
    }
    format!("{y:04}-{m:02}-{d:02}")
}

// ------------------------------------------------------------------ log MSG

#[test]
fn the_first_entry_makes_log_md_with_its_header() {
    let s = store();
    let run = log(&s, &["started on [[project-x]]"]).ok();
    assert_eq!(run.stdout, "- 2026-12-09 — started on [[project-x]]\n");
    assert_eq!(s.read("log.md"), format!("{HEADER}- 2026-12-09 — started on [[project-x]]\n"));
}

#[test]
fn a_new_entry_goes_above_the_first_entry() {
    let s = store();
    s.write("log.md", "# My log\n\nnotes on top\n\n- 2026-12-01 — older\n  more\n- 2026-11-30 — oldest\n");
    let run = log(&s, &["newer"]).ok();
    assert_eq!(run.stdout, "- 2026-12-09 — newer\n");
    assert_eq!(
        s.read("log.md"),
        "# My log\n\nnotes on top\n\n- 2026-12-09 — newer\n- 2026-12-01 — older\n  more\n- 2026-11-30 — oldest\n"
    );
}

#[test]
fn a_log_with_no_entry_gets_one_after_a_blank_line() {
    let s = store();
    s.write("log.md", "# Log\n\nintro\n\n\n");
    log(&s, &["first"]).ok();
    assert_eq!(s.read("log.md"), "# Log\n\nintro\n\n- 2026-12-09 — first\n");
}

#[test]
fn the_date_is_the_clock_s() {
    let s = Sandbox::new().at("2027-01-02T23:59:00Z");
    s.clean_store();
    assert_eq!(log(&s, &["x"]).ok().stdout, "- 2027-01-02 — x\n");
}

#[test]
fn no_message_is_refused() {
    for args in [&[][..], &[""]] {
        let s = store();
        let run = log(&s, args).code(1);
        assert_eq!(run.said(), ["pinax: log needs a message (or --for <page> to read a page's entries)"], "{args:?}");
        assert!(!s.store().join("log.md").exists(), "{args:?}");
    }
}

// ------------------------------------------------------------------ log --for P

/// A store whose log.md and archives name project-x and home in each form.
fn logged() -> Sandbox {
    let s = store();
    s.write(
        "log.md",
        &format!(
            "{HEADER}- 2026-12-08 — shipped [[project-x]]\n- 2026-12-07 — cleaned [[areas/home]]\n\
             - 2026-12-06 — [[projects/project-x]] by its path\n  a continuation naming [[project-x]]\n\
             - 2026-12-05 — nothing linked\n- 2026-12-04 — [[project-x]] and [[home]]\n"
        ),
    );
    s.write(
        "log-archive/2026.md",
        &format!(
            "{}- 2026-01-03 — began [[project-x]]\n- 2026-01-02 — [[projects/project-x]]\n",
            archive_header("2026")
        ),
    );
    s.write("log-archive/2025.md", &format!("{}- 2025-06-01 — idea for [[project-x]]\n", archive_header("2025")));
    s.write("log-archive/notes.txt", "- 2024-01-01 — [[project-x]] in a file that is no archive\n");
    s
}

#[test]
fn for_lists_the_entries_naming_the_page_archives_included_newest_first() {
    let s = logged();
    let run = log(&s, &["--for", "project-x"]).ok();
    assert_eq!(
        run.stdout,
        "- 2026-12-08 — shipped [[project-x]]\n\
         - 2026-12-06 — [[projects/project-x]] by its path\n\
         - 2026-12-04 — [[project-x]] and [[home]]\n\
         - 2026-01-03 — began [[project-x]]\n\
         - 2025-06-01 — idea for [[project-x]]\n"
    );
}

#[test]
fn for_takes_a_path_and_matches_the_path_form_in_log_md() {
    let s = logged();
    let run = log(&s, &["--for", "areas/home.md"]).ok();
    assert_eq!(run.stdout, "- 2026-12-07 — cleaned [[areas/home]]\n- 2026-12-04 — [[project-x]] and [[home]]\n");
}

#[test]
fn an_entry_written_twice_is_listed_once() {
    let s = store();
    s.write("log.md", "- 2026-12-08 — [[home]]\n- 2026-12-08 — [[home]]\n");
    s.write("log-archive/2026.md", "- 2026-12-08 — [[home]]\n");
    assert_eq!(log(&s, &["--for", "home"]).ok().stdout, "- 2026-12-08 — [[home]]\n");
}

#[test]
fn for_a_page_no_entry_names() {
    let s = store();
    assert_eq!(log(&s, &["--for", "home"]).ok().stdout, "(no log entries for home)\n");
    s.write("log.md", "- 2026-12-08 — [[project-x]]\n");
    assert_eq!(log(&s, &["--for", "home"]).ok().stdout, "(no log entries for home)\n");
}

#[test]
fn for_a_page_that_is_not_there_is_refused() {
    let s = logged();
    let run = log(&s, &["--for", "nope"]).code(1);
    assert_eq!(run.said(), ["pinax: no page matching 'nope'"]);
    assert_eq!(run.stdout, "");
}

#[test]
fn for_writes_nothing() {
    let s = logged();
    let before = s.tree();
    log(&s, &["--for", "project-x", "ignored message"]).ok();
    assert_eq!(s.tree(), before);
}

#[test]
fn for_reads_what_rotate_log_moved() {
    let s = store();
    s.write("log.md", &format!("{HEADER}- 2026-12-08 — [[home]] new\n- 2026-12-01 — [[home]] old\n"));
    rotate(&s, &["--force", "--keep", "1"]).ok();
    assert_eq!(log(&s, &["--for", "home"]).ok().stdout, "- 2026-12-08 — [[home]] new\n- 2026-12-01 — [[home]] old\n");
}

// ------------------------------------------------------------------ rotate-log

#[test]
fn with_no_log_md_there_is_nothing_to_rotate() {
    let s = store();
    assert_eq!(rotate(&s, &["--force"]).ok().stdout, "no log.md\n");
    assert!(!s.store().join("log-archive").exists());
}

#[test]
fn a_log_within_the_threshold_is_left_as_it_is() {
    let s = store();
    let text = format!("{HEADER}{}", entries(396, &[]));
    s.write("log.md", &text);
    assert_eq!(rotate(&s, &[]).ok().stdout, "log.md is 400 lines (<= 400) — nothing to rotate\n");
    assert_eq!(s.read("log.md"), text);
    assert_eq!(rotate(&s, &["--threshold", "401"]).ok().stdout, "log.md is 400 lines (<= 401) — nothing to rotate\n");
    assert!(!s.store().join("log-archive").exists());
}

#[test]
fn past_the_threshold_it_keeps_the_newest_150_entries() {
    let s = store();
    s.write("log.md", &format!("{HEADER}{}", entries(397, &[])));
    let run = rotate(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "rotated 247 entries → log-archive/2025.md, log-archive/2026.md; log.md now 154 lines (150 entries)\n\
         commit with: pinax commit -m 'pinax rotate-log: 247 entries' log.md log-archive/2025.md log-archive/2026.md\n"
    );
    let all = entries(397, &[]);
    let lines: Vec<&str> = all.lines().collect();
    assert_eq!(s.read("log.md"), format!("{HEADER}{}\n", lines[..150].join("\n")));
    // 2026-12-08 back 341 days is 2026-01-01: entries 0..=341 are 2026's
    assert_eq!(s.read("log-archive/2026.md"), format!("{}{}\n", archive_header("2026"), lines[150..342].join("\n")));
    assert_eq!(s.read("log-archive/2025.md"), format!("{}{}\n", archive_header("2025"), lines[342..].join("\n")));
}

#[test]
fn force_rotates_under_the_threshold_and_keep_sets_how_many_stay() {
    let s = store();
    s.write("log.md", &format!("{HEADER}- 2026-12-08 — c\n- 2026-12-07 — b\n- 2025-12-31 — a\n"));
    let run = rotate(&s, &["--force", "--keep", "1"]).ok();
    assert_eq!(
        run.stdout,
        "rotated 2 entries → log-archive/2025.md, log-archive/2026.md; log.md now 5 lines (1 entries)\n\
         commit with: pinax commit -m 'pinax rotate-log: 2 entries' log.md log-archive/2025.md log-archive/2026.md\n"
    );
    assert_eq!(s.read("log.md"), format!("{HEADER}- 2026-12-08 — c\n"));
    assert_eq!(s.read("log-archive/2026.md"), format!("{}- 2026-12-07 — b\n", archive_header("2026")));
    assert_eq!(s.read("log-archive/2025.md"), format!("{}- 2025-12-31 — a\n", archive_header("2025")));
}

#[test]
fn moved_entries_go_above_what_the_archive_holds() {
    let s = store();
    s.write("log.md", &format!("{HEADER}- 2026-12-08 — c\n- 2026-12-07 — b\n"));
    s.write("log-archive/2026.md", "# Kept head\n\n- 2026-01-01 — a\n  its note\ntrailing text\n");
    let run = rotate(&s, &["--force", "--keep", "1"]).ok();
    assert_eq!(
        run.stdout,
        "rotated 1 entries → log-archive/2026.md; log.md now 5 lines (1 entries)\n\
         commit with: pinax commit -m 'pinax rotate-log: 1 entries' log.md log-archive/2026.md\n"
    );
    assert_eq!(
        s.read("log-archive/2026.md"),
        "# Kept head\n\n- 2026-12-07 — b\n- 2026-01-01 — a\n  its note\ntrailing text\n"
    );
}

#[test]
fn continuation_lines_move_with_their_entry_and_free_text_stays() {
    let s = store();
    s.write(
        "log.md",
        &format!(
            "{HEADER}- 2026-12-08 — c\n  c's note\n\n- 2026-12-07 — b\n\tb's note\n\n- 2026-12-06 — a\n  a's note\n\n\
             Free text someone appended.\n- 2026-12-01 — after the free text\n"
        ),
    );
    let run = rotate(&s, &["--force", "--keep", "1"]).ok();
    assert_eq!(
        run.stdout,
        "rotated 2 entries → log-archive/2026.md; log.md now 9 lines (1 entries)\n\
         commit with: pinax commit -m 'pinax rotate-log: 2 entries' log.md log-archive/2026.md\n"
    );
    assert_eq!(
        s.read("log.md"),
        format!(
            "{HEADER}- 2026-12-08 — c\n  c's note\n\nFree text someone appended.\n- 2026-12-01 — after the free text\n"
        )
    );
    assert_eq!(
        s.read("log-archive/2026.md"),
        format!("{}- 2026-12-07 — b\n\tb's note\n\n- 2026-12-06 — a\n  a's note\n", archive_header("2026"))
    );
}

#[test]
fn too_few_entries_leave_nothing_to_rotate() {
    let s = store();
    let text = format!("{HEADER}{}", entries(3, &[]));
    s.write("log.md", &text);
    assert_eq!(rotate(&s, &["--force"]).ok().stdout, "log.md has only 3 entries — nothing to rotate\n");
    assert_eq!(s.read("log.md"), text);
    assert!(!s.store().join("log-archive").exists());
}

#[test]
fn long_entries_shrink_what_stays_until_the_log_fits() {
    let s = store();
    let note: Vec<String> = (1..15).map(|i| format!("  line {i}")).collect();
    let note: Vec<&str> = note.iter().map(String::as_str).collect();
    // 40 entries of 15 lines: keeping 26 makes 4 + 390 lines, within 400
    s.write("log.md", &format!("{HEADER}{}", entries(40, &note)));
    let run = rotate(&s, &[]).ok();
    assert!(
        run.stdout.starts_with("rotated 14 entries → log-archive/2026.md; log.md now 394 lines (26 entries)\n"),
        "{}",
        run.stdout
    );
    assert_eq!(s.read("log.md").lines().count(), 394);
}

#[test]
fn what_stays_never_shrinks_below_20_entries() {
    let s = store();
    let note: Vec<String> = (1..30).map(|i| format!("  line {i}")).collect();
    let note: Vec<&str> = note.iter().map(String::as_str).collect();
    // 25 entries of 30 lines: even 20 of them run past 400 lines
    s.write("log.md", &format!("{HEADER}{}", entries(25, &note)));
    let run = rotate(&s, &[]).ok();
    assert!(
        run.stdout.starts_with("rotated 5 entries → log-archive/2026.md; log.md now 604 lines (20 entries)\n"),
        "{}",
        run.stdout
    );
    let s = store();
    s.write("log.md", &format!("{HEADER}{}", entries(12, &note)));
    let run = rotate(&s, &["--force", "--keep", "10"]).ok();
    assert!(
        run.stdout.starts_with("rotated 2 entries → "),
        "a floor of 12 entries never keeps more than --keep: {}",
        run.stdout
    );
}

#[test]
fn rotate_log_commits_nothing() {
    let s = Sandbox::new().at(NOW);
    s.crypt_store();
    s.write("log.md", &format!("{HEADER}{}", entries(3, &[])));
    s.commit_all("log");
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    rotate(&s, &["--force", "--keep", "1"]).ok();
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    let status = s.git(&["status", "--porcelain"]).ok().stdout;
    assert_eq!(status, " M log.md\n?? log-archive/\n");
}

// ------------------------------------------------------------------ the store's state

#[test]
fn a_locked_store_refuses_each_of_them() {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    let before = s.tree();
    for args in [&["log", "an entry"][..], &["log", "--for", "q"], &["rotate-log", "--force"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(run.said(), [LOCKED], "{args:?}");
        assert_eq!(run.stdout, "", "{args:?}");
    }
    assert_eq!(s.tree(), before);
}

#[test]
fn a_plain_store_refuses_the_writers() {
    let s = store();
    s.git_init();
    s.write("log.md", &format!("{HEADER}{}", entries(3, &[])));
    s.commit_all("a plain store");
    let before = s.tree();
    for args in [&["log", "an entry"][..], &["rotate-log", "--force", "--keep", "1"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(
            run.said(),
            ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"],
            "{args:?}"
        );
    }
    assert_eq!(s.tree(), before);
}
