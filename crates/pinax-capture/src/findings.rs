//! The inbox findings (brain.py 10961–11022, `_inbox_findings` on the working tree): whether each capture in the
//! inbox is well formed. It is when it is named `<YYYY-MM-DD>-<HHMM>-e-<8 hex>.md` after its own `captured` stamp and
//! its content's hash, has frontmatter holding only a capture's keys, each one non-empty value, a `captured` stamp
//! that is a real date and a time, and some text after it. A capture that is not is a warning in the working tree (a
//! malformed file is the person's to fix or delete) and an error in a capture the commit adds (`staged`); an `about` that names no single page is a warning wherever it is
//! judged, since the page may have moved since the capture was made. A file that cannot be read as text is passed
//! over.

use std::cell::OnceCell;

use pinax_kernel::date::Date;
use pinax_kernel::finding::{Finding, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, Value, strip};
use pinax_pages::resolve::{RefIndex, store_pages};

use crate::capture::{EntryId, KEYS};
use crate::inbox::captures;

/// A capture that is not well formed.
const MALFORMED: Rule = Rule::new("capture.malformed");

/// A capture's `about` that names no single page.
const ABOUT: Rule = Rule::new("capture.about");

/// The inbox findings of the working tree, whose files are `files` (the store's files git sees), read from `store`.
pub fn worktree(files: &[RelPath], store: &dyn StoreFiles) -> Vec<Finding> {
    let texts: Vec<(&RelPath, String)> =
        captures(files).into_iter().filter_map(|path| Some((path, store.read_text(path).ok()?))).collect();
    judge(&texts, &|| store_pages(files, store), Severity::Warning)
}

/// The inbox findings of a commit (brain's `_inbox_findings` with `staged`): each capture among `added` (the files the
/// commit adds) read from `store` (the staged tree, whose files are `files`); a malformed one is an error, since nothing
/// can fix a committed capture but deleting it.
pub fn staged(added: &[RelPath], files: &[RelPath], store: &dyn StoreFiles) -> Vec<Finding> {
    let texts: Vec<(&RelPath, String)> =
        captures(added).into_iter().filter_map(|path| Some((path, store.read_text(path).ok()?))).collect();
    judge(&texts, &|| store_pages(files, store), Severity::Error)
}

/// The findings on each capture of `texts`, by path: what makes it malformed weighs `malformed`; an `about` naming no
/// single page among `pages` (read only when a capture has an `about`) is a warning.
fn judge(texts: &[(&RelPath, String)], pages: &dyn Fn() -> Vec<(RelPath, Page)>, malformed: Severity) -> Vec<Finding> {
    let read = OnceCell::new();
    let index = OnceCell::new();
    let mut findings = Vec::new();
    for (path, text) in texts {
        let mut found = Vec::new();
        let mut soft = Vec::new();
        let name = path.as_str().rsplit('/').next().unwrap_or_default();
        let named = Name::of(name);
        match &named {
            None => found.push("not named <YYYY-MM-DD>-<HHMM>-e-<8 hex>.md".to_owned()),
            Some(n) if n.id != EntryId::of(text).as_str() => {
                found.push(format!("the id in its name is not the hash of its content ({})", EntryId::of(text)));
            }
            Some(_) => {}
        }
        let page = parse(text);
        match &page {
            None => found.push("no frontmatter: a capture opens with `---` and `captured: …`".to_owned()),
            Some(page) => {
                let mut keys: Vec<&str> = Vec::new();
                for key in page.order() {
                    if !keys.contains(&key.as_str()) {
                        keys.push(key);
                    }
                }
                for key in keys.into_iter().filter(|k| !KEYS.contains(k)) {
                    found.push(format!("unknown key `{key}` (a capture holds {})", KEYS.join(", ")));
                }
                for key in KEYS {
                    if page.get(key).is_some_and(|v| !matches!(v, Value::Text(s) if !s.is_empty())) {
                        found.push(format!("`{key}` must be one non-empty value"));
                    }
                }
                match page.text("captured").filter(|s| is_stamp(s)) {
                    None => found.push("`captured` is missing or not `YYYY-MM-DD HH:MM`".to_owned()),
                    Some(stamp) => {
                        if named.as_ref().is_some_and(|n| n.stamp() != stamp) {
                            found.push("its name's date and time are not its `captured` stamp".to_owned());
                        }
                    }
                }
                if let Some(about) = page.text("about").filter(|a| !a.is_empty()) {
                    let index = index.get_or_init(|| RefIndex::of(read.get_or_init(pages)));
                    if index.resolve(about).is_none() {
                        soft.push(format!("`about` {about} names no single page"));
                    }
                }
                if strip(page.body()).is_empty() {
                    found.push("no text".to_owned());
                }
            }
        }
        findings.extend(found.into_iter().map(|m| Finding::warning(MALFORMED, path, m).as_severity(malformed)));
        findings.extend(soft.into_iter().map(|m| Finding::warning(ABOUT, path, m)));
    }
    findings
}

