use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::clock::Clock;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_pages::frontmatter::without_upkeep;

use crate::clock::is_page_path;
use crate::ports::{BlobId, Change, ChangeKind, History, HistoryError, Landed, Landings};
use crate::renames::{Gone, Moves, Present, moved_in};
use crate::substance::decode;

pub struct Asked<'a> {
    pub day: Date,
    pub pages: &'a [&'a RelPath],
    pub is_there: &'a dyn Fn(&RelPath) -> bool,
    pub text: &'a dyn Fn(&RelPath) -> Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stood {
    NotReached,
    Reached(BTreeMap<RelPath, Vec<u8>>),
}

type At = BTreeMap<RelPath, BlobId>;

fn last<'c>(newest_first: impl Iterator<Item = &'c Landed>) -> At {
    let mut last: BTreeMap<&RelPath, &Change> = BTreeMap::new();
    for change in newest_first.flat_map(|landed| &landed.changes) {
        last.entry(&change.path).or_insert(change);
    }
    let there = last.into_iter().filter(|(_, change)| change.kind != ChangeKind::Deleted);
    there.filter_map(|(path, change)| Some((path.clone(), change.new.clone()?))).collect()
}

// D-088
pub fn stood(history: &(impl History + Landings), clock: &dyn Clock, asked: &Asked<'_>) -> Result<Stood, HistoryError> {
    let is_by_then = |landed: &&Landed| clock.local_of(landed.author).is_some_and(|at| at.date() <= asked.day);
    let paths: Vec<&str> = asked.pages.iter().map(|path| path.as_str()).collect();
    if paths.is_empty() {
        return Ok(Stood::Reached(BTreeMap::new()));
    }
    let mut stood = last(history.landed(&paths)?.iter().filter(is_by_then));
    let new: BTreeSet<&RelPath> = asked.pages.iter().copied().filter(|path| !stood.contains_key(*path)).collect();
    if new.is_empty() {
        return Ok(Stood::Reached(read(history, stood)?));
    }
    let commits = history.landed(&[])?;
    if !commits.iter().any(|landed| is_by_then(&landed)) {
        return Ok(Stood::NotReached);
    }
    let gone = last(commits.iter().filter(is_by_then));
    let gone = gone.into_iter().filter(|(path, _)| is_page_path(path) && !(asked.is_there)(path));
    let gone: At = gone.collect();
    stood.extend(gone.clone());
    let mut texts = read(history, stood)?;
    let gone = gone.into_keys().filter_map(|path| {
        let digest = without_upkeep(&decode(texts.get(&path)?));
        Some(Gone { path, digest, is_committed: true })
    });
    let gone: Vec<Gone> = gone.collect();
    let heads = last(commits.iter());
    let present = Present {
        new: new.iter().filter_map(|path| Some(((*path).clone(), without_upkeep(&(asked.text)(path)?)))).collect(),
        is_there: asked.is_there,
        is_at_head: &|path| heads.contains_key(path),
    };
    let Moves { pairs, .. } = moved_in(&commits, &mut *history.one_by_one(), &gone, present);
    for (was, now) in pairs {
        if let Some(text) = texts.remove(&was) {
            texts.insert(now, text);
        }
    }
    texts.retain(|path, _| asked.pages.contains(&path));
    Ok(Stood::Reached(texts))
}

