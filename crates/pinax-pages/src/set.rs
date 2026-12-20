//! `pinax set PAGE FIELD VALUE` and `pinax unset PAGE FIELD` (brain.py 4365–4419 and 4468–4631: `SETTABLE`,
//! `_coerce_field`, `_store_findings`, `_plan_set`, `_plan_unset`): one field of one page rewritten in place, planned
//! as a write set.
//!
//! `set` takes a field the registry marks settable and a value that is not blank (`Setting::parse`, before the page is
//! read). The value is coerced by the field: a status or an attention must be one of the schema's names, a date
//! field takes `today` for the clock's date, a shape field is coerced by its row (stripped; a reference wrapped in
//! `[[ ]]`, a list of them from a comma list; refused with the row's reason), a bare `parent` is made a reference,
//! and any other core field takes the value as given. A status that crosses into active or done stamps `started` or
//! `finished` when the page has none. `updated` is today. The page is refused when the write would break it: its
//! validation's errors, and for `with`, `subject` or `parent` what only the whole store can say (a reference that
//! names no single file, a `with` or `subject` that names no person, a parent loop through it), and for a goal's
//! `horizon` or `parent` a horizon nesting error it would add.
//!
//! `unset` removes any field but a required one, re-validated the same way; a field the page lacks is no write.
//!
//! `add_item` adds one item to a list field (`track`'s claim in `repos`), `updated` stamped and the page re-validated
//! the same way, with the findings of a rule another context owns on it beside its own.

use pinax_kernel::date::Date;
use pinax_kernel::finding::Finding;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;

use crate::field_findings::bad_value;
use crate::fields::{FIELDS, Field, FieldType, field};
use crate::frontmatter::{parse, serialize};
use crate::horizon;
use crate::new::{Store, on_disk};
use crate::page::{Page, PageRef, Value, strip};
use crate::plan::{Plan, Unreadable};
use crate::py;
use crate::resolve::ref_target;
use crate::schema::{Attention, Kind, Status};
use crate::validate::{self, REQUIRED, ref_values, refers_to, validate_page};

/// What only the Links context can say about a page a writer is about to save: the writer asks, the caller answers.
pub trait StoreLinks {
    /// The error on the page at `path` when `target`, a reference it holds, names no single file of the store (a
    /// broken or an ambiguous link).
    fn unresolved(&self, path: &RelPath, target: &str) -> Option<Finding>;

    /// An error for each loop of `parent` among `pages` (the store's pages with frontmatter) through the page at
    /// `path`.
    fn cycles_through(&self, pages: &[(RelPath, Page)], path: &RelPath) -> Vec<Finding>;
}

/// Why a writer of one page writes nothing: a refusal with its code, or a file it had to read and could not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    Refused(Refusal),
    Unreadable(Unreadable),
}

impl From<Unreadable> for EditError {
    fn from(unreadable: Unreadable) -> EditError {
        EditError::Unreadable(unreadable)
    }
}

impl From<Refusal> for EditError {
    fn from(refusal: Refusal) -> EditError {
        EditError::Refused(refusal)
    }
}

/// A BadValue refusal saying `why`.
pub(crate) fn bad(why: impl Into<String>) -> EditError {
    EditError::Refused(Refusal::new(RefusalCode::BadValue, why))
}

/// The page at `path`, read from the store's files: Unreadable when it cannot be read as text, NoFrontmatter when it
/// has none.
pub fn read(files: &dyn StoreFiles, path: &RelPath) -> Result<Page, EditError> {
    let text =
        files.read_text(path).map_err(|error| EditError::Unreadable(Unreadable { path: path.clone(), error }))?;
    parse(&text).ok_or_else(|| Refusal::new(RefusalCode::NoFrontmatter, format!("{path} has no frontmatter")).into())
}

/// The errors of validating `page`, about to be saved at `path` in `store`.
pub(crate) fn errors(path: &RelPath, page: &Page, store: &Store<'_>) -> Vec<Finding> {
    let at = validate::Store { files: store.files, listed: store.listed };
    validate_page(path, Some(page), true, store.extra, at, None).into_iter().filter(Finding::is_error).collect()
}

