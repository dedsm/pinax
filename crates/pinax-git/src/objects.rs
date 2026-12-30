use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::Path;

use pinax_exec::run::RunOutcome;
use pinax_gate::ports::{
    AttributeSources, InfoAttributes, Introduced, ObjectId, PushLine, PushRange, PushRangeError, Range, RefName,
    RemoteRef, StagedTreeError, Undecryptable,
};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;
use walkdir::{DirEntry, WalkDir};

use crate::history::raw_records;
use crate::repo::{Repo, config_records};
use crate::staged::{Object, Unsmudged, failure};

pub fn push_lines(text: &str) -> Vec<PushLine> {
    text.lines()
        .filter_map(|line| {
            let [from, local, remote_ref, remote] = line.split_whitespace().collect::<Vec<_>>()[..] else {
                return None;
            };
            let remote_ref = RemoteRef(remote_ref.to_owned());
            Some(match ObjectId::parse(local) {
                Some(id) if id.is_zero() => PushLine::Delete,
                Some(local) => PushLine::Send {
                    from: from.to_owned(),
                    remote_ref,
                    local,
                    remote: ObjectId::parse(remote).filter(|id| !id.is_zero()),
                },
                None if local.bytes().all(|b| b == b'0') => PushLine::Delete,
                None => PushLine::Unreadable { remote_ref, local: local.to_owned() },
            })
        })
        .collect()
}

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

fn listed_objects(out: &[u8]) -> Vec<(ObjectId, Option<String>)> {
    let listed = String::from_utf8_lossy(out).into_owned();
    let object = |line: &str| {
        let (id, path) = line.split_once(' ').unwrap_or((line, ""));
        Some((ObjectId::parse(id)?, Some(path.to_owned()).filter(|p| !p.is_empty())))
    };
    listed.lines().filter_map(object).collect()
}

fn message_of(commit: &[u8]) -> String {
    let headers = commit.windows(2).position(|bytes| bytes == b"\n\n").map_or(commit.len(), |at| at + 2);
    String::from_utf8_lossy(&commit[headers..]).into_owned()
}

fn listed_refs(out: &[u8]) -> Result<Vec<RefName>, PushRangeError> {
    String::from_utf8_lossy(out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| RefName::parse(l).ok_or_else(|| PushRangeError(format!("git for-each-ref: {l:?} is no ref name"))))
        .collect()
}

fn added_blobs(out: &[u8]) -> Vec<Introduced> {
    let mut first: Vec<Introduced> = Vec::new();
    let mut seen = BTreeSet::new();
    for record in out.split(|b| *b == 1).skip(1) {
        let mut parts = record.splitn(2, |b| *b == 0);
        let ids = parts.next().and_then(|ids| std::str::from_utf8(ids).ok()).unwrap_or_default();
        let mut ids = ids.split_whitespace();
        let Some(commit) = ids.next().and_then(ObjectId::parse) else { continue };
        let is_of_the_first_commit = ids.next().is_none();
        for raw in raw_records(parts.next().unwrap_or_default()) {
            let Some(blob) = ObjectId::parse(raw.ids[1]).filter(|blob| seen.insert(blob.clone())) else { continue };
            first.push(Introduced { blob, commit: commit.clone(), is_of_the_first_commit });
        }
    }
    first
}

fn attribute_files(store: &Path) -> Vec<String> {
    let is_the_store_s = |entry: &DirEntry| {
        let is_another_repository =
            entry.depth() > 0 && entry.file_type().is_dir() && entry.path().join(".git").exists();
        entry.file_name() != ".git" && !is_another_repository
    };
    let is_one = |entry: &DirEntry| entry.file_name().eq_ignore_ascii_case(".gitattributes");
    WalkDir::new(store)
        .min_depth(1)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(is_the_store_s)
        .filter_map(Result::ok)
        .filter(is_one)
        .filter_map(|entry| Some(entry.path().strip_prefix(store).ok()?.to_string_lossy().into_owned()))
        .collect()
}

