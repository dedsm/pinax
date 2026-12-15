//! `normalize`: the repair-on-drift pass over pages' frontmatter (brain.py 4662–4750: `_normalize_paths`,
//! `_fill_gitkeeps`, `_store_gitkeeps`, `cmd_normalize`).
//!
//! A page is rewritten only when the pass changes what its frontmatter reads as: its text before is brain's
//! serialisation of what it reads, not the bytes it holds, so a page whose only drift is the order of its keys, a
//! comment or its quoting is left as it is. The pass, field by field as brain makes it:
//!
//! - `status` and `kind` lowercased and their synonyms mapped (a page without one gets it, empty);
//! - `tags` sorted, each once;
//! - `owner: me` where the page has no owner;
//! - a bare `parent`, `with` (each item) or `subject` made a reference (`subject: me` stays);
//! - the scaffold's sentinel date in `created` or `updated` made today.
//!
//! With no paths named it reads the store's pages (`discover`) and fills every empty `.gitkeep`. Nothing is written
//! here: the result is the write set, which the caller applies whole once every page was read, so a page that cannot
//! be read stops the run before any file changes (brain wrote the pages before it as it went).

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

use crate::discover;
use crate::frontmatter::{parse, serialize};
use crate::page::{Page, PageRef, Value};
use crate::ports::PageUniverse;
use crate::py;
use crate::schema::{GITKEEP, SCAFFOLD_DATE, kind_synonym, status_synonym};

/// What `normalize` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The store's pages, and its `.gitkeep`s.
    Store,
    /// These files, in this order; one that is not there is skipped.
    Paths(Vec<RelPath>),
}

/// One file to write: its path and its new text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    pub path: RelPath,
    pub text: String,
}

/// The files a run of `normalize` changes, in the order it says so.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteSet {
    writes: Vec<Write>,
}

impl WriteSet {
    /// The writes, in order.
    pub fn writes(&self) -> &[Write] {
        &self.writes
    }

    /// Whether nothing changes.
    pub fn is_empty(&self) -> bool {
        self.writes.is_empty()
    }
}

/// A file `normalize` had to read and could not: still ciphertext, not text, or not readable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub path: RelPath,
    pub error: ReadError,
}

/// The write set that normalizes `target` in the store whose files are `files` (and, for the whole store, whose
/// files git sees are `universe`), today being `today`.
pub fn normalize(
    target: &Target,
    universe: &dyn PageUniverse,
    files: &dyn StoreFiles,
    today: Date,
) -> Result<WriteSet, Unreadable> {
    let listed;
    let (paths, keeps) = match target {
        Target::Store => {
            listed = universe.files();
            (discover::pages(&listed), discover::gitkeeps(&listed))
        }
        Target::Paths(paths) => (paths.clone(), Vec::new()),
    };
    let mut set = WriteSet::default();
    for path in paths {
        if set.writes.iter().any(|w| w.path == path) {
            continue;
        }
        let text = match files.read_text(&path) {
            Ok(text) => text,
            Err(ReadError::Missing) => continue,
            Err(error) => return Err(Unreadable { path, error }),
        };
        let Some(mut page) = parse(&text) else { continue };
        let before = serialize(&page);
        normalize_page(&mut page, today);
        let after = serialize(&page);
        if before != after {
            set.writes.push(Write { path, text: after });
        }
    }
    for path in keeps {
        // brain's `st_size == 0` on a regular file: anything that cannot be read is no empty `.gitkeep`.
        if files.read_prefix(&path, 1).is_ok_and(|b| b.is_empty()) {
            set.writes.push(Write { path, text: GITKEEP.to_owned() });
        }
    }
    Ok(set)
}

/// The text brain's `str()` reads a field as: the text itself, a list as Python prints it, nothing as empty.
fn as_text(value: Option<&Value>) -> String {
    match value {
        None => String::new(),
        Some(Value::Text(s)) => s.clone(),
        Some(Value::List(items)) => py::repr_list(items),
    }
}

/// Whether a field is falsy to Python: absent, empty text or an empty list.
fn is_empty(value: Option<&Value>) -> bool {
    match value {
        None => true,
        Some(Value::Text(s)) => s.is_empty(),
        Some(Value::List(items)) => items.is_empty(),
    }
}

/// `value` as a reference, unless it already holds one.
fn referenced(value: &str) -> String {
    if PageRef::is_written(value) { value.to_owned() } else { PageRef::to(value).into() }
}

