use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::time::{Duration, Instant};

use pinax_activity::ports::{
    BlobId, Change, ChangeKind, Commit, History, HistoryError, Landed, Landings, OneByOne, Overrun, Repository,
};
use pinax_exec::run::RunOutcome;
use pinax_gate::ports::StagedTreeError;
use pinax_kernel::date::Date;
use pinax_kernel::message::mechanical_trailer_keys;
use pinax_kernel::relpath::RelPath;

use crate::repo::{MOVES, Repo};
use crate::staged::{BlobsStopped, failure};

fn format() -> String {
    let keys: Vec<String> = mechanical_trailer_keys().iter().map(|k| format!("key={k}")).collect();
    format!("--format=%x01%m%H%x00%as%x00%(trailers:{},valueonly,separator=%x2C)%x00%s%x00", keys.join(","))
}

const FILE_MODES: [&str; 3] = ["000000", "100644", "100755"];

fn blob_id(text: &str) -> Option<BlobId> {
    (!text.bytes().all(|b| b == b'0')).then(|| BlobId(text.to_owned()))
}

pub(crate) struct Raw<'a> {
    pub(crate) modes: [&'a str; 2],
    pub(crate) ids: [&'a str; 2],
    pub(crate) status: &'a str,
    pub(crate) path: &'a [u8],
}

pub(crate) fn raw_records(bytes: &[u8]) -> Vec<Raw<'_>> {
    let mut fields = bytes.split(|b| *b == 0);
    let mut found = Vec::new();
    while let Some(field) = fields.next() {
        let Some(meta) = std::str::from_utf8(field).ok().and_then(|f| f.trim_start_matches('\n').strip_prefix(':'))
        else {
            continue;
        };
        let Some(path) = fields.next() else { break };
        let words: Vec<&str> = meta.split(' ').collect();
        if let [old_mode, new_mode, old, new, status] = words[..] {
            found.push(Raw { modes: [old_mode, new_mode], ids: [old, new], status, path });
        }
    }
    found
}

pub(crate) fn raw_changes(bytes: &[u8]) -> Vec<Change> {
    raw_records(bytes)
        .into_iter()
        .filter(|raw| raw.modes.iter().all(|mode| FILE_MODES.contains(mode)))
        .filter_map(|raw| {
            let kind = match raw.status.chars().next() {
                Some('A') => ChangeKind::Added,
                Some('D') => ChangeKind::Deleted,
                _ => ChangeKind::Modified,
            };
            let path = std::str::from_utf8(raw.path).ok().and_then(|p| RelPath::new(p).ok())?;
            Some(Change { kind, old: blob_id(raw.ids[0]), new: blob_id(raw.ids[1]), path })
        })
        .collect()
}

fn commits(bytes: &[u8]) -> Result<Vec<(bool, Commit)>, HistoryError> {
    let unreadable = || HistoryError::Failed("git log: unreadable record".to_owned());
    let mut found = Vec::new();
    for record in bytes.split(|b| *b == 1).skip(1) {
        let mut parts = record.splitn(5, |b| *b == 0);
        let mut next = || parts.next().ok_or_else(unreadable);
        let (id, date, trailers, subject, rest) = (next()?, next()?, next()?, next()?, next()?);
        let (side, id) = id.split_first().ok_or_else(unreadable)?;
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        let date: Date = text(date).parse().map_err(|_| unreadable())?;
        let commit = Commit {
            id: text(id),
            date,
            subject: text(subject),
            trailers: text(trailers).split(',').filter(|t| !t.is_empty()).map(str::to_owned).collect(),
            changes: raw_changes(rest),
        };
        found.push((*side == b'<', commit));
    }
    Ok(found)
}

fn landings(bytes: &[u8]) -> Result<Vec<Landed>, HistoryError> {
    let records = bytes.split(|b| *b == 1).skip(1).map(|record| {
        let (author, rest) = record.iter().position(|b| *b == 0).map(|at| record.split_at(at))?;
        Some(Landed { author: std::str::from_utf8(author).ok()?.parse().ok()?, changes: raw_changes(rest) })
    });
    records.collect::<Option<_>>().ok_or_else(|| HistoryError::Failed("git log: unreadable record".to_owned()))
}

fn stopped(e: BlobsStopped) -> HistoryError {
    match e {
        BlobsStopped::Failed(e) => HistoryError::Failed(e.0),
        BlobsStopped::Overrun => HistoryError::Overrun,
    }
}