/// What a capture's name says: its date, its time and its id.
pub(crate) struct Name<'a> {
    pub(crate) date: &'a str,
    time: &'a str,
    id: &'a str,
}

impl<'a> Name<'a> {
    /// The parts of `name` when it is `<YYYY-MM-DD>-<HHMM>-e-<8 hex>.md`.
    pub(crate) fn of(name: &'a str) -> Option<Name<'a>> {
        let stem = name.strip_suffix(".md")?;
        let b = stem.as_bytes();
        let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|d| d.iter().all(u8::is_ascii_digit));
        let hex = |r: std::ops::Range<usize>| {
            b.get(r).is_some_and(|d| d.iter().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')))
        };
        let shape = b.len() == 26
            && digits(0..4)
            && b[4] == b'-'
            && digits(5..7)
            && b[7] == b'-'
            && digits(8..10)
            && b[10] == b'-'
            && digits(11..15)
            && &b[15..18] == b"-e-"
            && hex(18..26);
        shape.then(|| Name { date: &stem[..10], time: &stem[11..15], id: &stem[16..] })
    }

    /// The `captured` stamp it names: `YYYY-MM-DD HH:MM`.
    fn stamp(&self) -> String {
        format!("{} {}:{}", self.date, &self.time[..2], &self.time[2..])
    }
}

/// Whether `s` is a capture's stamp: `YYYY-MM-DD HH:MM` (the time's digits as they are), on a day the calendar has.
fn is_stamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 16
        && b[10] == b' '
        && b[13] == b':'
        && [11, 12, 14, 15].iter().all(|&i| b[i].is_ascii_digit())
        && s.get(..10).is_some_and(|d| d.parse::<Date>().is_ok())
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn said(files: &[(&str, &str)]) -> Vec<String> {
        let listed: Vec<RelPath> = files.iter().map(|(p, _)| path(p)).collect();
        let store = files.iter().fold(MemoryStore::new(), |s, (p, t)| s.with(path(p), *t));
        worktree(&listed, &store).iter().map(ToString::to_string).collect()
    }

    /// The inbox file holding `text`, named after its own hash at 08:00 on 2026-12-10.
    fn named(text: &str) -> String {
        format!("raw/inbox/2026-12-10-0800-{}.md", EntryId::of(text))
    }

    #[test]
    fn a_well_formed_capture_has_no_finding() {
        let text = "---\ncaptured: 2026-12-10 08:00\nabout: \"[[p]]\"\nitem: x\nfrom: today\n---\nhi\n";
        let page = "---\ntitle: P\n---\n";
        assert_eq!(said(&[(&named(text), text), ("projects/p.md", page)]), Vec::<String>::new());
    }

    #[test]
    fn its_findings_come_in_brain_s_order_the_about_last() {
        let text = "---\ncaptured: 2026-12-10 0800\nzz: 1\nfrom:\nabout: \"[[gone]]\"\n---\n \n";
        let p = named(text);
        assert_eq!(
            said(&[(&p, text)]),
            [
                format!("{p}: unknown key `zz` (a capture holds captured, about, item, from)"),
                format!("{p}: `from` must be one non-empty value"),
                format!("{p}: `captured` is missing or not `YYYY-MM-DD HH:MM`"),
                format!("{p}: no text"),
                format!("{p}: `about` [[gone]] names no single page"),
            ]
        );
    }

    #[test]
    fn the_name_s_shape() {
        assert!(Name::of("2026-12-10-0800-e-0123abcd.md").is_some());
        for bad in
            ["2026-12-10-0800-e-0123ABCD.md", "2026-12-10-0800-e-0123abc.md", "2026-12-10-800-e-0123abcd.md", "x.md"]
        {
            assert!(Name::of(bad).is_none(), "{bad}");
        }
        assert!(is_stamp("2026-12-10 99:99"));
        assert!(!is_stamp("2026-13-10 08:00") && !is_stamp("2026-12-10T08:00") && !is_stamp("2026-12-10 08:0"));
    }

    #[test]
    fn a_file_with_no_frontmatter_is_not_judged_for_its_text() {
        let p = "raw/inbox/2026-12-10-0800-e-00000001.md";
        let not_hash = format!("{p}: the id in its name is not the hash of its content ({})", EntryId::of(""));
        let no_frontmatter = format!("{p}: no frontmatter: a capture opens with `---` and `captured: …`");
        assert_eq!(said(&[(p, "")]), [not_hash, no_frontmatter]);
    }

    #[test]
    fn a_file_that_is_not_text_is_passed_over() {
        let listed = [path("raw/inbox/x.md")];
        let store = MemoryStore::new().with(path("raw/inbox/x.md"), b"\xff".to_vec());
        assert!(worktree(&listed, &store).is_empty());
    }
}
