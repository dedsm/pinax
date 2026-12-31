use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::relpath::RelPath;
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::shared::curtain::{Shareable, shareable};

type Bytes = [u8; 32];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pages: BTreeMap<RelPath, Bytes>,
    rest: BTreeMap<RelPath, Option<Bytes>>,
    seen: Option<String>,
    commit: Option<String>,
}

impl Reading {
    pub fn of(seen: Option<String>, commit: Option<String>) -> Reading {
        Reading { seen, commit, ..Reading::default() }
    }

    pub fn page(&mut self, path: RelPath, bytes: &[u8]) {
        self.pages.insert(path, Sha256::digest(bytes).into());
    }

    pub fn file(&mut self, path: RelPath, bytes: Option<&[u8]>) {
        self.rest.insert(path, bytes.map(|bytes| Sha256::digest(bytes).into()));
    }

    fn paths(&self) -> impl Iterator<Item = &RelPath> {
        self.pages.keys().chain(self.rest.keys())
    }

    fn of_the_file(&self, path: &RelPath) -> Option<Option<Bytes>> {
        self.pages.get(path).copied().map(Some).or_else(|| self.rest.get(path).copied())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wrote(BTreeMap<RelPath, (Option<Bytes>, Option<Bytes>)>);

impl Wrote {
    pub fn puts(&mut self, path: &RelPath, was: Option<&[u8]>, now: Option<&[u8]>) {
        let digest = |bytes: Option<&[u8]>| bytes.map(|bytes| Sha256::digest(bytes).into());
        self.0.entry(path.clone()).or_insert_with(|| (digest(was), None)).1 = digest(now);
    }

    fn is_all_that_differs(&self, was: &Reading, now: &Reading) -> bool {
        let paths: BTreeSet<&RelPath> = [was, now].into_iter().flat_map(Reading::paths).collect();
        let is_own = |path: &RelPath| {
            let (was, now) = (was.of_the_file(path), now.of_the_file(path));
            was == now || self.0.get(path).is_some_and(|wrote| *wrote == (was.flatten(), now.flatten()))
        };
        paths.into_iter().all(is_own) && (was.commit == now.commit || !self.0.is_empty())
    }
}

/// How far the count `Changes` is told by went with what the browser itself asked for: it stood at `from`, and at `to`
/// once that was done, the same when nothing of the store changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OwnStep {
    pub from: u64,
    pub to: u64,
}

/// What changed in the store since the browser last heard, by name alone: every page that did, or none while the store
/// is locked, `at` the time to ask from next, whether what is private is `hidden`, and whether the store is followed: when it
/// is not, nothing is ever told, and an answer says only that the run goes on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Changes {
    pub at: u64,
    pub followed: bool,
    pub hidden: bool,
    pub pages: Vec<PageChanged>,
}

/// A page that changed, or is gone, and when it last did, in the count `Changes` is told by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PageChanged {
    pub path: String,
    pub gone: bool,
    pub at: u64,
}

pub struct News {
    at: u64,
    followed: bool,
    read: Reading,
    last: BTreeMap<RelPath, u64>,
}

shareable! {
    Changes => true,
}

impl News {
    pub fn from(read: Reading) -> News {
        News { at: 0, followed: true, read, last: BTreeMap::new() }
    }

    pub fn of_none_followed() -> News {
        News { followed: false, ..News::from(Reading::default()) }
    }

    pub fn after(self, before: &News) -> News {
        News { at: before.at + 1, ..self }
    }

    pub(crate) fn is_followed(&self) -> bool {
        self.followed
    }

    pub(crate) fn now(&self) -> u64 {
        self.at
    }

    pub(crate) fn makes(&mut self, read: Reading, wrote: &Wrote) -> Option<OwnStep> {
        let is_own = wrote.is_all_that_differs(&self.read, &read);
        let from = self.at;
        self.hears(read);
        is_own.then_some(OwnStep { from, to: self.at })
    }

    pub(crate) fn turns(&mut self) {
        self.at += 1;
    }

    pub(crate) fn hears(&mut self, read: Reading) {
        if read == self.read {
            return;
        }
        self.at += 1;
        let was = std::mem::replace(&mut self.read, read);
        let differs = |path: &&RelPath| was.pages.get(*path) != self.read.pages.get(*path);
        for path in was.pages.keys().chain(self.read.pages.keys()).filter(differs) {
            self.last.insert(path.clone(), self.at);
        }
    }

