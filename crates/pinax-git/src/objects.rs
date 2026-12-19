//! git's objects as the encryption rules read them (brain.py 2747–2765 `_decrypt_problems`, 2798–2855
//! `_attribute_sources`, 2957–3049 `_object_types`, `_range_objects`, `_introducing_commits`, `_message_findings`,
//! `_has_object`; 7296–7311 `_decrypt`): the decrypting read of an encrypted blob judged (G3), the repository's
//! attribute sources (G5), and the history a push would send or each local ref reaches (the Gate's PushRange).
//!
//! A blob is decrypted through git's own smudge route (`cat-file --filters --path`), up to `DECRYPT_WORKERS` at a
//! time. The pushed range is `<tip> --not [<remote id>] --remotes=<remote>`: its blobs from `rev-list --objects`,
//! typed by one `cat-file --batch-check`; the commit that brought each blob from one `log --reverse --raw` over the
//! range, as brain reads it; the messages from `log --format`. The deep check's range is `<ref> [--not <refs walked
//! before>…]`, over the refs `for-each-ref` lists; a blob a ref names directly, which no tree holds, is an error
//! (brain passed it over). git's pre-push lines are parsed here too (`push_lines`). The working tree's attribute files
//! are the ones `ls-files --others` lists (every file git does not track, ignored ones included): git's listing stands
//! in for brain's walk of the store, and the tracked ones are the index's (D-014).

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;

use pinax_exec::run::RunOutcome;
use pinax_gate::ports::{
    AttributeSources, InfoAttributes, ObjectId, PushLine, PushRange, PushRangeError, Range, RefName, RemoteRef,
    StagedTreeError, Undecryptable,
};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::repo::Repo;
use crate::staged::{DECRYPT_WORKERS, failure};

/// What each of git's pre-push lines (`<local ref> <local id> <remote ref> <remote id>`, brain.py 2989–3000) asks; a
/// line of other than four words asks nothing and is left out.
pub fn push_lines(text: &str) -> Vec<PushLine> {
    text.lines()
        .filter_map(|line| {
            let [_, local, remote_ref, remote] = line.split_whitespace().collect::<Vec<_>>()[..] else { return None };
            let remote_ref = RemoteRef(remote_ref.to_owned());
            Some(match ObjectId::parse(local) {
                Some(id) if id.is_zero() => PushLine::Delete,
                Some(local) => {
                    PushLine::Send { remote_ref, local, remote: ObjectId::parse(remote).filter(|id| !id.is_zero()) }
                }
                None if local.bytes().all(|b| b == b'0') => PushLine::Delete,
                None => PushLine::Unreadable { remote_ref, local: local.to_owned() },
            })
        })
        .collect()
}

/// The arguments naming `range` to rev-list and log: a push's `<tip> --not [<remote id>] --remotes=<remote>`, a
/// ref's `<ref> [--not <walked>…]` (every name a full ref name, so none reads as an option).
fn range_args(range: &Range) -> Vec<String> {
    match range {
        Range::Push { tip, known, remote } => {
            let mut args = vec![tip.to_string(), "--not".to_owned()];
            args.extend(known.iter().map(ToString::to_string));
            args.push(format!("--remotes={remote}"));
            args
        }
        Range::Reach { reference, walked } => {
            let mut args = vec![reference.to_string()];
            if !walked.is_empty() {
                args.push("--not".to_owned());
                args.extend(walked.iter().map(ToString::to_string));
            }
            args
        }
    }
}

/// The objects `rev-list --objects` lists past the commits (trees, blobs and tags), each with its path: none for a
/// root tree, or for an object a ref names directly.
fn listed_objects(out: &[u8]) -> Vec<(ObjectId, Option<String>)> {
    String::from_utf8_lossy(out)
        .lines()
        .filter_map(|line| {
            let (id, path) = line.split_once(' ')?;
            Some((ObjectId::parse(id)?, Some(path.to_owned()).filter(|p| !p.is_empty())))
        })
        .collect()
}

/// The refs `for-each-ref --format=%(refname)` lists, in its order; a line that is no full ref name is an error.
fn listed_refs(out: &[u8]) -> Result<Vec<RefName>, PushRangeError> {
    String::from_utf8_lossy(out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| RefName::parse(l).ok_or_else(|| PushRangeError(format!("git for-each-ref: {l:?} is no ref name"))))
        .collect()
}

