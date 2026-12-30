use std::collections::BTreeMap;

use data_encoding::HEXLOWER;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ObjectId;
use pinax_pages::frontmatter::without_upkeep;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ports::SeenNote;

pub fn digest(bytes: &[u8]) -> String {
    HEXLOWER.encode(&Sha256::digest(bytes))
}

// D-067
pub fn digest_of(page: &[u8]) -> String {
    std::str::from_utf8(page).map_or_else(|_| digest(page), |text| digest(without_upkeep(text).as_bytes()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noted {
    pub digest: String,
    pub lines: usize,
    pub version: Option<ObjectId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pages: BTreeMap<RelPath, Noted>,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    digest: String,
    lines: usize,
    version: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Record {
    pages: BTreeMap<String, Kept>,
}

impl Noted {
    pub fn of(page: &[u8], lines: usize, version: Option<ObjectId>) -> Noted {
        Noted { digest: digest_of(page), lines, version }
    }
}

impl Record {
    fn seen(self) -> Option<Seen> {
        let page = |(path, kept): (String, Kept)| {
            let version = kept.version.map(|id| ObjectId::parse(&id).ok_or(())).transpose().ok()?;
            Some((RelPath::new(&path).ok()?, Noted { digest: kept.digest, lines: kept.lines, version }))
        };
        Some(Seen { pages: self.pages.into_iter().map(page).collect::<Option<_>>()? })
    }

    fn of(seen: &Seen) -> Record {
        let page = |(path, noted): (&RelPath, &Noted)| {
            let version = noted.version.as_ref().map(ToString::to_string);
            (path.to_string(), Kept { digest: noted.digest.clone(), lines: noted.lines, version })
        };
        Record { pages: seen.pages.iter().map(page).collect() }
    }
}

pub struct Own<'a> {
    pub path: &'a RelPath,
    pub was: String,
    pub now: Noted,
    pub is_added: Option<bool>,
    pub named: &'a BTreeMap<RelPath, usize>,
}

impl Own<'_> {
    fn before(&self, now: usize) -> usize {
        match self.is_added {
            Some(true) => now.saturating_sub(1),
            Some(false) => now + 1,
            None => now,
        }
    }

    fn is_seen(&self, noted: &Noted) -> bool {
        let is_named = self.named.contains_key(self.path);
        let before = if is_named { self.before(self.now.lines) } else { self.now.lines };
        noted.digest == self.was && noted.lines >= before
    }

    pub fn on(&self, path: &RelPath, noted: &Noted) -> Noted {
        if path == self.path {
            let now = || Noted { version: self.now.version.clone().or(noted.version.clone()), ..self.now.clone() };
            return if self.is_seen(noted) { now() } else { noted.clone() };
        }
        let lines = self.named.get(path).filter(|now| self.before(**now) == noted.lines);
        Noted { lines: lines.copied().unwrap_or(noted.lines), ..noted.clone() }
    }
}

// D-067
impl Seen {
    pub fn read(note: &dyn SeenNote) -> Result<Option<Seen>, String> {
        Ok(note.read()?.and_then(|bytes| serde_json::from_slice::<Record>(&bytes).ok()?.seen()))
    }

    pub fn keep(&self, note: &dyn SeenNote) -> Result<(), String> {
        note.replace(&serde_json::to_vec(&Record::of(self)).map_err(|why| why.to_string())?)
    }

    pub fn of(&self, path: &RelPath) -> Option<&Noted> {
        self.pages.get(path)
    }

    pub fn paths(&self) -> Vec<RelPath> {
        self.pages.keys().cloned().collect()
    }

    pub fn sees(&mut self, path: &RelPath, noted: Noted) {
        let known = self.pages.remove(path).and_then(|noted| noted.version);
        self.pages.insert(path.clone(), Noted { version: noted.version.or(known), ..noted });
    }

    pub fn moves(&mut self, from: &RelPath, to: &RelPath) {
        if let Some(noted) = self.pages.remove(from) {
            self.pages.insert(to.clone(), noted);
        }
    }

    pub fn forgets(&mut self, path: &RelPath) {
        self.pages.remove(path);
    }

    pub fn gives(&mut self, own: &Own<'_>) {
        for (path, noted) in &mut self.pages {
            *noted = own.on(path, noted);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::cell::RefCell;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn noted(text: &str, lines: usize, version: Option<&str>) -> Noted {
        Noted {
            digest: digest(text.as_bytes()),
            lines,
            version: version.map(|id| ObjectId::parse(&id.repeat(40)).expect("an id")),
        }
    }

    fn seen(pages: &[(&str, Noted)]) -> Seen {
        let mut seen = Seen::default();
        pages.iter().for_each(|(at, noted)| seen.sees(&path(at), noted.clone()));
        seen
    }

    #[derive(Default)]
    struct Note(RefCell<Option<Vec<u8>>>);

    impl SeenNote for Note {
        fn read(&self) -> Result<Option<Vec<u8>>, String> {
            Ok(self.0.borrow().clone())
        }

        fn replace(&self, bytes: &[u8]) -> Result<(), String> {
            *self.0.borrow_mut() = Some(bytes.to_vec());
            Ok(())
        }

        fn held(&self) -> Option<Box<dyn Any>> {
            None
        }
    }

    #[test]
    fn what_is_noted_is_read_as_it_was_kept_and_a_record_that_names_no_page_or_no_version_is_none() {
        let note = Note::default();
        assert_eq!(Seen::read(&note), Ok(None));
        let kept = seen(&[("a.md", noted("a", 1, Some("1"))), ("p/b.md", noted("b", 0, None))]);
        kept.keep(&note).expect("kept");
        assert_eq!(Seen::read(&note), Ok(Some(kept)));
        for (path, version) in [("../x", "null"), ("a.md", "\"not an id\"")] {
            let record = format!("{{\"pages\":{{\"{path}\":{{\"digest\":\"d\",\"lines\":1,\"version\":{version}}}}}}}");
            note.replace(record.as_bytes()).expect("kept");
            assert_eq!(Seen::read(&note), Ok(None), "{record}");
        }
    }

    #[test]
    fn a_page_dated_anew_or_written_in_another_order_has_the_same_digest_and_no_other_edit_has() {
        let was = digest_of(b"---\ntitle: P\nkind: project\nupdated: 2026-01-01\n---\n\nText.\n");
        assert_eq!(digest_of(b"---\ntitle: P\nkind: project\nupdated: 2026-02-02\n---\n\nText.\n"), was);
        assert_eq!(digest_of(b"---\nupdated: 2026-01-01\nkind: project\ntitle: P\n---\n\nText.\n"), was);
        assert_ne!(digest_of(b"---\ntitle: P\nkind: project\nupdated: 2026-01-01\n---\n\nText!\n"), was);
        assert_ne!(digest_of(b"---\ntitle: Q\nkind: project\nupdated: 2026-01-01\n---\n\nText.\n"), was);
        assert_eq!(digest_of(b"\xff"), digest(b"\xff"));
    }

    #[test]
    fn a_page_git_lost_the_place_of_keeps_the_version_it_was_noted_with() {
        let mut seen = seen(&[("a.md", noted("a", 1, Some("1")))]);
        seen.moves(&path("a.md"), &path("b.md"));
        seen.sees(&path("b.md"), noted("b", 2, None));
        assert_eq!(seen.of(&path("b.md")), Some(&noted("b", 2, Some("1"))));
        assert_eq!(seen.of(&path("a.md")), None);
    }

    #[test]
    fn a_change_of_one_s_own_is_seen_where_nothing_else_was_new() {
        let own = |named: &BTreeMap<RelPath, usize>, pages: &[(&str, Noted)]| {
            let mut seen = seen(pages);
            let (at, now) = (path("a.md"), noted("A", 3, Some("2")));
            seen.gives(&Own { path: &at, was: digest(b"a"), now, is_added: Some(true), named });
            seen
        };
        let named = BTreeMap::from([(path("a.md"), 3), (path("b.md"), 5), (path("c.md"), 5)]);
        let after = own(
            &named,
            &[
                ("a.md", noted("a", 2, Some("1"))),
                ("b.md", noted("b", 4, None)),
                ("c.md", noted("c", 3, None)),
                ("d.md", noted("d", 1, None)),
            ],
        );
        assert_eq!(after.of(&path("a.md")), Some(&noted("A", 3, Some("2"))));
        assert_eq!(after.of(&path("b.md")).map(|noted| noted.lines), Some(5), "the entry names it too");
        assert_eq!(after.of(&path("c.md")).map(|noted| noted.lines), Some(3), "one line of it was new already");
        assert_eq!(after.of(&path("d.md")).map(|noted| noted.lines), Some(1));
        for new in [noted("older", 2, Some("1")), noted("a", 1, Some("1"))] {
            assert_eq!(own(&named, &[("a.md", new.clone())]).of(&path("a.md")), Some(&new), "it had news");
        }
    }
}
