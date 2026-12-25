use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::difflib::ratio_of;
use pinax_kernel::relpath::RelPath;

use crate::clock::{is_page_path, page_buckets};
use crate::ports::{BlobId, Change, ChangeKind, Landed, Landings, OneByOne};
use crate::substance::decode;

const SIMILAR: f32 = 0.5;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    pub pairs: Vec<(RelPath, RelPath)>,
    pub left: Vec<RelPath>,
}

type Texts = [(RelPath, Vec<u8>)];

pub fn moved_since(history: &dyn Landings, gone: &Texts, new: &Texts, stands: &dyn Fn(&RelPath) -> bool) -> Moves {
    if gone.is_empty() {
        return Moves::default();
    }
    let Ok(commits) = history.landed(&page_buckets()) else {
        return Moves { pairs: moved(gone, new), left: Vec::new() };
    };
    let mut texts = history.one_by_one().ok();
    let last = |path: &RelPath| {
        let of_it = |(nth, commit): (usize, &'_ Landed)| {
            commit.changes.iter().find(|change| change.path == *path).map(|change| (nth, change.clone()))
        };
        commits.iter().enumerate().find_map(of_it)
    };
    let mut removed: BTreeMap<usize, Vec<&RelPath>> = BTreeMap::new();
    let (mut at, mut left): (BTreeMap<RelPath, RelPath>, Vec<RelPath>) = (BTreeMap::new(), Vec::new());
    let (mut taken, mut never) = (Vec::new(), Vec::new());
    for (path, text) in gone {
        match last(path) {
            None => never.push((path.clone(), text.clone())),
            Some((nth, change)) if change.kind == ChangeKind::Deleted => removed.entry(nth).or_default().push(path),
            Some(_) => taken.push((path.clone(), text.clone())),
        }
    }
    let oldest = removed.keys().next_back().map_or(0, |nth| nth + 1);
    for (nth, commit) in commits.iter().enumerate().take(oldest).rev() {
        at.extend(removed.remove(&nth).into_iter().flatten().map(|path| (path.clone(), path.clone())));
        let is_deleted = |change: &&Change| change.kind == ChangeKind::Deleted;
        let deleted = commit.changes.iter().filter(is_deleted);
        let leaving: Vec<(&RelPath, RelPath)> =
            deleted.filter_map(|change| Some((&change.path, at.remove(&change.path)?))).collect();
        if leaving.is_empty() {
            continue;
        }
        let moves = moved_in(commit, texts.as_deref_mut());
        for (from, page) in leaving {
            match moves.iter().find(|(was, _)| was == from) {
                Some((_, to)) => drop(at.insert(to.clone(), page)),
                None => left.push(page),
            }
        }
    }
    let mut pairs = Vec::new();
    for (path, page) in at {
        if new.iter().any(|(at, _)| *at == path) {
            pairs.push((page, path));
        } else if stands(&path) || taken.iter().any(|(at, _)| *at == path) {
            left.push(page);
        } else {
            let id = last(&path).and_then(|(_, change)| change.new);
            let text = id.zip(texts.as_mut()).and_then(|(id, texts)| texts.read(&id, &path));
            taken.extend(text.map(|text| (page, text)));
        }
    }
    let unpaired = |pairs: &[(RelPath, RelPath)], is: &dyn Fn(&RelPath) -> bool| -> Vec<(RelPath, Vec<u8>)> {
        let is_free = |path: &RelPath| is(path) && pairs.iter().all(|(_, to)| to != path);
        new.iter().filter(|(path, _)| is_free(path)).cloned().collect()
    };
    let is_uncommitted = |path: &RelPath| last(path).is_none_or(|(_, change)| change.kind == ChangeKind::Deleted);
    pairs.extend(moved(&taken, &unpaired(&pairs, &is_uncommitted)));
    let of_the_never = moved(&never, &unpaired(&pairs, &|_| true));
    left.extend(
        never.into_iter().map(|(path, _)| path).filter(|path| of_the_never.iter().all(|(from, _)| from != path)),
    );
    pairs.extend(of_the_never);
    Moves { pairs, left }
}