    pub(crate) fn since(&self, heard: Option<u64>) -> Option<Changes> {
        let from = heard.unwrap_or(self.at);
        if heard == Some(self.at) {
            return None;
        }
        let pages = self.last.iter().filter(|(_, at)| **at > from).map(|(path, at)| PageChanged {
            path: path.to_string(),
            gone: !self.read.pages.contains_key(path),
            at: *at,
        });
        Some(Changes { at: self.at, followed: self.followed, hidden: false, pages: pages.collect() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(pages: &[(&str, &str)], config: &str) -> Reading {
        let path = |text: &str| RelPath::new(text).expect("a path");
        let mut read = Reading::default();
        for (page, text) in pages {
            read.page(path(page), text.as_bytes());
        }
        read.file(path("pinax.toml"), Some(config.as_bytes()));
        read
    }

    fn told(changes: Option<Changes>) -> Option<(u64, Vec<(String, bool)>)> {
        changes.map(|told| (told.at, told.pages.into_iter().map(|page| (page.path, page.gone)).collect()))
    }

    #[test]
    fn what_changed_since_is_told_by_name_each_page_once_and_the_same_bytes_are_nothing() {
        let mut news = News::from(reading(&[("projects/a.md", "a"), ("projects/b.md", "b")], ""));
        assert_eq!(told(news.since(None)), Some((0, vec![])));
        assert_eq!(told(news.since(Some(0))), None);
        news.hears(reading(&[("projects/a.md", "a"), ("projects/b.md", "b")], ""));
        assert_eq!(told(news.since(Some(0))), None);
        news.hears(reading(&[("projects/a.md", "A"), ("projects/c.md", "c")], ""));
        news.hears(reading(&[("projects/a.md", "AA"), ("projects/c.md", "c")], ""));
        let page = |path: &str, gone| (path.to_owned(), gone);
        let since_0 = vec![page("projects/a.md", false), page("projects/b.md", true), page("projects/c.md", false)];
        assert_eq!(told(news.since(Some(0))), Some((2, since_0)));
        assert_eq!(told(news.since(Some(1))), Some((2, vec![page("projects/a.md", false)])));
        assert_eq!(told(news.since(Some(2))), None);
    }

    const ONE: OwnStep = OwnStep { from: 0, to: 1 };

    #[test]
    fn a_change_is_the_app_s_own_only_when_it_wrote_all_that_differs() {
        let read = |a: &str, b: &str| reading(&[("projects/a.md", a), ("projects/b.md", b)], "");
        let wrote = |was: &str, now: &str| {
            let mut wrote = Wrote::default();
            wrote.puts(&RelPath::new("projects/a.md").expect("a path"), Some(was.as_bytes()), Some(now.as_bytes()));
            wrote
        };
        let made = |now: Reading, wrote: &Wrote| News::from(read("a", "b")).makes(now, wrote);
        assert_eq!(made(read("A", "b"), &wrote("a", "A")), Some(ONE));
        assert_eq!(
            made(read("a", "b"), &Wrote::default()),
            Some(OwnStep { from: 0, to: 0 }),
            "nothing of the store changed"
        );
        assert_eq!(made(read("A", "B"), &wrote("a", "A")), None, "another page changed too");
        assert_eq!(made(read("A!", "b"), &wrote("a", "A")), None, "written on once the app had written");
        assert_eq!(made(read("A", "b"), &wrote("a!", "A")), None, "written on before the app wrote");
        assert_eq!(made(read("a!", "b"), &Wrote::default()), None);
        let mut news = News::from(read("a", "b"));
        news.hears(read("a", "B"));
        let after_another_s = news.makes(read("a", "B"), &Wrote::default());
        assert_eq!(after_another_s, Some(OwnStep { from: 1, to: 1 }), "a step of another's is not in it");
        let with_a_picture = || {
            let mut read = read("A", "b");
            read.file(RelPath::new("raw/a.png").expect("a path"), None);
            read
        };
        assert_eq!(made(with_a_picture(), &wrote("a", "A")), None, "a file there now that is no text");
        let at = |commit: &str| Reading { commit: Some(commit.to_owned()), ..read("A", "b") };
        assert_eq!(made(at("c"), &wrote("a", "A")), Some(ONE), "the commit of what it wrote");
        assert_eq!(News::from(at("c")).makes(at("d"), &Wrote::default()), None, "a commit another made");
        let mut twice = wrote("a", "part");
        twice.puts(&RelPath::new("projects/a.md").expect("a path"), Some(b"part"), Some(b"A"));
        assert_eq!(made(read("A", "b"), &twice), Some(ONE));
    }

    #[test]
    fn a_change_of_what_is_no_page_is_told_with_no_name() {
        let mut news = News::from(reading(&[], "a"));
        news.hears(reading(&[], "b"));
        assert_eq!(told(news.since(Some(0))), Some((1, vec![])));
    }
}
