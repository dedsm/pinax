use std::collections::BTreeMap;

use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{LOG_ARCHIVE_DIR, StoreFiles, log_path};
use pinax_pages::page::stem;

use crate::rotate::is_entry;

const HEADER: &str = "# Log\n\nAppend-only activity log. Newest first.\n";

const RECENT: usize = 10_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message(String);

impl Message {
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

pub fn entry(today: Date, message: &Message) -> String {
    format!("- {today} — {}", message.0)
}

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

pub fn without(text: &str, entry: &str) -> Option<String> {
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    let at = lines.iter().position(|line| line.trim_end_matches(['\r', '\n']) == entry)?;
    lines.remove(at);
    if !lines.iter().any(|line| line.starts_with("- ")) {
        while lines.last().is_some_and(|line| line.trim().is_empty()) {
            lines.pop();
        }
    }
    Some(lines.concat())
}

pub fn entry_dates(text: &str) -> Vec<Date> {
    text.lines()
        .filter(|l| l.starts_with("- "))
        .take(RECENT)
        .filter(|l| is_entry(l) && l.as_bytes().get(12) == Some(&b' '))
        .filter_map(|l| l[2..12].parse().ok())
        .collect()
}

pub fn entries_for(page: &RelPath, files: &[RelPath], store: &dyn StoreFiles) -> Vec<String> {
    entries_by_page(files, store).of(page)
}

pub fn entries_by_page(files: &[RelPath], store: &dyn StoreFiles) -> ByPage {
    let mut naming = ByPage::default();
    for line in entries(store, &log_path()).into_iter().take(RECENT) {
        naming.adds(&line);
    }
    for archive in archives(files) {
        for line in entries(store, archive) {
            naming.adds(&line);
        }
    }
    naming
}

#[derive(Default)]
pub struct ByPage {
    named: BTreeMap<String, BTreeMap<String, usize>>,
    read: usize,
}

impl ByPage {
    pub fn of_the_entry(entry: &str) -> ByPage {
        let mut naming = ByPage::default();
        naming.adds(entry);
        naming
    }

    fn adds(&mut self, line: &str) {
        self.read += 1;
        for (at, open) in line.match_indices("[[") {
            let name = line[at + open.len()..].split_once("]]").map(|(name, _)| name);
            if let Some(name) = name {
                self.named.entry(name.to_owned()).or_default().entry(line.to_owned()).or_insert(self.read);
            }
        }
    }

    fn lines(&self, page: &RelPath) -> BTreeMap<&String, usize> {
        let whole = page.as_str().strip_suffix(".md").unwrap_or(page.as_str());
        let named = [stem(page.as_str()), whole].map(|name| self.named.get(name));
        named.into_iter().flatten().flatten().map(|(line, at)| (line, *at)).collect()
    }

    pub fn of(&self, page: &RelPath) -> Vec<String> {
        self.lines(page).into_keys().rev().cloned().collect()
    }

