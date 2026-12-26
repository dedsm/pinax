use std::collections::BTreeMap;
use std::fmt;

use crate::fields::OLD_NAMES;
use crate::py;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    List(Vec<String>),
}

impl serde::Serialize for Value {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Value::Text(s) => serializer.serialize_str(s),
            Value::List(items) => items.serialize(serializer),
        }
    }
}

impl Value {
    pub fn to_python_str(&self) -> String {
        match self {
            Value::Text(s) => s.clone(),
            Value::List(items) => py::repr_list(items),
        }
    }

    pub fn is_falsy(&self) -> bool {
        match self {
            Value::Text(s) => s.is_empty(),
            Value::List(items) => items.is_empty(),
        }
    }
}

pub fn strip(s: &str) -> &str {
    py::strip(s)
}

pub fn is_slug_part(part: &str) -> bool {
    let mut chars = part.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

pub fn reference(path: &str) -> &str {
    if path.split('/').count() <= 2 { stem(path) } else { path.strip_suffix(".md").unwrap_or(path) }
}

pub fn stem(path: &str) -> &str {
    let name = path.rsplit('/').find(|part| !part.is_empty() && *part != ".").unwrap_or("");
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => &name[..i],
        _ => name,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reject {
    pub line: usize,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OldName {
    pub line: usize,
    pub was: &'static str,
    pub now: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    fields: BTreeMap<String, Value>,
    order: Vec<String>,
    key_lines: BTreeMap<String, usize>,
    old_names: Vec<OldName>,
    rejects: Vec<Reject>,
    body: String,
}

fn under_new_names(read: &mut [(String, Value, usize)]) -> Vec<OldName> {
    let mut found = Vec::new();
    for (was, now) in OLD_NAMES {
        if read.iter().any(|(key, ..)| key == now) {
            continue;
        }
        for (key, _, line) in read.iter_mut().filter(|(key, ..)| key == was) {
            now.clone_into(key);
            found.push(OldName { line: *line, was, now });
        }
    }
    found
}

impl Page {
    pub(crate) fn new(mut read: Vec<(String, Value, usize)>, rejects: Vec<Reject>, body: String) -> Page {
        let mut page = Page {
            fields: BTreeMap::new(),
            order: Vec::new(),
            key_lines: BTreeMap::new(),
            old_names: under_new_names(&mut read),
            rejects,
            body,
        };
        for (key, value, line) in read {
            page.key_lines.entry(key.clone()).or_insert(line);
            page.order.push(key.clone());
            page.fields.insert(key, value);
        }
        page
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.fields.get(key)
    }

    pub fn text(&self, key: &str) -> Option<&str> {
        match self.fields.get(key) {
            Some(Value::Text(s)) => Some(s),
            _ => None,
        }
    }

    pub fn set(&mut self, key: &str, value: Value) {
        if self.fields.insert(key.to_owned(), value).is_none() {
            self.order.push(key.to_owned());
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        self.order.retain(|k| k != key);
        self.key_lines.remove(key);
        self.fields.remove(key).is_some()
    }

    pub fn order(&self) -> &[String] {
        &self.order
    }

    pub fn key_line(&self, key: &str) -> Option<usize> {
        self.key_lines.get(key).copied()
    }

    pub fn old_names(&self) -> &[OldName] {
        &self.old_names
    }

    pub fn rejects(&self) -> &[Reject] {
        &self.rejects
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub(crate) fn set_body(&mut self, body: String) {
        self.body = body;
    }

    pub fn has(&self, key: &str) -> bool {
        self.fields.contains_key(key)
    }
}

pub fn ref_values(value: Option<&Value>) -> Vec<&str> {
    match value {
        Some(Value::List(items)) => items.iter().map(String::as_str).collect(),
        Some(Value::Text(v)) if !v.is_empty() => vec![v.as_str()],
        _ => Vec::new(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageRef(String);

impl PageRef {
    pub fn to(target: &str) -> PageRef {
        PageRef(format!("[[{target}]]"))
    }

    pub fn is_written(value: &str) -> bool {
        value.contains("[[")
    }

    pub fn written(value: &str) -> String {
        if PageRef::is_written(value) { value.to_owned() } else { PageRef::to(value).into() }
    }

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
