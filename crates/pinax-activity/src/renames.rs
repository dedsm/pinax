//! The clock's own rename pairing (brain.py 7169–7207 `_pair_renames`): git's history is read without its rename
//! detection, so a commit that moves a page deletes one path and adds another, and the clock pairs them here, the same
//! way for plaintext and encrypted pages (the blobs are read decrypted).

use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::difflib::ratio_of;
use pinax_kernel::relpath::RelPath;

use crate::ports::BlobId;
use crate::substance::decode;

/// The least ratio of their lines at which a deletion and an addition are one page moved: git's default similarity.
const SIMILAR: f32 = 0.5;

/// A commit's deleted pages `dels` and added pages `adds` (each a path and its blob id) paired into moves, as (old
/// path, new path): equal blob ids first, then by the ratio of their lines (`texts` holding each blob's plaintext; at
/// least one half), greedily from the highest, ties by path.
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
            // An upper bound of the ratio, from the lengths alone (difflib's `real_quick_ratio`).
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
    fn deletions_and_additions_pair_as_brain_pairs_them() {
        // test_fast_activity's `test_rename_pairing`: (name, deleted, added, texts, pairs).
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