/// The InvalidPage refusal of `errors`, under `head`.
pub(crate) fn invalid(head: &str, errors: &[Finding]) -> EditError {
    let said: Vec<String> = errors.iter().map(ToString::to_string).collect();
    Refusal::new(RefusalCode::InvalidPage, format!("{head}\n  {}", said.join("\n  "))).into()
}

/// What a writer says when a page would be saved broken.
pub(crate) const INVALID: &str = "refusing to write invalid page:";

/// Whether `page` is a goal.
fn is_goal(page: &Page) -> bool {
    page.text("kind") == Some(Kind::Goal.name())
}

/// Whether the page has a value for `key` that Python reads as true.
fn truthy(page: &Page, key: &str) -> bool {
    page.get(key).is_some_and(|v| !v.is_falsy())
}

/// A frontmatter value of text.
fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

/// What `set` is asked to write: a settable field and a value that is not blank, as given.
#[derive(Clone, Debug)]
pub struct Setting {
    field: &'static Field,
    value: String,
}

impl Setting {
    /// `field` set to `value` on the page `named` names (named only for the remedy of an empty value): FieldNotSettable
    /// unless the registry marks the field settable, BadValue when the value is blank.
    pub fn parse(named: &str, field_name: &str, value: &str) -> Result<Setting, Refusal> {
        let Some(field) = field(field_name).filter(|f| f.settable) else {
            let mut settable: Vec<String> = FIELDS.iter().filter(|f| f.settable).map(|f| f.name.to_owned()).collect();
            settable.sort();
            let why =
                format!("field '{field_name}' is not settable via `set` (settable: {})", py::repr_list(&settable));
            return Err(Refusal::new(RefusalCode::FieldNotSettable, why));
        };
        // An empty value would write `next: ` and read as set to every query: removal is `unset`'s job.
        if strip(value).is_empty() {
            let why = format!("empty value for '{field_name}' — use `pinax unset {named} {field_name}` to remove it");
            return Err(Refusal::new(RefusalCode::BadValue, why));
        }
        Ok(Setting { field, value: value.to_owned() })
    }
}

/// The value a shape field takes from the command line's text (brain's `_coerce_field`): stripped; a list of
/// references from a comma list, a reference wrapped in `[[ ]]` (`me` stays), a date `today` the clock's date; refused
/// with the row's reason.
fn coerce(f: &Field, value: &str, today: Date) -> Result<Value, EditError> {
    let value = strip(value);
    let candidate = match f.ty {
        FieldType::Refs => {
            Value::List(value.split(',').map(strip).filter(|x| !x.is_empty()).map(PageRef::written).collect())
        }
        FieldType::Ref if value == "me" => text(value),
        FieldType::Ref => Value::Text(PageRef::written(value)),
        FieldType::Date if value == "today" => Value::Text(today.to_string()),
        _ => text(value),
    };
    match bad_value(f, &candidate) {
        Some(why) => Err(bad(format!("{} {why}", f.name))),
        None => Ok(candidate),
    }
}