/// Each blob the commits of `log --reverse --raw -z --no-abbrev --format=%x01%H%x00` add or change to, with the first
/// commit to do it (brain.py 2991–3001): a record per commit, its raw lines `:<mode> <mode> <old> <new> <status>`, each
/// followed by its path, NUL-separated.
fn added_blobs(out: &[u8]) -> BTreeMap<ObjectId, ObjectId> {
    let mut first = BTreeMap::new();
    for record in String::from_utf8_lossy(out).split('\u{1}').skip(1) {
        let Some((commit, raw)) = record.split_once('\0') else { continue };
        let Some(commit) = ObjectId::parse(commit.trim()) else { continue };
        for field in raw.split('\0').map(str::trim_start).filter(|f| f.starts_with(':')) {
            if let Some(new) = field.split(' ').nth(3).and_then(ObjectId::parse) {
                first.entry(new).or_insert_with(|| commit.clone());
            }
        }
    }
    first
}

/// The commits of `log -z --format=%H%x00%B`, each with its message: an id and a message, then the next, all
/// NUL-separated (git keeps no NUL in a message). Anything else is an error, never a commit passed over: a message is
/// judged whole, whatever bytes it holds.
fn commit_messages(out: &[u8]) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
    let text = String::from_utf8_lossy(out);
    let mut fields: Vec<&str> = text.split('\0').collect();
    if fields.last() == Some(&"") {
        fields.pop();
    }
    if !fields.len().is_multiple_of(2) {
        return Err(PushRangeError("git log: a commit without its message".to_owned()));
    }
    fields
        .chunks(2)
        .map(|pair| match ObjectId::parse(pair[0].trim()) {
            Some(id) => Ok((id, pair[1].to_owned())),
            None => Err(PushRangeError(format!("git log: {:?} is no commit id", pair[0]))),
        })
        .collect()
}

impl Repo {
    /// Why the encrypted blob `id`, read at `path`, is no plaintext a commit may hold, or none.
    fn judge(&self, id: &ObjectId, path: &RelPath) -> Option<Undecryptable> {
        match self.git.run(["cat-file", "--filters", &format!("--path={path}"), id.as_str()]) {
            RunOutcome::Ok(out) if is_ciphertext(&out.stdout) => Some(Undecryptable::Twice),
            RunOutcome::Ok(out) if out.stdout.is_empty() => Some(Undecryptable::Empty),
            RunOutcome::Ok(_) => None,
            _ => Some(Undecryptable::Fails),
        }
    }

    /// `judge` over each of `blobs`, up to `DECRYPT_WORKERS` at a time, in their order.
    pub(crate) fn judge_all(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>> {
        let size = blobs.len().div_ceil(DECRYPT_WORKERS).max(1);
        std::thread::scope(|scope| {
            let workers: Vec<_> = blobs
                .chunks(size)
                .map(|part| scope.spawn(move || part.iter().map(|(id, path)| self.judge(id, path)).collect::<Vec<_>>()))
                .collect();
            workers
                .into_iter()
                .zip(blobs.chunks(size))
                // A worker that panicked read nothing it can vouch for: each of its blobs fails, in its place.
                .flat_map(|(w, part)| w.join().unwrap_or_else(|_| vec![Some(Undecryptable::Fails); part.len()]))
                .collect::<Vec<_>>()
        })
        .into_iter()
        .chain(std::iter::repeat(Some(Undecryptable::Fails)))
        .take(blobs.len())
        .collect()
    }

    /// The bytes of each blob of `ids`, keyed by its id.
    pub(crate) fn blob_map(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, StagedTreeError> {
        let wanted: BTreeSet<&str> = ids.iter().map(ObjectId::as_str).collect();
        let raw = self.raw_blobs(&wanted)?;
        Ok(ids.iter().filter_map(|id| raw.get(id.as_str()).map(|b| (id.clone(), b.clone()))).collect())
    }

    /// The repository's attribute sources: the index's paths (from the snapshot, listed once a run), the working
    /// tree's untracked paths, info/attributes and attr.tree.
    pub(crate) fn attributes(&self) -> AttributeSources {
        let snap = self.snapshot();
        let index =
            snap.as_ref().map(|s| s.index.keys().chain(s.unmerged.iter()).cloned().collect()).map_err(|e| (*e).clone());
        let index_file = snap.as_ref().ok().and_then(|s| s.index_file.as_deref());
        let untracked =
            self.staged_output(index_file, "ls-files --others", ["ls-files", "-z", "--others"]).map(|out| {
                out.split(|b| *b == 0)
                    .filter(|p| !p.is_empty())
                    .map(|p| String::from_utf8_lossy(p).into_owned())
                    .collect()
            });
        // git's path, relative to the store as pinax names it (brain.py 2835–2836): an absolute one from git would
        // resolve the store's links (macOS's /var is /private/var) and name another path than the store's.
        let info = match self.git.run(["rev-parse", "--git-path", "info/attributes"]) {
            RunOutcome::Ok(out) => {
                let path = self.git.store().join(String::from_utf8_lossy(&out.stdout).trim());
                let text = match std::fs::read(&path) {
                    Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
                    Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(e.to_string()),
                };
                Ok(InfoAttributes { path: path.display().to_string(), text })
            }
            out => Err(StagedTreeError(failure("rev-parse", &out))),
        };
        let attr_tree = match self.git.run(["config", "--get", "attr.tree"]) {
            RunOutcome::Ok(out) => Ok(Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())),
            RunOutcome::Unavailable(f) if f.exit == Some(1) && f.stderr.trim().is_empty() => Ok(None),
            out => Err(StagedTreeError(failure("config", &out))),
        };
        AttributeSources { index, untracked, info, attr_tree }
    }
}

impl PushRange for Repo {
    fn refs(&self) -> Result<Vec<RefName>, PushRangeError> {
        match self.git.run(["for-each-ref", "--format=%(refname)"]) {
            RunOutcome::Ok(out) => listed_refs(&out.stdout),
            out => Err(PushRangeError(failure("for-each-ref", &out))),
        }
    }

