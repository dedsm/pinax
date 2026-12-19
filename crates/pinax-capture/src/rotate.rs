//! `rotate-log`: moving log.md's older entries into the yearly archives (brain.py 9417–9507: `LOG_MAX_LINES`,
//! `LOG_KEEP_ENTRIES`, `_log_entry_groups` and `cmd_rotate_log`).
//!
//! Pure mechanics: entries move verbatim, newest first everywhere, nothing summarised. log.md is read as its head (the
//! lines before the first dated entry), its entries (a line `- YYYY-MM-DD…` and the blank or indented lines after it)
//! and its tail (from the first other line on, free text someone appended, which stays). Past the threshold, or
//! always when forced, the newest `keep` entries stay; while they still run past the threshold, fewer stay, never
//! fewer than 20 (or all of them, when there are fewer), so the health flag and its remedy converge. The rest go to
//! `log-archive/<their year>.md`, above the entries the archive already holds, under its head, a new archive
//! getting its header. The rotation is computed whole before anything is written, and commits nothing: it names the
//! `pinax commit -m` line that does.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::LazyLock;

use pinax_kernel::message::Mechanical;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use regex::Regex;

use crate::log::{ARCHIVE_DIR, LOG, path as log_path};

/// log.md's length, in lines, past which it wants rotating.
pub const MAX_LINES: usize = 400;

/// How many of the newest entries stay in log.md.
pub const KEEP_ENTRIES: usize = 150;

/// The fewest entries that stay in log.md when long entries make the log run past the threshold.
const FLOOR: usize = 20;

/// What `rotate-log` was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Rotate only past this many lines.
    pub threshold: usize,
    /// The newest entries to keep in log.md.
    pub keep: usize,
    /// Rotate even within the threshold.
    pub force: bool,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { threshold: MAX_LINES, keep: KEEP_ENTRIES, force: false }
    }
}

/// A log file that could not be read: its path and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub path: RelPath,
    pub error: ReadError,
}

/// What a rotation comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rotation {
    /// There is no log.md.
    NoLog,
    /// log.md is `lines` lines, within `threshold`, and the rotation was not forced.
    WithinThreshold { lines: usize, threshold: usize },
    /// Every one of log.md's `entries` entries stays.
    TooFew { entries: usize },
    /// Entries move.
    Rotated(Rotated),
}

/// A rotation that moves entries: the files it writes, and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rotated {
    /// The archives it writes, by year, then log.md, each with its new text.
    pub writes: Vec<(RelPath, String)>,
    /// How many entries move.
    moved: usize,
    /// log.md's lines after it.
    lines: usize,
    /// The entries that stay.
    kept: usize,
}

/// log.md's lines read as brain reads them: the head, the entries (each with its continuation lines), the tail.
struct Groups<'a> {
    head: Vec<&'a str>,
    entries: Vec<Vec<&'a str>>,
    tail: Vec<&'a str>,
}

/// Whether `line` opens a dated entry: `- ` and a date's shape, `YYYY-MM-DD` (brain's `^- \d{4}-\d{2}-\d{2}`, its
/// digits ASCII ones, so an entry's year is the four bytes after the dash).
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

/// The lines of log.md, its `text`, when rotate-log has work to do on it: past `MAX_LINES`, with more entries than
/// the floor a rotation keeps (brain's `log_size` token, 8810–8818: a nag whose remedy would do nothing never comes).
pub fn due(text: &str) -> Option<usize> {
    let lines: Vec<&str> = text.lines().collect();
    (lines.len() > MAX_LINES && Groups::of(&lines).entries.len() > FLOOR).then_some(lines.len())
}

/// `lines` as a file holds them: joined, trailing line breaks dropped, one put back.
fn file(lines: &[&str]) -> String {
    format!("{}\n", lines.join("\n").trim_end_matches('\n'))
}