impl Repo {
    fn run_within<I, S>(&self, args: I, within: Option<Duration>) -> Result<RunOutcome, Overrun>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        match self.git.run_for(args, within) {
            RunOutcome::TimedOut { .. } => Err(Overrun),
            out => Ok(out),
        }
    }

    fn read<I, S>(&self, verb: &str, args: I, within: Option<Duration>) -> Result<Vec<u8>, HistoryError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        match self.run_within(args, within)? {
            RunOutcome::Ok(out) => Ok(out.stdout),
            out => Err(HistoryError::Failed(failure(verb, &out))),
        }
    }
}

fn logged(range: &str, paths: &[&str]) -> Vec<String> {
    // D-042
    let args = ["--no-optional-locks", "log", "--no-merges", "--full-history", "--raw", "-z", "--no-renames"];
    let args = args.into_iter().chain(["--abbrev=40", "--reverse", "--topo-order"]).map(str::to_owned);
    args.chain([format(), range.to_owned(), "--".to_owned()])
        .chain(paths.iter().map(|path| (*path).to_owned()))
        .collect()
}

impl History for Repo {
    fn repository(&self, within: Option<Duration>) -> Result<Repository, Overrun> {
        if !self.git.store().join(".git").exists() {
            return Ok(Repository::NotARepository);
        }
        let layout = match self.layout(within) {
            Ok(layout) => layout,
            Err(RunOutcome::TimedOut { .. }) => return Err(Overrun),
            Err(out) => return Ok(Repository::Failed(out.detail().unwrap_or("rev-parse").to_owned())),
        };
        self.git_dir.get_or_init(|| layout.git_dir);
        if layout.shallow {
            return Ok(Repository::Shallow);
        }
        Ok(match layout.head {
            Some(head) => Repository::Ready { head: head.trim().to_owned() },
            None => Repository::Empty,
        })
    }

    fn commits(&self, paths: &[&str], within: Option<Duration>) -> Result<Vec<Commit>, HistoryError> {
        let read = commits(&self.read("log", logged("HEAD", paths), within)?)?;
        Ok(read.into_iter().map(|(_, commit)| commit).collect())
    }

    // D-067
    fn descended(
        &self,
        from: &str,
        paths: &[&str],
        within: Option<Duration>,
    ) -> Result<Option<Vec<Commit>>, HistoryError> {
        let RunOutcome::Ok(out) = self.run_within(logged(&format!("{from}...HEAD"), paths), within)? else {
            return Ok(None);
        };
        let read = commits(&out.stdout)?;
        let is_left = read.iter().any(|(is_left, _)| *is_left);
        Ok((!is_left).then(|| read.into_iter().map(|(_, commit)| commit).collect()))
    }

    fn blobs(
        &self,
        wanted: &[(BlobId, RelPath)],
        within: Option<Duration>,
    ) -> Result<BTreeMap<BlobId, Vec<u8>>, HistoryError> {
        let deadline = within.map(|w| Instant::now() + w);
        let mut first: BTreeMap<&str, &str> = BTreeMap::new();
        for (id, path) in wanted {
            first.entry(id.0.as_str()).or_insert(path.as_str());
        }
        let pairs: Vec<(&str, &str)> = first.iter().map(|(id, path)| (*path, *id)).collect();
        let is_followed = self.git.knows_the_files();
        if is_followed {
            let failed = |why: StagedTreeError| HistoryError::Failed(why.0);
            let snap = self.snapshot().map_err(failed)?;
            self.takes_what_is_clean(&snap, &[], |path| self.copy_as_it_stood(&snap, path)).map_err(failed)?;
        }
        let unread = self.unread(&pairs);
        let read = self.texts_read(&unread, deadline).map_err(stopped)?;
        let mut texts: BTreeMap<BlobId, Vec<u8>> = {
            let mut answers = self.git.answers();
            let known =
                |(path, id): &(&str, &str)| Some((BlobId((*id).to_owned()), answers.texts.of(id, path)?.clone()));
            pairs.iter().filter_map(known).collect()
        };
        if is_followed {
            let snap = self.snapshot().map_err(|why| HistoryError::Failed(why.0))?;
            let is_last = |path: &str, id: &str| snap.head_entry(path).is_some_and(|(_, last)| last == id);
            let last = unread.iter().zip(&read).filter(|((path, id), _)| is_last(path, id));
            self.remember(last.map(|((path, id), text)| (*path, *id, text.clone())));
        }
        texts.extend(unread.iter().zip(read).map(|((_, id), text)| (BlobId((*id).to_owned()), text)));
        Ok(texts)
    }

