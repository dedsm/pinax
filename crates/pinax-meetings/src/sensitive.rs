//! The sensitive set (brain.py 5247–5280 and 4796–4806, `_person_subject`, `_sensitive_kind`, `_sensitive_paths` and
//! `_stem_is_neutral`): the pages whose very file name would say who they are about, and where each belongs.
//!
//! A series (tagged `series`), a meeting page (one whose `parent` is a series) and a report (a perf-review or evidence
//! page whose `subject` is a person, not `me`) are the whole list: nothing else gets a neutral id. A series and a
//! report sit directly under their bucket at their neutral stem; a meeting page at `resources/<series id>/<date>-<series id>.md`, its date from
//! its file name.

use std::collections::BTreeMap;

use pinax_config::switches::{ContextSwitch, Switch};
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, Value, stem, strip};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::neutral::is_neutral;

/// Whether the meetings and reviews commands run, `setting` being `contexts.meetings` in force: refused with
/// ContextOff when it is `off`. `auto` turns the context on when the store has series, perf or evidence pages, and
/// every command here works on one (a series `new` creates, a sensitive page `mv --neutral` renames, the sensitive
/// pages N1 and N2 judge), so under `auto` they run, and with no such page they find nothing.
pub fn switched_on(setting: Switch) -> Result<(), Refusal> {
    match setting {
        Switch::Off => Err(Refusal::new(
            RefusalCode::ContextOff,
            format!(
                "meetings and reviews are switched off ({} = off): set it to auto or on to use series, meetings and \
                 neutral IDs",
                ContextSwitch::Meetings.key()
            ),
        )),
        Switch::Auto | Switch::On => Ok(()),
    }
}

/// What makes a page sensitive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitive {
    /// A series.
    Series,
    /// A meeting page of a series.
    Meeting,
    /// A perf-review or evidence page about a person.
    Report,
}

/// Whether `page`'s `subject` names someone other than its owner.
pub fn person_subject(page: &Page) -> bool {
    matches!(page.get("subject"), Some(Value::Text(subject)) if !matches!(strip(subject), "" | "me"))
}

/// What makes `page` sensitive, `index` resolving its `parent`, or none.
pub fn kind(page: &Page, index: &RefIndex<'_>) -> Option<Sensitive> {
    if ShapeTag::Series.on(page) {
        return Some(Sensitive::Series);
    }
    if (ShapeTag::PerfReview.on(page) || ShapeTag::Evidence.on(page)) && person_subject(page) {
        return Some(Sensitive::Report);
    }
    index.parent_of(page).filter(|(_, parent)| ShapeTag::Series.on(parent)).map(|_| Sensitive::Meeting)
}

/// Every sensitive page of `pages` (the store's pages with frontmatter), by path.
pub fn set(pages: &[(RelPath, Page)]) -> BTreeMap<RelPath, Sensitive> {
    let index = RefIndex::of(pages);
    pages.iter().filter_map(|(path, page)| Some((path.clone(), kind(page, &index)?))).collect()
}

/// A meeting page's date: the date its file name at `path` starts with.
pub fn meeting_date(path: &RelPath) -> Option<Date> {
    let name = stem(path.as_str());
    name.get(..11).filter(|p| p.ends_with('-')).and_then(|p| p[..10].parse().ok())
}

/// Where a meeting page of the series `series_id` on `date` sits.
pub fn meeting_path(series_id: &str, date: Date) -> RelPath {
    RelPath::new(&format!("resources/{series_id}/{date}-{series_id}.md")).expect("a store path")
}

/// Whether the page `page` at `path`, sensitive as `kind` says, already sits at its neutral path: a series and a
/// report directly under its bucket by a neutral stem (`<bucket>/<id>.md`), a meeting page at its series' path for its
/// date. The whole path is judged, never the stem alone: git-crypt leaves every folder name in plaintext, so a neutral
/// stem in a folder that names the person (`resources/jane-doe/n-7k3q9x.md`) still says who the page is about (brain
/// judged the stem alone, `_stem_is_neutral`: a bug this does not keep).
pub fn at_neutral_path(path: &RelPath, page: &Page, kind: Sensitive, index: &RefIndex<'_>) -> bool {
    if kind != Sensitive::Meeting {
        return path.as_str().split('/').count() == 2 && is_neutral(stem(path.as_str()));
    }
    let Some((series, _)) = index.parent_of(page) else { return false };
    let id = stem(series.as_str());
    is_neutral(id) && meeting_date(path).is_some_and(|date| meeting_path(id, date) == *path)
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;
    use pinax_pages::resolve::store_pages;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    /// The page `front` makes, read as the store reads one (Pages' `store_pages` over the kernel's in-memory store).
    fn page(front: &str) -> Page {
        let at = path("resources/x.md");
        let store = MemoryStore::new().with(at.clone(), format!("---\n{front}---\n"));
        store_pages(&[at], &store).pop().expect("a page").1
    }

    #[test]
    fn off_is_refused_and_auto_and_on_run() {
        assert_eq!(switched_on(Switch::Off).map_err(|r| r.code()), Err(RefusalCode::ContextOff));
        assert!(switched_on(Switch::Auto).is_ok() && switched_on(Switch::On).is_ok());
    }

    #[test]
    fn the_whole_list() {
        let pages = vec![
            (path("resources/n-0000a1.md"), page("tags: [series]\n")),
            (path("resources/n-0000a1/2026-12-09-n-0000a1.md"), page("parent: \"[[n-0000a1]]\"\n")),
            (path("resources/r.md"), page("tags: [perf-review]\nsubject: \"[[pat]]\"\n")),
            (path("resources/mine.md"), page("tags: [evidence]\nsubject: me\n")),
            (path("resources/pat.md"), page("tags: [person]\n")),
            (path("projects/p.md"), page("parent: \"[[pat]]\"\n")),
        ];
        let found = set(&pages);
        assert_eq!(
            found.into_iter().map(|(p, k)| (p.as_str().to_owned(), k)).collect::<Vec<_>>(),
            [
                ("resources/n-0000a1.md".to_owned(), Sensitive::Series),
                ("resources/n-0000a1/2026-12-09-n-0000a1.md".to_owned(), Sensitive::Meeting),
                ("resources/r.md".to_owned(), Sensitive::Report),
            ]
        );
        let index = RefIndex::of(&pages);
        assert!(at_neutral_path(&pages[1].0, &pages[1].1, Sensitive::Meeting, &index));
        assert!(!at_neutral_path(&pages[2].0, &pages[2].1, Sensitive::Report, &index));
    }

    #[test]
    fn a_meeting_date_is_its_file_names_prefix() {
        assert_eq!(meeting_date(&path("resources/x/2026-12-09-x.md")), "2026-12-09".parse().ok());
        assert_eq!(meeting_date(&path("resources/x/standup.md")), None);
        assert_eq!(meeting_date(&path("resources/2026-13-09-x.md")), None);
    }
}