    pub fn first_read_first(&self, page: &RelPath) -> Vec<String> {
        let mut lines: Vec<(usize, &String)> = self.lines(page).into_iter().map(|(line, at)| (at, line)).collect();
        lines.sort();
        lines.into_iter().map(|(_, line)| line.clone()).collect()
    }
}

pub fn read_line(line: &str) -> (Option<Date>, String) {
    match Logged::of(line) {
        Some(Logged { date, text }) => (Some(date), text),
        None => (None, line.strip_prefix("- ").unwrap_or(line).to_owned()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Logged {
    pub date: Date,
    pub text: String,
}

impl Logged {
    fn of(line: &str) -> Option<Logged> {
        if !is_entry(line) || line.as_bytes().get(12) != Some(&b' ') {
            return None;
        }
        let text = line[13..].strip_prefix("— ")?;
        Some(Logged { date: line[2..12].parse().ok()?, text: text.to_owned() })
    }
}

pub fn all_entries(files: &[RelPath], store: &dyn StoreFiles) -> Vec<Logged> {
    let mut all = entries(store, &log_path());
    for archive in archives(files).into_iter().rev() {
        all.extend(entries(store, archive));
    }
    all.iter().filter_map(|line| Logged::of(line)).collect()
}

pub fn files(files: &[RelPath]) -> Vec<RelPath> {
    let log = log_path();
    let log = files.contains(&log).then_some(log);
    log.into_iter().chain(archives(files).into_iter().cloned()).collect()
}

fn is_heading(line: &str) -> bool {
    let words = line.trim_end().trim_start_matches('#');
    let signs = line.trim_end().len() - words.len();
    (1..=6).contains(&signs) && (words.is_empty() || words.starts_with(' '))
}

pub fn blanked(text: &str, is_out: &dyn Fn(&str) -> bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    for line in text.split_inclusive('\n') {
        let goes_on =
            |part: &&mut String| !is_entry(line) && !is_heading(line) && (is_entry(part) || !line.starts_with("- "));
        match parts.last_mut().filter(goes_on) {
            Some(part) => part.push_str(line),
            None => parts.push(line.to_owned()),
        }
    }
    let lines_alone = |part: String| "\n".repeat(part.matches('\n').count());
    parts.into_iter().map(|part| if is_out(&part) { lines_alone(part) } else { part }).collect()
}

pub fn no_entries(page: &RelPath) -> String {
    format!("(no log entries for {})", stem(page.as_str()))
}

fn entries(store: &dyn StoreFiles, path: &RelPath) -> Vec<String> {
    let text = store.read_text(path).unwrap_or_default();
    text.lines().filter(|l| l.starts_with("- ")).map(str::to_owned).collect()
}

fn archives(files: &[RelPath]) -> Vec<&RelPath> {
    crate::markdown_in(files, LOG_ARCHIVE_DIR)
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

    #[test]
    fn a_line_with_no_date_keeps_its_words() {
        let store = MemoryStore::new().with(log_path(), "- 2026-12-08 — a [[p]]\n- 2026-13-08 — b [[p]]\n");
        let date = "2026-12-08".parse().expect("a date");
        let lines = entries_for(&path("projects/p.md"), &[], &store);
        assert_eq!(
            lines.iter().map(|line| read_line(line)).collect::<Vec<_>>(),
            [(None, "2026-13-08 — b [[p]]".to_owned()), (Some(date), "a [[p]]".to_owned())]
        );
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
    fn an_entry_taken_back_leaves_the_log_as_it_was_before_it() {
        let e = "- 2026-12-09 — x";
        for log in ["# L\n- 2026-01-01 — a\n", "# L\n\n- a\n- 2026-12-09 — x, y\n\nEnd.\n", "# L\n", HEADER] {
            assert_eq!(without(&insert(Some(log), e), e).as_deref(), Some(log));
        }
        assert_eq!(without(&insert(None, e), e).as_deref(), Some(HEADER));
        assert_eq!(without("- 2026-12-09 — x, y\n  - 2026-12-09 — x\n", e), None, "not as it was written");
        assert_eq!(without("- 2026-12-09 — b\n- 2026-12-09 — x", e).as_deref(), Some("- 2026-12-09 — b\n"));
    }

    #[test]
    fn an_empty_message_is_refused() {
        assert_eq!(Message::new("").map_err(|r| r.code()), Err(RefusalCode::MissingArgument));
        assert!(Message::new(" ").is_ok());
    }

    #[test]
    fn an_entry_taken_out_goes_with_what_is_under_it_and_leaves_its_lines_empty() {
        let log = "# Log\n\n- 2026-01-03 — x\n  more\n\n  of it\n- 2026-01-02 — y\ngoes on\n## x\n- 2026-01-01 — x";
        let out = blanked(log, &|part| part.contains('x'));
        assert_eq!(out, "# Log\n\n\n\n\n\n- 2026-01-02 — y\ngoes on\n\n");
        assert_eq!(blanked(log, &|part| part.contains("of it")).lines().nth(6), Some("- 2026-01-02 — y"));
        assert_eq!(blanked(log, &|_| false), log);
        let of_several = "- 2026-01-03 — x:\n- y\n#z\n- z\n## 2026-01-02\n- x\n- y\n";
        let out = blanked(of_several, &|part| part.contains('x'));
        assert_eq!(out, "\n\n\n\n## 2026-01-02\n\n- y\n", "one with no date is alone, but under one with a date");
    }

    #[test]
    fn a_slice_reads_log_md_and_the_archives_by_stem_or_path() {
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
            [
                "- 2026-02-01 — [[a/p]]",
                "- 2026-01-01 — [[p]]",
                "- 2025-05-01 — [[p]]",
                "- 2025-02-01 — [[a/p]]",
                "- 2025-01-01 — [[p]]"
            ]
        );
        assert!(entries_for(&path("a/r.md"), &files, &store).is_empty());
        let entry = ByPage::of_the_entry("- 2026-12-09 — [[a/p]] and [[q|the q]] by [[r]]");
        assert_eq!(["a/p.md", "b/p.md", "q.md", "a/r.md"].map(|page| entry.of(&path(page)).len()), [1, 0, 0, 1]);
        assert_eq!(no_entries(&path("a/r.md")), "(no log entries for r)");
    }

    #[test]
    fn a_log_that_cannot_be_read_adds_nothing() {
        let store = MemoryStore::new().with_unreadable(path("log.md"), "Is a directory");
        assert!(entries_for(&path("p.md"), &[], &store).is_empty());
    }
}