/// The plan that writes `setting` on the page at `path` in `store`, today being `today`, `links` answering for the
/// Links context.
pub fn set(
    setting: &Setting,
    path: &RelPath,
    store: &Store<'_>,
    links: &dyn StoreLinks,
    today: Date,
) -> Result<Plan, EditError> {
    let mut page = read(store.files, path)?;
    let (f, value) = (setting.field, setting.value.as_str());
    let new_value = match f.name {
        "status" => {
            let Ok(status) = value.parse::<Status>() else {
                let names: Vec<String> = Status::NAMES.iter().map(|n| (*n).to_owned()).collect();
                return Err(bad(format!("status must be one of {}", py::repr_list(&names))));
            };
            // Only a status that crosses into active or done is a lifecycle event: re-setting the one the page has
            // invents no date (an area is active without ever having started).
            if page.get("status") != Some(&text(value)) {
                let stamp = match status {
                    Status::Active => Some("started"),
                    Status::Done => Some("finished"),
                    _ => None,
                };
                if let Some(key) = stamp.filter(|key| !truthy(&page, key)) {
                    page.set(key, Value::Text(today.to_string()));
                }
            }
            text(value)
        }
        "attention" => {
            if value.parse::<Attention>().is_err() {
                let names: Vec<String> = Attention::NAMES.iter().map(|n| (*n).to_owned()).collect();
                let why = format!("attention must be one of {} (unset it for ordinary work)", py::repr_list(&names));
                return Err(bad(why));
            }
            text(value)
        }
        _ if f.core && f.ty == FieldType::Date => {
            // `today`, so a caller never hand-types a date (and never copies one out of the store).
            let value = if value == "today" { today.to_string() } else { value.to_owned() };
            if value.parse::<Date>().is_err() {
                return Err(bad(format!("{} must be an ISO YYYY-MM-DD date (or 'today')", f.name)));
            }
            Value::Text(value)
        }
        _ if !f.core => coerce(f, value, today)?,
        // A parent is a reference: written as one, the gate sees it.
        "parent" => Value::Text(PageRef::written(value)),
        _ => text(value),
    };
    let shown = match &new_value {
        Value::List(items) => items.join(", "),
        Value::Text(v) => v.clone(),
    };
    page.set(f.name, new_value);
    page.set("updated", Value::Text(today.to_string()));

    let mut errors = errors(path, &page, store);
    if f.refers_to.is_some() || f.name == "parent" {
        errors.extend(store_findings(path, &page, store, links)?);
    }
    if ["horizon", "parent"].contains(&f.name) && is_goal(&page) {
        errors.extend(horizon::added(&on_disk(store)?, path, &page));
    }
    if !errors.is_empty() {
        return Err(invalid(INVALID, &errors));
    }
    let mut plan = Plan::default();
    plan.put(store.files, path.clone(), serialize(&page));
    plan.say(format!("{path}: {} = {shown}", f.name));
    Ok(plan)
}

/// What only the whole store can say about `page`, about to be saved at `path` (brain's `_store_findings`): each
/// reference of a field that must name a person (`with`, `subject`: the registry's `refers_to`) that names no single
/// file, each that names a page that is not a person, and each parent loop through it. The page takes the place of its copy on disk.
fn store_findings(
    path: &RelPath,
    page: &Page,
    store: &Store<'_>,
    links: &dyn StoreLinks,
) -> Result<Vec<Finding>, Unreadable> {
    let mut found = Vec::new();
    for referring in FIELDS.iter().filter(|f| f.refers_to.is_some()) {
        for reference in ref_values(page.get(referring.name)).into_iter().filter(|r| strip(r) != "me") {
            found.extend(links.unresolved(path, ref_target(reference)));
        }
    }
    let pages = with_page(on_disk(store)?, path, page);
    found.extend(refers_to(&pages).into_iter().filter(|f| f.path.as_ref() == Some(path)));
    found.extend(links.cycles_through(&pages, path));
    Ok(found)
}

/// The store's pages `on_disk`, `page` in the place of its copy at `path`, or after them.
pub(crate) fn with_page(on_disk: Vec<(RelPath, Page)>, path: &RelPath, page: &Page) -> Vec<(RelPath, Page)> {
    let mut pages: Vec<(RelPath, Page)> = on_disk.into_iter().filter(|(p, _)| p != path).collect();
    pages.push((path.clone(), page.clone()));
    pages
}

/// What `unset` is asked to remove: any field but a required one.
#[derive(Clone, Debug)]
pub struct Unsetting(String);

impl Unsetting {
    /// `field`, removed: FieldNotSettable when it is required (removing it would leave the page invalid).
    pub fn parse(field: &str) -> Result<Unsetting, Refusal> {
        if REQUIRED.contains(&field) {
            let required: Vec<String> = REQUIRED.iter().map(|r| (*r).to_owned()).collect();
            let why = format!("cannot unset required field '{field}' (required: {})", py::repr_list(&required));
            return Err(Refusal::new(RefusalCode::FieldNotSettable, why));
        }
        Ok(Unsetting(field.to_owned()))
    }
}

