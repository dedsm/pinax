use std::borrow::Cow;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

use crate::done::done;
use crate::frontmatter::{parse, serialize};
use crate::new::{NEXT_LINE, Store};
use crate::page::{Page, Value, strip};
use crate::schema::{Attention, Status};
use crate::set::{EditError, INVALID, Setting, StoreLinks, Unsetting, errors, invalid, read, set, unset};

pub(crate) const UPDATED: &str = "updated";

const NEXT: &str = "next";

const FINISHED: &str = "finished";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Status(Status),
    Due(Option<Date>),
    Focus(bool),
    Next(Option<String>),
    Finish { with_its_step: bool },
    Reopen(Status),
}

enum Edit {
    Set(&'static str, String),
    Unset(&'static str),
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FieldReplaced {
    field: String,
    was: Option<Value>,
    now: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct LinesReplaced {
    now: String,
    saying_now: usize,
    was: Vec<(usize, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replaced {
    fields: Vec<FieldReplaced>,
    lines: LinesReplaced,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    pub text: String,
    pub replaced: Replaced,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PutBack {
    Text(String),
    ChangedSince,
}

pub struct Over<'a> {
    pub files: &'a dyn StoreFiles,
    pub path: &'a RelPath,
    pub text: &'a str,
}

impl StoreFiles for Over<'_> {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        if path == self.path { Ok(self.text.as_bytes().to_vec()) } else { self.files.read_raw(path) }
    }
}

impl Change {
    fn edits(&self) -> Vec<Edit> {
        let held = |field, value: Option<String>| value.map_or(Edit::Unset(field), |value| Edit::Set(field, value));
        let status = |status: &Status| Edit::Set("status", status.name().to_owned());
        match self {
            Change::Status(to) => vec![status(to)],
            Change::Due(due) => vec![held("due", due.map(|due| due.to_string()))],
            Change::Focus(is_in_focus) => {
                vec![held("attention", is_in_focus.then(|| Attention::Focus.name().to_owned()))]
            }
            Change::Next(next) => vec![held(NEXT, next.clone())],
            Change::Finish { with_its_step: true } => vec![Edit::Unset(NEXT), Edit::Done],
            Change::Finish { with_its_step: false } => vec![Edit::Done],
            Change::Reopen(to) => vec![Edit::Unset(FINISHED), status(to)],
        }
    }

    fn holds_of(&self, page: &Page) -> bool {
        if *self == Change::Focus(false) {
            return page.text("attention") != Some(Attention::Focus.name());
        }
        let is_a_step = matches!(self, Change::Next(Some(_)));
        !is_a_step
            && self.edits().into_iter().all(|edit| match edit {
                Edit::Set(field, value) => page.get(field) == Some(&Value::Text(value)),
                Edit::Unset(field) => !page.has(field),
                Edit::Done => page.text("status") == Some(Status::Done.name()) && page.has(FINISHED),
            })
    }
}

impl Replaced {
    pub fn is_nothing(&self) -> bool {
        self.fields.is_empty() && self.lines.was.is_empty()
    }
}

pub fn change(
    change: &Change,
    path: &RelPath,
    store: &Store<'_>,
    links: &dyn StoreLinks,
    today: Date,
) -> Result<Option<Changed>, EditError> {
    let was = read(store.files, path)?;
    if change.holds_of(&was) {
        return Ok(None);
    }
    let mut text: Option<String> = None;
    for edit in change.edits() {
        let over = text.as_deref().map(|text| Over { files: store.files, path, text });
        let files = over.as_ref().map_or(store.files, |over| over);
        let store = &Store { files, listed: store.listed, extra: store.extra };
        let plan = match edit {
            Edit::Set(field, value) => set(&Setting::parse(path.as_str(), field, &value)?, path, store, links, today)?,
            Edit::Unset(field) => unset(&Unsetting::parse(field)?, path, store, today)?,
            Edit::Done => done(path, store, today)?,
        };
        text = plan.set().writes().first().map(|write| write.text.clone()).or(text);
    }
    let Some(mut now) = text.as_deref().and_then(parse) else { return Ok(None) };
    let fields = replaced(&was, &now);
    let (body, lines) = following(now.body(), &next_of(&was), &next_of(&now));
    now.set_body(body);
    Ok(Some(Changed { text: serialize(&now), replaced: Replaced { fields, lines } }))
}

fn replaced(was: &Page, now: &Page) -> Vec<FieldReplaced> {
    let added = now.order().iter().filter(|key| was.get(key).is_none());
    was.order()
        .iter()
        .chain(added)
        .filter(|key| was.get(key) != now.get(key))
        .map(|key| FieldReplaced { field: key.clone(), was: was.get(key).cloned(), now: now.get(key).cloned() })
        .collect()
}

fn next_of(page: &Page) -> String {
    page.get(NEXT).map(|next| strip(&next.to_python_str()).to_owned()).unwrap_or_default()
}

fn said_on(line: &str) -> &str {
    let said = strip(line.strip_prefix(NEXT_LINE).unwrap_or(line));
    let past_a_comment = said.strip_prefix("<!--").and_then(|rest| rest.split_once("-->")).map(|(_, rest)| rest);
    if past_a_comment == Some("") { "" } else { said }
}

fn next_lines(body: &str) -> impl Iterator<Item = &str> {
    body.lines().filter(|line| line.starts_with(NEXT_LINE))
}

fn with_next_lines(body: &str, mut to: impl FnMut(&str) -> Option<String>) -> String {
    let line = |whole| {
        let line = str::trim_end_matches(whole, ['\r', '\n']);
        let now = if line.starts_with(NEXT_LINE) { to(line) } else { None };
        now.map_or(Cow::Borrowed(whole), |now| Cow::Owned(format!("{now}{}", &whole[line.len()..])))
    };
    body.split_inclusive('\n').map(line).collect()
}

fn following(body: &str, was: &str, now: &str) -> (String, LinesReplaced) {
    if was == now {
        return (body.to_owned(), LinesReplaced::default());
    }
    let to = if now.is_empty() { NEXT_LINE.to_owned() } else { format!("{NEXT_LINE} {now}") };
    let (mut saying_now, mut replaced) = (0, Vec::new());
    let body = with_next_lines(body, |line| {
        let follows = said_on(line) == was;
        if follows {
            replaced.push((saying_now, line.to_owned()));
        }
        saying_now += usize::from(follows || line == to);
        follows.then(|| to.clone())
    });
    (body, LinesReplaced { now: to, saying_now, was: replaced })
}

impl LinesReplaced {
    fn put_back(&self, body: &str) -> String {
        if next_lines(body).filter(|line| *line == self.now).count() != self.saying_now {
            return body.to_owned();
        }
        let mut nth = 0;
        with_next_lines(body, |line| {
            if line != self.now {
                return None;
            }
            nth += 1;
            self.was.iter().find(|(at, _)| at + 1 == nth).map(|(_, was)| was.clone())
        })
    }
}

// D-055
pub fn put_back(replaced: &Replaced, path: &RelPath, store: &Store<'_>) -> Result<PutBack, EditError> {
    let mut page = read(store.files, path)?;
    let (kept, since): (Vec<&FieldReplaced>, Vec<&FieldReplaced>) =
        replaced.fields.iter().partition(|replaced| page.get(&replaced.field) == replaced.now.as_ref());
    if since.iter().any(|replaced| replaced.field != UPDATED) {
        return Ok(PutBack::ChangedSince);
    }
    for FieldReplaced { field, was, .. } in kept {
        match was {
            Some(was) => page.set(field, was.clone()),
            None => drop(page.remove(field)),
        }
    }
    page.set_body(replaced.lines.put_back(page.body()));
    let errors = errors(path, &page, store);
    if errors.is_empty() { Ok(PutBack::Text(serialize(&page))) } else { Err(invalid(INVALID, &errors)) }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pinax_kernel::finding::Finding;
    use pinax_kernel::store::MemoryStore;

    use super::*;

    struct NoLinks;

    impl StoreLinks for NoLinks {
        fn unresolved(&self, _: &RelPath, _: &str) -> Option<Finding> {
            None
        }

        fn cycles_through(&self, _: &[(RelPath, Page)], _: &RelPath) -> Vec<Finding> {
            Vec::new()
        }
    }

    const PAGE: &str = "---\ntitle: P\nkind: project\nstatus: planned\nowner: me\ncreated: 2026-12-01\nupdated: \
                        2026-12-01\n---\n\n# P\n";

    fn with<T>(text: &str, told: impl FnOnce(&RelPath, &Store<'_>) -> T) -> T {
        let path = RelPath::new("projects/p.md").expect("a path");
        let files = MemoryStore::new().with(path.clone(), text);
        let extra = BTreeSet::new();
        told(&path, &Store { files: &files, listed: std::slice::from_ref(&path), extra: &extra })
    }

    fn changed(text: &str, to: &Change) -> Option<Changed> {
        let today = "2026-12-09".parse().expect("a date");
        with(text, |path, store| change(to, path, store, &NoLinks, today)).expect("valid")
    }

    fn back(text: &str, replaced: &Replaced) -> PutBack {
        with(text, |path, store| put_back(replaced, path, store)).expect("valid")
    }

    #[test]
    fn a_change_says_each_field_it_replaced_and_putting_them_back_is_the_page_as_it_was() {
        let day: Date = "2026-12-20".parse().expect("a date");
        for (to, fields) in [
            (Change::Status(Status::Active), &["status", "updated", "started"][..]),
            (Change::Due(Some(day)), &["updated", "due"]),
            (Change::Focus(true), &["updated", "attention"]),
            (Change::Finish { with_its_step: true }, &["updated", "status", "finished"]),
        ] {
            let Changed { text, replaced } = changed(PAGE, &to).expect("a change");
            let mut named: Vec<&str> = replaced.fields.iter().map(|replaced| replaced.field.as_str()).collect();
            let mut fields = fields.to_vec();
            named.sort_unstable();
            fields.sort_unstable();
            assert_eq!(named, fields, "{to:?}");
            assert_eq!(changed(&text, &to), None, "{to:?} holds already");
            assert_eq!(back(&text, &replaced), PutBack::Text(PAGE.to_owned()), "{to:?}");
        }
        assert_eq!(changed(PAGE, &Change::Due(None)), None);
        assert_eq!(changed(PAGE, &Change::Focus(false)), None);
    }

    #[test]
    fn a_field_changed_since_is_never_put_back_and_updated_alone_stays() {
        let Changed { text, replaced } = changed(PAGE, &Change::Status(Status::Active)).expect("a change");
        assert_eq!(back(&text.replace("started: 2026-12-09", "started: 2026-12-02"), &replaced), PutBack::ChangedSince);
        let later = text.replace("updated: 2026-12-09", "updated: 2026-12-10");
        let PutBack::Text(text) = back(&later, &replaced) else { panic!("put back") };
        assert_eq!(text, PAGE.replace("updated: 2026-12-01", "updated: 2026-12-10"));
    }

    #[test]
    fn an_attention_of_another_kind_comes_back_with_the_focus_undone() {
        let tracked = PAGE.replace("owner: me", "attention: tracking\nowner: me");
        assert_eq!(changed(&tracked, &Change::Focus(false)), None);
        let Changed { text, replaced } = changed(&tracked, &Change::Focus(true)).expect("a change");
        let PutBack::Text(text) = back(&text, &replaced) else { panic!("put back") };
        assert!(text.contains("\nattention: tracking\n"), "{text}");
    }

    fn with_next(field: &str, lines: &str) -> String {
        PAGE.replace("owner: me", &format!("{field}owner: me")) + lines
    }

    #[test]
    fn a_line_that_says_the_next_step_follows_the_field_and_comes_back_with_it() {
        let next = |step: &str| Change::Next(Some(step.to_owned()));
        let lines =
            "\n**Next:** Ask \n**Next:** Ask Ann\n**Next:**\r\n- **Next:** Ask\n**Next:** <!-- a --> b <!-- c -->\n";
        let (set, unset) = ("next: Ask\n", "");
        for (field, to, want) in [
            (set, next("Go"), lines.replace("**Next:** Ask \n", "**Next:** Go\n")),
            (set, Change::Next(None), lines.replace("**Next:** Ask \n", "**Next:**\n")),
            (set, Change::Finish { with_its_step: true }, lines.replace("**Next:** Ask \n", "**Next:**\n")),
            (set, Change::Finish { with_its_step: false }, lines.to_owned()),
            (set, next("Ask"), lines.to_owned()),
            (unset, next("Go"), lines.replace("**Next:**\r\n", "**Next:** Go\r\n")),
        ] {
            let page = with_next(field, lines);
            let Changed { text, replaced } = changed(&page, &to).expect("a change");
            assert!(text.ends_with(&want), "{to:?}: {text}");
            assert_eq!(back(&text, &replaced), PutBack::Text(page), "{to:?}");
        }
        let template = with_next(unset, "\n**Next:** <!-- one action -->\n");
        let Changed { text, replaced } = changed(&template, &next("Go")).expect("a change");
        assert!(text.ends_with("\n**Next:** Go\n"), "{text}");
        assert_eq!(back(&text, &replaced), PutBack::Text(template.clone()));
        let above = text.replace("**Next:** Go", "**Next:** Stop\n**Next:** Go");
        let was_above = template.replace("**Next:** <!--", "**Next:** Stop\n**Next:** <!--");
        assert_eq!(back(&above, &replaced), PutBack::Text(was_above), "wherever it stands now");
        let since = text.replace("**Next:** Go", "**Next:** Stop");
        let PutBack::Text(text) = back(&since, &replaced) else { panic!("put back") };
        assert!(
            text.ends_with("\n**Next:** Stop\n") && !text.contains("\nnext:"),
            "a line written since stays: {text}"
        );
    }

    #[test]
    fn a_line_that_said_it_before_is_never_taken_for_the_one_changed() {
        let page = with_next("next: Ask\n", "\n**Next:** Go\n**Next:** Ask\n");
        let Changed { text, replaced } = changed(&page, &Change::Next(Some("Go".to_owned()))).expect("a change");
        assert_eq!(back(&text, &replaced), PutBack::Text(page));
        let since = text.replacen("**Next:** Go\n**Next:** Go", "**Next:** Go\n**Next:** Stop", 1);
        let PutBack::Text(text) = back(&since, &replaced) else { panic!("put back") };
        assert!(text.ends_with("\n**Next:** Go\n**Next:** Stop\n"), "{text}");
    }

    #[test]
    fn work_opened_again_keeps_no_day_it_was_finished() {
        let finished =
            PAGE.replace("status: planned", "status: done").replace("\n---\n\n", "\nfinished: 2026-12-02\n---\n\n");
        let Changed { text, replaced } = changed(&finished, &Change::Reopen(Status::Active)).expect("a change");
        assert!(text.contains("\nstatus: active\n") && text.contains("\nstarted: 2026-12-09\n"), "{text}");
        assert!(!text.contains("finished"), "{text}");
        assert_eq!(back(&text, &replaced), PutBack::Text(finished.clone()));
        let done = Change::Finish { with_its_step: false };
        assert_eq!(changed(&finished, &done), None, "it is finished already");
    }
}
