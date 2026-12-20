//! log.md, the store's activity log (brain.py 6576–6596, 9369–9414: `_recent_log`, `_archived_log`, `_log_insert`,
//! `_append_log_entry` and `cmd_log`).
//!
//! An entry is `- YYYY-MM-DD — <message>`, dated by the clock, put above the first line that starts with `- `, so the
//! log reads newest first; a log.md that is not there is written with its header. A page's slice of the log is every
//! line of log.md starting with `- ` that links to the page by its stem or by its path, and every such line of the
//! yearly archives (`log-archive/*.md`, what `rotate-log` moved out) that links to it by its stem, each once, newest
//! (the greatest line) first. A log file that cannot be read adds nothing to a slice.

use std::collections::BTreeSet;

use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use pinax_pages::page::stem;

use crate::rotate::is_entry;

/// The log's file.
pub const LOG: &str = "log.md";

/// The folder of the yearly archives `rotate-log` writes.
pub const ARCHIVE_DIR: &str = "log-archive";

/// The header of a log.md `log` writes when there is none.
const HEADER: &str = "# Log\n\nAppend-only activity log. Newest first.\n";

/// The most `- ` lines of log.md a slice and the entries' dates read (brain's `_recent_log(10_000)`).
const RECENT: usize = 10_000;

/// The log's path.
pub fn path() -> RelPath {
    RelPath::new(LOG).expect("log.md is a store path")
}

/// What an entry says: not empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message(String);

impl Message {
    /// `given`, refused when it is empty (brain tests the argument for truth).
    pub fn new(given: &str) -> Result<Message, Refusal> {
        if given.is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingArgument,
                "log needs a message (or --for <page> to read a page's entries)",
            ));
        }
        Ok(Message(given.to_owned()))
    }
}

/// The entry `message` makes on `today`.
pub fn entry(today: Date, message: &Message) -> String {
    format!("- {today} — {}", message.0)
}

/// log.md's text `text` (none when there is no log.md) with `entry` put newest first: above the first line starting
/// with `- `, or, when there is none, after the text less its trailing blank lines and one blank line.
pub fn insert(text: Option<&str>, entry: &str) -> String {
    let Some(text) = text else { return format!("{HEADER}\n{entry}\n") };
    let mut lines: Vec<&str> = text.lines().collect();
    match lines.iter().position(|l| l.starts_with("- ")) {
        Some(first) => lines.insert(first, entry),
        None => {
            while lines.last().is_some_and(|l| l.trim().is_empty()) {
                lines.pop();
            }
            lines.extend(["", entry]);
        }
    }
    format!("{}\n", lines.join("\n"))
}

/// The dates of log.md's recent entries, as `text` holds them, newest first: each line among its first 10,000 that
/// start with `- ` which opens `- YYYY-MM-DD ` (brain's `_log_dates`).
pub fn entry_dates(text: &str) -> Vec<Date> {
    text.lines()
        .filter(|l| l.starts_with("- "))
        .take(RECENT)
        .filter(|l| is_entry(l) && l.as_bytes().get(12) == Some(&b' '))
        .filter_map(|l| l[2..12].parse().ok())
        .collect()
}

/// The page at `page`'s slice of the log, read from `store`, whose files are `files`: newest first, each line once.
pub fn entries_for(page: &RelPath, files: &[RelPath], store: &dyn StoreFiles) -> Vec<String> {
    let slug = format!("[[{}]]", stem(page.as_str()));
    let by_path = format!("[[{}]]", page.as_str().strip_suffix(".md").unwrap_or(page.as_str()));
    let mut hits = BTreeSet::new();
    for line in entries(store, &path()).into_iter().take(RECENT) {
        if line.contains(&slug) || line.contains(&by_path) {
            hits.insert(line);
        }
    }
    for archive in archives(files) {
        hits.extend(entries(store, archive).into_iter().filter(|line| line.contains(&slug)));
    }
    hits.into_iter().rev().collect()
}

/// A log entry, `- <date> — <text>`, as `perf` reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Logged {
    pub date: Date,
    pub text: String,
}

impl Logged {
    /// The entry `line` is: a dated one with an em dash and its text; none for any other.
    fn of(line: &str) -> Option<Logged> {
        if !is_entry(line) || line.as_bytes().get(12) != Some(&b' ') {
            return None;
        }
        let text = line[13..].strip_prefix("— ")?;
        Some(Logged { date: line[2..12].parse().ok()?, text: text.to_owned() })
    }
}