impl Repo {
    fn judge(&self, id: &ObjectId, path: &RelPath) -> Option<Undecryptable> {
        match self.smudge(id.as_str(), path.as_str(), None) {
            Ok(plain) if plain.is_empty() => Some(Undecryptable::Empty),
            Ok(_) => None,
            Err(Unsmudged::Twice) => Some(Undecryptable::Twice),
            Err(Unsmudged::Fails(_) | Unsmudged::Overrun) => Some(Undecryptable::Fails),
        }
    }

    pub(crate) fn judge_all(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>> {
        let wanted: Vec<(&str, &str)> = blobs.iter().map(|(id, path)| (path.as_str(), id.as_str())).collect();
        let unread = self.unread(&wanted);
        let asked: Vec<(&str, &str)> = unread.iter().map(|(path, id)| (*id, *path)).collect();
        let read = self.smudged(&asked, None).unwrap_or_default();
        self.remember(unread.iter().zip(read).filter_map(|((path, id), smudged)| {
            let (_, text) = smudged.filter(|(_, text)| !is_ciphertext(text))?;
            Some((*path, *id, text))
        }));
        let known = |id: &ObjectId, path: &RelPath| {
            let mut answers = self.git.answers();
            let text = answers.texts.of(id.as_str(), path.as_str())?;
            Some((text.is_empty(), is_ciphertext(text)))
        };
        let judged = |(id, path): &(ObjectId, RelPath)| match known(id, path) {
            Some((true, _)) => Some(Undecryptable::Empty),
            Some((_, true)) => Some(Undecryptable::Twice),
            Some(_) => None,
            None => self.judge(id, path),
        };
        blobs.iter().map(judged).collect()
    }

    pub(crate) fn blob_map(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, StagedTreeError> {
        let wanted: BTreeSet<&str> = ids.iter().map(ObjectId::as_str).collect();
        let raw = self.raw_objects(&wanted)?;
        Ok(ids.iter().filter_map(|id| Some((id.clone(), raw.get(id.as_str())?.bytes.clone()))).collect())
    }

    fn objects(&self, range: &Range) -> Result<Vec<(ObjectId, Option<String>, Object)>, PushRangeError> {
        let mut args: Vec<String> = ["rev-list", "--objects"].map(str::to_owned).to_vec();
        let tip = match range {
            Range::Push { tip, .. } => {
                args.push("--ignore-missing".to_owned());
                Some(tip)
            }
            Range::Reach { .. } => None,
        };
        args.extend(range_args(range));
        let listed = match self.git.run(&args) {
            RunOutcome::Ok(out) => listed_objects(&out.stdout),
            out => return Err(PushRangeError(failure("rev-list --objects", &out))),
        };
        let ids: BTreeSet<&str> = listed.iter().map(|(id, _)| id).chain(tip).map(ObjectId::as_str).collect();
        let mut raw = self.raw_objects(&ids).map_err(|why| PushRangeError(why.0))?;
        let object = |(id, path): (ObjectId, Option<String>)| {
            let object = raw.remove(id.as_str())?;
            Some((id, path, object))
        };
        Ok(listed.into_iter().filter_map(object).collect())
    }

    pub(crate) fn attributes(&self) -> AttributeSources {
        let snap = self.snapshot();
        let index =
            snap.as_ref().map(|s| s.index.keys().chain(s.unmerged.iter()).cloned().collect()).map_err(|e| (*e).clone());
        let untracked = Ok(attribute_files(self.git.store()));
        let info = match self.layout(None) {
            Ok(layout) => {
                let path = self.git.store().join(layout.info_attributes.trim());
                let text = match std::fs::read(&path) {
                    Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
                    Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(e.to_string()),
                };
                Ok(InfoAttributes { path: path.display().to_string(), text })
            }
            Err(out) => Err(StagedTreeError(failure("rev-parse", &out))),
        };
        let attr_tree = match self.config_read() {
            RunOutcome::Ok(out) => Ok(config_records(&out.stdout).remove("attr.tree").map(|v| v.trim().to_owned())),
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

    // D-042
    fn blobs(&self, range: &Range) -> Result<Vec<(ObjectId, RelPath)>, PushRangeError> {
        let named = self.objects(range)?.into_iter().filter(|(_, _, object)| object.kind == "blob");
        named
            .map(|(id, path, _)| match path.as_deref().map(RelPath::new) {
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

    fn introduced_by(&self, range: &Range) -> Vec<Introduced> {
        let mut args: Vec<String> = [
            "log",
            "--ignore-missing",
            "--reverse",
            "--raw",
            "-z",
            "--root",
            "--no-renames",
            "--no-abbrev",
            "--format=%x01%H %P%x00",
        ]
        .map(str::to_owned)
        .to_vec();
        args.extend(range_args(range));
        self.git.run(&args).ok().map(|out| added_blobs(&out)).unwrap_or_default()
    }

    fn messages(&self, range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
        let commits = self.objects(range)?.into_iter().filter(|(_, _, object)| object.kind == "commit");
        Ok(commits.map(|(id, _, object)| (id, message_of(&object.bytes))).collect())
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
        assert_eq!(
            listed_objects(out.as_bytes()),
            [(id.clone(), None), (id.clone(), None), (id, Some("projects/p q.md".to_owned()))]
        );
    }

    #[test]
    fn each_blob_is_named_by_the_first_commit_that_brought_it() {
        let (c1, c2, null, a, b) = ("c".repeat(40), "d".repeat(40), "0".repeat(40), "a".repeat(40), "b".repeat(40));
        let out = format!(
            "\u{1}{c1} \0\n:000000 100644 {null} {a} A\0:000000 100644 {null} {b} A\0\
             \u{1}{c2} {c1}\0\n:100644 100644 {a} {b} M\0x.md\0"
        );
        let id = |t: &str| ObjectId::parse(t).expect("an id");
        let found = added_blobs(out.as_bytes());
        let found: Vec<_> = found.into_iter().map(|one| (one.blob, one.commit, one.is_of_the_first_commit)).collect();
        assert_eq!(found, [(id(&a), id(&c1), true), (id(&b), id(&c2), false)]);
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
        repo.forget();
        let head = String::from_utf8(repo.git.run(["rev-parse", "HEAD"]).ok().expect("HEAD")).expect("text");
        let id = |t: &str| ObjectId::parse(t.trim()).expect("an id");
        let range = Range::Push { tip: id(&head), known: Some(id(&base)), remote: "origin".into() };
        let blobs = repo.blobs(&range).expect("the blobs");
        let paths: Vec<&str> = blobs.iter().map(|(_, p)| p.as_str()).collect();
        assert_eq!(paths, ["a.md", "d/b.md"], "no tree among them, nothing the base holds");
        let b = blobs.iter().find(|(_, p)| p.as_str() == "d/b.md").map(|(i, _)| i.clone()).expect("d/b.md");
        let added = repo.introduced_by(&range).into_iter().find(|one| one.blob == b).expect("its commit").commit;
        assert_ne!(added, id(&head), "the commit that brought it, not the tip");
        let messages = repo.messages(&range).expect("the messages");
        assert_eq!(messages.iter().map(|(_, m)| m.trim()).collect::<Vec<_>>(), ["projects: 1 file", "notes"]);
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
                PushLine::Send {
                    from: "refs/heads/main".into(),
                    remote_ref: to("refs/heads/main"),
                    local: id(&one),
                    remote: None
                },
                PushLine::Send {
                    from: "refs/heads/x".into(),
                    remote_ref: to("refs/heads/x"),
                    local: id(&one),
                    remote: Some(id(&two))
                },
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
        repo.forget();
        let head = String::from_utf8(repo.git.run(["rev-parse", "HEAD"]).ok().expect("HEAD")).expect("text");
        let id = |t: &str| ObjectId::parse(t.trim()).expect("an id");
        let range = Range::Push { tip: id(&head), known: Some(id(&base)), remote: "origin".into() };
        let messages = repo.messages(&range).expect("the messages");
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].1.trim_end(), "projects: 1 file\n\u{1}narrative");
    }
}