/// The normalize pass over `page`'s fields, today being `today`.
pub fn normalize_page(page: &mut Page, today: Date) {
    let status = as_text(page.get("status")).to_lowercase();
    let status = status_synonym(&status).map_or(status, |s| s.name().to_owned());
    page.set("status", Value::Text(status));
    let kind = as_text(page.get("kind")).to_lowercase();
    let kind = kind_synonym(&kind).map_or(kind, |k| k.name().to_owned());
    page.set("kind", Value::Text(kind));

    if let Some(Value::List(tags)) = page.get("tags") {
        let mut tags = tags.clone();
        tags.sort();
        tags.dedup();
        page.set("tags", Value::List(tags));
    }
    if is_empty(page.get("owner")) {
        page.set("owner", Value::Text("me".to_owned()));
    }

    // A bare `parent: hub` predating the writers' wrapping: the reference the gate and mv both understand.
    let parent = page.get("parent").filter(|v| !is_empty(Some(v)));
    let parent = as_text(parent);
    let parent = py::strip(&parent);
    if !parent.is_empty() && !PageRef::is_written(parent) {
        page.set("parent", Value::Text(PageRef::to(parent).into()));
    }
    // The same for `with` (a list of people) and `subject` (`me` stays as it is).
    let with = match page.get("with") {
        Some(Value::Text(s)) if !py::strip(s).is_empty() => Some(vec![py::strip(s).to_owned()]),
        Some(Value::List(items)) => Some(items.clone()),
        _ => None,
    };
    if let Some(with) = with {
        page.set("with", Value::List(with.iter().map(|x| referenced(x)).collect()));
    }
    if let Some(Value::Text(subject)) = page.get("subject") {
        let bare = py::strip(subject);
        if !bare.is_empty() && bare != "me" && !PageRef::is_written(subject) {
            let wrapped = PageRef::to(bare).into();
            page.set("subject", Value::Text(wrapped));
        }
    }

    // Freshly seeded scaffold pages carry the sentinel date: stamp them for real.
    for field in ["created", "updated"] {
        if page.text(field) == Some(SCAFFOLD_DATE) {
            page.set(field, Value::Text(today.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{CRYPT_HEADER, MemoryStore};

    use super::*;
    use crate::ports::MemoryUniverse;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn today() -> Date {
        Date::new(2026, 1, 15).expect("a date")
    }

    fn normalized(text: &str) -> String {
        let mut page = parse(text).expect("frontmatter");
        normalize_page(&mut page, today());
        serialize(&page)
    }

    #[test]
    fn a_list_where_text_goes_reads_as_python_prints_it() {
        let got = normalized("---\nstatus: [WIP, b]\nkind: project\nowner: me\nparent: [x]\n---\n");
        assert_eq!(got, "---\nkind: project\nstatus: \"['wip', 'b']\"\nowner: me\nparent: \"[[['x']]]\"\n---\n\n");
    }

    #[test]
    fn an_empty_owner_list_is_no_owner_and_a_blank_with_stays() {
        let got = normalized("---\nkind: project\nstatus: active\nowner: []\nwith:  \n---\n");
        assert_eq!(got, "---\nkind: project\nstatus: active\nowner: me\nwith: \n---\n\n");
    }

    #[test]
    fn named_paths_are_read_once_in_order_and_missing_ones_skipped() {
        let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\nbody\n";
        let files = MemoryStore::new().with(path("b.md"), drift).with(path("a.md"), drift);
        let target = Target::Paths(vec![path("b.md"), path("none.md"), path("a.md"), path("b.md")]);
        let set = normalize(&target, &MemoryUniverse::default(), &files, today()).expect("read");
        let written: Vec<&str> = set.writes().iter().map(|w| w.path.as_str()).collect();
        assert_eq!(written, ["b.md", "a.md"]);
    }

    #[test]
    fn an_unreadable_page_stops_the_run() {
        let files = MemoryStore::new()
            .with(path("projects/a.md"), "---\nstatus: wip\n---\n")
            .with(path("projects/x.md"), CRYPT_HEADER)
            .with_unreadable(path("projects/d.md"), "Is a directory");
        let universe = MemoryUniverse(vec![path("projects/a.md"), path("projects/x.md")]);
        let got = normalize(&Target::Store, &universe, &files, today());
        assert_eq!(got, Err(Unreadable { path: path("projects/x.md"), error: ReadError::Locked }));
        let got = normalize(&Target::Paths(vec![path("projects/d.md")]), &universe, &files, today());
        assert_eq!(got.map_err(|e| e.error), Err(ReadError::Unreadable("Is a directory".into())));
    }

    #[test]
    fn only_an_empty_gitkeep_is_filled() {
        let files = MemoryStore::new()
            .with(path("a/.gitkeep"), "")
            .with(path("b/.gitkeep"), "mine\n")
            .with_unreadable(path("c/.gitkeep"), "Is a directory");
        let universe = MemoryUniverse(vec![path("c/.gitkeep"), path("b/.gitkeep"), path("a/.gitkeep")]);
        let set = normalize(&Target::Store, &universe, &files, today()).expect("read");
        assert_eq!(set.writes(), [Write { path: path("a/.gitkeep"), text: GITKEEP.to_owned() }]);
    }
}
