use std::collections::BTreeMap;
use std::fmt;
use std::sync::LazyLock;

use pinax_kernel::message::Mechanical;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{LOG_ARCHIVE_DIR, LOG_FILE, ReadError, StoreFiles, log_path};
use regex::Regex;

pub const MAX_LINES: usize = 400;

pub const KEEP_ENTRIES: usize = 150;

const FLOOR: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub threshold: usize,
    pub keep: usize,
    pub force: bool,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { threshold: MAX_LINES, keep: KEEP_ENTRIES, force: false }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub path: RelPath,
    pub error: ReadError,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rotation {
    NoLog,
    WithinThreshold { lines: usize, threshold: usize },
    TooFew { entries: usize },
    Rotated(Rotated),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rotated {
    pub archives: Vec<Archive>,
    pub log: String,
    pub moved: Moved,
    entries: usize,
    lines: usize,
    kept: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archive {
    pub path: RelPath,
    pub was: Option<String>,
    pub now: String,
    pub moved: Block,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block(String);

impl Block {
    pub fn taken_out(&self, archive: &str) -> Option<String> {
        archive.contains(&self.0).then(|| archive.replacen(&self.0, "", 1))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved(Vec<String>);

impl Moved {
    pub fn put_back(&self, log: &str) -> String {
        let lines: Vec<&str> = log.lines().collect();
        let Groups { head, entries, tail } = Groups::of(&lines);
        let mut back = head;
        back.extend(entries.iter().flatten());
        back.extend(self.0.iter().map(String::as_str));
        back.extend(tail);
        file(&back)
    }
}

struct Groups<'a> {
    head: Vec<&'a str>,
    entries: Vec<Vec<&'a str>>,
    tail: Vec<&'a str>,
}

pub(crate) fn is_entry(line: &str) -> bool {
    static ENTRY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^- [0-9]{4}-[0-9]{2}-[0-9]{2}").expect("a valid pattern"));
    ENTRY.is_match(line)
}

impl<'a> Groups<'a> {
    fn of(lines: &[&'a str]) -> Groups<'a> {
        let Some(first) = lines.iter().position(|l| is_entry(l)) else {
            return Groups { head: lines.to_vec(), entries: Vec::new(), tail: Vec::new() };
        };
        let mut groups = Groups { head: lines[..first].to_vec(), entries: Vec::new(), tail: Vec::new() };
        let mut current: Vec<&str> = Vec::new();
        for (i, &line) in lines.iter().enumerate().skip(first) {
            if is_entry(line) {
                if !current.is_empty() {
                    groups.entries.push(std::mem::take(&mut current));
                }
                current.push(line);
            } else if line.trim().is_empty() || line.starts_with([' ', '\t']) {
                current.push(line);
            } else {
                groups.tail = lines[i..].to_vec();
                break;
            }
        }
        if !current.is_empty() {
            groups.entries.push(current);
        }
        groups
    }
}

pub fn due(text: &str) -> Option<usize> {
    let lines: Vec<&str> = text.lines().collect();
    (lines.len() > MAX_LINES && Groups::of(&lines).entries.len() > FLOOR).then_some(lines.len())
}

fn file(lines: &[&str]) -> String {
    format!("{}\n", lines.join("\n").trim_end_matches('\n'))
}

pub fn rotate(store: &dyn StoreFiles, limits: Limits) -> Result<Rotation, Unread> {
    let log = log_path();
    let text = match store.read_text(&log) {
        Ok(text) => text,
        Err(ReadError::Missing) => return Ok(Rotation::NoLog),
        Err(error) => return Err(Unread { path: log, error }),
    };
    rotated(&text, store, limits)
}

pub fn rotated(log: &str, archives: &dyn StoreFiles, limits: Limits) -> Result<Rotation, Unread> {
    let lines: Vec<&str> = log.lines().collect();
    if lines.len() <= limits.threshold && !limits.force {
        return Ok(Rotation::WithinThreshold { lines: lines.len(), threshold: limits.threshold });
    }
    let Groups { head, entries, tail } = Groups::of(&lines);
    let keep = limits.keep.min(entries.len());
    let floor = FLOOR.min(entries.len());
    let mut kept = keep;
    let length = |kept: usize| head.len() + tail.len() + entries[..kept].iter().map(Vec::len).sum::<usize>();
    while kept > floor && length(kept) > limits.threshold {
        kept -= 1;
    }
    let (hot, cold) = entries.split_at(kept);
    if cold.is_empty() {
        return Ok(Rotation::TooFew { entries: entries.len() });
    }
    let mut by_year: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for entry in cold {
        by_year.entry(&entry[0][2..6]).or_default().extend(entry);
    }
    let mut written = Vec::new();
    for (year, moved) in &by_year {
        let path = RelPath::new(&format!("{LOG_ARCHIVE_DIR}/{year}.md")).expect("a year makes a store path");
        let was = match archives.read_text(&path) {
            Ok(old) => Some(old),
            Err(ReadError::Missing) => None,
            Err(error) => return Err(Unread { path, error }),
        };
        let now = match &was {
            Some(old) => {
                let old_lines: Vec<&str> = old.lines().collect();
                let old = Groups::of(&old_lines);
                let mut body = old.head;
                body.extend(moved);
                body.extend(old.entries.iter().flatten());
                body.extend(old.tail);
                file(&body)
            }
            None => {
                let header =
                    format!("# Log archive {year}\n\nRotated out of {LOG_FILE} by `pinax rotate-log`. Newest first.\n");
                format!("{header}\n{}", file(moved))
            }
        };
        written.push(Archive { path, was, now, moved: Block(file(moved)) });
    }
    let mut new_lines = head.clone();
    new_lines.extend(hot.iter().flatten());
    new_lines.extend(&tail);
    Ok(Rotation::Rotated(Rotated {
        archives: written,
        log: file(&new_lines),
        moved: Moved(cold.iter().flatten().map(|line| (*line).to_owned()).collect()),
        entries: cold.len(),
        lines: new_lines.len(),
        kept,
    }))
}

impl fmt::Display for Rotation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rotation::NoLog => write!(f, "no {LOG_FILE}"),
            Rotation::WithinThreshold { lines, threshold } => {
                write!(f, "{LOG_FILE} is {lines} lines (<= {threshold}) — nothing to rotate")
            }
            Rotation::TooFew { entries } => write!(f, "{LOG_FILE} has only {entries} entries — nothing to rotate"),
            Rotation::Rotated(r) => {
                let archives: Vec<&str> = r.archives.iter().map(|archive| archive.path.as_str()).collect();
                writeln!(
                    f,
                    "rotated {} entries → {}; {LOG_FILE} now {} lines ({} entries)",
                    r.entries,
                    archives.join(", "),
                    r.lines,
                    r.kept
                )?;
                let subject = Mechanical::RotateLog { entries: r.entries }.to_string();
                let quoted = shlex::try_quote(&subject).expect("a subject holds no NUL");
                write!(f, "commit with: pinax commit -m {quoted} {LOG_FILE} {}", archives.join(" "))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn forced(keep: usize) -> Limits {
        Limits { keep, force: true, ..Limits::default() }
    }

    #[test]
    fn an_entry_opens_on_a_date_s_shape() {
        for good in ["- 2026-12-09 — x", "- 2026-12-09", "- 0000-99-99x"] {
            assert!(is_entry(good), "{good}");
        }
        for bad in ["-  2026-12-09", "- 2026/12/09", "* 2026-12-09", "- 2026-1-09", "  - 2026-12-09"] {
            assert!(!is_entry(bad), "{bad}");
        }
    }

    #[test]
    fn the_groups_keep_continuations_and_stop_at_free_text() {
        let lines = ["# h", "", "- 2026-01-02 — b", "  more", "", "- 2026-01-01 — a", "free", "- 2025-01-01 — c"];
        let g = Groups::of(&lines);
        assert_eq!(g.head, ["# h", ""]);
        assert_eq!(g.entries, [vec!["- 2026-01-02 — b", "  more", ""], vec!["- 2026-01-01 — a"]]);
        assert_eq!(g.tail, ["free", "- 2025-01-01 — c"]);
        let none = Groups::of(&["# h", "text"]);
        assert_eq!((none.head.len(), none.entries.len(), none.tail.len()), (2, 0, 0));
    }

    #[test]
    fn a_rotation_gives_the_archives_and_the_log() {
        let store = MemoryStore::new()
            .with(path("log.md"), "# L\n- 2026-01-03 — c\n- 2026-01-02 — b\n- 2025-12-31 — a\n")
            .with(path("log-archive/2026.md"), "# A\n- 2026-01-01 — z\n");
        let Ok(Rotation::Rotated(r)) = rotate(&store, forced(1)) else { panic!("a rotation") };
        let written: Vec<(&str, Option<&str>, &str)> =
            r.archives.iter().map(|a| (a.path.as_str(), a.was.as_deref(), a.now.as_str())).collect();
        assert_eq!(
            written,
            [
                (
                    "log-archive/2025.md",
                    None,
                    "# Log archive 2025\n\nRotated out of log.md by `pinax rotate-log`. Newest first.\n\n\
                     - 2025-12-31 — a\n"
                ),
                ("log-archive/2026.md", Some("# A\n- 2026-01-01 — z\n"), "# A\n- 2026-01-02 — b\n- 2026-01-01 — z\n"),
            ]
        );
        assert_eq!(r.log, "# L\n- 2026-01-03 — c\n");
        assert_eq!(
            Rotation::Rotated(r).to_string(),
            "rotated 2 entries → log-archive/2025.md, log-archive/2026.md; log.md now 2 lines (1 entries)\n\
             commit with: pinax commit -m 'pinax rotate-log: 2 entries' log.md log-archive/2025.md log-archive/2026.md"
        );
    }

    #[test]
    fn what_moved_goes_back_under_the_entries_that_stayed_and_those_written_since() {
        let log = "# L\n\n- 2026-01-03 — c\n\n- 2026-01-02 — b\n  more\n- 2025-12-31 — a\n\nEnd.\n";
        let Ok(Rotation::Rotated(r)) = rotated(log, &MemoryStore::new(), forced(1)) else { panic!("a rotation") };
        assert_eq!(r.moved.put_back(&r.log), log);
        let since = |log: &str| log.replacen("- ", "- 2026-01-04 — theirs\n- ", 1);
        assert_eq!(r.moved.put_back(&since(&r.log)), since(log));
    }

    #[test]
    fn what_moved_is_taken_out_of_an_archive_written_since_and_never_of_one_that_lacks_it() {
        let store = MemoryStore::new().with(path("log-archive/2026.md"), "# A\n- 2026-01-01 — z\n");
        let log = "- 2026-01-03 — c\n- 2026-01-02 — b\n  more\n";
        let Ok(Rotation::Rotated(r)) = rotated(log, &store, forced(1)) else { panic!("a rotation") };
        let Archive { was, now, moved, .. } = &r.archives[0];
        let since = |text: &str| format!("{text}theirs\n");
        assert_eq!(moved.taken_out(&since(now)), was.as_deref().map(since));
        assert_eq!(moved.taken_out("# A\n"), None);
    }

    #[test]
    fn nothing_moves_without_a_log_within_the_threshold_or_with_too_few_entries() {
        assert_eq!(rotate(&MemoryStore::new(), forced(1)), Ok(Rotation::NoLog));
        let store = MemoryStore::new().with(path("log.md"), "- 2026-01-01 — a\n- 2026-01-02 — b\n");
        let within = rotate(&store, Limits::default());
        assert_eq!(within, Ok(Rotation::WithinThreshold { lines: 2, threshold: 400 }));
        assert_eq!(rotate(&store, forced(2)), Ok(Rotation::TooFew { entries: 2 }));
        assert_eq!(
            rotate(&store, forced(9)).map(|r| r.to_string()),
            Ok("log.md has only 2 entries — nothing to rotate".into())
        );
    }

    #[test]
    fn a_log_or_an_archive_that_cannot_be_read_stops_it() {
        let locked = MemoryStore::new().with(path("log.md"), pinax_kernel::store::CRYPT_HEADER);
        assert_eq!(rotate(&locked, forced(1)), Err(Unread { path: path("log.md"), error: ReadError::Locked }));
        let store = MemoryStore::new()
            .with(path("log.md"), "- 2026-01-02 — b\n- 2026-01-01 — a\n")
            .with_unreadable(path("log-archive/2026.md"), "Is a directory");
        assert_eq!(
            rotate(&store, forced(1)),
            Err(Unread { path: path("log-archive/2026.md"), error: ReadError::Unreadable("Is a directory".into()) })
        );
    }
}
