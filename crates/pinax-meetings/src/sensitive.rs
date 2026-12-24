use std::collections::BTreeMap;

use pinax_config::switches::{ContextSwitch, Switch};
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, Value, stem, strip};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::neutral::is_neutral;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outward<'p> {
    Title,
    Neutral(&'p str),
    Nameless,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitive {
    Series,
    Meeting,
    Report,
}

pub fn person_subject(page: &Page) -> bool {
    matches!(page.get("subject"), Some(Value::Text(subject)) if !matches!(strip(subject), "" | "me"))
}

pub fn kind(page: &Page, index: &RefIndex<'_>) -> Option<Sensitive> {
    if ShapeTag::Series.on(page) {
        return Some(Sensitive::Series);
    }
    if (ShapeTag::PerfReview.on(page) || ShapeTag::Evidence.on(page)) && person_subject(page) {
        return Some(Sensitive::Report);
    }
    index.parent_of(page).filter(|(_, parent)| ShapeTag::Series.on(parent)).map(|_| Sensitive::Meeting)
}

pub fn set(pages: &[(RelPath, Page)]) -> BTreeMap<RelPath, Sensitive> {
    let index = RefIndex::of(pages);
    pages.iter().filter_map(|(path, page)| Some((path.clone(), kind(page, &index)?))).collect()
}

pub fn outward<'p>(path: &'p RelPath, sensitive: &BTreeMap<RelPath, Sensitive>) -> Outward<'p> {
    match path.as_str().split('/').map(stem).find(|name| is_neutral(name)) {
        Some(id) => Outward::Neutral(id),
        None if sensitive.contains_key(path) => Outward::Nameless,
        None => Outward::Title,
    }
}

pub fn meeting_date(path: &RelPath) -> Option<Date> {
    let name = stem(path.as_str());
    name.get(..11).filter(|p| p.ends_with('-')).and_then(|p| p[..10].parse().ok())
}

pub fn meeting_path(series_id: &str, date: Date) -> RelPath {
    RelPath::new(&format!("resources/{series_id}/{date}-{series_id}.md")).expect("a store path")
}

// D-042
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
    fn what_may_leave_the_store_of_a_page_is_its_neutral_id_when_its_path_holds_one() {
        let sensitive = BTreeMap::from([(path("resources/kept.md"), Sensitive::Report)]);
        for (at, name) in [
            ("resources/n-0000a1.md", Outward::Neutral("n-0000a1")),
            ("resources/n-0000a1/2026-12-09-n-0000a1.md", Outward::Neutral("n-0000a1")),
            ("resources/kept.md", Outward::Nameless),
            ("projects/p.md", Outward::Title),
        ] {
            assert_eq!(outward(&path(at), &sensitive), name, "{at}");
        }
    }

    #[test]
    fn a_meeting_date_is_its_file_names_prefix() {
        assert_eq!(meeting_date(&path("resources/x/2026-12-09-x.md")), "2026-12-09".parse().ok());
        assert_eq!(meeting_date(&path("resources/x/standup.md")), None);
        assert_eq!(meeting_date(&path("resources/2026-13-09-x.md")), None);
    }
}
