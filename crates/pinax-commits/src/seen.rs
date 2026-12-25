use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use data_encoding::BASE64URL_NOPAD;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ports::{Blob, Index, IndexError, SeenVersions};
use crate::writeset::{checked_blob, git_refusal};

const RECORD: RelPath = RelPath::from_static(".pinax-seen.json");

const TRIES: usize = 20;

const PROBE: &str = "Pinax writes this to see that it is encrypted.\n";

pub fn digest(bytes: &[u8]) -> String {
    BASE64URL_NOPAD.encode(&Sha256::digest(bytes))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub bytes: Vec<u8>,
    pub lines: Vec<String>,
    pub is_apart: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub text: String,
    pub lines: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_apart: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    pages: BTreeMap<String, Kept>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pub is_first: bool,
    pub pages: BTreeMap<RelPath, Kept>,
    tree: Option<String>,
    ids: BTreeMap<RelPath, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Sees { path: RelPath, version: Version },
    Moved { from: RelPath, to: RelPath },
    Lines { path: RelPath, lines: Vec<String> },
    Forgets(RelPath),
}

pub struct Given {
    before: Vec<u8>,
    after: String,
}

pub struct LineEdit<'a> {
    pub is_added: bool,
    pub key: String,
    pub names: &'a dyn Fn(&RelPath) -> bool,
}

pub struct OwnEdit<'a> {
    pub path: &'a RelPath,
    pub was: &'a str,
    pub now: &'a str,
    pub edit: &'a dyn Fn(&str) -> Option<String>,
    pub line: Option<LineEdit<'a>>,
}

impl OwnEdit<'_> {
    fn text(&self, text: &[u8]) -> Option<Vec<u8>> {
        if text == self.was.as_bytes() {
            return Some(self.now.as_bytes().to_vec());
        }
        std::str::from_utf8(text).ok().and_then(self.edit).map(String::into_bytes)
    }

    fn lines(&self, path: &RelPath, lines: &[String]) -> Option<Vec<String>> {
        let LineEdit { is_added, key, .. } = self.line.as_ref().filter(|line| (line.names)(path))?;
        let mut lines = lines.to_vec();
        if *is_added {
            lines.push(key.clone());
        } else if let Some(at) = lines.iter().position(|line| line == key) {
            lines.remove(at);
        }
        Some(lines)
    }

    pub fn on(&self, path: &RelPath, version: &Version) -> Version {
        let bytes = if path == self.path { self.text(&version.bytes) } else { None };
        let lines = self.lines(path, &version.lines);
        Version::new(
            bytes.unwrap_or_else(|| version.bytes.clone()),
            lines.unwrap_or_else(|| version.lines.clone()),
            version.is_apart,
        )
    }
}

impl Version {
    pub fn new(bytes: Vec<u8>, mut lines: Vec<String>, is_apart: bool) -> Version {
        lines.sort();
        Version { bytes, lines, is_apart }
    }

    pub fn id(&self) -> String {
        let of = std::iter::once(digest(&self.bytes)).chain(self.lines.iter().cloned()).collect::<Vec<_>>().join("\n");
        digest(format!("{of}\n{}", self.is_apart).as_bytes())
    }
}

impl Kept {
    pub fn holds(&self, version: &Version) -> bool {
        self.text == digest(&version.bytes) && self.lines == version.lines && self.is_apart == version.is_apart
    }
}

impl Seen {
    pub fn read(versions: &dyn SeenVersions, is_encrypted: bool) -> Result<Seen, IndexError> {
        let Some((tree, held)) = versions.held()? else {
            return Ok(Seen { is_first: true, ..Seen::default() });
        };
        let tree = Some(tree);
        let record = held.get(&RECORD).map(|id| (id.clone(), RECORD));
        let read = versions.texts(record.as_slice(), is_encrypted)?.pop().flatten();
        let Some(record) = read.and_then(|bytes| serde_json::from_slice::<Record>(&bytes).ok()) else {
            return Ok(Seen { is_first: true, tree, ..Seen::default() });
        };
        let pages = record.pages.into_iter().filter_map(|(path, kept)| Some((RelPath::new(&path).ok()?, kept)));
        Ok(Seen { is_first: false, pages: pages.collect(), tree, ids: held })
    }

    pub fn is_there(&self, path: &RelPath) -> bool {
        self.ids.contains_key(path)
    }

    pub fn texts(
        &self,
        paths: &[&RelPath],
        versions: &dyn SeenVersions,
        is_encrypted: bool,
    ) -> Result<BTreeMap<RelPath, Vec<u8>>, IndexError> {
        let held = paths.iter().filter_map(|path| Some((self.ids.get(*path)?.clone(), (*path).clone())));
        let held: Vec<(String, RelPath)> = held.collect();
        let texts = versions.texts(&held, is_encrypted)?;
        let read = held.into_iter().zip(texts).filter_map(|((_, path), text)| Some((path, text?)));
        Ok(read.filter(|(path, text)| self.pages.get(path).is_some_and(|kept| kept.text == digest(text))).collect())
    }
}

