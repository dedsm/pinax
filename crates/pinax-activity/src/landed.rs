use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::clock::Clock;
use pinax_kernel::date::LocalDateTime;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{LOG_ARCHIVE_DIR, LOG_FILE, is_log, log_path};

use crate::ports::{BlobId, HistoryError, Landed, Landings, OneByOne};
use crate::substance::decode;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub path: RelPath,
    pub lines: Vec<String>,
}

type LogFiles = BTreeMap<RelPath, BlobId>;

struct Log<'a> {
    stood: Vec<LogFiles>,
    wrote: Vec<i64>,
    texts: Box<dyn OneByOne + 'a>,
    read: BTreeMap<BlobId, BTreeSet<String>>,
}

impl Log<'_> {
    fn of<'a>(commits: &[Landed], texts: Box<dyn OneByOne + 'a>) -> Log<'a> {
        let touching: Vec<&Landed> =
            commits.iter().filter(|commit| commit.changes.iter().any(|c| is_log(&c.path))).collect();
        let mut newest = LogFiles::new();
        for change in touching.iter().rev().flat_map(|commit| &commit.changes).filter(|change| is_log(&change.path)) {
            stands(&mut newest, &change.path, change.new.as_ref());
        }
        let mut stood = vec![newest];
        for commit in &touching {
            let mut before = stood[stood.len() - 1].clone();
            for change in commit.changes.iter().filter(|change| is_log(&change.path)) {
                stands(&mut before, &change.path, change.old.as_ref());
            }
            stood.push(before);
        }
        Log { stood, wrote: touching.iter().map(|commit| commit.author).collect(), texts, read: BTreeMap::new() }
    }

    fn held(&mut self, at: usize, line: &str) -> bool {
        let files = self.stood[at].clone();
        let (log, archives): (Vec<_>, Vec<_>) = files.into_iter().partition(|(path, _)| *path == log_path());
        log.into_iter().chain(archives.into_iter().rev()).any(|(path, id)| {
            let texts = &mut self.texts;
            let lines = self.read.entry(id).or_insert_with_key(|id| {
                let text = texts.read(id, &path).map(|bytes| decode(&bytes)).unwrap_or_default();
                text.lines().map(str::to_owned).collect()
            });
            lines.contains(line)
        })
    }

    fn wrote(&mut self, line: &str) -> Option<i64> {
        if self.wrote.is_empty() || !self.held(0, line) {
            return None;
        }
        let (mut holds, mut lacks) = (0, self.wrote.len());
        while lacks - holds > 1 {
            let between = holds.midpoint(lacks);
            if self.held(between, line) { holds = between } else { lacks = between }
        }
        self.wrote.get(holds).copied()
    }
}

fn stands(files: &mut LogFiles, path: &RelPath, id: Option<&BlobId>) {
    match id {
        Some(id) => files.insert(path.clone(), id.clone()),
        None => files.remove(path),
    };
}