fn read(history: &impl History, stood: At) -> Result<BTreeMap<RelPath, Vec<u8>>, HistoryError> {
    let wanted: Vec<(BlobId, RelPath)> = stood.into_iter().map(|(path, id)| (id, path)).collect();
    let texts = history.blobs(&wanted, None)?;
    Ok(wanted.into_iter().filter_map(|(id, path)| Some((path, texts.get(&id)?.clone()))).collect())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use pinax_kernel::clock::StoppedClock;

    use super::*;
    use crate::ports::{Commit, OneByOne, Overrun, Repository};

    type Step = (&'static str, ChangeKind, char);

    struct Told(Vec<(i64, Vec<Step>)>);

    fn text(id: &BlobId) -> Vec<u8> {
        format!("---\ntitle: P\nupdated: 2026-01-01\n---\n\n{}\n", id.0).into_bytes()
    }

    impl Landings for Told {
        fn landed(&self, paths: &[&str]) -> Result<Vec<Landed>, HistoryError> {
            let is_asked = |(at, ..): &&Step| paths.is_empty() || paths.contains(at);
            let change = |(at, kind, of): &Step| {
                let (blob, is_gone) = (Some(BlobId(of.to_string())), *kind == ChangeKind::Deleted);
                let (old, new) = if is_gone { (blob, None) } else { (None, blob) };
                Change { path: path(at), old, new, kind: *kind }
            };
            let landed = |(day, steps): &(i64, Vec<Step>)| Landed {
                author: day * 86_400,
                changes: steps.iter().filter(is_asked).map(change).collect(),
            };
            Ok(self.0.iter().map(landed).filter(|landed| !landed.changes.is_empty()).collect())
        }

        fn one_by_one(&self) -> Box<dyn OneByOne + '_> {
            Box::new(Texts)
        }
    }

    struct Texts;

    impl OneByOne for Texts {
        fn read(&mut self, id: &BlobId, _: &RelPath) -> Option<Vec<u8>> {
            Some(text(id))
        }
    }

    impl History for Told {
        fn repository(&self, _: Option<Duration>) -> Result<Repository, Overrun> {
            Err(Overrun)
        }

        fn commits(&self, _: &[&str], _: Option<Duration>) -> Result<Vec<Commit>, HistoryError> {
            Ok(Vec::new())
        }

        fn descended(&self, _: &str, _: &[&str], _: Option<Duration>) -> Result<Option<Vec<Commit>>, HistoryError> {
            Ok(None)
        }

        fn blobs(
            &self,
            wanted: &[(BlobId, RelPath)],
            _: Option<Duration>,
        ) -> Result<BTreeMap<BlobId, Vec<u8>>, HistoryError> {
            Ok(wanted.iter().map(|(id, _)| (id.clone(), text(id))).collect())
        }

        fn uncommitted(&self, _: &[&str], _: Option<Duration>) -> Result<Vec<Change>, HistoryError> {
            Ok(Vec::new())
        }

        fn working(&self, _: &RelPath) -> Option<Vec<u8>> {
            None
        }
    }

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a store path")
    }

    #[test]
    fn the_page_of_a_day_is_its_last_version_by_then_wherever_it_was() {
        use ChangeKind::{Added, Deleted, Modified};
        const A: &str = "projects/a.md";
        const B: &str = "archive/a.md";
        let stands = |of: Option<char>| match of {
            Some(of) => Stood::Reached(BTreeMap::from([(path(A), text(&BlobId(of.to_string())))])),
            None => Stood::Reached(BTreeMap::new()),
        };
        let cases = [
            (
                "changed that day and after",
                vec![(5, vec![(A, Modified, 'c')]), (3, vec![(A, Modified, 'b')])],
                stands(Some('b')),
            ),
            ("made since", vec![(4, vec![(A, Added, 'a')]), (1, vec![("log.md", Added, 'l')])], stands(None)),
            (
                "moved since",
                vec![(4, vec![(B, Deleted, 'a'), (A, Added, 'a')]), (1, vec![(B, Added, 'a')])],
                stands(Some('a')),
            ),
            (
                "removed by then, and made again",
                vec![(4, vec![(A, Added, 'b')]), (2, vec![(A, Deleted, 'a')])],
                stands(None),
            ),
            ("the history begins later", vec![(4, vec![(A, Added, 'a')])], Stood::NotReached),
        ];
        let clock = StoppedClock::on("1970-01-09", 9);
        for (name, history, want) in cases {
            let asked = Asked {
                day: "1970-01-04".parse().expect("a date"),
                pages: &[&path(A)],
                is_there: &|at| at.as_str() == A,
                text: &|_| Some(String::from_utf8(text(&BlobId("a".to_owned()))).expect("a text")),
            };
            assert_eq!(stood(&Told(history), &clock, &asked), Ok(want), "{name}");
        }
    }
}
