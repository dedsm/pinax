use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::difflib::ratio_of;
use pinax_kernel::relpath::RelPath;
use pinax_pages::frontmatter::without_upkeep;

use crate::clock::{is_page_path, page_buckets};
use crate::ports::{BlobId, Change, ChangeKind, HistoryError, Landed, Landings, OneByOne};
use crate::substance::decode;

const SIMILAR: f32 = 0.5;

pub struct Gone {
    pub path: RelPath,
    pub digest: String,
    pub is_committed: bool,
}

pub struct Present<'a> {
    pub new: BTreeMap<RelPath, String>,
    pub is_there: &'a dyn Fn(&RelPath) -> bool,
    pub is_at_head: &'a dyn Fn(&RelPath) -> bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Moves {
    pub pairs: Vec<(RelPath, RelPath)>,
    pub left: Vec<RelPath>,
}

// D-067
pub fn moved_since(history: &dyn Landings, gone: &[Gone], present: Present<'_>) -> Result<Moves, HistoryError> {
    let is_followed = left_the_head(gone, &present).next().is_some();
    let commits = if is_followed { history.landed(&page_buckets())? } else { Vec::new() };
    Ok(moved_in(&commits, &mut *history.one_by_one(), gone, present))
}

fn left_the_head<'g>(gone: &'g [Gone], present: &Present<'_>) -> impl Iterator<Item = &'g RelPath> {
    gone.iter().filter(|one| one.is_committed && !(present.is_at_head)(&one.path)).map(|one| &one.path)
}

pub(crate) fn moved_in(commits: &[Landed], texts: &mut dyn OneByOne, gone: &[Gone], present: Present<'_>) -> Moves {
    let followed: BTreeMap<RelPath, Option<RelPath>> =
        left_the_head(gone, &present).map(|page| (page.clone(), stands_at(page, commits, texts))).collect();
    let Present { mut new, is_there, is_at_head } = present;
    let mut moves = Moves::default();
    for Gone { path, digest, .. } in gone {
        let like_it = || new.iter().find(|(_, of)| *of == digest).map(|(to, _)| to.clone());
        let to = match followed.get(path) {
            Some(Some(to)) if is_there(to) => Some(to.clone()).filter(|to| new.contains_key(to)),
            Some(Some(to)) if is_at_head(to) => like_it(),
            Some(_) => None,
            None => like_it(),
        };
        match to {
            Some(to) => {
                new.remove(&to);
                moves.pairs.push((path.clone(), to));
            }
            None if is_at_head(path) => {}
            None => moves.left.push(path.clone()),
        }
    }
    moves
}

fn stands_at(page: &RelPath, newest_first: &[Landed], texts: &mut dyn OneByOne) -> Option<RelPath> {
    let mut at = page.clone();
    let mut since = newest_first;
    loop {
        let touches = |landed: &Landed| landed.changes.iter().any(|change| change.path == at);
        let nth = match since.iter().position(touches) {
            Some(nth) if at == *page => nth,
            _ => match since.iter().rposition(|landed| removed(landed, &at).is_some()) {
                Some(nth) => nth,
                None => return Some(at),
            },
        };
        let Some(gone) = removed(&since[nth], &at) else { return Some(at) };
        at = moved_to(gone, &since[nth], texts)?;
        since = &since[..nth];
    }
}

fn moved_to(gone: &Change, landed: &Landed, texts: &mut dyn OneByOne) -> Option<RelPath> {
    let is_added = |change: &&Change| change.kind == ChangeKind::Added && is_page_path(&change.path);
    let added: Vec<&Change> = landed.changes.iter().filter(is_added).collect();
    if let Some(same) = added.iter().find(|change| change.new == gone.old) {
        return Some(same.path.clone());
    }
    let mut read =
        |id: &Option<BlobId>, path: &RelPath| Some(without_upkeep(&decode(&texts.read(id.as_ref()?, path)?)));
    let was = if added.is_empty() { None } else { read(&gone.old, &gone.path) }?;
    let same = added.iter().find(|change| read(&change.new, &change.path).as_ref() == Some(&was))?;
    Some(same.path.clone())
}

