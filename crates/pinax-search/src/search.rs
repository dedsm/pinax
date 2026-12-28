use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::relpath::RelPath;
use pinax_links::generated::{Catalog, Entry, written};
use pinax_links::graph::Node;
use pinax_links::lint::Named;
use pinax_pages::discover::bucket_of;
use pinax_pages::page::Page;
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Bucket, ShapeTag, is_live_work};
use sha2::{Digest as _, Sha256};

use crate::passages::{Passage, cut};
use crate::ports::{Database, Digest, Kept, Near, Speaks, Weight};
use crate::words::Words;

pub const EACH_GROUP: usize = 10;

pub const AROUND_A_CHANGE: usize = 20;

const PASSAGES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Found,
    Linked,
    Parent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit<'a> {
    pub entry: &'a Entry,
    pub why: Why,
    pub passages: Vec<Passage>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found<'a> {
    pub current: Vec<Hit<'a>>,
    pub records: Vec<Hit<'a>>,
    pub left_out: usize,
}

pub struct Search<'a> {
    pub catalog: &'a Catalog,
    pub nodes: &'a [Node],
    pub database: &'a dyn Database,
    pub words: &'a Words,
    pub is_left_out: &'a dyn Fn(&RelPath) -> bool,
}

type Taken<'a> = (Vec<(&'a Entry, Why)>, BTreeSet<&'a RelPath>);

fn is_a_record(entry: &Entry) -> bool {
    let is_dated = |page: &Page| ShapeTag::Event.on(page) || ShapeTag::Digest.on(page);
    bucket_of(&entry.path) == Some(Bucket::Archive)
        || entry.page.as_ref().is_some_and(|page| is_finished(page) || is_dated(page))
}

fn is_live(entry: &Entry) -> bool {
    entry.page.as_ref().is_some_and(is_live_work)
}

fn most_words(a: Weight, b: Weight) -> Ordering {
    b.words.cmp(&a.words)
}

fn most_said(a: Weight, b: Weight) -> Ordering {
    b.much.total_cmp(&a.much)
}

