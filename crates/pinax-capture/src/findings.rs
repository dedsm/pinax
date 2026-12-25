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

const MALFORMED: Rule = Rule::new("capture.malformed");

const ABOUT: Rule = Rule::new("capture.about");

pub fn worktree(files: &[RelPath], store: &dyn StoreFiles) -> Vec<Finding> {
    let texts: Vec<(&RelPath, String)> =
        captures(files).into_iter().filter_map(|path| Some((path, store.read_text(path).ok()?))).collect();
    judge(&texts, &|| store_pages(files, store), Severity::Warning)
}

// D-063
pub fn staged(
    added: &[RelPath],
    files: &[RelPath],
    store: &dyn StoreFiles,
    last_removed: &dyn Fn(&RelPath) -> Result<Option<String>, String>,
) -> Vec<Finding> {
    let mut texts = Vec::new();
    let mut unread = Vec::new();
    for path in captures(added) {
        let Ok(text) = store.read_text(path) else { continue };
        let is_wrong = !wrong(path, &text, parse(&text).as_ref()).is_empty();
        match is_wrong.then(|| last_removed(path)) {
            Some(Ok(Some(held))) if held == text => continue,
            Some(Err(why)) => {
                let why = format!("what the history held of it last cannot be read ({why})");
                unread.push(Finding::warning(MALFORMED, path, why).as_severity(Severity::Error));
            }
            _ => {}
        }
        texts.push((path, text));
    }
    let mut findings = judge(&texts, &|| store_pages(files, store), Severity::Error);
    findings.extend(unread);
    findings
}

fn judge(texts: &[(&RelPath, String)], pages: &dyn Fn() -> Vec<(RelPath, Page)>, malformed: Severity) -> Vec<Finding> {
    let read = OnceCell::new();
    let index = OnceCell::new();
    let mut findings = Vec::new();
    for (path, text) in texts {
        let page = parse(text);
        let found = wrong(path, text, page.as_ref());
        let about = page.as_ref().and_then(|page| page.text("about")).filter(|about| !about.is_empty());
        let index = || index.get_or_init(|| RefIndex::of(read.get_or_init(pages)));
        let soft = about
            .filter(|about| index().resolve(about).is_none())
            .map(|about| format!("`about` {about} names no single page"));
        findings.extend(found.into_iter().map(|m| Finding::warning(MALFORMED, path, m).as_severity(malformed)));
        findings.extend(soft.into_iter().map(|m| Finding::warning(ABOUT, path, m)));
    }
    findings
}

pub(crate) fn wrong(path: &RelPath, text: &str, page: Option<&Page>) -> Vec<String> {
    let mut found = Vec::new();
    let name = path.as_str().rsplit('/').next().unwrap_or_default();
    let named = Name::of(name);
    match &named {
        None => found.push("not named <YYYY-MM-DD>-<HHMM>-e-<8 hex>.md".to_owned()),
        Some(n) if n.id != EntryId::of(text).as_str() => {
            found.push(format!("the id in its name is not the hash of its content ({})", EntryId::of(text)));
        }
        Some(_) => {}
    }
    found.extend(wrong_in_its_head(page));
    let stamp = page.and_then(|page| page.text("captured")).filter(|stamp| is_stamp(stamp));
    if stamp.is_some_and(|stamp| named.is_some_and(|named| named.stamp() != stamp)) {
        found.push("its name's date and time are not its `captured` stamp".to_owned());
    }
    found.extend(no_text(page));
    found
}

pub(crate) fn is_wrong_within(page: Option<&Page>) -> bool {
    !wrong_in_its_head(page).is_empty() || no_text(page).is_some()
}

fn no_text(page: Option<&Page>) -> Option<String> {
    page.filter(|page| strip(page.body()).is_empty()).map(|_| "no text".to_owned())
}

fn wrong_in_its_head(page: Option<&Page>) -> Vec<String> {
    let Some(page) = page else {
        return vec!["no frontmatter: a capture opens with `---` and `captured: …`".to_owned()];
    };
    let mut found = Vec::new();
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
    if !page.text("captured").is_some_and(is_stamp) {
        found.push("`captured` is missing or not `YYYY-MM-DD HH:MM`".to_owned());
    }
    found
}

pub(crate) struct Name<'a> {
    pub(crate) date: &'a str,
    time: &'a str,
    id: &'a str,
}

impl<'a> Name<'a> {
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

    pub(crate) fn stamp(&self) -> String {
        format!("{} {}:{}", self.date, &self.time[..2], &self.time[2..])
    }
}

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

    fn named(text: &str) -> String {
        format!("raw/inbox/2026-12-10-0800-{}.md", EntryId::of(text))
    }

    #[test]
    fn a_well_formed_capture_has_no_finding() {
        let text = "---\ncaptured: 2026-12-10 08:00\nabout: \"[[p]]\"\nitem: x\n---\nhi\n";
        let page = "---\ntitle: P\n---\n";
        assert_eq!(said(&[(&named(text), text), ("projects/p.md", page)]), Vec::<String>::new());
    }

    #[test]
    fn its_findings_come_in_order_the_about_last() {
        let text = "---\ncaptured: 2026-12-10 0800\nzz: 1\nitem:\nabout: \"[[gone]]\"\n---\n \n";
        let p = named(text);
        assert_eq!(
            said(&[(&p, text)]),
            [
                format!("{p}: unknown key `zz` (a capture holds captured, about, item)"),
                format!("{p}: `item` must be one non-empty value"),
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
    fn a_malformed_capture_that_comes_back_as_the_history_held_it_last_is_not_judged_again() {
        let listed = ["a", "b", "c", "d"].map(|name| path(&format!("raw/inbox/{name}.md")));
        let store = listed.iter().fold(MemoryStore::new(), |store, path| store.with(path.clone(), "as it was\n"));
        let last_removed = |path: &RelPath| match path.as_str() {
            "raw/inbox/a.md" => Ok(Some("as it was\n".to_owned())),
            "raw/inbox/b.md" => Ok(Some("as it was\n\n".to_owned())),
            "raw/inbox/c.md" => Ok(None),
            _ => Err("git log: gone".to_owned()),
        };
        let found = staged(&listed, &listed, &store, &last_removed);
        assert!(found.iter().all(Finding::is_error));
        let unread = "raw/inbox/d.md: what the history held of it last cannot be read (git log: gone)";
        let about = |name: &str| found.iter().filter(|f| f.to_string().contains(name)).count();
        assert_eq!(["a.md", "b.md", "c.md", "d.md"].map(about), [0, 2, 2, 3]);
        assert!(found.iter().any(|f| f.to_string().contains(unread)));
    }

    #[test]
    fn a_file_that_is_not_text_is_passed_over() {
        let listed = [path("raw/inbox/x.md")];
        let store = MemoryStore::new().with(path("raw/inbox/x.md"), b"\xff".to_vec());
        assert!(worktree(&listed, &store).is_empty());
    }
}