fn moved_in(commit: &Landed, mut texts: Option<&mut (dyn OneByOne + '_)>) -> Vec<(RelPath, RelPath)> {
    let of = |kind: ChangeKind, id: fn(&Change) -> &Option<BlobId>| -> Vec<(RelPath, BlobId)> {
        let changes = commit.changes.iter().filter(|change| change.kind == kind && is_page_path(&change.path));
        changes.filter_map(|change| Some((change.path.clone(), id(change).clone()?))).collect()
    };
    let (dels, adds) = (of(ChangeKind::Deleted, |change| &change.old), of(ChangeKind::Added, |change| &change.new));
    if adds.is_empty() {
        return Vec::new();
    }
    let mut read = |(path, id): &(RelPath, BlobId)| Some((id.clone(), texts.as_mut()?.read(id, path)?));
    let read: BTreeMap<BlobId, Vec<u8>> = dels.iter().chain(&adds).filter_map(&mut read).collect();
    let told = |of: &[(RelPath, BlobId)], others: &[(RelPath, BlobId)]| -> Vec<(RelPath, BlobId)> {
        let is_told = |id: &BlobId| read.contains_key(id) || others.iter().any(|(_, other)| other == id);
        of.iter().filter(|(_, id)| is_told(id)).cloned().collect()
    };
    pair(&told(&dels, &adds), &told(&adds, &dels), &read)
}

fn moved(gone: &[(RelPath, Vec<u8>)], new: &[(RelPath, Vec<u8>)]) -> Vec<(RelPath, RelPath)> {
    let texts: BTreeMap<&[u8], BlobId> =
        gone.iter().chain(new).enumerate().map(|(nth, (_, text))| (text.as_slice(), BlobId(nth.to_string()))).collect();
    let named = |pages: &[(RelPath, Vec<u8>)]| -> Vec<(RelPath, BlobId)> {
        pages.iter().map(|(path, text)| (path.clone(), texts[text.as_slice()].clone())).collect()
    };
    let read = texts.iter().map(|(text, id)| (id.clone(), text.to_vec())).collect();
    pair(&named(gone), &named(new), &read)
}

// D-031
pub(crate) fn pair(
    dels: &[(RelPath, BlobId)],
    adds: &[(RelPath, BlobId)],
    texts: &BTreeMap<BlobId, Vec<u8>>,
) -> Vec<(RelPath, RelPath)> {
    let (mut dels, mut adds) = (dels.to_vec(), adds.to_vec());
    dels.sort();
    adds.sort();
    let (mut used_d, mut used_a): (BTreeSet<&RelPath>, BTreeSet<&RelPath>) = (BTreeSet::new(), BTreeSet::new());
    let mut pairs = Vec::new();
    let mut by_id: BTreeMap<&BlobId, Vec<&RelPath>> = BTreeMap::new();
    for (path, id) in &dels {
        by_id.entry(id).or_default().push(path);
    }
    for (apath, aid) in &adds {
        if let Some(dpath) = by_id.get(aid).and_then(|found| found.iter().find(|d| !used_d.contains(*d))) {
            used_d.insert(dpath);
            used_a.insert(apath);
            pairs.push(((*dpath).clone(), apath.clone()));
        }
    }
    let rest_d: Vec<&(RelPath, BlobId)> = dels.iter().filter(|(p, _)| !used_d.contains(p)).collect();
    let rest_a: Vec<&(RelPath, BlobId)> = adds.iter().filter(|(p, _)| !used_a.contains(p)).collect();
    if rest_d.is_empty() || rest_a.is_empty() {
        return pairs;
    }
    let texts: BTreeMap<&BlobId, String> = rest_d
        .iter()
        .chain(&rest_a)
        .map(|(_, id)| (id, texts.get(id).map(|b| decode(b)).unwrap_or_default()))
        .collect();
    let lines: BTreeMap<&BlobId, Vec<&str>> = texts.iter().map(|(id, t)| (*id, t.split('\n').collect())).collect();
    let mut scored: Vec<(f32, &RelPath, &RelPath)> = Vec::new();
    for (dpath, did) in &rest_d {
        for (apath, aid) in &rest_a {
            let (a, b) = (&lines[did], &lines[aid]);
            let bound = 2.0 * a.len().min(b.len()) as f32 / (a.len() + b.len()) as f32;
            if bound < SIMILAR {
                continue;
            }
            let r = ratio_of(a, b);
            if r >= SIMILAR {
                scored.push((r, dpath, apath));
            }
        }
    }
    scored.sort_by(|x, y| y.0.total_cmp(&x.0).then_with(|| (x.1, x.2).cmp(&(y.1, y.2))));
    for (_, dpath, apath) in scored {
        if used_d.contains(dpath) || used_a.contains(apath) {
            continue;
        }
        used_d.insert(dpath);
        used_a.insert(apath);
        pairs.push((dpath.clone(), apath.clone()));
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::HistoryError;

    #[test]
    fn a_page_moved_is_paired_by_its_text_and_one_rewritten_is_not() {
        let page = |at: &str, text: &str| (path(at), text.as_bytes().to_vec());
        let gone = [page("a.md", "one\ntwo\nthree\nfour"), page("b.md", "same"), page("c.md", "x\ny")];
        let new = [page("d.md", "one\ntwo\nthree\nfive"), page("e.md", "same"), page("f.md", "p\nq")];
        let pairs = moved(&gone, &new);
        assert_eq!(pairs, [(path("b.md"), path("e.md")), (path("a.md"), path("d.md"))]);
    }

    type Step = (&'static str, ChangeKind, char);

    struct Told(Vec<Vec<Step>>);

    struct Reading;

    fn text(of: char) -> Vec<u8> {
        lines(if of >= 'y' { "other " } else { "line " }, &[&of.to_string()])
    }

    impl OneByOne for Reading {
        fn read(&mut self, id: &BlobId, _: &RelPath) -> Option<Vec<u8>> {
            id.0.chars().next().filter(|of| !of.is_ascii_uppercase()).map(text)
        }
    }

    impl Landings for Told {
        fn landed(&self, _: &[&str]) -> Result<Vec<Landed>, HistoryError> {
            let change = |(at, kind, of): &Step| {
                let blob = Some(id(*of));
                let (old, new) = if *kind == ChangeKind::Deleted { (blob, None) } else { (None, blob) };
                Change { path: path(at), old, new, kind: *kind }
            };
            Ok(self.0.iter().map(|of| Landed { author: 0, changes: of.iter().map(change).collect() }).collect())
        }

        fn one_by_one(&self) -> Result<Box<dyn OneByOne + '_>, HistoryError> {
            Ok(Box::new(Reading))
        }
    }

    #[test]
    fn a_page_is_followed_move_by_move_and_one_made_after_it_was_removed_is_another() {
        use ChangeKind::{Added, Deleted, Modified};
        const A: &str = "projects/a.md";
        const B: &str = "projects/b.md";
        const C: &str = "archive/c.md";
        let gone = [(path(A), text('a'))];
        let to =
            |of: char, history: Vec<Vec<Step>>| moved_since(&Told(history), &gone, &[(path(C), text(of))], &|_| false);
        let moved = |newest_first: Vec<Vec<Step>>| to('c', newest_first);
        let paired = Moves { pairs: vec![(path(A), path(C))], left: Vec::new() };
        let forgotten = Moves { pairs: Vec::new(), left: vec![path(A)] };
        let (begun, first) = (vec![(A, Added, 'a')], vec![(A, Deleted, 'a'), (B, Added, 'b')]);
        let cases = [
            ("neither is committed", vec![begun.clone()], &paired),
            ("in one commit", vec![vec![(C, Modified, 'c')], vec![(A, Deleted, 'a'), (C, Added, 'c')]], &paired),
            ("twice, in two", vec![vec![(B, Deleted, 'b'), (C, Added, 'c')], first.clone()], &paired),
            ("twice, the second not committed", vec![first.clone(), begun.clone()], &paired),
            ("seen before it was committed", vec![vec![(C, Added, 'c')]], &paired),
            ("removed, then another made", vec![vec![(C, Added, 'c')], vec![(A, Deleted, 'a')]], &forgotten),
            ("removed, another not committed", vec![vec![(A, Deleted, 'a')]], &forgotten),
            ("moved, then removed", vec![vec![(C, Added, 'c')], vec![(B, Deleted, 'b')], first], &forgotten),
            ("another added beside, its text unread", vec![vec![(A, Deleted, 'A'), (C, Added, 'C')]], &forgotten),
            ("unread, and the same", vec![vec![(A, Deleted, 'A'), (C, Added, 'A')]], &paired),
            ("another added beside", vec![vec![(A, Deleted, 'a'), (B, Added, 'z')]], &forgotten),
            ("its removal is not committed", vec![vec![(C, Added, 'c')], begun], &Moves::default()),
        ];
        for (name, history, want) in cases {
            assert_eq!(moved(history), *want, "{name}");
        }
        let rewritten = vec![vec![(C, Modified, 'z')], vec![(A, Deleted, 'a'), (C, Added, 'a')]];
        assert_eq!(to('z', rewritten), paired, "moved, then rewritten");
        assert_eq!(to('z', Vec::new()), forgotten, "never committed, and nothing is like it");
        assert_eq!(moved_since(&Told(Vec::new()), &gone, &[], &|_| false), forgotten, "never committed, and gone");
    }

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a store path")
    }

    fn id(c: char) -> BlobId {
        BlobId(c.to_string().repeat(40))
    }

    fn lines(prefix: &str, extra: &[&str]) -> Vec<u8> {
        let mut text: String = (0..10).map(|i| format!("{prefix}{i}\n")).collect();
        for e in extra {
            text.push_str(e);
            text.push('\n');
        }
        text.into_bytes()
    }

    #[test]
    fn deletions_and_additions_pair_by_equal_blobs_then_by_likeness() {
        type Case = (&'static str, Vec<(&'static str, char)>, Vec<(&'static str, char)>, Vec<(char, Vec<u8>)>);
        let cases: Vec<(Case, Vec<(&str, &str)>)> = vec![
            (
                (
                    "equal blob ids pair first",
                    vec![("projects/a.md", '1'), ("projects/b.md", '2')],
                    vec![("archive/b.md", '2'), ("archive/a.md", '1')],
                    vec![],
                ),
                vec![("projects/a.md", "archive/a.md"), ("projects/b.md", "archive/b.md")],
            ),
            (
                (
                    "a rename with edits pairs by ratio",
                    vec![("projects/px.md", 'a')],
                    vec![("projects/py.md", 'b'), ("projects/pz.md", 'c')],
                    vec![('a', lines("line ", &[])), ('b', lines("line ", &["one more"])), ('c', lines("other ", &[]))],
                ),
                vec![("projects/px.md", "projects/py.md")],
            ),
            (
                (
                    "below half is no rename",
                    vec![("projects/a.md", 'a')],
                    vec![("projects/b.md", 'b')],
                    vec![('a', b"a\nb\nc\nd\n".to_vec()), ('b', b"w\nx\ny\nz\n".to_vec())],
                ),
                vec![],
            ),
            (
                (
                    "greedy, the highest ratio first",
                    vec![("projects/old.md", '1')],
                    vec![("projects/far.md", '3'), ("projects/near.md", '2')],
                    vec![('1', lines("l", &[])), ('2', lines("l", &["x"])), ('3', lines("l", &["x", "y", "z"]))],
                ),
                vec![("projects/old.md", "projects/near.md")],
            ),
            (
                (
                    "equal ratios: the first by path",
                    vec![("projects/old.md", '1')],
                    vec![("projects/far.md", '3'), ("projects/near.md", '2')],
                    vec![('1', lines("l", &[])), ('2', lines("l", &["x"])), ('3', lines("l", &["y"]))],
                ),
                vec![("projects/old.md", "projects/far.md")],
            ),
        ];
        for ((name, dels, adds, texts), want) in cases {
            let dels: Vec<_> = dels.into_iter().map(|(p, c)| (path(p), id(c))).collect();
            let adds: Vec<_> = adds.into_iter().map(|(p, c)| (path(p), id(c))).collect();
            let texts: BTreeMap<BlobId, Vec<u8>> = texts.into_iter().map(|(c, t)| (id(c), t)).collect();
            let mut got = pair(&dels, &adds, &texts);
            got.sort();
            let want: Vec<(RelPath, RelPath)> = want.into_iter().map(|(d, a)| (path(d), path(a))).collect();
            assert_eq!(got, want, "{name}");
        }
    }

    #[test]
    fn a_blob_shared_by_two_deletions_pairs_once() {
        let (dels, adds) = (
            vec![(path("projects/a.md"), id('1')), (path("projects/b.md"), id('1'))],
            vec![(path("archive/a.md"), id('1'))],
        );
        assert_eq!(pair(&dels, &adds, &BTreeMap::new()), [(path("projects/a.md"), path("archive/a.md"))]);
    }
}