impl<'a> Search<'a> {
    pub fn find(&self, most: usize) -> Result<Found<'a>, String> {
        let words = self.database.each_once(self.words)?;
        let speaking = self.speaking(&words)?;
        let (records, current): (Vec<&Entry>, Vec<&Entry>) = speaking.into_iter().partition(|entry| is_a_record(entry));
        let (current, passed) = self.first(most, current);
        let (records, passed_too) = self.first(most, records);
        Ok(Found {
            current: self.shown(&words, current)?,
            records: self.shown(&words, records)?,
            left_out: passed.len() + passed_too.len(),
        })
    }

    pub fn around(&self, changed: &RelPath, most: usize) -> Result<Found<'a>, String> {
        let words = self.database.each_once(self.words)?;
        let mut speaking = self.speaking(&words)?;
        speaking.retain(|entry| entry.path != *changed && !is_a_record(entry));
        let (mut taken, mut passed) = self.first(most, speaking);
        for (entry, why) in self.beside(changed) {
            if (self.is_left_out)(&entry.path) {
                passed.insert(&entry.path);
            } else if !taken.iter().any(|(listed, _)| listed.path == entry.path) {
                taken.push((entry, why));
            }
        }
        Ok(Found { current: self.shown(&words, taken)?, records: Vec::new(), left_out: passed.len() })
    }

    fn pages(&self) -> impl Iterator<Item = &'a Entry> + use<'a> {
        let generated = written();
        self.catalog.pages().iter().filter(move |entry| !generated.contains(&entry.path))
    }

    fn speaking(&self, words: &Words) -> Result<Vec<&'a Entry>, String> {
        let pages: BTreeMap<&str, &Entry> = self.pages().map(|entry| (entry.path.as_str(), entry)).collect();
        self.bring_up_to_date(&pages)?;
        let speaking = self.database.speaking(words)?;
        let mut weighed: Vec<(Weight, &Entry)> =
            speaking.iter().filter_map(|Speaks { path, weight }| Some((*weight, *pages.get(path.as_str())?))).collect();
        weighed.sort_by(|&(a, one), &(b, other)| {
            most_words(a, b)
                .then_with(|| is_live(other).cmp(&is_live(one)))
                .then_with(|| most_said(a, b))
                .then_with(|| one.path.cmp(&other.path))
        });
        Ok(weighed.into_iter().map(|(_, entry)| entry).collect())
    }

    fn bring_up_to_date(&self, pages: &BTreeMap<&str, &Entry>) -> Result<(), String> {
        let held = self.database.held()?;
        let changed: Vec<Kept> = pages
            .iter()
            .filter_map(|(path, entry)| {
                let digest: Digest = Sha256::digest(entry.text().as_bytes()).into();
                (held.get(*path) != Some(&digest)).then(|| Kept { path: entry.path.clone(), digest, cut: cut(entry) })
            })
            .collect();
        let gone: Vec<&str> = held.keys().map(String::as_str).filter(|path| !pages.contains_key(path)).collect();
        if changed.is_empty() && gone.is_empty() {
            return Ok(());
        }
        self.database.keep(&changed, &gone)
    }

    fn first(&self, most: usize, order: Vec<&'a Entry>) -> Taken<'a> {
        let mut taken = Vec::new();
        let mut passed = BTreeSet::new();
        for entry in order {
            if taken.len() == most {
                break;
            }
            if (self.is_left_out)(&entry.path) {
                passed.insert(&entry.path);
            } else {
                taken.push((entry, Why::Found));
            }
        }
        (taken, passed)
    }

    fn beside(&self, changed: &RelPath) -> Vec<(&'a Entry, Why)> {
        let index = RefIndex::of(self.nodes);
        let this = self.catalog.pages().iter().find(|entry| entry.path == *changed);
        let parent = this.and_then(|entry| index.parent_of(entry.page.as_ref()?)).map(|(path, _)| path);
        let named = this.map(Named::by);
        let is_named = |entry: &Entry| named.as_ref().is_some_and(|named| named.holds(&entry.path));
        let is_linked = |entry: &Entry| is_named(entry) || Named::by(entry).holds(changed);
        let others = || self.pages().filter(|entry| entry.path != *changed && !is_a_record(entry));
        let mut linked: Vec<&Entry> = others().filter(|e| Some(&e.path) != parent && is_linked(e)).collect();
        linked.sort_by(|a, b| a.path.cmp(&b.path));
        let parent = others().filter(|entry| Some(&entry.path) == parent).map(|entry| (entry, Why::Parent));
        linked.into_iter().map(|entry| (entry, Why::Linked)).chain(parent).collect()
    }

    fn shown(&self, words: &Words, taken: Vec<(&'a Entry, Why)>) -> Result<Vec<Hit<'a>>, String> {
        let hit = |(entry, why): (&'a Entry, Why)| {
            let mut near = self.database.nearest(words, &entry.path)?;
            near.sort_by(|a, b| most_words(a.weight, b.weight).then_with(|| most_said(a.weight, b.weight)));
            let passages = near.into_iter().take(PASSAGES).map(|Near { passage, .. }| passage).collect();
            Ok(Hit { entry, why, passages })
        };
        taken.into_iter().map(hit).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::memory::MemoryDatabase;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn page(at: &str, fields: &str, says: &str) -> Entry {
        Entry::new(path(at), format!("---\ntitle: T\n{fields}\n---\n\n{says}\n"))
    }

    fn asked<T>(pages: &[Entry], database: &MemoryDatabase, ask: impl Fn(&Search<'_>) -> T) -> T {
        let catalog = Catalog::of(pages.to_vec(), &[]);
        let nodes: Vec<Node> = pages.iter().filter_map(|p| Some((p.path.clone(), p.page.clone()?))).collect();
        let words = Words::of("boats tide").expect("words");
        let is_left_out = |path: &RelPath| path.as_str().contains("private");
        ask(&Search { catalog: &catalog, nodes: &nodes, database, words: &words, is_left_out: &is_left_out })
    }

    fn told(hits: &[Hit<'_>]) -> Vec<(String, Why)> {
        hits.iter().map(|hit| (hit.entry.slug().to_owned(), hit.why)).collect()
    }

    fn slugs(hits: &[Hit<'_>]) -> Vec<String> {
        hits.iter().map(|hit| hit.entry.slug().to_owned()).collect()
    }

    #[test]
    fn a_page_with_more_of_the_words_is_first_then_live_work_then_the_one_that_says_them_most() {
        let live = "kind: project\nstatus: active";
        let pages = [
            page("projects/z-live.md", live, "boats"),
            page("projects/a-planned.md", "kind: project\nstatus: planned", "boats, and more is said of them"),
            page("projects/b-planned.md", "kind: project\nstatus: planned", "boats"),
            page("resources/both.md", "kind: resource\nstatus: active", &format!("boats tide{}", " so on".repeat(99))),
            page("projects/over.md", "kind: project\nstatus: done", "boats tide"),
            page("mocs/people.md", "kind: moc", "boats tide"),
        ];
        asked(&pages, &MemoryDatabase::default(), |search| {
            let found = search.find(10).expect("found");
            assert_eq!(slugs(&found.current), ["both", "z-live", "b-planned", "a-planned"]);
            assert_eq!(slugs(&found.records), ["over"]);
        });
    }

    #[test]
    fn the_three_passages_with_most_of_the_words_are_shown_then_those_that_say_them_in_the_fewest() {
        let says = "boats and so on\n\nboats\n\nno word\n\nthe tide, and the boats\n\nboats";
        asked(&[page("projects/a.md", "", says)], &MemoryDatabase::default(), |search| {
            let found = search.find(1).expect("found");
            let lines: Vec<usize> = found.current[0].passages.iter().map(|passage| passage.line).collect();
            assert_eq!(lines, [12, 8, 14]);
        });
    }

    #[test]
    fn a_word_asked_in_two_forms_counts_once_for_a_page_and_for_a_passage() {
        let pages = [
            page("projects/a.md", "kind: project\nstatus: active", "boat boats"),
            page(
                "resources/b.md",
                "",
                "the tide goes out, and the wind with it\n\nboats and boat\n\ntide and the wind",
            ),
        ];
        let asked_in_forms = Words::of("boat boats tide wind").expect("words");
        asked(&pages, &MemoryDatabase::default(), |search| {
            let found = Search { words: &asked_in_forms, ..*search }.find(9).expect("found");
            assert_eq!(slugs(&found.current), ["b", "a"]);
            let lines: Vec<usize> = found.current[0].passages.iter().map(|passage| passage.line).collect();
            assert_eq!(lines, [10, 6, 8]);
        });
    }

    #[test]
    fn a_private_page_met_on_the_way_is_counted_once_and_takes_no_place() {
        let live = "kind: project\nstatus: active";
        let mut pages = vec![
            page("projects/changed.md", "parent: \"[[up]]\"", "[[private-b]] and [[down]]"),
            page("projects/a.md", live, "boats"),
            page("projects/private-b.md", live, "boats"),
            page("projects/c.md", live, "boats"),
            page("projects/private-d.md", live, "boats"),
            page("resources/down.md", "status: active", "no word of it"),
            page("areas/up.md", "status: active", "[[changed]]"),
        ];
        asked(&pages, &MemoryDatabase::default(), |search| {
            let around = search.around(&path("projects/changed.md"), 2).expect("found");
            let want = [("a", Why::Found), ("c", Why::Found), ("down", Why::Linked), ("up", Why::Parent)];
            assert_eq!(told(&around.current), want.map(|(slug, why)| (slug.to_owned(), why)));
            assert_eq!(around.left_out, 1);
        });
        pages.truncate(1);
        asked(&pages, &MemoryDatabase::default(), |search| {
            assert_eq!(search.around(&path("projects/changed.md"), 2), Ok(Found::default()));
        });
    }

    #[test]
    fn only_what_changed_since_the_last_search_is_handed_to_the_database() {
        let database = MemoryDatabase::default();
        let mut pages = vec![page("projects/a.md", "", "boats"), page("projects/b.md", "", "tides")];
        let find = |pages: &[Entry]| asked(pages, &database, |search| slugs(&search.find(9).expect("found").current));
        assert_eq!(find(&pages), ["a", "b"]);
        assert_eq!(find(&pages), ["a", "b"]);
        pages[1] = page("projects/b.md", "", "nothing");
        assert_eq!(find(&pages), ["a"]);
        pages.remove(0);
        assert_eq!(find(&pages), Vec::<String>::new());
        let read: Vec<Vec<String>> = database.read.borrow().clone();
        assert_eq!(read, [vec!["projects/a.md", "projects/b.md"], vec!["projects/b.md"], vec![]]);
        assert_eq!(database.held.borrow().keys().collect::<Vec<_>>(), ["projects/b.md"]);
    }
}