/// The plan that removes `unsetting`'s field from the page at `path` in `store`, today being `today`: no write when
/// the page lacks it.
pub fn unset(unsetting: &Unsetting, path: &RelPath, store: &Store<'_>, today: Date) -> Result<Plan, EditError> {
    let field = unsetting.0.as_str();
    let mut page = read(store.files, path)?;
    let mut plan = Plan::default();
    if !page.remove(field) {
        plan.say(format!("{path}: {field} already unset"));
        return Ok(plan);
    }
    page.set("updated", Value::Text(today.to_string()));
    let mut errors = errors(path, &page, store);
    // Unsetting a goal's horizon makes it a quarter goal: the nesting rule holds here as in `set` and `new`.
    if ["horizon", "parent"].contains(&field) && is_goal(&page) {
        errors.extend(horizon::added(&on_disk(store)?, path, &page));
    }
    if !errors.is_empty() {
        return Err(invalid(INVALID, &errors));
    }
    plan.put(store.files, path.clone(), serialize(&page));
    plan.say(format!("{path}: {field} unset"));
    Ok(plan)
}

/// The plan that adds `item` to the list field `field` of the page at `path` in `store`, after the items it holds,
/// today being `today`: `updated` is today, and the page is refused when the write would break it, by its validation's
/// errors and the errors `more` finds on it (a rule another context owns, such as a workspace claim's), or when the
/// field holds a value that is no list, which is kept. It says nothing: the caller words what it did.
pub fn add_item(
    path: &RelPath,
    field: &str,
    item: &str,
    store: &Store<'_>,
    today: Date,
    more: &dyn Fn(&Page) -> Vec<Finding>,
) -> Result<Plan, EditError> {
    let mut page = read(store.files, path)?;
    let mut items = match page.get(field) {
        Some(Value::List(items)) => items.clone(),
        None => Vec::new(),
        // a value that is no list is never replaced: the page is refused with what its validation says of it
        Some(_) => return Err(invalid(INVALID, &errors(path, &page, store))),
    };
    items.push(item.to_owned());
    page.set(field, Value::List(items));
    page.set("updated", Value::Text(today.to_string()));
    let mut errors = errors(path, &page, store);
    errors.extend(more(&page).into_iter().filter(Finding::is_error));
    if !errors.is_empty() {
        return Err(invalid(INVALID, &errors));
    }
    let mut plan = Plan::default();
    plan.put(store.files, path.clone(), serialize(&page));
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pinax_kernel::store::MemoryStore;

    use super::*;

    /// Links that find nothing wrong.
    struct NoLinks;

    impl StoreLinks for NoLinks {
        fn unresolved(&self, _: &RelPath, _: &str) -> Option<Finding> {
            None
        }

        fn cycles_through(&self, _: &[(RelPath, Page)], _: &RelPath) -> Vec<Finding> {
            Vec::new()
        }
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn today() -> Date {
        "2026-12-09".parse().expect("a date")
    }

    const PAGE: &str = "---\ntitle: P\nkind: project\nstatus: planned\nowner: me\ncreated: 2026-12-01\nupdated: \
                        2026-12-01\n---\n\n# P\n";

    fn run(field: &str, value: &str) -> Result<Plan, EditError> {
        let files = MemoryStore::new().with(path("projects/p.md"), PAGE);
        let listed = [path("projects/p.md")];
        let extra = BTreeSet::new();
        let setting = Setting::parse("p", field, value).map_err(EditError::Refused)?;
        set(&setting, &listed[0], &Store { files: &files, listed: &listed, extra: &extra }, &NoLinks, today())
    }

    fn code(result: Result<Plan, EditError>) -> RefusalCode {
        match result {
            Err(EditError::Refused(r)) => r.code(),
            other => panic!("not refused: {other:?}"),
        }
    }

    #[test]
    fn an_item_is_added_after_the_list_and_a_value_that_is_no_list_is_kept() {
        let add = |page: &str| {
            let files = MemoryStore::new().with(path("projects/p.md"), page);
            let listed = [path("projects/p.md")];
            let extra = BTreeSet::new();
            let store = Store { files: &files, listed: &listed, extra: &extra };
            add_item(&listed[0], "repos", "~/b", &store, today(), &|_: &Page| Vec::new())
        };
        let listed = PAGE.replace("---\n\n", "repos:\n  - ~/a\n---\n\n");
        let plan = add(&listed).expect("written");
        let written = &plan.set().writes()[0].text;
        assert!(written.contains("repos:\n  - ~/a\n  - ~/b\n") && written.contains("updated: 2026-12-09"), "{written}");
        let scalar = PAGE.replace("---\n\n", "repos: ~/a\n---\n\n");
        assert_eq!(code(add(&scalar)), RefusalCode::InvalidPage);
    }

    #[test]
    fn each_refusal_has_its_code() {
        assert_eq!(code(run("kind", "area")), RefusalCode::FieldNotSettable);
        assert_eq!(code(run("next", " ")), RefusalCode::BadValue);
        assert_eq!(code(run("status", "wip")), RefusalCode::BadValue);
        assert_eq!(code(run("quiet_days", "x")), RefusalCode::BadValue);
        assert_eq!(code(run("horizon", "year")), RefusalCode::InvalidPage);
        assert_eq!(Unsetting::parse("created").map(|_| ()).map_err(|r| r.code()), Err(RefusalCode::FieldNotSettable));
    }

    #[test]
    fn a_page_still_ciphertext_stops_a_check_over_the_store() {
        let goal = "---\ntitle: G\nkind: goal\nstatus: active\ncreated: 2026-12-01\nupdated: 2026-12-01\n---\n";
        let mut cipher = pinax_kernel::store::CRYPT_HEADER.to_vec();
        cipher.push(1);
        let (g, child) = (path("goals/g.md"), path("goals/c.md"));
        let files = MemoryStore::new().with(g.clone(), goal).with(child.clone(), cipher);
        let listed = [g.clone(), child.clone()];
        let extra = BTreeSet::new();
        let store = Store { files: &files, listed: &listed, extra: &extra };
        let setting = Setting::parse("g", "horizon", "year").expect("a setting");
        let unreadable = Unreadable { path: child, error: pinax_kernel::store::ReadError::Locked };
        assert_eq!(set(&setting, &g, &store, &NoLinks, today()), Err(EditError::Unreadable(unreadable.clone())));
        let unsetting = Unsetting::parse("horizon").expect("an unsetting");
        let held = MemoryStore::new()
            .with(g.clone(), goal.replace("updated: 2026-12-01\n", "updated: 2026-12-01\nhorizon: year\n"))
            .with(path("goals/c.md"), pinax_kernel::store::CRYPT_HEADER);
        let store = Store { files: &held, listed: &listed, extra: &extra };
        assert!(matches!(unset(&unsetting, &g, &store, today()), Err(EditError::Unreadable(_))));
    }

    #[test]
    fn a_shape_field_is_coerced_by_its_row() {
        let with = field("with").expect("with");
        assert_eq!(
            coerce(with, " a, [[b]] ,, ", today()),
            Ok(Value::List(vec!["[[a]]".to_owned(), "[[b]]".to_owned()]))
        );
        let subject = field("subject").expect("subject");
        assert_eq!(coerce(subject, " me ", today()), Ok(text("me")));
        assert_eq!(coerce(subject, "pat", today()), Ok(text("[[pat]]")));
        let anchor = field("review_anchor").expect("review_anchor");
        assert_eq!(coerce(anchor, "today", today()), Ok(text("2026-12-09")));
    }

    #[test]
    fn the_plan_writes_the_page_and_says_the_value() {
        let plan = run("status", "active").expect("a plan");
        assert_eq!(plan.out(), ["projects/p.md: status = active"]);
        let [write] = plan.set().writes() else { panic!("one write") };
        assert!(write.text.contains("\nupdated: 2026-12-09\nstarted: 2026-12-09\n"), "{}", write.text);
    }
}