pub struct Keeping<'a> {
    pub versions: &'a dyn SeenVersions,
    pub index: &'a dyn Index,
    pub is_encrypted: bool,
}

impl Keeping<'_> {
    pub fn read(&self) -> Result<Seen, IndexError> {
        Seen::read(self.versions, self.is_encrypted)
    }

    pub fn first(&self, pages: Vec<(RelPath, Version)>) -> Result<(), Refusal> {
        let paths: BTreeSet<RelPath> = pages.iter().map(|(path, _)| path.clone()).collect();
        let as_committed = self.versions.as_committed(&paths).map_err(git_refusal)?;
        let stored = |blob: Blob| (!self.is_encrypted || is_ciphertext(&blob.head)).then_some(blob.id);
        let stored: BTreeMap<RelPath, String> =
            as_committed.into_iter().filter_map(|(path, blob)| Some((path, stored(blob)?))).collect();
        self.keep_from(
            &stored,
            &|seen| {
                let sees =
                    |(path, version): &(RelPath, Version)| Edit::Sees { path: path.clone(), version: version.clone() };
                Ok(if seen.is_first { pages.iter().map(sees).collect() } else { Vec::new() })
            },
            true,
        )
        .map(drop)
    }

    pub fn keep(&self, edits: &dyn Fn(&Seen) -> Result<Vec<Edit>, Refusal>) -> Result<bool, Refusal> {
        self.keep_from(&BTreeMap::new(), &|seen| if seen.is_first { Ok(Vec::new()) } else { edits(seen) }, false)
    }

    fn blob(&self, path: &RelPath, text: &str) -> Result<String, Refusal> {
        if self.is_encrypted {
            checked_blob(path, PROBE, true, self.index)?;
        }
        Ok(checked_blob(path, text, self.is_encrypted, self.index)?.id)
    }

    pub fn gives(&self, own: &OwnEdit<'_>, back: Option<&Given>) -> Result<Option<Given>, Refusal> {
        let given = RefCell::new(None);
        self.keep(&|seen| {
            let mut edits = Vec::new();
            if let Some(kept) = seen.pages.get(own.path) {
                let is_as_it_was = kept.text == digest(own.was.as_bytes());
                let before = if is_as_it_was {
                    Some(own.was.as_bytes().to_vec())
                } else {
                    let read = seen.texts(&[own.path], self.versions, self.is_encrypted);
                    read.ok().and_then(|mut read| read.remove(own.path))
                };
                let text = match back.filter(|back| back.after == kept.text) {
                    Some(back) => Some(back.before.clone()),
                    None => before.as_deref().and_then(|text| own.text(text)),
                };
                if let Some(bytes) = text {
                    *given.borrow_mut() = before.map(|before| Given { before, after: digest(&bytes) });
                    let version = Version::new(bytes, kept.lines.clone(), kept.is_apart);
                    edits.push(Edit::Sees { path: own.path.clone(), version });
                }
            }
            let lines = |(path, kept): (&RelPath, &Kept)| {
                Some(Edit::Lines { path: path.clone(), lines: own.lines(path, &kept.lines)? })
            };
            edits.extend(seen.pages.iter().filter_map(lines));
            Ok(edits)
        })?;
        Ok(given.take())
    }

    fn keep_from(
        &self,
        stored: &BTreeMap<RelPath, String>,
        edits: &dyn Fn(&Seen) -> Result<Vec<Edit>, Refusal>,
        begins: bool,
    ) -> Result<bool, Refusal> {
        for _ in 0..TRIES {
            let mut seen = self.read().map_err(git_refusal)?;
            let was = seen.clone();
            let mut texts = BTreeMap::new();
            for edit in edits(&seen)? {
                seen.takes(edit, &mut texts);
            }
            if seen == was && !(begins && seen.is_first) {
                return Ok(false);
            }
            for (path, text) in &texts {
                let id = match stored.get(path) {
                    Some(id) => id.clone(),
                    None => self.blob(path, &String::from_utf8_lossy(text))?,
                };
                seen.ids.insert(path.clone(), id);
            }
            let pages = seen.pages.iter().map(|(path, kept)| (path.to_string(), kept.clone())).collect();
            let record = serde_json::to_string(&Record { pages })
                .map_err(|why| Refusal::new(RefusalCode::BadValue, why.to_string()))?;
            seen.ids.insert(RECORD, self.blob(&RECORD, &record)?);
            if self.versions.replace(was.tree.as_deref(), &seen.ids).map_err(git_refusal)? {
                return Ok(true);
            }
        }
        Err(Refusal::new(RefusalCode::BadValue, "what you saw: another program keeps changing it"))
    }
}

impl Seen {
    pub fn follows(&mut self, from: &RelPath, to: &RelPath) {
        self.takes(Edit::Moved { from: from.clone(), to: to.clone() }, &mut BTreeMap::new());
    }