/// Every entry of the log, as `perf` reads them: those of `log.md`, newest first as the file holds them, then each
/// yearly archive's, the newest year first. A line that is no entry in that form is passed over.
pub fn all_entries(files: &[RelPath], store: &dyn StoreFiles) -> Vec<Logged> {
    let mut all = entries(store, &path());
    for archive in archives(files).into_iter().rev() {
        all.extend(entries(store, archive));
    }
    all.iter().filter_map(|line| Logged::of(line)).collect()
}

/// What `log --for` prints for the page at `page` when its slice is empty.
pub fn no_entries(page: &RelPath) -> String {
    format!("(no log entries for {})", stem(page.as_str()))
}

/// The lines of the log file at `path` starting with `- `; none when it cannot be read.
fn entries(store: &dyn StoreFiles, path: &RelPath) -> Vec<String> {
    let text = store.read_text(path).unwrap_or_default();
    text.lines().filter(|l| l.starts_with("- ")).map(str::to_owned).collect()
}

/// The yearly archives among `files` (the store's files git sees, tracked or not ignored): each `.md` file directly in
/// log-archive/, a dot-name included, as brain's `pathlib` glob of `*.md` finds them. Brain's glob also found an
/// archive git ignores; the store's file list is how the domain sees a folder, so such an archive is passed over.
fn archives(files: &[RelPath]) -> Vec<&RelPath> {
    crate::markdown_in(files, ARCHIVE_DIR)
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    #[test]
    fn an_entry_is_a_date_an_em_dash_and_its_text() {
        let date = "2026-12-08".parse().expect("a date");
        assert_eq!(Logged::of("- 2026-12-08 — did a [[page]]"), Some(Logged { date, text: "did a [[page]]".into() }));
        for line in ["- 2026-12-08 did it", "- 2026-12-08", "- 2026-13-08 — x", "- yesterday — x"] {
            assert_eq!(Logged::of(line), None, "{line}");
        }
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    #[test]
    fn the_recent_entries_dates_newest_first() {
        let dates = entry_dates("# Log\n\n- 2026-12-08 a\n  more\n- 2026-12-01 b\n- 2026-11-xx c\n- 2026-11-01x\n");
        assert_eq!(dates.iter().map(ToString::to_string).collect::<Vec<_>>(), ["2026-12-08", "2026-12-01"]);
    }

    #[test]
    fn an_entry_is_dated_and_goes_newest_first() {
        let today = Date::new(2026, 12, 9).expect("a date");
        let e = entry(today, &Message::new("x").expect("a message"));
        assert_eq!(e, "- 2026-12-09 — x");
        assert_eq!(insert(None, &e), format!("{HEADER}\n{e}\n"));
        assert_eq!(insert(Some("# L\n- 2026-01-01 — a\n"), &e), format!("# L\n{e}\n- 2026-01-01 — a\n"));
        assert_eq!(insert(Some("# L\n\n \n"), &e), format!("# L\n\n{e}\n"));
        assert_eq!(insert(Some(""), &e), format!("\n{e}\n"));
    }

    #[test]
    fn an_empty_message_is_refused() {
        assert_eq!(Message::new("").map_err(|r| r.code()), Err(RefusalCode::MissingArgument));
        assert!(Message::new(" ").is_ok());
    }

    #[test]
    fn a_slice_reads_log_md_by_stem_or_path_and_the_archives_by_stem() {
        let files = [
            path("log-archive/2025.md"),
            path("log-archive/.hidden.md"),
            path("log-archive/deeper/2024.md"),
            path("log-archive/notes.txt"),
        ];
        let store = MemoryStore::new()
            .with(
                path("log.md"),
                "- 2026-02-01 — [[a/p]]\n- 2026-01-01 — [[p]]\n  - [[p]] nested\n- 2026-03-01 — [[q]]\n",
            )
            .with(files[0].clone(), "- 2025-01-01 — [[p]]\n- 2025-02-01 — [[a/p]]\n- 2026-01-01 — [[p]]\n")
            .with(files[1].clone(), "- 2025-05-01 — [[p]]\n")
            .with(files[2].clone(), "- 2024-01-01 — [[p]]\n")
            .with(files[3].clone(), "- 2023-01-01 — [[p]]\n");
        assert_eq!(
            entries_for(&path("a/p.md"), &files, &store),
            ["- 2026-02-01 — [[a/p]]", "- 2026-01-01 — [[p]]", "- 2025-05-01 — [[p]]", "- 2025-01-01 — [[p]]"]
        );
        assert!(entries_for(&path("a/r.md"), &files, &store).is_empty());
        assert_eq!(no_entries(&path("a/r.md")), "(no log entries for r)");
    }

    #[test]
    fn a_log_that_cannot_be_read_adds_nothing() {
        let store = MemoryStore::new().with_unreadable(path("log.md"), "Is a directory");
        assert!(entries_for(&path("p.md"), &[], &store).is_empty());
    }
}