    fn uncommitted(&self, paths: &[&str], within: Option<Duration>) -> Result<Vec<Change>, HistoryError> {
        let is_asked = |change: &Change| {
            let path = change.path.as_str();
            paths
                .iter()
                .any(|asked| path.strip_prefix(asked).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
        };
        Ok(raw_changes(&self.read("diff-index", MOVES, within)?).into_iter().filter(is_asked).collect())
    }

    fn working(&self, path: &RelPath) -> Option<Vec<u8>> {
        match self.git.copies() {
            Some(copies) => self.copied(copies, path).map(|copy| copy.bytes),
            None => self.working_file(path.as_str()),
        }
    }
}

impl Landings for Repo {
    fn landed(&self, paths: &[&str]) -> Result<Vec<Landed>, HistoryError> {
        let mut args = vec![
            "--no-optional-locks",
            "log",
            "--no-merges",
            "--full-history",
            "--raw",
            "-z",
            "--no-renames",
            "--abbrev=40",
            "--topo-order",
            "--format=%x01%at%x00",
            "HEAD",
            "--",
        ];
        args.extend(paths);
        landings(&self.read("log", args, None)?)
    }

    fn one_by_one(&self) -> Box<dyn OneByOne + '_> {
        Box::new(self.spoken_to())
    }
}

#[cfg(test)]
mod tests {
    use pinax_gate::ports::StagedTree;
    use pinax_kernel::store::{FileStood, WorkingCopies, WorkingCopy};

    use super::*;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";
    const NULL: &str = "0000000000000000000000000000000000000000";

    #[test]
    fn raw_records_are_read_once_regular_files_only() {
        let out = format!(
            "\n:000000 100644 {NULL} {A} A\0projects/a.md\0:100644 100644 {A} {B} M\0projects/b c.md\0\
             :100644 120000 {A} {B} T\0projects/link.md\0:100644 100755 {A} {B} T\0projects/x.md\0\
             :100644 000000 {A} {NULL} D\0projects/gone.md\0"
        );
        let found = raw_changes(out.as_bytes());
        let got: Vec<(ChangeKind, Option<&str>, Option<&str>, &str)> = found
            .iter()
            .map(|c| {
                (c.kind, c.old.as_ref().map(|b| b.0.as_str()), c.new.as_ref().map(|b| b.0.as_str()), c.path.as_str())
            })
            .collect();
        assert_eq!(
            got,
            [
                (ChangeKind::Added, None, Some(A), "projects/a.md"),
                (ChangeKind::Modified, Some(A), Some(B), "projects/b c.md"),
                (ChangeKind::Modified, Some(A), Some(B), "projects/x.md"),
                (ChangeKind::Deleted, Some(A), None, "projects/gone.md"),
            ]
        );
    }

    #[test]
    fn a_landing_is_its_author_s_time_and_its_changes() {
        let out = format!("\x01171\x00\x00\n:100644 100644 {A} {B} M\0log.md\0\x01-5\x00\x00");
        let found = landings(out.as_bytes()).expect("read");
        assert_eq!(
            found.iter().map(|found| (found.author, found.changes.len())).collect::<Vec<_>>(),
            [(171, 1), (-5, 0)]
        );
        assert!(landings(b"\x01soon\x00").is_err());
    }

    #[test]
    fn texts_are_read_one_by_one_from_one_run_past_one_that_is_missing() {
        let (_dir, repo) = crate::repo::tests::repo(&[("log.md", "one\n\ntwo"), ("p.md", "")]);
        let ids: Vec<BlobId> = ["log.md", "p.md"]
            .map(|path| {
                BlobId(
                    repo.git
                        .run(["rev-parse", &format!("HEAD:{path}")])
                        .ok()
                        .map_or_else(String::new, |id| String::from_utf8_lossy(&id).trim().to_owned()),
                )
            })
            .to_vec();
        let path = RelPath::new("log.md").expect("a path");
        let mut texts = repo.one_by_one();
        assert_eq!(texts.read(&ids[0], &path).as_deref(), Some(&b"one\n\ntwo"[..]));
        assert_eq!(texts.read(&BlobId(A.to_owned()), &path), None);
        assert_eq!(texts.read(&ids[1], &path).as_deref(), Some(&b""[..]));
        assert_eq!(repo.landed(&["p.md"]).expect("the log").len(), 1);
    }

    #[derive(Debug)]
    struct Handed(WorkingCopy);

