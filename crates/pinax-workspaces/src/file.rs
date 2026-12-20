//! workspaces.md (brain.py 13381–13531, 13692–13756): the store file that keeps the two answers a page does not hold,
//! the workspaces to ignore for good and those snoozed until a date. Its two sections, `## Ignored` and `## Snoozed`,
//! are the CLI's, rewritten in place (each entry on a line of its own, sorted; `_(none)_` when there is none) and kept
//! last; everything else in the file is the person's and kept as it is. A store without the file reads as its
//! scaffold.
//!
//! Its presence is what `contexts.workspaces = auto` turns on: the switch is Configuration's to parse, what `auto`
//! means here this context's to say (`switched_on`).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use pinax_config::switches::Switch;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use regex::Regex;

/// The file's path in the store.
pub const WORKSPACES: RelPath = RelPath::from_static("workspaces.md");

/// How many days a snooze lasts unless `--days` says otherwise.
pub const SNOOZE_DAYS: i64 = 30;

/// What a store without the file reads as: the scaffold's prose, before its two sections (which a write appends).
const SCAFFOLD: &str = "# Workspaces

Which repositories and directories this pinax tracks, ignores, or will ask about
later — see `.agents/rules/workspaces.md`. Tracked ones are not listed here: a
page claims a workspace in its `repos:` frontmatter (`pinax track <page>`), and
`pinax where --all` prints every claim. The two sections below are written by
`pinax ignore` and `pinax snooze`; keep them last and edit them only through the CLI.
";

/// The CLI's two sections, in the file's order.
const SECTIONS: [&str; 2] = ["Ignored", "Snoozed"];

/// A section's heading (`## <name>`), and an entry of one (`` - `<key>` `` and, anywhere after it, a date).
static HEADING: LazyLock<Regex> = LazyLock::new(|| pattern(r"^##\s+(.+?)\s*$"));
static ITEM: LazyLock<Regex> = LazyLock::new(|| pattern(r"^- `([^`]+)`(?:.*?(\d{4}-\d{2}-\d{2}))?"));

fn pattern(p: &str) -> Regex {
    Regex::new(p).unwrap_or_else(|e| unreachable!("a valid pattern: {e}"))
}

/// The heading `line` is, when it is one: its name.
fn heading(line: &str) -> Option<&str> {
    HEADING.captures(line).and_then(|c| c.get(1)).map(|m| m.as_str())
}

/// workspaces.md as read: its text, and each section's entries (its key, and the date the line holds: since when it
/// is ignored, until when it is snoozed; empty when it holds none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    text: String,
    pub ignored: BTreeMap<String, String>,
    pub snoozed: BTreeMap<String, String>,
}

impl File {
    /// The file the store holds, or its scaffold when it has none, or one that cannot be read as text; a file still
    /// ciphertext is never the scaffold, and is said (`ReadError::Locked`).
    pub fn read(files: &dyn StoreFiles) -> Result<File, ReadError> {
        let text = match files.read_text(&WORKSPACES) {
            Ok(text) => text,
            Err(ReadError::Locked) => return Err(ReadError::Locked),
            Err(_) => SCAFFOLD.to_owned(),
        };
        Ok(File::parse(text))
    }

    fn parse(text: String) -> File {
        let mut file = File { text: String::new(), ignored: BTreeMap::new(), snoozed: BTreeMap::new() };
        let mut section = None;
        for line in text.lines() {
            if let Some(name) = heading(line) {
                section = SECTIONS.iter().position(|s| *s == name);
                continue;
            }
            if let (Some(i), Some(c)) = (section, ITEM.captures(line)) {
                let date = c.get(2).map_or("", |m| m.as_str()).to_owned();
                file.section(i).insert(c[1].to_owned(), date);
            }
        }
        file.text = text;
        file
    }

    fn section(&mut self, i: usize) -> &mut BTreeMap<String, String> {
        if i == 0 { &mut self.ignored } else { &mut self.snoozed }
    }

    /// Whether either section names `key`.
    pub fn names(&self, key: &str) -> bool {
        self.ignored.contains_key(key) || self.snoozed.contains_key(key)
    }

    /// Drops `key` from both sections.
    pub fn forget(&mut self, key: &str) {
        self.ignored.remove(key);
        self.snoozed.remove(key);
    }

    /// Ignores `key` from `today` on, in place of any other answer.
    pub fn ignore(&mut self, key: &str, today: Date) {
        self.forget(key);
        self.ignored.insert(key.to_owned(), today.to_string());
    }

    /// Snoozes `key` until `until`, in place of any other answer.
    pub fn snooze(&mut self, key: &str, until: Date) {
        self.forget(key);
        self.snoozed.insert(key.to_owned(), until.to_string());
    }

