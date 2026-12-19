//! A note leaving raw/ as an event page (brain.py 4759–4782, `_adopt_event`, and `cmd_mv`'s rules for raw/,
//! 5067–5098). raw/ holds what was exchanged, received or sent and frozen as sent, and never changes; a note written
//! for oneself that was filed there by mistake (a prep, a call script) is the one file that leaves it, adopted as an
//! event page in resources/: its frontmatter stamped, or kept and tagged when it has some.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use regex::Regex;

use crate::frontmatter::parse;
use crate::page::{Page, PageRef, Value, stem};
use crate::schema::{Bucket, Kind, ShapeTag, Status};
use crate::shapes::INBOX_DIR;
use crate::slug::{date_prefix, title_case};
use crate::validate::{self, RAW_DIR, validate_page};

/// What an event page is.
const KIND: Kind = Kind::Resource;

/// The bucket an adopted note goes to: its kind's.
pub fn bucket() -> Bucket {
    KIND.bucket()
}

/// A note's first heading (brain's `^#\s+(.+?)\s*$`, multi-line).
static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#\s+(.+?)\s*$").expect("a valid pattern"));

/// Whether `path` is under raw/.
pub fn is_raw(path: &RelPath) -> bool {
    path.as_str().strip_prefix(RAW_DIR).is_some_and(|rest| rest.starts_with('/'))
}

/// Whether the file of raw/ at `path` may leave it, `event` being whether it is asked to as an event page: only then,
/// and never an inbox capture, which is filed into a page instead.
pub fn may_leave(path: &RelPath, event: bool) -> Result<(), Refusal> {
    if !event {
        let why = format!(
            "'{path}' is in raw/, which is immutable — only a note you wrote for yourself may leave it, as an event \
             page: add --event"
        );
        return Err(Refusal::new(RefusalCode::BadValue, why));
    }
    if path.as_str().starts_with(INBOX_DIR) {
        let why = format!("{path} is an inbox capture — file it into a page and delete it instead");
        return Err(Refusal::new(RefusalCode::BadValue, why));
    }
    Ok(())
}

/// The store an adopted note is checked in: its files, those git sees (the note at its new path among them), and the
/// fields it declares.
#[derive(Clone, Copy)]
pub struct Store<'a> {
    pub files: &'a dyn StoreFiles,
    pub listed: &'a [RelPath],
    pub extra: &'a BTreeSet<String>,
}

/// The event page the note `text`, moved to `path`, becomes, `parent` being the page it serves when one is given and
/// `today` the clock's day. A note without frontmatter gets it: its title from its first heading (else its file name,
/// dashes made spaces, in title case), `kind: resource`, `status: done`, `owner: me`, `created` the date its file name
/// starts with (the day it was written; else today) and `updated` today. Either way it is tagged `event` (the tags
/// sorted, once each) and its `parent` set (a bare one made `[[…]]`). InvalidPage when the page that makes breaks the
/// schema: nothing has moved yet.
pub fn adopt(
    path: &RelPath,
    text: &str,
    parent: Option<&str>,
    store: &Store<'_>,
    today: Date,
) -> Result<Page, Refusal> {
    let mut page = parse(text).unwrap_or_else(|| fresh(path, text, today));
    let mut tags: Vec<String> = match page.get("tags") {
        Some(Value::List(items)) => items.clone(),
        Some(Value::Text(t)) if !t.is_empty() => vec![t.clone()],
        _ => Vec::new(),
    };
    tags.push(ShapeTag::Event.name().to_owned());
    tags.sort();
    tags.dedup();
    page.set("tags", Value::List(tags));
    if let Some(parent) = parent.filter(|p| !p.is_empty()) {
        page.set("parent", Value::Text(PageRef::written(parent)));
    }
    let checked = validate::Store { files: store.files, listed: store.listed };
    let errors: Vec<String> = validate_page(path, Some(&page), true, store.extra, checked)
        .into_iter()
        .filter(|f| f.is_error())
        .map(|f| f.to_string())
        .collect();
    if !errors.is_empty() {
        let why = format!(
            "the adopted frontmatter would be invalid (fix the note by hand, then run this again):\n  {}",
            errors.join("\n  ")
        );
        return Err(Refusal::new(RefusalCode::InvalidPage, why));
    }
    Ok(page)
}

