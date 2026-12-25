use std::collections::BTreeMap;

use pinax_kernel::relpath::RelPath;
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};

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
}

/// What changed in the store since the browser last heard, by name alone: every page that did, `at` the time to ask
/// from next, and whether the store is followed: when it is not, nothing is ever told, and an answer says only that the
/// run goes on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Changes {
    pub at: u64,
    pub followed: bool,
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

impl News {
    pub fn from(read: Reading) -> News {
        News { at: 0, followed: true, read, last: BTreeMap::new() }
    }

    pub fn of_none_followed() -> News {
        News { followed: false, ..News::from(Reading::default()) }
    }

    pub(crate) fn is_followed(&self) -> bool {
        self.followed
    }

    pub(crate) fn now(&self) -> u64 {
        self.at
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
        Some(Changes { at: self.at, followed: self.followed, pages: pages.collect() })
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

    #[test]
    fn a_change_of_what_is_no_page_is_told_with_no_name() {
        let mut news = News::from(reading(&[], "a"));
        news.hears(reading(&[], "b"));
        assert_eq!(told(news.since(Some(0))), Some((1, vec![])));
    }
}