    /// The file's text with its two sections rewritten in place (appended when it lacks one), everything else kept:
    /// runs of blank lines are one blank line, and the text ends with one newline.
    pub fn text(&self) -> String {
        let body = |name: &str| -> Vec<String> {
            let items = if name == SECTIONS[0] { &self.ignored } else { &self.snoozed };
            if items.is_empty() {
                return vec![String::new(), "_(none)_".to_owned(), String::new()];
            }
            let line = |(k, d): (&String, &String)| match (name == SECTIONS[1], d.is_empty()) {
                (true, _) => format!("- `{k}` — until {d}"),
                (false, true) => format!("- `{k}`"),
                (false, false) => format!("- `{k}` — {d}"),
            };
            std::iter::once(String::new()).chain(items.iter().map(line)).chain([String::new()]).collect()
        };
        let mut out: Vec<String> = Vec::new();
        let (mut skipping, mut seen) = (false, Vec::new());
        for line in self.text.trim_end_matches('\n').split('\n') {
            if let Some(name) = heading(line) {
                skipping = SECTIONS.contains(&name);
                if skipping {
                    seen.push(name.to_owned());
                    out.push(line.to_owned());
                    out.extend(body(name));
                    continue;
                }
            }
            if !skipping {
                out.push(line.to_owned());
            }
        }
        for name in SECTIONS.iter().filter(|name| !seen.iter().any(|s| s == *name)) {
            out.extend([String::new(), format!("## {name}")]);
            out.extend(body(name));
        }
        let joined = out.join("\n");
        let mut text = String::with_capacity(joined.len());
        let mut newlines = 0;
        for c in joined.chars() {
            newlines = if c == '\n' { newlines + 1 } else { 0 };
            if newlines <= 2 {
                text.push(c);
            }
        }
        format!("{}\n", text.trim_end_matches('\n'))
    }
}

/// The day a snooze of `days` days from `today` ends: refused when it is not a day after today (or past the calendar).
pub fn until(today: Date, days: i64) -> Result<Date, Refusal> {
    let refused = || Refusal::new(RefusalCode::BadValue, "--days must be at least 1");
    if days < 1 {
        return Err(refused());
    }
    today.add_days(days).ok_or_else(refused)
}

/// Whether the workspace commands run, `setting` being `contexts.workspaces` in force: `on` always, `off` never, and
/// `auto` when the store holds workspaces.md (in whatever state); refused with ContextOff otherwise.
pub fn switched_on(setting: Switch, files: &dyn StoreFiles) -> Result<(), Refusal> {
    let why = match setting {
        Switch::On => return Ok(()),
        Switch::Auto if !matches!(files.read_raw(&WORKSPACES), Err(ReadError::Missing)) => return Ok(()),
        Switch::Auto => "contexts.workspaces = auto, and the store has no workspaces.md",
        Switch::Off => "contexts.workspaces = off",
    };
    Err(Refusal::new(
        RefusalCode::ContextOff,
        format!("workspaces are switched off ({why}): set it to on to use where, track, ignore and snooze"),
    ))
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn day(s: &str) -> Date {
        s.parse().unwrap_or_else(|e| panic!("{s}: {e:?}"))
    }

    #[test]
    fn a_store_without_the_file_reads_and_writes_the_scaffold() {
        let mut file = File::read(&MemoryStore::new()).expect("the scaffold");
        assert!(file.ignored.is_empty() && file.snoozed.is_empty());
        file.ignore("~/a", day("2026-12-09"));
        assert_eq!(file.text(), format!("{SCAFFOLD}\n## Ignored\n\n- `~/a` — 2026-12-09\n\n## Snoozed\n\n_(none)_\n"));
    }

    #[test]
    fn the_sections_are_read_and_rewritten_in_place() {
        let text = "# W\n\nmine\n\n## Snoozed\n\n- `~/b` — until 2027-01-01\n- `~/c` (no date)\n\n## Ignored\n\n\
                    _(none)_\n- `~/d` — since 2026-01-02, kept\n\n## Other\n\n- `~/x` — 2026-01-01\n";
        let mut file = File::parse(text.to_owned());
        assert_eq!(file.snoozed, BTreeMap::from([("~/b".into(), "2027-01-01".into()), ("~/c".into(), String::new())]));
        assert_eq!(file.ignored, BTreeMap::from([("~/d".into(), "2026-01-02".into())]));
        file.snooze("~/d", day("2027-02-01"));
        assert_eq!(
            file.text(),
            "# W\n\nmine\n\n## Snoozed\n\n- `~/b` — until 2027-01-01\n- `~/c` — until \n- `~/d` — until 2027-02-01\n\n\
             ## Ignored\n\n_(none)_\n\n## Other\n\n- `~/x` — 2026-01-01\n"
        );
    }

    #[test]
    fn ciphertext_is_never_the_scaffold() {
        let locked = MemoryStore::new().with(WORKSPACES, pinax_kernel::store::CRYPT_HEADER.to_vec());
        assert_eq!(File::read(&locked), Err(ReadError::Locked));
        assert!(switched_on(Switch::Auto, &locked).is_ok());
    }

    #[test]
    fn auto_is_on_with_the_file() {
        let none = MemoryStore::new();
        assert_eq!(switched_on(Switch::Auto, &none).map_err(|r| r.code()), Err(RefusalCode::ContextOff));
        assert!(switched_on(Switch::On, &none).is_ok());
        let with = MemoryStore::new().with(WORKSPACES, "# W\n");
        assert!(switched_on(Switch::Auto, &with).is_ok());
        assert_eq!(switched_on(Switch::Off, &with).map_err(|r| r.code()), Err(RefusalCode::ContextOff));
    }
}
