use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::relpath::RelPath;
use pinax_links::generated::{Catalog, Entry, written};
use pinax_links::graph::Node;
use pinax_links::lint::Named;
use pinax_pages::query::is_a_record;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::is_live_work;
use sha2::{Digest as _, Sha256};

use crate::passages::{Passage, cut};
use crate::ports::{Database, Digest, Kept, Near, Speaks, Weight};
use crate::words::Words;

pub const CURRENT: usize = 10;

pub const RECORDS: usize = 5;

pub const SOURCES: usize = 5;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source<'a> {
    pub path: &'a RelPath,
    pub passages: Vec<Passage>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found<'a> {
    pub current: Vec<Hit<'a>>,
    pub records: Vec<Hit<'a>>,
    pub sources: Vec<Source<'a>>,
    pub left_out: usize,
}

pub struct Search<'a> {
    pub catalog: &'a Catalog,
    pub nodes: &'a [Node],
    pub database: &'a dyn Database,
    pub words: &'a Words,
    pub is_left_out: &'a dyn Fn(&RelPath) -> bool,
}

type Taken<'a> = (Vec<&'a Entry>, BTreeSet<&'a RelPath>);

fn is_over(entry: &Entry) -> bool {
    is_a_record(&entry.path, entry.page.as_ref())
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

fn found(taken: Vec<&Entry>) -> Vec<(&Entry, Why)> {
    taken.into_iter().map(|entry| (entry, Why::Found)).collect()
}

fn speaking<'a>(
    database: &dyn Database,
    searched: impl Iterator<Item = &'a Entry>,
    words: &Words,
) -> Result<Vec<&'a Entry>, String> {
    let searched: BTreeMap<&str, &Entry> = searched.map(|entry| (entry.path.as_str(), entry)).collect();
    bring_up_to_date(database, &searched)?;
    let speaking = database.speaking(words)?;
    let mut weighed: Vec<(Weight, &Entry)> =
        speaking.iter().filter_map(|Speaks { path, weight }| Some((*weight, *searched.get(path.as_str())?))).collect();
    weighed.sort_by(|&(a, one), &(b, other)| {
        most_words(a, b)
            .then_with(|| is_live(other).cmp(&is_live(one)))
            .then_with(|| most_said(a, b))
            .then_with(|| one.path.cmp(&other.path))
    });
    Ok(weighed.into_iter().map(|(_, entry)| entry).collect())
}

fn bring_up_to_date(database: &dyn Database, searched: &BTreeMap<&str, &Entry>) -> Result<(), String> {
    let held = database.held()?;
    let changed: Vec<Kept> = searched
        .iter()
        .filter_map(|(path, entry)| {
            let digest: Digest = Sha256::digest(entry.text().as_bytes()).into();
            (held.get(*path) != Some(&digest)).then(|| Kept { path: entry.path.clone(), digest, cut: cut(entry) })
        })
        .collect();
    let gone: Vec<&str> = held.keys().map(String::as_str).filter(|path| !searched.contains_key(path)).collect();
    if changed.is_empty() && gone.is_empty() {
        return Ok(());
    }
    database.keep(&changed, &gone)
}

fn nearest(database: &dyn Database, words: &Words, path: &RelPath) -> Result<Vec<Passage>, String> {
    let mut near = database.nearest(words, path)?;
    near.sort_by(|a, b| most_words(a.weight, b.weight).then_with(|| most_said(a.weight, b.weight)));
    Ok(near.into_iter().take(PASSAGES).map(|Near { passage, .. }| passage).collect())
}

impl<'a> Search<'a> {
    pub fn find(&self, sources: &'a [Entry], kept: &dyn Database, most: Option<usize>) -> Result<Found<'a>, String> {
        let words = self.database.each_once(self.words)?;
        let pages = speaking(self.database, self.pages(), &words)?;
        let (records, current): (Vec<&Entry>, Vec<&Entry>) = pages.into_iter().partition(|entry| is_over(entry));
        let (current, passed) = self.first(most.unwrap_or(CURRENT), current);
        let (records, passed_too) = self.first(most.unwrap_or(RECORDS), records);
        let files = speaking(kept, sources.iter(), &words)?;
        let (files, not_shown) = self.first(most.unwrap_or(SOURCES), files);
        let source = |file: &'a Entry| Ok(Source { path: &file.path, passages: nearest(kept, &words, &file.path)? });
        Ok(Found {
            current: self.shown(&words, found(current))?,
            records: self.shown(&words, found(records))?,
            sources: files.into_iter().map(source).collect::<Result<_, String>>()?,
            left_out: passed.len() + passed_too.len() + not_shown.len(),
        })
    }

    pub fn around(&self, changed: &RelPath, most: usize) -> Result<Found<'a>, String> {
        let words = self.database.each_once(self.words)?;
        let mut pages = speaking(self.database, self.pages(), &words)?;
        pages.retain(|entry| entry.path != *changed && !is_over(entry));
        let (taken, mut passed) = self.first(most, pages);
        let mut taken = found(taken);
        for (entry, why) in self.beside(changed) {
            if (self.is_left_out)(&entry.path) {
                passed.insert(&entry.path);
            } else if !taken.iter().any(|(listed, _)| listed.path == entry.path) {
                taken.push((entry, why));
            }
        }
        Ok(Found { current: self.shown(&words, taken)?, left_out: passed.len(), ..Found::default() })
    }