    fn takes(&mut self, edit: Edit, texts: &mut BTreeMap<RelPath, Vec<u8>>) {
        match edit {
            Edit::Sees { path, version } => {
                let text = digest(&version.bytes);
                let is_kept = self.ids.contains_key(&path) && self.pages.get(&path).is_some_and(|was| was.text == text);
                if !is_kept {
                    self.ids.remove(&path);
                    texts.insert(path.clone(), version.bytes);
                }
                self.pages.insert(path, Kept { text, lines: version.lines, is_apart: version.is_apart });
            }
            Edit::Moved { from, to } => {
                if let Some(kept) = self.pages.remove(&from) {
                    self.pages.insert(to.clone(), kept);
                }
                if let Some(id) = self.ids.remove(&from) {
                    self.ids.insert(to, id);
                }
            }
            Edit::Lines { path, mut lines } => {
                lines.sort();
                if let Some(kept) = self.pages.get_mut(&path) {
                    kept.lines = lines;
                }
            }
            Edit::Forgets(path) => {
                self.pages.remove(&path);
                self.ids.remove(&path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::ports::{MemoryIndex, MemorySeen};

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn version(text: &str) -> Version {
        Version::new(text.as_bytes().to_vec(), vec!["a line".to_owned()], false)
    }

    fn sees(page: &str, text: &str) -> Edit {
        Edit::Sees { path: path(page), version: version(text) }
    }

    #[test]
    fn what_was_seen_is_read_back_and_the_same_again_writes_nothing() {
        let index = MemoryIndex::new(&[], MemoryStore::new());
        let versions = MemorySeen::over(&index);
        let keeping = Keeping { versions: &versions, index: &index, is_encrypted: true };
        assert!(keeping.read().expect("read").is_first);
        assert_eq!(keeping.keep(&|_| Ok(vec![sees("a.md", "one")])), Ok(false), "nothing before the first run");
        keeping.first(vec![(path("a.md"), version("one")), (path("b.md"), version("two"))]).expect("kept");
        let seen = keeping.read().expect("read");
        assert!(!seen.is_first && seen.pages[&path("a.md")].holds(&version("one")));
        let (a, b) = (path("a.md"), path("b.md"));
        let texts = seen.texts(&[&a, &b, &path("c.md")], &versions, true).expect("the texts");
        assert_eq!(texts, BTreeMap::from([(a.clone(), b"one".to_vec()), (b.clone(), b"two".to_vec())]));
        assert_eq!(keeping.keep(&|_| Ok(vec![sees("a.md", "one")])), Ok(false));
        let edits = vec![sees("a.md", "three"), Edit::Moved { from: b.clone(), to: path("c.md") }];
        assert_eq!(keeping.keep(&|_| Ok(edits.clone())), Ok(true));
        let seen = keeping.read().expect("read");
        assert_eq!(seen.pages.keys().map(RelPath::as_str).collect::<Vec<_>>(), ["a.md", "c.md"]);
        assert_eq!(seen.texts(&[&path("c.md")], &versions, true).expect("the texts")[&path("c.md")], b"two");
        assert_eq!(keeping.keep(&|_| Ok(vec![Edit::Forgets(path("c.md"))])), Ok(true));
        assert!(!keeping.read().expect("read").pages.contains_key(&path("c.md")));
    }

    #[test]
    fn a_run_that_writes_between_loses_nothing() {
        let index = MemoryIndex::new(&[], MemoryStore::new());
        let versions = MemorySeen::over(&index);
        let keeping = Keeping { versions: &versions, index: &index, is_encrypted: true };
        keeping.first(vec![(path("a.md"), version("one")), (path("b.md"), version("two"))]).expect("kept");
        let is_beside = std::cell::Cell::new(true);
        let kept = keeping.keep(&|_| {
            if is_beside.replace(false) {
                assert_eq!(keeping.keep(&|_| Ok(vec![sees("b.md", "beside")])), Ok(true));
            }
            Ok(vec![sees("a.md", "here")])
        });
        assert_eq!(kept, Ok(true));
        let seen = keeping.read().expect("read");
        assert!(seen.pages[&path("a.md")].holds(&version("here")));
        assert!(seen.pages[&path("b.md")].holds(&version("beside")));
    }

    #[test]
    fn a_version_that_does_not_encrypt_is_refused_and_a_record_that_cannot_be_read_is_none() {
        let index = MemoryIndex::new(&[], MemoryStore::new()).with_plain_filter();
        let versions = MemorySeen::over(&index);
        let keeping = Keeping { versions: &versions, index: &index, is_encrypted: true };
        let refused = keeping.first(vec![(path("a.md"), version("one"))]).expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::PlaintextStaged);
        assert!(versions.held().expect("read").is_none());
        let index = MemoryIndex::new(&[], MemoryStore::new());
        let versions = MemorySeen::over(&index);
        let keeping = Keeping { versions: &versions, index: &index, is_encrypted: true };
        keeping.first(vec![(path("a.md"), version("one"))]).expect("kept");
        versions.lose(RECORD.as_str());
        assert!(keeping.read().expect("read").is_first);
        keeping.first(vec![(path("a.md"), version("two"))]).expect("kept again");
        assert!(keeping.read().expect("read").pages[&path("a.md")].holds(&version("two")));
    }
}