    impl WorkingCopies for Handed {
        fn copy(&self, _path: &RelPath) -> Option<WorkingCopy> {
            Some(self.0.clone())
        }

        fn forget(&self) {}
    }

    #[test]
    fn a_page_s_copy_is_what_git_holds_only_while_it_stands_as_git_s_list_has_it() {
        let (dir, repo) = crate::repo::tests::repo(&[("p.md", "held\n")]);
        let page = RelPath::new("p.md").expect("a path");
        let stood = |file: &str| pinax_exec::stamp::at(&dir.path().join(file));
        let id = repo.head_ids().expect("HEAD").into_values().next().expect("its blob");
        let wanted = [(BlobId(id.to_string()), page.clone())];
        let read = |stood: Option<FileStood>| {
            let copy = WorkingCopy { bytes: b"handed\n".to_vec(), stood };
            let repo = repo.remembering_nothing().with_copies(std::sync::Arc::new(Handed(copy)));
            repo.as_it_stands(std::slice::from_ref(&page));
            assert_eq!(repo.working(&page).as_deref(), Some(&b"handed\n"[..]), "the page as the run read it");
            repo.blobs(&wanted, None).expect("read").into_values().next().expect("its text")
        };
        assert_eq!(read(stood("p.md")), b"handed\n");
        assert_eq!(read(None), b"held\n", "written since it was read, or while it was");
        std::fs::write(dir.path().join("other"), "x").expect("written");
        assert_eq!(read(stood("other")), b"held\n");
    }

    #[test]
    fn a_page_put_back_since_it_was_read_is_not_taken_for_what_git_holds() {
        let (dir, repo) = crate::repo::tests::repo(&[("p.md", "held\n")]);
        let page = RelPath::new("p.md").expect("a path");
        let id = repo.head_ids().expect("HEAD").into_values().next().expect("its blob");
        std::fs::write(dir.path().join("p.md"), "an edit, longer\n").expect("written");
        let stood = pinax_exec::stamp::at(&dir.path().join("p.md"));
        let copy = WorkingCopy { bytes: b"an edit, longer\n".to_vec(), stood };
        let repo = repo.remembering_nothing().with_copies(std::sync::Arc::new(Handed(copy)));
        repo.as_it_stands(std::slice::from_ref(&page));
        crate::repo::tests::git(dir.path(), &["checkout", "--", "p.md"]);
        let read = repo.blobs(&[(BlobId(id.to_string()), page)], None).expect("read");
        assert_eq!(read.into_values().next().as_deref(), Some(&b"held\n"[..]));
    }

    #[test]
    fn what_came_after_a_commit_is_read_only_where_the_head_descends_from_it() {
        let (dir, repo) = crate::repo::tests::repo(&[("p.md", "one\n")]);
        let git = |args: &[&str]| crate::repo::tests::git(dir.path(), args);
        let head = || {
            repo.forget();
            match repo.repository(None) {
                Ok(Repository::Ready { head }) => head,
                other => panic!("{other:?}"),
            }
        };
        let first = head();
        std::fs::write(dir.path().join("p.md"), "two\n").expect("written");
        git(&["commit", "-q", "-am", "projects: 1 file"]);
        let second = head();
        let since = |from: &str| repo.descended(from, &["p.md"], None).expect("read").map(|found| found.len());
        assert_eq!((since(&first), since(&second)), (Some(1), Some(0)));
        git(&["reset", "-q", "--hard", &first]);
        repo.forget();
        assert_eq!((since(&second), since(&"1".repeat(40))), (None, None), "taken back, then never here");
    }

    #[test]
    fn a_commit_s_header_and_its_changes() {
        let out = format!(
            "\x01>{A}\x002026-11-20\x00true,TRUE\x00log\x00\x00\n:100644 100644 {A} {B} M\0log.md\0\
             \x01<{B}\x002026-11-21\x00\x00store: 1 file\x00\x00"
        );
        let found = commits(out.as_bytes()).expect("read");
        let (sides, found): (Vec<bool>, Vec<Commit>) = found.into_iter().unzip();
        assert_eq!(sides, [false, true]);
        assert_eq!(found[0].date, "2026-11-20".parse().expect("a date"));
        assert_eq!(found[0].trailers, ["true", "TRUE"]);
        assert_eq!(found[0].subject, "log");
        assert_eq!(found[0].changes.len(), 1);
        assert!(found[1].trailers.is_empty() && found[1].changes.is_empty());
        assert!(commits(format!("\x01>{A}\x00not a date\x00\x00s\x00").as_bytes()).is_err());
    }
}