    fn has_object(&self, id: &ObjectId) -> bool {
        self.git.run(["cat-file", "-e", id.as_str()]).ok().is_some()
    }

    fn blobs(&self, range: &Range) -> Result<Vec<(ObjectId, RelPath)>, PushRangeError> {
        let mut args = vec!["rev-list".to_owned(), "--objects".to_owned()];
        args.extend(range_args(range));
        let objects = match self.git.run(&args) {
            RunOutcome::Ok(out) => listed_objects(&out.stdout),
            out => return Err(PushRangeError(failure("rev-list --objects", &out))),
        };
        let ids: BTreeSet<&str> = objects.iter().map(|(id, _)| id.as_str()).collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
        let command = self.git.command(["cat-file", "--batch-check"]).map_err(|r| PushRangeError(r.0))?;
        let types: BTreeMap<String, String> = match command.stdin(input).run() {
            RunOutcome::Ok(out) => String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|l| {
                    let mut words = l.split(' ');
                    Some((words.next()?.to_owned(), words.next()?.to_owned()))
                })
                .collect(),
            out => return Err(PushRangeError(failure("cat-file --batch-check", &out))),
        };
        if let Some(missing) = ids.iter().find(|id| !types.contains_key(**id)) {
            return Err(PushRangeError(format!("git cat-file --batch-check: no answer for {missing}")));
        }
        objects
            .into_iter()
            .filter(|(id, _)| types.get(id.as_str()).is_some_and(|t| t == "blob"))
            // A path that is no store path, or a blob no tree holds, is read as an error, never passed over: the blob
            // is still in the history.
            .map(|(id, path)| match path.as_deref().map(RelPath::new) {
                Some(Ok(path)) => Ok((id, path)),
                Some(Err(_)) => Err(PushRangeError(format!("git rev-list --objects: {path:?} is no store path"))),
                None => {
                    Err(PushRangeError(format!("{id} is a blob no tree holds (a ref names it): it cannot be judged")))
                }
            })
            .collect()
    }