/// The rotation of the store's log.md under `limits`, the archives it reaches read from `store`.
pub fn rotate(store: &dyn StoreFiles, limits: Limits) -> Result<Rotation, Unread> {
    let log = log_path();
    let text = match store.read_text(&log) {
        Ok(text) => text,
        Err(ReadError::Missing) => return Ok(Rotation::NoLog),
        Err(error) => return Err(Unread { path: log, error }),
    };
    let lines: Vec<&str> = text.lines().collect();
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
        // An entry's first line is `- YYYY-…`: its year is the four digits after the dash.
        by_year.entry(&entry[0][2..6]).or_default().extend(entry);
    }
    let mut writes = Vec::new();
    for (year, moved) in &by_year {
        let path = RelPath::new(&format!("{ARCHIVE_DIR}/{year}.md")).expect("a year makes a store path");
        let body = match store.read_text(&path) {
            Ok(old) => {
                let old_lines: Vec<&str> = old.lines().collect();
                let old = Groups::of(&old_lines);
                let mut body = old.head;
                body.extend(moved);
                body.extend(old.entries.iter().flatten());
                body.extend(old.tail);
                file(&body)
            }
            Err(ReadError::Missing) => {
                let header =
                    format!("# Log archive {year}\n\nRotated out of {LOG} by `pinax rotate-log`. Newest first.\n");
                format!("{header}\n{}", file(moved))
            }
            Err(error) => return Err(Unread { path, error }),
        };
        writes.push((path, body));
    }
    let mut new_lines = head.clone();
    new_lines.extend(hot.iter().flatten());
    new_lines.extend(&tail);
    writes.push((log, file(&new_lines)));
    Ok(Rotation::Rotated(Rotated { writes, moved: cold.len(), lines: new_lines.len(), kept }))
}

impl Rotated {
    /// The archives it writes, by year.
    fn archives(&self) -> impl Iterator<Item = &RelPath> {
        self.writes.iter().map(|(path, _)| path).filter(|p| p.as_str() != LOG)
    }
}

/// What `rotate-log` prints: why nothing moved, or what moved and the line that commits it (its subject the
/// kernel's, quoted for a POSIX shell as Python's `shlex.quote` quotes it).
impl fmt::Display for Rotation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rotation::NoLog => write!(f, "no {LOG}"),
            Rotation::WithinThreshold { lines, threshold } => {
                write!(f, "{LOG} is {lines} lines (<= {threshold}) — nothing to rotate")
            }
            Rotation::TooFew { entries } => write!(f, "{LOG} has only {entries} entries — nothing to rotate"),
            Rotation::Rotated(r) => {
                let archives: Vec<&str> = r.archives().map(RelPath::as_str).collect();
                writeln!(
                    f,
                    "rotated {} entries → {}; {LOG} now {} lines ({} entries)",
                    r.moved,
                    archives.join(", "),
                    r.lines,
                    r.kept
                )?;
                let subject = Mechanical::RotateLog { entries: r.moved }.to_string();
                let quoted = shlex::try_quote(&subject).expect("a subject holds no NUL");
                write!(f, "commit with: pinax commit -m {quoted} {LOG} {}", archives.join(" "))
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
    fn a_rotation_writes_the_archives_then_the_log() {
        let store = MemoryStore::new()
            .with(path("log.md"), "# L\n- 2026-01-03 — c\n- 2026-01-02 — b\n- 2025-12-31 — a\n")
            .with(path("log-archive/2026.md"), "# A\n- 2026-01-01 — z\n");
        let Ok(Rotation::Rotated(r)) = rotate(&store, forced(1)) else { panic!("a rotation") };
        let written: Vec<(&str, &str)> = r.writes.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        assert_eq!(
            written,
            [
                (
                    "log-archive/2025.md",
                    "# Log archive 2025\n\nRotated out of log.md by `pinax rotate-log`. Newest first.\n\n\
                     - 2025-12-31 — a\n"
                ),
                ("log-archive/2026.md", "# A\n- 2026-01-02 — b\n- 2026-01-01 — z\n"),
                ("log.md", "# L\n- 2026-01-03 — c\n"),
            ]
        );
        assert_eq!(
            Rotation::Rotated(r).to_string(),
            "rotated 2 entries → log-archive/2025.md, log-archive/2026.md; log.md now 2 lines (1 entries)\n\
             commit with: pinax commit -m 'pinax rotate-log: 2 entries' log.md log-archive/2025.md log-archive/2026.md"
        );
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
