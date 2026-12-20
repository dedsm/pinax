//! A page: its frontmatter fields, in the order the page holds them, and the body after them (brain.py's `Page`); and
//! a page reference as a frontmatter field writes it (`[[target]]`).
//!
//! A page is read and written by the frontmatter codec (`frontmatter`); this is the value it reads into and writes
//! from.

use std::collections::BTreeMap;
use std::fmt;

use crate::py;

/// A frontmatter field's value: one line of text, or a list (inline `[a, b]` or a block of `- item` lines).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    List(Vec<String>),
}

/// As JSON reads a frontmatter value: a string, or a list of strings.
impl serde::Serialize for Value {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Value::Text(s) => serializer.serialize_str(s),
            Value::List(items) => items.serialize(serializer),
        }
    }
}

impl Value {
    /// The value as brain's `str()` reads it: the text itself, a list as Python prints it (`['a', 'b']`).
    pub fn to_python_str(&self) -> String {
        match self {
            Value::Text(s) => s.clone(),
            Value::List(items) => py::repr_list(items),
        }
    }

    /// Whether Python reads it as false: empty text or an empty list.
    pub fn is_falsy(&self) -> bool {
        match self {
            Value::Text(s) => s.is_empty(),
            Value::List(items) => items.is_empty(),
        }
    }
}

/// `s.strip()` as Python strips: whitespace is Python's (`str.isspace`), the four information separators included.
pub fn strip(s: &str) -> &str {
    py::strip(s)
}

/// Whether `part` is one a page's path may hold under its bucket, `[A-Za-z0-9][A-Za-z0-9._-]*` (ASCII): the whitelist
/// `new`'s slug and `mv`'s destination share, so `mv` never makes a path `new` could not, and `..`, a hidden name, a
/// space or a backslash never becomes a file name.
pub fn is_slug_part(part: &str) -> bool {
    let mut chars = part.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The page at `path` as a link names it (brain's `page_ref`): its stem when it lies directly under a bucket (or at the
/// root), else its path without `.md`.
pub fn reference(path: &str) -> &str {
    if path.split('/').count() <= 2 { stem(path) } else { path.strip_suffix(".md").unwrap_or(path) }
}

/// The stem of the last part of `path`, as Python's `PurePath.stem` reads it (brain's `slug_of`): the part's name less
/// its last suffix, a suffix being a dot and something after it that is not the name's first character
/// (`a.b.md` → `a.b`, `.md` → `.md`); `.` parts and repeated or trailing slashes are read away first.
pub fn stem(path: &str) -> &str {
    let name = path.rsplit('/').find(|part| !part.is_empty() && *part != ".").unwrap_or("");
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => &name[..i],
        _ => name,
    }
}

/// A frontmatter line nothing could read: neither `key: value`, a comment, nor an item of the block list above it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reject {
    /// Its line in the file, from 1 (the opening `---` is line 1).
    pub line: usize,
    /// The line as written.
    pub text: String,
}

/// A page with frontmatter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Each key's value; a key the page holds twice has its last.
    fields: BTreeMap<String, Value>,
    /// The keys in the order the page holds them, a key held twice listed twice.
    order: Vec<String>,
    /// The line of each key's first `key:`, from 1.
    key_lines: BTreeMap<String, usize>,
    /// The frontmatter lines nothing could read.
    rejects: Vec<Reject>,
    /// Everything after the closing `---` line.
    body: String,
}

impl Page {
    /// A page of `fields` (key, value and the line of its `key:`, in the page's order), `rejects` and `body`.
    pub(crate) fn new(read: Vec<(String, Value, usize)>, rejects: Vec<Reject>, body: String) -> Page {
        let mut page = Page { fields: BTreeMap::new(), order: Vec::new(), key_lines: BTreeMap::new(), rejects, body };
        for (key, value, line) in read {
            page.key_lines.entry(key.clone()).or_insert(line);
            page.order.push(key.clone());
            page.fields.insert(key, value);
        }
        page
    }

    /// The value of `key`.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.fields.get(key)
    }

    /// The text of `key`, when it holds text rather than a list.
    pub fn text(&self, key: &str) -> Option<&str> {
        match self.fields.get(key) {
            Some(Value::Text(s)) => Some(s),
            _ => None,
        }
    }

    /// Sets `key` to `value`: in its place when the page holds it, else after the keys it holds (a field of the
    /// registry is written in the registry's place either way).
    pub fn set(&mut self, key: &str, value: Value) {
        if self.fields.insert(key.to_owned(), value).is_none() {
            self.order.push(key.to_owned());
        }
    }

    /// Removes `key`, every time the page holds it; whether it held it.
    pub fn remove(&mut self, key: &str) -> bool {
        self.order.retain(|k| k != key);
        self.key_lines.remove(key);
        self.fields.remove(key).is_some()
    }

    /// The keys in the page's order, a key held twice listed twice.
    pub fn order(&self) -> &[String] {
        &self.order
    }

    /// The line of `key`'s first `key:` in the file, from 1.
    pub fn key_line(&self, key: &str) -> Option<usize> {
        self.key_lines.get(key).copied()
    }

    /// The frontmatter lines nothing could read.
    pub fn rejects(&self) -> &[Reject] {
        &self.rejects
    }

    /// Everything after the closing `---` line.
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Whether the page has a value for `key`.
    pub fn has(&self, key: &str) -> bool {
        self.fields.contains_key(key)
    }
}

/// The values of a reference field: a list's items, or a single value when it is not empty (brain's `_ref_values`).
pub fn ref_values(value: Option<&Value>) -> Vec<&str> {
    match value {
        Some(Value::List(items)) => items.iter().map(String::as_str).collect(),
        Some(Value::Text(v)) if !v.is_empty() => vec![v.as_str()],
        _ => Vec::new(),
    }
}

/// A reference to a page as a frontmatter field writes it: `[[target]]`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageRef(String);

impl PageRef {
    /// The reference to `target` (a slug, a store path without `.md`, or either with `|label` or `#heading`).
    pub fn to(target: &str) -> PageRef {
        PageRef(format!("[[{target}]]"))
    }

    /// Whether `value` is already written as a reference: it holds `[[` (brain's test, which leaves anything holding a
    /// link as it is).
    pub fn is_written(value: &str) -> bool {
        value.contains("[[")
    }

    /// `value` as a field writes a reference: as it is when it already holds one, else made one (a bare `parent: hub`
    /// is `[[hub]]`, so the gate sees it).
    pub fn written(value: &str) -> String {
        if PageRef::is_written(value) { value.to_owned() } else { PageRef::to(value).into() }
    }

    /// The reference as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PageRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<PageRef> for String {
    fn from(r: PageRef) -> String {
        r.0
    }
}
