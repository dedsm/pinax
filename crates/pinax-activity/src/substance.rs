//! What counts as a change (brain.py 7057–7166: `_fold`, `_decode`, `_substance`, `_raw_body`, `_log_diff`,
//! `_log_net`, `_stem_index`, `_log_targets`): a page's substance is its `status` line and its body lines outside the
//! generated regions, each folded (its wikilinks blanked, its whitespace dropped), so a link rewrite or a reflow is no
//! change; a log file's new lines are those a commit adds that it removes nowhere else, so a line moved between log
//! files is none.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use pinax_kernel::relpath::RelPath;
use pinax_links::region;
use pinax_links::wikilink::wikilink_targets;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Value, stem};
use regex::Regex;
use similar::{Algorithm, DiffOp, capture_diff_slices};

/// A wikilink as the fold blanks it: anything between `[[` and `]]` on one line.
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[[^\]\n]*\]\]").expect("a valid pattern"));

/// A run of whitespace.
static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("a valid pattern"));

/// A page's substance: its status (none without frontmatter or without one), and its folded non-empty body lines.
pub(crate) type Substance = (Option<String>, Vec<String>);

/// `line` with every wikilink blanked to `[[]]` and all whitespace removed: what is left is what a person wrote.
pub(crate) fn fold(line: &str) -> String {
    SPACE.replace_all(&LINK.replace_all(line, "[[]]"), "").into_owned()
}

/// `bytes` as text: invalid UTF-8 replaced, CRLF read as LF.
pub(crate) fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// The substance of a page written `text` (none: absent). A page without a closing `---` is all body.
pub(crate) fn substance(text: Option<&str>) -> Substance {
    let Some(text) = text else { return (None, Vec::new()) };
    let page = parse(text);
    let status = page.as_ref().and_then(|p| p.get("status")).map(Value::to_python_str);
    let body = region::blank(page.as_ref().map_or(text, |p| p.body()));
    (status, body.split('\n').map(fold).filter(|f| !f.is_empty()).collect())
}

/// A page's body as written (none: absent), for telling a change confined to the frontmatter from a body change that
/// is not substantive.
pub(crate) fn raw_body(text: Option<&str>) -> Option<String> {
    let text = text?;
    Some(parse(text).map_or_else(|| text.to_owned(), |p| p.body().to_owned()))
}

/// The folded lines going from `old` to `new` (none: absent) removes, and the (folded, raw) non-blank lines it adds,
/// by a diff of the folded lines.
fn log_diff(old: Option<&str>, new: Option<&str>) -> (Vec<String>, Vec<(String, String)>) {
    let a_raw: Vec<&str> = old.unwrap_or_default().split('\n').collect();
    let b_raw: Vec<&str> = new.unwrap_or_default().split('\n').collect();
    let a: Vec<String> = a_raw.iter().map(|l| fold(l)).collect();
    let b: Vec<String> = b_raw.iter().map(|l| fold(l)).collect();
    let (mut removed, mut added) = (Vec::new(), Vec::new());
    for op in capture_diff_slices(Algorithm::Myers, &a, &b) {
        let (old_range, new_range) = match op {
            DiffOp::Equal { .. } => continue,
            DiffOp::Delete { old_index, old_len, .. } => (old_index..old_index + old_len, 0..0),
            DiffOp::Insert { new_index, new_len, .. } => (0..0, new_index..new_index + new_len),
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                (old_index..old_index + old_len, new_index..new_index + new_len)
            }
        };
        removed.extend(a[old_range].iter().filter(|x| !x.is_empty()).cloned());
        added.extend(new_range.filter(|j| !b[*j].is_empty()).map(|j| (b[j].clone(), b_raw[j].to_owned())));
    }
    (removed, added)
}

/// The raw lines a commit adds to its log files, `changes` being every (old, new) log file it touches (none: absent).
/// Compared folded, so a reflow or a link rewrite adds nothing; and the lines the commit removes from any of them are
/// pooled first, so a line moved within a file or between files (a rotation into log-archive/) is not new.
pub(crate) fn log_net(changes: &[(Option<String>, Option<String>)]) -> Vec<String> {
    let diffs: Vec<_> = changes.iter().map(|(old, new)| log_diff(old.as_deref(), new.as_deref())).collect();
    let mut pool: BTreeMap<&str, usize> = BTreeMap::new();
    for (removed, _) in &diffs {
        for x in removed {
            *pool.entry(x).or_default() += 1;
        }
    }
    let mut out = Vec::new();
    for (_, added) in &diffs {
        for (folded, raw) in added {
            match pool.get_mut(folded.as_str()) {
                Some(n) if *n > 0 => *n -= 1,
                _ => out.push(raw.clone()),
            }
        }
    }
    out
}