fn removed<'a>(landed: &'a Landed, path: &RelPath) -> Option<&'a Change> {
    landed.changes.iter().find(|change| change.kind == ChangeKind::Deleted && change.path == *path)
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

    type Step = (&'static str, ChangeKind, char);

    struct Told(Vec<Vec<Step>>);

    impl Landings for Told {
        fn landed(&self, _: &[&str]) -> Result<Vec<Landed>, HistoryError> {
            let change = |(at, kind, of): &Step| {
                let blob = Some(id(*of));
                let (old, new) = if *kind == ChangeKind::Deleted { (blob, None) } else { (None, blob) };
                Change { path: path(at), old, new, kind: *kind }
            };
            Ok(self.0.iter().map(|of| Landed { author: 0, changes: of.iter().map(change).collect() }).collect())
        }

        fn one_by_one(&self) -> Box<dyn OneByOne + '_> {
            Box::new(Texts)
        }
    }

    struct Texts;

    impl OneByOne for Texts {
        fn read(&mut self, id: &BlobId, _: &RelPath) -> Option<Vec<u8>> {
            let (day, says) = if id.0.starts_with('d') { (2, "a") } else { (1, &id.0[..1]) };
            Some(format!("---\ntitle: P\nupdated: 2026-01-0{day}\n---\n\n{says}\n").into_bytes())
        }
    }

    #[test]
    fn a_page_is_followed_move_by_move_and_one_made_after_it_was_removed_is_another() {
        use ChangeKind::{Added, Deleted, Modified};
        const A: &str = "projects/a.md";
        const B: &str = "projects/b.md";
        const C: &str = "archive/c.md";
        let (begun, first) = (vec![(A, Added, 'a')], vec![(A, Deleted, 'a'), (B, Added, 'a')]);
        let cases = [
            ("no move is committed", vec![begun.clone()], Some(A)),
            ("in one commit", vec![vec![(C, Modified, 'c')], vec![(A, Deleted, 'a'), (C, Added, 'a')]], Some(C)),
            ("twice", vec![vec![(B, Deleted, 'b'), (C, Added, 'b')], first.clone(), begun], Some(C)),
            ("once, and no more", vec![first.clone()], Some(B)),
            ("removed, then another made", vec![vec![(C, Added, 'a')], vec![(A, Deleted, 'a')]], None),
            ("moved, then removed", vec![vec![(C, Added, 'a')], vec![(B, Deleted, 'a')], first], None),
            ("moved, and dated anew by that", vec![vec![(A, Deleted, 'a'), (C, Added, 'c'), (B, Added, 'd')]], Some(B)),
            ("moved and rewritten at once", vec![vec![(A, Deleted, 'a'), (B, Added, 'b')]], None),
        ];
        for (name, history, want) in cases {
            let commits = Told(history).landed(&[]).expect("a history");
            assert_eq!(stands_at(&path(A), &commits, &mut Texts), want.map(path), "{name}");
        }
    }

    #[test]
    fn what_was_seen_goes_with_a_page_to_where_it_was_moved_or_is_let_go() {
        use ChangeKind::{Added, Deleted};
        const A: &str = "projects/a.md";
        const B: &str = "projects/b.md";
        const C: &str = "archive/c.md";
        let committed = || vec![vec![(A, Deleted, 'a'), (B, Added, 'a')]];
        type Case =
            (&'static str, Vec<Vec<Step>>, bool, &'static [(&'static str, &'static str)], &'static [&'static str]);
        let cases: [(Case, Option<&str>, bool); 8] = [
            (("moved by a commit", committed(), true, &[(B, "other")], &[B]), Some(B), false),
            (("moved by a commit to a page seen already", committed(), true, &[(C, "a")], &[B]), None, true),
            (("moved by a commit, then by hand", committed(), true, &[(C, "a")], &[]), Some(C), false),
            (("moved by hand, not committed", vec![], true, &[(B, "other"), (C, "a")], &[A]), Some(C), false),
            (("removed by hand, not committed", vec![], true, &[(C, "other")], &[A]), None, false),
            (("removed by a commit", vec![vec![(A, Deleted, 'a')]], true, &[(C, "a")], &[]), None, true),
            (("never committed, moved", vec![], false, &[(C, "a")], &[]), Some(C), false),
            (("never committed, removed", vec![], false, &[(C, "other")], &[]), None, true),
        ];
        for ((name, history, is_committed, new, there), to, is_left) in cases {
            let gone = [Gone { path: path(A), digest: "a".to_owned(), is_committed }];
            let is_new = |at: &RelPath| new.iter().any(|(new, _)| *new == at.as_str());
            let at_head: &[&str] = if history.is_empty() { there } else { &[B] };
            let present = Present {
                new: new.iter().map(|(at, digest)| (path(at), (*digest).to_owned())).collect(),
                is_there: &|at| is_new(at) || (at.as_str() != A && there.contains(&at.as_str())),
                is_at_head: &|at| at_head.contains(&at.as_str()),
            };
            let want = Moves {
                pairs: to.map(|to| (path(A), path(to))).into_iter().collect(),
                left: is_left.then(|| path(A)).into_iter().collect(),
            };
            assert_eq!(moved_since(&Told(history), &gone, present), Ok(want), "{name}");
        }
    }

    #[test]
    fn two_pages_moved_alike_go_to_two_places() {
        let gone = ["projects/a.md", "projects/b.md"].map(|at| Gone {
            path: path(at),
            digest: "a".to_owned(),
            is_committed: false,
        });
        let new = BTreeMap::from([(path("archive/a.md"), "a".to_owned()), (path("archive/b.md"), "a".to_owned())]);
        let present = Present { new, is_there: &|_| true, is_at_head: &|_| false };
        let moves = moved_since(&Told(vec![]), &gone, present).expect("no history to read");
        let to: Vec<&str> = moves.pairs.iter().map(|(_, to)| to.as_str()).collect();
        assert_eq!((to, moves.left), (vec!["archive/a.md", "archive/b.md"], vec![]));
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