/// The frontmatter a note without any gets, its whole text its body.
fn fresh(path: &RelPath, text: &str, today: Date) -> Page {
    let name = stem(path.as_str());
    let title = HEADING
        .captures(text)
        .and_then(|c| c.get(1))
        .map_or_else(|| title_case(&name.replace('-', " ")), |m| m.as_str().to_owned());
    let written = date_prefix(name).and_then(|n| name[..n - 1].parse::<Date>().ok()).unwrap_or(today);
    let mut page = Page::new(Vec::new(), Vec::new(), text.to_owned());
    for (key, value) in [
        ("title", title),
        ("kind", KIND.name().to_owned()),
        ("status", Status::Done.name().to_owned()),
        ("owner", "me".to_owned()),
        ("created", written.to_string()),
        ("updated", today.to_string()),
    ] {
        page.set(key, Value::Text(value));
    }
    page
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::frontmatter::serialize;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn today() -> Date {
        "2026-01-15".parse().expect("a date")
    }

    fn adopted(at: &str, text: &str, parent: Option<&str>) -> Result<String, String> {
        let files = MemoryStore::new();
        let extra = BTreeSet::new();
        let listed = [path(at)];
        let store = Store { files: &files, listed: &listed, extra: &extra };
        adopt(&path(at), text, parent, &store, today()).map(|p| serialize(&p)).map_err(|r| r.to_string())
    }

    #[test]
    fn only_an_event_leaves_raw_and_never_from_the_inbox() {
        assert!(is_raw(&path("raw/a.md")) && !is_raw(&path("resources/raw/a.md")));
        assert_eq!(may_leave(&path("raw/a.md"), true), Ok(()));
        assert_eq!(may_leave(&path("raw/a.md"), false).map_err(|r| r.code()), Err(RefusalCode::BadValue));
        assert_eq!(may_leave(&path("raw/inbox/a.md"), true).map_err(|r| r.code()), Err(RefusalCode::BadValue));
    }

    #[test]
    fn a_note_without_frontmatter_is_stamped() {
        let got = adopted("resources/2025-12-31-prep.md", "intro\n# Prep  \n", Some("p"));
        assert_eq!(
            got,
            Ok("---\ntitle: Prep\nkind: resource\nstatus: done\nowner: me\ncreated: 2025-12-31\nupdated: 2026-01-15\n\
                parent: \"[[p]]\"\ntags: [event]\n---\n\nintro\n# Prep  \n"
                .to_owned())
        );
        let got = adopted("resources/2025-13-01-x.md", "x\n", None).expect("adopted");
        assert!(got.contains("title: 2025 13 01 X\n") && got.contains("created: 2026-01-15\n"), "{got}");
    }

    #[test]
    fn a_note_with_frontmatter_keeps_it_and_is_tagged_once() {
        let text = "---\ntitle: T\nkind: resource\nstatus: done\nowner: me\ncreated: 2025-01-01\nupdated: 2025-01-01\n\
                    tags: [z, event]\n---\nbody\n";
        let got = adopted("resources/t.md", text, Some("[[q]]")).expect("adopted");
        assert!(got.contains("updated: 2025-01-01\nparent: \"[[q]]\"\ntags: [event, z]\n"), "{got}");
    }

    #[test]
    fn an_invalid_adoption_is_refused() {
        let text = "---\ntitle: T\nkind: resource\nstatus: done\nowner: me\ncreated: 2025-01-01\nupdated: soon\n---\n";
        let got = adopted("resources/t.md", text, None);
        assert!(got.is_err_and(|e| e.starts_with("the adopted frontmatter would be invalid")));
    }
}