/// The pages of `pages` by their stem.
pub(crate) fn stems(pages: &BTreeSet<RelPath>) -> BTreeMap<&str, Vec<&RelPath>> {
    let mut found: BTreeMap<&str, Vec<&RelPath>> = BTreeMap::new();
    for p in pages {
        found.entry(stem(p.as_str())).or_default().push(p);
    }
    found
}

/// The pages a log line names, resolved as the linter resolves them: a path form must be a page, a bare stem must
/// name exactly one (an ambiguous stem names none).
pub(crate) fn log_targets<'p>(
    line: &str,
    pages: &'p BTreeSet<RelPath>,
    stems: &BTreeMap<&str, Vec<&'p RelPath>>,
) -> BTreeSet<&'p RelPath> {
    let mut out = BTreeSet::new();
    for target in wikilink_targets(line) {
        if target.contains('/') {
            let path = format!("{}.md", target.strip_suffix(".md").unwrap_or(target));
            if let Some(p) = pages.iter().find(|p| p.as_str() == path) {
                out.insert(p);
            }
        } else if let Some([one]) = stems.get(target).map(Vec::as_slice) {
            out.insert(*one);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    #[test]
    fn what_is_substantive() {
        let page = "---\ntitle: T\nstatus: active\nverified: 2026-11-01\n---\n\n# T\n\nwork\n";
        let base = substance(Some(page));
        // a stamp is no substance; the status line is
        assert_eq!(substance(Some(&page.replace("2026-11-01", "2026-12-01"))), base);
        assert_ne!(substance(Some(&page.replace("active", "done"))), base);
        // a reflow, a blank line, a link rewrite and CRLF are none; a word is
        assert_eq!(substance(Some(&page.replace("work", "  work  \n\n"))), base);
        assert_eq!(substance(Some(&decode(page.replace('\n', "\r\n").as_bytes()))), base);
        let linked = page.replace("work", "work on [[a]]");
        assert_eq!(substance(Some(&linked.replace("[[a]]", "[[b|x]]"))), substance(Some(&linked)));
        assert_ne!(substance(Some(&page.replace("work", "worked"))), base);
        // a generated region is no substance
        let region = format!("{page}<!-- BEGIN generated: g -->\nPR #1 merged\n<!-- END generated -->\n");
        assert_eq!(substance(Some(&region)), base);
        // a page without frontmatter is all body; an absent one has none
        assert_eq!(substance(Some("# x\n")), (None, vec!["#x".to_owned()]));
        assert_eq!(substance(None), (None, Vec::new()));
    }

    #[test]
    fn the_lines_a_commit_adds_to_the_log() {
        let old = "# Log\n\n- 2026-11-01 — a [[x]]\n";
        assert_eq!(log_net(&[(some(old), some(&format!("{old}- 2026-11-02 — b\n")))]), ["- 2026-11-02 — b"]);
        // a reflow and a link rewrite add nothing
        assert!(log_net(&[(some(old), some(&old.replace("[[x]]", "[[y]]  ")))]).is_empty());
        // a line moved between files is not new; a line beside it is
        let archive = "# Archive\n";
        let moved = (some(old), some("# Log\n\n- 2026-12-01 — c\n"));
        let into = (some(archive), some(&format!("{archive}- 2026-11-01 — a [[x]]\n")));
        assert_eq!(log_net(&[moved, into]), ["- 2026-12-01 — c"]);
        // a deleted file's lines are removed
        assert!(log_net(&[(some(old), None), (None, some(old))]).is_empty());
    }

    #[test]
    fn the_pages_a_log_line_names() {
        let pages: BTreeSet<RelPath> = ["projects/a.md", "projects/b.md", "areas/b.md", "projects/sub/c.md"]
            .iter()
            .map(|p| RelPath::new(p).expect("a path"))
            .collect();
        let stems = stems(&pages);
        let named = |line: &str| -> Vec<String> {
            log_targets(line, &pages, &stems).into_iter().map(ToString::to_string).collect()
        };
        assert_eq!(
            named("[[a|label]] [[b]] [[projects/sub/c]] [[a#h]] [[none]]"),
            ["projects/a.md", "projects/sub/c.md"]
        );
        assert_eq!(named("[[areas/b.md]]"), ["areas/b.md"]);
    }
}
