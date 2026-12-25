use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;

use crate::frontmatter::{parse, serialize};
use crate::new::Store;
use crate::page::{Page, Value};
use crate::schema::{Attention, Status};
use crate::set::{EditError, INVALID, Setting, StoreLinks, Unsetting, errors, invalid, read, set, unset};

const UPDATED: &str = "updated";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Status(Status),
    Due(Option<Date>),
    Focus(bool),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replaced {
    field: String,
    was: Option<Value>,
    now: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    pub text: String,
    pub replaced: Vec<Replaced>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PutBack {
    Text(String),
    ChangedSince,
}

impl Change {
    fn field(self) -> &'static str {
        match self {
            Change::Status(_) => "status",
            Change::Due(_) => "due",
            Change::Focus(_) => "attention",
        }
    }

    fn value(self) -> Option<String> {
        match self {
            Change::Status(status) => Some(status.name().to_owned()),
            Change::Due(due) => due.map(|due| due.to_string()),
            Change::Focus(is_in_focus) => is_in_focus.then(|| Attention::Focus.name().to_owned()),
        }
    }

    fn holds_of(self, page: &Page) -> bool {
        match self {
            Change::Focus(false) => page.text("attention") != Some(Attention::Focus.name()),
            _ => page.get(self.field()).cloned() == self.value().map(Value::Text),
        }
    }
}

pub fn change(
    change: Change,
    path: &RelPath,
    store: &Store<'_>,
    links: &dyn StoreLinks,
    today: Date,
) -> Result<Option<Changed>, EditError> {
    let was = read(store.files, path)?;
    if change.holds_of(&was) {
        return Ok(None);
    }
    let plan = match change.value() {
        Some(value) => set(&Setting::parse(path.as_str(), change.field(), &value)?, path, store, links, today)?,
        None => unset(&Unsetting::parse(change.field())?, path, store, today)?,
    };
    Ok(plan
        .set()
        .writes()
        .first()
        .map(|write| Changed { replaced: replaced(&was, &write.text), text: write.text.clone() }))
}

fn replaced(was: &Page, text: &str) -> Vec<Replaced> {
    let Some(now) = parse(text) else { return Vec::new() };
    let added = now.order().iter().filter(|key| was.get(key).is_none());
    was.order()
        .iter()
        .chain(added)
        .filter(|key| was.get(key) != now.get(key))
        .map(|key| Replaced { field: key.clone(), was: was.get(key).cloned(), now: now.get(key).cloned() })
        .collect()
}

pub fn put_back(replaced: &[Replaced], path: &RelPath, store: &Store<'_>) -> Result<PutBack, EditError> {
    let mut page = read(store.files, path)?;
    let (kept, since): (Vec<&Replaced>, Vec<&Replaced>) =
        replaced.iter().partition(|replaced| page.get(&replaced.field) == replaced.now.as_ref());
    if since.iter().any(|replaced| replaced.field != UPDATED) {
        return Ok(PutBack::ChangedSince);
    }
    for Replaced { field, was, .. } in kept {
        match was {
            Some(was) => page.set(field, was.clone()),
            None => drop(page.remove(field)),
        }
    }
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

    fn changed(text: &str, to: Change) -> Option<Changed> {
        let today = "2026-12-09".parse().expect("a date");
        with(text, |path, store| change(to, path, store, &NoLinks, today)).expect("valid")
    }

    fn back(text: &str, replaced: &[Replaced]) -> PutBack {
        with(text, |path, store| put_back(replaced, path, store)).expect("valid")
    }

    #[test]
    fn a_change_says_each_field_it_replaced_and_putting_them_back_is_the_page_as_it_was() {
        let day: Date = "2026-12-20".parse().expect("a date");
        for (to, fields) in [
            (Change::Status(Status::Active), &["status", "updated", "started"][..]),
            (Change::Due(Some(day)), &["updated", "due"]),
            (Change::Focus(true), &["updated", "attention"]),
        ] {
            let Changed { text, replaced } = changed(PAGE, to).expect("a change");
            let mut named: Vec<&str> = replaced.iter().map(|replaced| replaced.field.as_str()).collect();
            let mut fields = fields.to_vec();
            named.sort_unstable();
            fields.sort_unstable();
            assert_eq!(named, fields, "{to:?}");
            assert_eq!(changed(&text, to), None, "{to:?} holds already");
            assert_eq!(back(&text, &replaced), PutBack::Text(PAGE.to_owned()), "{to:?}");
        }
        assert_eq!(changed(PAGE, Change::Due(None)), None);
        assert_eq!(changed(PAGE, Change::Focus(false)), None);
    }

    #[test]
    fn a_field_changed_since_is_never_put_back_and_updated_alone_stays() {
        let Changed { text, replaced } = changed(PAGE, Change::Status(Status::Active)).expect("a change");
        assert_eq!(back(&text.replace("started: 2026-12-09", "started: 2026-12-02"), &replaced), PutBack::ChangedSince);
        let later = text.replace("updated: 2026-12-09", "updated: 2026-12-10");
        let PutBack::Text(text) = back(&later, &replaced) else { panic!("put back") };
        assert_eq!(text, PAGE.replace("updated: 2026-12-01", "updated: 2026-12-10"));
    }

    #[test]
    fn an_attention_of_another_kind_comes_back_with_the_focus_undone() {
        let tracked = PAGE.replace("owner: me", "attention: tracking\nowner: me");
        assert_eq!(changed(&tracked, Change::Focus(false)), None);
        let Changed { text, replaced } = changed(&tracked, Change::Focus(true)).expect("a change");
        let PutBack::Text(text) = back(&text, &replaced) else { panic!("put back") };
        assert!(text.contains("\nattention: tracking\n"), "{text}");
    }
}