pub fn landed(
    history: &dyn Landings,
    clock: &dyn Clock,
    asked: &[Asked],
) -> Result<BTreeMap<RelPath, LocalDateTime>, HistoryError> {
    let paths: Vec<&str> = asked.iter().map(|page| page.path.as_str()).chain([LOG_FILE, LOG_ARCHIVE_DIR]).collect();
    let commits = history.landed(&paths)?;
    let mut last: BTreeMap<&RelPath, i64> = BTreeMap::new();
    for commit in &commits {
        for change in &commit.changes {
            last.entry(&change.path).or_insert(commit.author);
        }
    }
    let mut log = Log::of(&commits, history.one_by_one()?);
    let mut dated = BTreeMap::new();
    for Asked { path, lines } in asked {
        let wrote = lines.iter().filter_map(|line| log.wrote(line)).collect::<Vec<_>>();
        let latest = wrote.into_iter().chain(last.get(path).copied()).max();
        dated.extend(latest.and_then(|at| clock.local_of(at)).map(|at| (path.clone(), at)));
    }
    Ok(dated)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use pinax_kernel::clock::StoppedClock;

    use super::*;
    use crate::ports::{Change, ChangeKind};

    struct Told {
        commits: Vec<Landed>,
        texts: BTreeMap<BlobId, String>,
        read: RefCell<usize>,
    }

    struct Reading<'a>(&'a Told);

    impl OneByOne for Reading<'_> {
        fn read(&mut self, id: &BlobId, _: &RelPath) -> Option<Vec<u8>> {
            *self.0.read.borrow_mut() += 1;
            self.0.texts.get(id).map(|text| text.clone().into_bytes())
        }
    }

    impl Landings for Told {
        fn landed(&self, _: &[&str]) -> Result<Vec<Landed>, HistoryError> {
            Ok(self.commits.clone())
        }

        fn one_by_one(&self) -> Result<Box<dyn OneByOne + '_>, HistoryError> {
            Ok(Box::new(Reading(self)))
        }
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    const DAY: i64 = 86_400;

    fn told(log: &[&str]) -> Told {
        let id = |nth: usize| (nth > 0).then(|| BlobId(format!("log{nth}")));
        let change =
            |nth: usize| Change { kind: ChangeKind::Modified, old: id(nth), new: id(nth + 1), path: log_path() };
        let mut commits: Vec<Landed> = (0..log.len())
            .map(|nth| Landed { author: i64::try_from(nth).expect("few") * DAY, changes: vec![change(nth)] })
            .collect();
        commits.reverse();
        let texts = log.iter().enumerate().filter_map(|(nth, text)| Some((id(nth + 1)?, (*text).to_owned())));
        Told { commits, texts: texts.collect(), read: RefCell::default() }
    }

    fn day(told: &Told, lines: &[&str]) -> Option<String> {
        let asked = Asked { path: path("projects/a.md"), lines: lines.iter().map(|line| (*line).to_owned()).collect() };
        let clock = StoppedClock::on("2026-12-09", 9);
        let dated = landed(told, &clock, std::slice::from_ref(&asked)).expect("dated");
        dated.get(&asked.path).map(|at| at.date().to_string())
    }

    #[test]
    fn a_line_is_dated_by_the_commit_that_added_it_found_by_halves() {
        let lines: Vec<String> = (0..64).map(|n| format!("- line {n}")).collect();
        let log: Vec<String> = (1..=64).map(|n| lines[..n].join("\n")).collect();
        let told = told(&log.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(day(&told, &["- line 9"]).as_deref(), Some("1970-01-10"));
        assert!(*told.read.borrow() <= 8, "{}", told.read.borrow());
        assert_eq!(day(&told, &["- line 0"]).as_deref(), Some("1970-01-01"));
        assert_eq!(day(&told, &["- line 63", "- line 2"]).as_deref(), Some("1970-03-05"), "the latest of them");
        assert_eq!(day(&told, &["- none"]), None, "committed nowhere");
    }

    #[test]
    fn a_page_is_dated_by_the_last_commit_that_changed_it_or_a_later_line() {
        let mut told = told(&["- a", "- a\n- b"]);
        let page = Change { kind: ChangeKind::Modified, old: None, new: None, path: path("projects/a.md") };
        told.commits.insert(0, Landed { author: 5 * DAY, changes: vec![page.clone()] });
        told.commits.push(Landed { author: 9 * DAY, changes: vec![page] });
        assert_eq!(day(&told, &["- b"]).as_deref(), Some("1970-01-06"), "the latest commit, whatever its author's day");
        told.commits.remove(0);
        told.commits.last_mut().expect("the first").author = 0;
        assert_eq!(day(&told, &["- b"]).as_deref(), Some("1970-01-02"));
    }

    #[test]
    fn a_line_moved_to_its_archive_keeps_its_day() {
        let mut told = told(&["- a", "- a\n- b", ""]);
        told.texts.insert(BlobId("old".to_owned()), "- a\n- b".to_owned());
        let archive = path("log-archive/2026.md");
        let moved = Change { kind: ChangeKind::Added, old: None, new: Some(BlobId("old".to_owned())), path: archive };
        told.commits[0].changes.push(moved);
        assert_eq!(day(&told, &["- a"]).as_deref(), Some("1970-01-01"));
        assert_eq!(day(&told, &["- b"]).as_deref(), Some("1970-01-02"));
    }
}
