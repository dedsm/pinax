//! The store's history, as the activity clock reads it (Activity's History; brain.py 7613–7645 `_parse_raw`,
//! `_clock_log`; 7326–7343 `_blobs`; 7796–7844 `_clock_history`'s probes and `_clock_uncommitted`). git's `-z` output
//! is parsed here, once (D-003: no port of `_git_unquote`): `log --raw` for the commits, `diff-index --raw` for the
//! working tree, `cat-file --batch` for the blobs, decrypted through git's own smudge route when they are ciphertext.
//! No read takes index.lock (a concurrent `git add` never meets it): `rev-parse`, `log` and `diff-index` pass
//! `--no-optional-locks`, the blobs are `cat-file` reads, which touch no index, and the working tree is read with the
//! plumbing `diff-index`, never the `diff` porcelain, which refreshes a stat-dirty index under index.lock. A read given
//! the time the clock's budget has left is killed once it has passed (brain's `_clock_git` timeout): `Overrun`.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use pinax_activity::ports::{BlobId, Change, ChangeKind, Commit, History, HistoryError, Overrun, Repository};
use pinax_exec::run::RunOutcome;
use pinax_kernel::date::Date;
use pinax_kernel::message::mechanical_trailer_keys;
use pinax_kernel::relpath::RelPath;

use crate::repo::Repo;
use crate::staged::{BlobsStopped, failure};

/// Each commit's header: its id, its author date, the values of its mechanical trailers (the kernel's keys, Pinax's
/// and brain's), its subject; each record opens with \x01, and its `--raw` changes follow.
fn format() -> String {
    let keys: Vec<String> = mechanical_trailer_keys().iter().map(|k| format!("key={k}")).collect();
    format!("--format=%x01%H%x00%as%x00%(trailers:{},valueonly,separator=%x2C)%x00%s%x00", keys.join(","))
}

/// The file modes of a regular file (or none): a symlink or a submodule is no page.
const FILE_MODES: [&str; 3] = ["000000", "100644", "100755"];

/// The id `text` names, none for git's null id.
fn blob_id(text: &str) -> Option<BlobId> {
    (!text.bytes().all(|b| b == b'0')).then(|| BlobId(text.to_owned()))
}

