use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufRead, BufReader, Write};

use pinax_activity::ports::{BlobId, OneByOne};
use pinax_commits::ports::{Blob, HeldVersions, IndexError, SeenVersions};
use pinax_exec::run::{Heard, RunOutcome, Says};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{CRYPT_HEADER, is_ciphertext};

use crate::index::why;
use crate::listing::{entries, names};
use crate::repo::Repo;

const SEEN_REF: &str = "refs/pinax/seen";

const BATCH: [&str; 3] = ["cat-file", "--batch", "--filters"];

const MISSING: &str = "BAD";

const NAMED: [(&str, &str); 2] = [("%", "%25"), ("/", "%2F")];

fn name_of(path: &RelPath) -> String {
    NAMED.iter().fold(path.to_string(), |name, (letter, written)| name.replace(letter, written))
}

fn path_of(name: &str) -> Option<RelPath> {
    let path = NAMED.iter().rev().fold(name.to_owned(), |path, (letter, written)| path.replace(written, letter));
    RelPath::new(&path).ok()
}

fn after(id: &str) -> String {
    format!("after-{id}")
}

type Smudged = Option<(usize, Vec<u8>)>;

fn answers(out: &[u8], wanted: &[(String, RelPath)]) -> Vec<Smudged> {
    let mut found = Vec::new();
    let mut rest = out;
    for (id, _) in wanted {
        let Some(line) = rest.iter().position(|byte| *byte == b'\n') else { break };
        let header = String::from_utf8_lossy(&rest[..line]).into_owned();
        let end = format!("\n{} missing\n", after(id));
        let Some(at) = rest[line..].windows(end.len()).position(|bytes| bytes == end.as_bytes()) else { break };
        let size = header.strip_prefix(&format!("{id} blob ")).and_then(|size| size.parse().ok());
        let text = rest.get(line + 1..line + at).unwrap_or_default();
        found.push(size.map(|size| (size, text.to_vec())));
        rest = &rest[line + at + end.len()..];
    }
    found
}

impl Repo {
    // D-061
    pub(crate) fn smudged(&self, wanted: &[(String, RelPath)]) -> Result<Vec<Smudged>, IndexError> {
        let mut found = Vec::with_capacity(wanted.len());
        loop {
            let asked = &wanted[found.len()..];
            let input: String = asked.iter().map(|(id, path)| format!("{id} {path}\n{} x\n", after(id))).collect();
            let out = match self.git.run_with_input(&BATCH, input.into_bytes()) {
                RunOutcome::Ok(out) => out.stdout,
                RunOutcome::Unavailable(failed) if !failed.did_not_run() => failed.stdout,
                out => return Err(IndexError::Git(why(&out))),
            };
            let answered = answers(&out, asked);
            let is_whole = answered.len() == asked.len();
            found.extend(answered);
            if is_whole {
                return Ok(found);
            }
            found.push(None);
            if found.len() == wanted.len() {
                return Ok(found);
            }
        }
    }
}

pub(crate) struct SpokenTo {
    says: Option<Says>,
    heard: BufReader<Heard>,
}

impl SpokenTo {
    fn answered(&mut self, wanted: (String, RelPath)) -> io::Result<Option<Vec<u8>>> {
        let (id, path) = &wanted;
        let Some(says) = &mut self.says else { return Ok(None) };
        write!(says, "{id} {path}\n{} x\n", after(id))?;
        says.flush()?;
        let end = format!("{} missing\n", after(id));
        let mut out = Vec::new();
        while !out.ends_with(end.as_bytes()) {
            if self.heard.read_until(b'\n', &mut out)? == 0 {
                return Ok(None);
            }
        }
        let text = answers(&out, std::slice::from_ref(&wanted)).pop().flatten();
        Ok(text.map(|(_, text)| text).filter(|text| !is_ciphertext(text)))
    }
}

impl Drop for SpokenTo {
    fn drop(&mut self) {
        drop(self.says.take());
        let _ = io::copy(&mut self.heard, &mut io::sink());
    }
}