    fn pages(&self) -> impl Iterator<Item = &'a Entry> + use<'a> {
        let generated = written();
        self.catalog.pages().iter().filter(move |entry| !generated.contains(&entry.path))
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
                taken.push(entry);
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
        let others = || self.pages().filter(|entry| entry.path != *changed && !is_over(entry));
        let mut linked: Vec<&Entry> = others().filter(|e| Some(&e.path) != parent && is_linked(e)).collect();
        linked.sort_by(|a, b| a.path.cmp(&b.path));
        let parent = others().filter(|entry| Some(&entry.path) == parent).map(|entry| (entry, Why::Parent));
        linked.into_iter().map(|entry| (entry, Why::Linked)).chain(parent).collect()
    }

    fn shown(&self, words: &Words, taken: Vec<(&'a Entry, Why)>) -> Result<Vec<Hit<'a>>, String> {
        let hit = |(entry, why): (&'a Entry, Why)| {
            Ok(Hit { entry, why, passages: nearest(self.database, words, &entry.path)? })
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

    fn find<'a>(search: &Search<'a>, most: usize) -> Found<'a> {
        search.find(&[], &MemoryDatabase::default(), Some(most)).expect("found")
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
            let found = find(search, 10);
            assert_eq!(slugs(&found.current), ["both", "z-live", "b-planned", "a-planned"]);
            assert_eq!(slugs(&found.records), ["over"]);
        });
    }

    #[test]
    fn the_three_passages_with_most_of_the_words_are_shown_then_those_that_say_them_in_the_fewest() {
        let says = "boats and so on\n\nboats\n\nno word\n\nthe tide, and the boats\n\nboats";
        asked(&[page("projects/a.md", "", says)], &MemoryDatabase::default(), |search| {
            let found = find(search, 1);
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
            let found = find(&Search { words: &asked_in_forms, ..*search }, 9);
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
        let current = |pages: &[Entry]| asked(pages, &database, |search| slugs(&find(search, 9).current));
        assert_eq!(current(&pages), ["a", "b"]);
        assert_eq!(current(&pages), ["a", "b"]);
        pages[1] = page("projects/b.md", "", "nothing");
        assert_eq!(current(&pages), ["a"]);
        pages.remove(0);
        assert_eq!(current(&pages), Vec::<String>::new());
        let read: Vec<Vec<String>> = database.read.borrow().clone();
        assert_eq!(read, [vec!["projects/a.md", "projects/b.md"], vec!["projects/b.md"], vec![]]);
        assert_eq!(database.held.borrow().keys().collect::<Vec<_>>(), ["projects/b.md"]);
    }

    #[test]
    fn a_file_is_weighed_among_the_files_alone_and_one_left_out_is_counted_and_takes_no_place() {
        let files = [
            Entry::new(path("log.md"), "- the boats\n- the tide\n".to_owned()),
            Entry::new(path("raw/private.md"), "boats tide".to_owned()),
            Entry::new(path("raw/z.md"), "no word of it".to_owned()),
            Entry::new(path("raw/a.md"), "boats".to_owned()),
        ];
        let kept = MemoryDatabase::default();
        let pages = [page("projects/a.md", "kind: project\nstatus: active", "boats")];
        let database = MemoryDatabase::default();
        asked(&pages, &database, |search| {
            let found = search.find(&files, &kept, None).expect("found");
            let told: Vec<_> = found.sources.iter().map(|s| (s.path.as_str(), s.passages.len())).collect();
            assert_eq!((told, found.left_out), (vec![("log.md", 2), ("raw/a.md", 1)], 1));
            let one = search.find(&files, &kept, Some(1)).expect("found");
            assert_eq!((one.current.len(), one.sources.len(), one.left_out), (1, 1, 1));
        });
        assert_eq!((database.held.borrow().len(), kept.held.borrow().len()), (1, 4));
    }
}