/// One record of `--raw -z` output: its two modes, its two blob ids, its status, and its path as git wrote it.
pub(crate) struct Raw<'a> {
    pub(crate) modes: [&'a str; 2],
    pub(crate) ids: [&'a str; 2],
    pub(crate) status: &'a str,
    pub(crate) path: &'a [u8],
}

/// The records of `--raw -z` output (`:<mode> <mode> <id> <id> <status>\0<path>\0`, each perhaps after a newline):
/// a field is a record only where one is due, never a path that starts with `:`. The one reader of git's `--raw`
/// output: the activity clock's changes and the commit that brought each blob a push sends both read through it.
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

/// The changes of `--raw -z` output: regular files only, a type change read as a modification; a path that is not a
/// store path names no page.
fn raw_changes(bytes: &[u8]) -> Vec<Change> {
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

/// The commits of `log --raw -z` output in `FORMAT`.
fn commits(bytes: &[u8]) -> Result<Vec<Commit>, HistoryError> {
    let unreadable = || HistoryError::Failed("git log: unreadable record".to_owned());
    let mut found = Vec::new();
    for record in bytes.split(|b| *b == 1).skip(1) {
        let mut parts = record.splitn(5, |b| *b == 0);
        let mut next = || parts.next().ok_or_else(unreadable);
        let (id, date, trailers, subject, rest) = (next()?, next()?, next()?, next()?, next()?);
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        let date: Date = text(date).parse().map_err(|_| unreadable())?;
        found.push(Commit {
            id: text(id),
            date,
            subject: text(subject),
            trailers: text(trailers).split(',').filter(|t| !t.is_empty()).map(str::to_owned).collect(),
            changes: raw_changes(rest),
        });
    }
    Ok(found)
}

/// A blob read's stop as the clock's: a failure, or its budget run out.
fn stopped(e: BlobsStopped) -> HistoryError {
    match e {
        BlobsStopped::Failed(e) => HistoryError::Failed(e.0),
        BlobsStopped::Overrun => HistoryError::Overrun,
    }
}

impl Repo {
    /// git with `args`, killed once `within` (none: no limit) has passed.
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

    /// The output of a read that must exit 0, or why it did not.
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

impl History for Repo {
    fn repository(&self, within: Option<Duration>) -> Result<Repository, Overrun> {
        if !self.git.store().join(".git").exists() {
            return Ok(Repository::NotARepository);
        }
        let out = self.run_within(
            ["--no-optional-locks", "rev-parse", "--absolute-git-dir", "--is-shallow-repository"],
            within,
        )?;
        let lines: Vec<String> = match &out {
            // Lines, not words: the git directory's path may hold a space.
            RunOutcome::Ok(o) => String::from_utf8_lossy(&o.stdout).lines().map(str::to_owned).collect(),
            _ => Vec::new(),
        };
        let [git_dir, shallow] = lines.as_slice() else {
            return Ok(Repository::Failed(out.detail().unwrap_or("rev-parse").to_owned()));
        };
        // The cache's place, which the clock reads next: asked here once.
        self.git_dir.get_or_init(|| Ok(PathBuf::from(git_dir)));
        if shallow == "true" {
            return Ok(Repository::Shallow);
        }
        Ok(match self.run_within(["--no-optional-locks", "rev-parse", "--verify", "-q", "HEAD"], within)? {
            RunOutcome::Ok(out) => Repository::Ready { head: String::from_utf8_lossy(&out.stdout).trim().to_owned() },
            _ => Repository::Empty,
        })
    }

    fn commits(
        &self,
        since: Option<&str>,
        paths: &[&str],
        within: Option<Duration>,
    ) -> Result<Vec<Commit>, HistoryError> {
        let format = format();
        let range = since.map_or_else(|| "HEAD".to_owned(), |since| format!("{since}..HEAD"));
        let mut args = vec![
            "--no-optional-locks",
            "log",
            "--no-merges",
            "--full-history",
            "--raw",
            "-z",
            "--no-renames",
            "--abbrev=40",
            "--reverse",
            "--topo-order",
            &format,
            &range,
            "--",
        ];
        args.extend(paths);
        commits(&self.read("log", args, within)?)
    }

    fn is_ancestor(&self, ancestor: &str, head: &str, within: Option<Duration>) -> Result<bool, Overrun> {
        let out = self.run_within(["merge-base", "--is-ancestor", ancestor, head], within)?;
        Ok(matches!(out, RunOutcome::Ok(_)))
    }

    fn blobs(
        &self,
        wanted: &[(BlobId, RelPath)],
        within: Option<Duration>,
    ) -> Result<BTreeMap<BlobId, Vec<u8>>, HistoryError> {
        let deadline = within.map(|w| Instant::now() + w);
        // One path per blob: the first that came with it says how it decrypts.
        let mut first: BTreeMap<&str, &str> = BTreeMap::new();
        for (id, path) in wanted {
            first.entry(id.0.as_str()).or_insert(path.as_str());
        }
        let ids: BTreeSet<&str> = first.keys().copied().collect();
        let raw = self.raw_blobs_by(&ids, deadline).map_err(stopped)?;
        let pairs: Vec<(&str, &str)> = first.iter().map(|(id, path)| (*path, *id)).collect();
        let plain = self.decrypt_all_by(&pairs, &raw, deadline).map_err(stopped)?;
        Ok(pairs.iter().zip(plain).map(|((_, id), (_, bytes))| (BlobId((*id).to_owned()), bytes)).collect())
    }

    fn uncommitted(&self, paths: &[&str], within: Option<Duration>) -> Result<Vec<Change>, HistoryError> {
        let mut args =
            vec!["--no-optional-locks", "diff-index", "HEAD", "--raw", "-z", "--no-renames", "--abbrev=40", "--"];
        args.extend(paths);
        Ok(raw_changes(&self.read("diff-index", args, within)?))
    }

    fn working(&self, path: &RelPath) -> Option<Vec<u8>> {
        self.working_file(path.as_str())
    }
}

#[cfg(test)]
mod tests {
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
    fn a_commit_s_header_and_its_changes() {
        let out = format!(
            "\x01{A}\x002026-11-20\x00true,TRUE\x00log\x00\x00\n:100644 100644 {A} {B} M\0log.md\0\
             \x01{B}\x002026-11-21\x00\x00store: 1 file\x00\x00"
        );
        let found = commits(out.as_bytes()).expect("read");
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].date, "2026-11-20".parse().expect("a date"));
        assert_eq!(found[0].trailers, ["true", "TRUE"]);
        assert_eq!(found[0].subject, "log");
        assert_eq!(found[0].changes.len(), 1);
        assert!(found[1].trailers.is_empty() && found[1].changes.is_empty());
        assert!(commits(format!("\x01{A}\x00not a date\x00\x00s\x00").as_bytes()).is_err());
    }
}