impl OneByOne for SpokenTo {
    fn read(&mut self, id: &BlobId, path: &RelPath) -> Option<Vec<u8>> {
        self.answered((id.0.clone(), path.clone())).ok().flatten()
    }
}

impl Repo {
    pub(crate) fn spoken_to(&self) -> Result<SpokenTo, String> {
        let (says, heard) = self.git.converse(&BATCH)?;
        Ok(SpokenTo { says: Some(says), heard: BufReader::new(heard) })
    }
}

impl SeenVersions for Repo {
    fn tree(&self) -> Result<Option<String>, IndexError> {
        let named = format!("{SEEN_REF}^{{tree}}");
        match self.git.run(["rev-parse", "--verify", "-q", "--end-of-options", &named]) {
            RunOutcome::Ok(out) => Ok(Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())),
            RunOutcome::Unavailable(failed) if failed.exit == Some(1) => Ok(None),
            out => Err(IndexError::Git(why(&out))),
        }
    }

    fn held(&self) -> Result<Option<HeldVersions>, IndexError> {
        let Some(tree) = self.tree()? else { return Ok(None) };
        let listed = match self.git.run(["ls-tree", "-z", "-l", &tree]) {
            RunOutcome::Ok(out) => out.stdout,
            out => return Err(IndexError::Git(why(&out))),
        };
        let held = names(&listed).filter_map(|record| {
            let (meta, name) = record.split_once('\t')?;
            let mut words = meta.split_whitespace().rev();
            let (size, id) = (words.next()?, words.next()?);
            (size != MISSING).then_some(())?;
            Some((path_of(name)?, id.to_owned()))
        });
        Ok(Some((tree, held.collect())))
    }

    fn texts(&self, wanted: &[(String, RelPath)], is_encrypted: bool) -> Result<Vec<Option<Vec<u8>>>, IndexError> {
        let read = |answer: Smudged| {
            let (stored, text) = answer?;
            let is_whole = !is_ciphertext(&text) && !(is_encrypted && stored == text.len());
            is_whole.then_some(text)
        };
        Ok(self.smudged(wanted)?.into_iter().map(read).collect())
    }

    fn as_committed(&self, paths: &BTreeSet<RelPath>) -> Result<BTreeMap<RelPath, Blob>, IndexError> {
        let git = |why: String| IndexError::Git(why);
        let listed = self.index_output(["ls-files", "-s", "-z"])?;
        let differing = self.index_output(["--no-optional-locks", "diff-files", "--name-only", "-z"])?;
        let differing: BTreeSet<String> = names(&differing).collect();
        let held: BTreeMap<RelPath, &str> = entries(&listed)
            .filter(|([_, _, stage], path)| *stage == "0" && !differing.contains(*path))
            .filter_map(|([_, id, _], path)| Some((RelPath::new(path).ok().filter(|path| paths.contains(path))?, id)))
            .collect();
        let raw = self.raw_blobs(&held.values().copied().collect()).map_err(|why| git(why.0))?;
        let blob = |id: &str| {
            let bytes = raw.get(id)?;
            Some(Blob { id: id.to_owned(), head: bytes.get(..CRYPT_HEADER.len()).unwrap_or(bytes).to_vec() })
        };
        Ok(held.into_iter().filter_map(|(path, id)| Some((path, blob(id)?))).collect())
    }

    fn replace(&self, was: Option<&str>, now: &BTreeMap<RelPath, String>) -> Result<bool, IndexError> {
        let mut listed: Vec<(String, &String)> = now.iter().map(|(path, id)| (name_of(path), id)).collect();
        listed.sort();
        let listing: String = listed.iter().map(|(name, id)| format!("100644 blob {id}\t{name}\0")).collect();
        let tree = match self.git.run_with_input(&["mktree", "-z", "--missing"], listing.into_bytes()) {
            RunOutcome::Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_owned(),
            out => return Err(IndexError::Git(why(&out))),
        };
        let was = was.map_or_else(|| "0".repeat(tree.len()), str::to_owned);
        let moved = self.git.run(["-c", "core.logAllRefUpdates=false", "update-ref", SEEN_REF, &tree, &was]);
        if moved.clone().ok().is_some() {
            return Ok(true);
        }
        let stands = SeenVersions::held(self)?.map(|(tree, _)| tree);
        if stands.unwrap_or_else(|| "0".repeat(tree.len())) == was {
            return Err(IndexError::Git(why(&moved)));
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::tests::repo;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn stored(repo: &Repo, text: &str) -> String {
        let out = repo.git.run_with_input(&["hash-object", "-w", "--stdin"], text.as_bytes().to_vec());
        String::from_utf8_lossy(&out.ok().expect("stored")).trim().to_owned()
    }

    #[test]
    fn a_path_is_a_name_of_the_tree_and_back() {
        for text in ["a/b c.md", "a%2Fb.md", "a%/25.md", "p.md"] {
            assert!(!name_of(&path(text)).contains('/'));
            assert_eq!(path_of(&name_of(&path(text))), Some(path(text)));
        }
    }

    #[test]
    fn the_versions_are_replaced_only_when_they_stand_as_they_were_read() {
        let (_dir, repo) = repo(&[("p.md", "a\n")]);
        assert_eq!(SeenVersions::held(&repo).expect("read"), None);
        let one =
            BTreeMap::from([(path("a/p q.md"), stored(&repo, "one\nafter\n")), (path("b.md"), stored(&repo, ""))]);
        assert_eq!(repo.replace(None, &one), Ok(true));
        let (tree, held) = SeenVersions::held(&repo).expect("read").expect("kept");
        assert_eq!(held, one);
        let lost = BTreeMap::from([(path("b.md"), "1".repeat(40)), (path("c.md"), one[&path("b.md")].clone())]);
        assert_eq!(repo.replace(Some(&tree), &lost), Ok(true));
        let (tree, held) = SeenVersions::held(&repo).expect("read").expect("kept");
        assert_eq!(held.keys().collect::<Vec<_>>(), [&path("c.md")], "one that is gone is not held");
        assert_eq!(repo.replace(None, &BTreeMap::new()), Ok(false), "it is there now");
        let two = BTreeMap::from([(path("b.md"), stored(&repo, "two"))]);
        assert_eq!(repo.replace(Some(&tree), &two), Ok(true));
        assert_eq!(repo.replace(Some(&tree), &one), Ok(false), "another came first");
        assert_eq!(SeenVersions::held(&repo).expect("read").expect("kept").1, two);
    }

    #[test]
    fn texts_are_read_in_one_run_and_one_lost_or_that_a_filter_stops_at_is_none() {
        let (dir, repo) = repo(&[(".gitattributes", "*.x filter=halts\n"), ("p.md", "a\n")]);
        for (key, value) in [("filter.halts.smudge", "false"), ("filter.halts.required", "true")] {
            crate::repo::tests::git(dir.path(), &["config", key, value]);
        }
        let (one, two) = (stored(&repo, "one\n\nlines"), stored(&repo, "two\n"));
        let wanted = [
            (one.clone(), path("a/p q.md")),
            ("1".repeat(40), path("b.md")),
            (two.clone(), path("b.x")),
            (two.clone(), path("c.md")),
        ];
        let read = |is_encrypted| repo.texts(&wanted, is_encrypted).expect("read");
        assert_eq!(read(false), [Some(b"one\n\nlines".to_vec()), None, None, Some(b"two\n".to_vec())]);
        assert_eq!(read(true), [None, None, None, None], "stored as it reads: it is not encrypted");
        assert_eq!(repo.texts(&[], true), Ok(Vec::new()));
        let paths = BTreeSet::from([path("p.md"), path("none.md")]);
        let committed = repo.as_committed(&paths).expect("read");
        assert_eq!(committed.keys().collect::<Vec<_>>(), [&path("p.md")]);
        std::fs::write(dir.path().join("p.md"), "changed\n").expect("written");
        assert!(repo.as_committed(&paths).expect("read").is_empty());
    }
}
