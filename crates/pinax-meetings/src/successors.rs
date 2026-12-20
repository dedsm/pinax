//! Evidence is prepend-only, judged from HEAD (brain.py 5924–5980, `_evidence_successors`): every evidence page HEAD
//! holds with lines, at a path the commit modifies or removes, has a successor in the staged tree that keeps those
//! lines. The successor is the page at the same path, else the one evidence page the commit adds for the same subject
//! (a page renamed is one). Brain also asks git's rename pairing, which differs in one case: a page renamed with its
//! `subject` changed in the same commit, which brain accepts as the renamed page and this refuses as deleted, since
//! moving committed evidence to another subject is no rename of the subject's page; the pairing is by subject alone.
//! There the committed lines must be its last lines, which
//! `rules::evidence` judges from what this returns. When the subject's lines went into an evidence page the commit
//! does not add (two pages for one subject, merged), each line must be in one of the subject's pages, judged here. A
//! page deleted, or stripped of its `evidence` tag, while it holds committed lines is an error.

use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::finding::{Finding, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;

use crate::evidence::{is_evidence, lines_of, pages_of, subject_key};
use crate::rules::PREPEND_ONLY;

/// The committed lines each staged evidence page must keep last: {its path: [(the path HEAD held them at, the lines)]}.
pub type Carried = BTreeMap<RelPath, Vec<(RelPath, Vec<String>)>>;

/// The successors of the evidence pages HEAD holds at the paths the commit modifies or removes (`head`, each path's
/// text in HEAD), in the staged tree whose pages with frontmatter are `pages` and whose files are `files`, `added`
/// being the paths it adds; with the errors of a page whose lines have no successor.
pub fn successors(
    head: &BTreeMap<RelPath, String>,
    pages: &[(RelPath, Page)],
    files: &dyn StoreFiles,
    added: &BTreeSet<RelPath>,
) -> (Carried, Vec<Finding>) {
    let index = RefIndex::of(pages);
    let by_path: BTreeMap<&RelPath, &Page> = pages.iter().map(|(p, page)| (p, page)).collect();
    let mut carried = Carried::new();
    let mut errors = Vec::new();
    for (path, text) in head.iter().filter(|(p, _)| p.as_str().ends_with(".md")) {
        let Some(old) = parse(text).filter(is_evidence) else { continue };
        let lines = lines_of(text);
        if lines.is_empty() {
            continue;
        }
        let mut successor = by_path.contains_key(path).then(|| path.clone());
        if successor.is_none() {
            let same = pages_of(pages, &index, &subject_key(&old, &index));
            match same.as_slice() {
                [(one, _)] if added.contains(one) => successor = Some(one.clone()),
                [] => {}
                same => {
                    let have: BTreeSet<String> = same
                        .iter()
                        .flat_map(|(p, _)| files.read_text(p).map(|t| lines_of(&t)).unwrap_or_default())
                        .collect();
                    let lost = lines.iter().filter(|l| !have.contains(*l)).count();
                    if lost > 0 {
                        let names: Vec<&str> = same.iter().map(|(p, _)| p.as_str()).collect();
                        errors.push(Finding::error(
                            PREPEND_ONLY,
                            path,
                            format!(
                                "evidence is prepend-only — {lost} committed line(s) are in none of {}: move every \
                                 line, unchanged",
                                names.join(", ")
                            ),
                        ));
                    }
                    continue;
                }
            }
        }
        let Some(successor) = successor else {
            errors.push(Finding::error(
                PREPEND_ONLY,
                path,
                format!(
                    "an evidence page with committed lines is deleted (or is no longer a page) — evidence is \
                     prepend-only: restore it (`git restore --staged --worktree {path}`), or move its lines into the \
                     subject's other evidence page"
                ),
            ));
            continue;
        };
        if !by_path.get(&successor).is_some_and(|p| is_evidence(p)) {
            errors.push(Finding::error(
                PREPEND_ONLY,
                &successor,
                "the `evidence` tag is dropped from a page with committed evidence lines — evidence is prepend-only: \
                 put the tag back",
            ));
            continue;
        }
        carried.entry(successor).or_default().push((path.clone(), lines));
    }
    (carried, errors)
}

/// The error of a commit whose `paths` HEAD cannot give: prepend-only is never judged against nothing.
pub fn unreadable(paths: &[RelPath], why: &str) -> Finding {
    let names: Vec<&str> = paths.iter().map(RelPath::as_str).collect();
    Finding::bare(
        Severity::Error,
        PREPEND_ONLY,
        format!(
            "{}: cannot read the committed version, so evidence cannot be checked as prepend-only: {why}",
            names.join(", ")
        ),
    )
}