    fn blob_bytes(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, PushRangeError> {
        self.blob_map(ids).map_err(|e| PushRangeError(e.0))
    }

    fn undecryptable(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>> {
        self.judge_all(blobs)
    }

    fn introduced_by(&self, range: &Range) -> BTreeMap<ObjectId, ObjectId> {
        let mut args: Vec<String> =
            ["log", "--reverse", "--raw", "-z", "--root", "--no-renames", "--no-abbrev", "--format=%x01%H%x00"]
                .map(str::to_owned)
                .to_vec();
        args.extend(range_args(range));
        self.git.run(&args).ok().map(|out| added_blobs(&out)).unwrap_or_default()
    }

    fn messages(&self, range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
        let mut args = vec!["log".to_owned(), "-z".to_owned(), "--format=%H%x00%B".to_owned()];
        args.extend(range_args(range));
        match self.git.run(&args) {
            RunOutcome::Ok(out) => commit_messages(&out.stdout),
            out => Err(PushRangeError(failure("log", &out))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rev_list_names_its_objects_with_their_paths() {
        let a = "a".repeat(40);
        let out = format!("{a}\n{a} \n{a} projects/p q.md\nnot-an-id x\n");
        let id = ObjectId::parse(&a).expect("an id");
        assert_eq!(listed_objects(out.as_bytes()), [(id.clone(), None), (id, Some("projects/p q.md".to_owned()))]);
    }

    #[test]
    fn each_commit_keeps_its_message() {
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        let out = format!("{a}\0projects: 1 file\n\n\0{b}\0notes\nmore\n\n\0");
        let found = commit_messages(out.as_bytes()).expect("the messages");
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].1, "projects: 1 file\n\n");
        assert_eq!(found[1], (ObjectId::parse(&b).expect("an id"), "notes\nmore\n\n".to_owned()));
    }

    #[test]
    fn a_range_brings_its_blobs_the_commit_that_added_each_and_its_messages() {
        let (dir, repo) = crate::repo::tests::repo(&[("a.md", "a\n")]);
        let git = |args: &[&str]| crate::repo::tests::git(dir.path(), args);
        let base = String::from_utf8(repo.git.run(["rev-parse", "HEAD"]).ok().expect("HEAD")).expect("text");
        std::fs::create_dir_all(dir.path().join("d")).expect("a directory");
        std::fs::write(dir.path().join("d/b.md"), "b\n").expect("written");
        git(&["add", "d/b.md"]);
        git(&["commit", "-q", "-m", "notes"]);
        std::fs::write(dir.path().join("a.md"), "a2\n").expect("written");
        git(&["commit", "-q", "-am", "projects: 1 file"]);
        let head = String::from_utf8(repo.git.run(["rev-parse", "HEAD"]).ok().expect("HEAD")).expect("text");
        let id = |t: &str| ObjectId::parse(t.trim()).expect("an id");
        let range = Range::Push { tip: id(&head), known: Some(id(&base)), remote: "origin".into() };
        let blobs = repo.blobs(&range).expect("the blobs");
        let paths: Vec<&str> = blobs.iter().map(|(_, p)| p.as_str()).collect();
        assert_eq!(paths, ["a.md", "d/b.md"], "no tree among them, nothing the base holds");
        let b = blobs.iter().find(|(_, p)| p.as_str() == "d/b.md").map(|(i, _)| i.clone()).expect("d/b.md");
        let added = repo.introduced_by(&range).get(&b).cloned().expect("its commit");
        assert_ne!(added, id(&head), "the commit that brought it, not the tip");
        let messages = repo.messages(&range).expect("the messages");
        assert_eq!(messages.iter().map(|(_, m)| m.trim()).collect::<Vec<_>>(), ["projects: 1 file", "notes"]);
        assert!(repo.has_object(&id(&base)));
        assert!(!repo.has_object(&id(&"2".repeat(40))));
        let gone = Range::Push { tip: id(&"1".repeat(40)), known: None, remote: "origin".into() };
        assert!(repo.blobs(&gone).is_err());
    }

    #[test]
    fn each_pre_push_line_is_read_once_into_what_it_asks() {
        let (zero, one, two) = ("0".repeat(40), "1".repeat(40), "2".repeat(40));
        let text = format!(
            "(delete) {zero} refs/heads/gone {one}\nrefs/heads/main {one} refs/heads/main {zero}\n\
             refs/heads/x {one} refs/heads/x {two}\nthree words only\nrefs/tags/t nothex refs/tags/t {zero}\n"
        );
        let id = |t: &str| ObjectId::parse(t).expect("an id");
        let to = |r: &str| RemoteRef(r.into());
        assert_eq!(
            push_lines(&text),
            [
                PushLine::Delete,
                PushLine::Send { remote_ref: to("refs/heads/main"), local: id(&one), remote: None },
                PushLine::Send { remote_ref: to("refs/heads/x"), local: id(&one), remote: Some(id(&two)) },
                PushLine::Unreadable { remote_ref: to("refs/tags/t"), local: "nothex".into() },
            ]
        );
    }

    #[test]
    fn a_message_is_read_whole_whatever_it_holds() {
        let (dir, repo) = crate::repo::tests::repo(&[("a.md", "a\n")]);
        let base = String::from_utf8(repo.git.run(["rev-parse", "HEAD"]).ok().expect("HEAD")).expect("text");
        std::fs::write(dir.path().join("a.md"), "a2\n").expect("written");
        crate::repo::tests::git(dir.path(), &["commit", "-q", "-am", "projects: 1 file\n\u{1}narrative"]);
        let head = String::from_utf8(repo.git.run(["rev-parse", "HEAD"]).ok().expect("HEAD")).expect("text");
        let id = |t: &str| ObjectId::parse(t.trim()).expect("an id");
        let range = Range::Push { tip: id(&head), known: Some(id(&base)), remote: "origin".into() };
        let messages = repo.messages(&range).expect("the messages");
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].1.trim_end(), "projects: 1 file\n\u{1}narrative");
        assert!(commit_messages(b"nothex\0body\0").is_err());
        assert!(commit_messages(&[b'1'; 40]).is_err());
    }
}
