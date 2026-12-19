//! The frontmatter codec: a page's text read into a `Page` and written back, byte for byte as brain v22 reads and
//! writes it (brain.py 1438–1530: `parse_page`, `_unquote`, `_needs_quote`, `_emit_scalar`, `serialize`).
//!
//! The grammar is brain's own small YAML subset, quirks included, and the quirks are the format (notes §1.1):
//!
//! - A page has frontmatter when its text starts with `---\n` and a later `\n---` closes it (which `\n----` does
//!   too); the body is what follows the closing line, less one newline.
//! - A line is `key: value` with the key of `[A-Za-z0-9_-]+` and at most one whitespace character after the colon.
//!   Blank lines and `#` comments are skipped; any other line is a reject, kept with its line number.
//! - A key with nothing after it, followed by `- item` lines, is a block list, each item taken after its first `-`;
//!   a value in `[` `]` is an inline list split on every comma, quotes or not. Matching outer quotes are taken off a
//!   value or an item, with no escapes.
//! - Written back: the registry's fields in its order, then the page's other keys in the page's order (a key held
//!   twice is written twice); `tags` inline, any other list a block, an empty one `[]`; a value quoted with `"` when it
//!   starts with one of `"'#[]{}>|*&!%@` or a backtick, holds a colon, or has whitespace around it; one blank line
//!   before the body unless it starts with one.
//!
//! A YAML library would read and write other bytes (its quoting, its escapes, its reading of `key: [a, "b, c"]`), so
//! the codec is our own (D-003). Whitespace is Python's, as brain's `strip` and `\s` read it (`py`).

use crate::fields;
use crate::page::{Page, Reject, Value};
use crate::py;

/// The line that opens and closes frontmatter.
const FENCE: &str = "---";

/// The page `text` holds, or `None` when it has no frontmatter.
pub fn parse(text: &str) -> Option<Page> {
    if !text.starts_with("---\n") {
        return None;
    }
    // brain's `text.find("\n---", 3)`: from the opening line's newline, so frontmatter may be empty.
    let end = text[3..].find("\n---").map(|i| i + 3)?;
    let fm = if end > 4 { &text[4..end] } else { "" };
    let after = &text[end + 4..];
    let body = after.strip_prefix('\n').unwrap_or(after);

    let lines: Vec<&str> = fm.split('\n').collect();
    let mut read = Vec::new();
    let mut rejects = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if py::strip(line).is_empty() || py::lstrip(line).starts_with('#') {
            i += 1;
            continue;
        }
        let Some((key, val)) = key_line(line) else {
            rejects.push(Reject { line: i + 2, text: line.to_owned() });
            i += 1;
            continue;
        };
        let line_no = i + 2;
        if val.is_empty() && lines.get(i + 1).is_some_and(|l| item_of(l).is_some()) {
            let mut items = Vec::new();
            i += 1;
            while let Some(item) = lines.get(i).and_then(|l| item_of(l)) {
                items.push(unquote(py::strip(item)).to_owned());
                i += 1;
            }
            read.push((key.to_owned(), Value::List(items), line_no));
            continue;
        }
        let value = match val.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            Some(inner) => {
                let inner = py::strip(inner);
                let items = if inner.is_empty() {
                    Vec::new()
                } else {
                    inner.split(',').map(|x| unquote(py::strip(x)).to_owned()).collect()
                };
                Value::List(items)
            }
            None => Value::Text(unquote(py::strip(val)).to_owned()),
        };
        read.push((key.to_owned(), value, line_no));
        i += 1;
    }
    Some(Page::new(read, rejects, body.to_owned()))
}

/// `line` as `key: value` (brain's `^([A-Za-z0-9_-]+):\s?(.*)$`): the key, and the value after at most one whitespace
/// character.
fn key_line(line: &str) -> Option<(&str, &str)> {
    let key_len = line.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).unwrap_or(line.len());
    if key_len == 0 {
        return None;
    }
    let (key, rest) = line.split_at(key_len);
    let rest = rest.strip_prefix(':')?;
    let mut chars = rest.chars();
    let val = match chars.next() {
        Some(c) if py::is_space(c) => chars.as_str(),
        _ => rest,
    };
    Some((key, val))
}

/// The text after the `-` of a block-list item line (brain's `^\s*-\s+`, then `split("-", 1)[1]`), or `None` when
/// `line` is not one.
fn item_of(line: &str) -> Option<&str> {
    let after = py::lstrip(line).strip_prefix('-')?;
    after.starts_with(py::is_space).then_some(after)
}

/// `s` without its outer quotes, when it starts and ends with the same one, `"` or `'` (brain's `_unquote`: no
/// escapes).
fn unquote(s: &str) -> &str {
    let mut chars = s.chars();
    match (chars.next(), chars.next_back()) {
        (Some(first), Some(last)) if first == last && (first == '"' || first == '\'') => chars.as_str(),
        _ => s,
    }
}

/// Whether a value is written in quotes (brain's `_needs_quote`).
fn needs_quote(s: &str) -> bool {
    let Some(first) = s.chars().next() else { return false };
    "\"'#[]{}>|*&!%@`".contains(first) || s.contains(':') || py::strip(s) != s
}

/// A value as written (brain's `_emit_scalar`): in double quotes when it needs them, with nothing escaped.
pub fn scalar(s: &str) -> String {
    if needs_quote(s) { format!("\"{s}\"") } else { s.to_owned() }
}

/// The text of `page`: its frontmatter as brain writes it, then its body.
pub fn serialize(page: &Page) -> String {
    let known: Vec<&str> = fields::names().filter(|k| page.has(k)).collect();
    let others = page.order().iter().map(String::as_str).filter(|k| !known.contains(k) && page.has(k));
    let mut out = vec![FENCE.to_owned()];
    for key in known.iter().copied().chain(others) {
        match page.get(key) {
            Some(Value::List(items)) if key == "tags" => {
                let items: Vec<String> = items.iter().map(|x| scalar(x)).collect();
                out.push(format!("{key}: [{}]", items.join(", ")));
            }
            Some(Value::List(items)) if items.is_empty() => out.push(format!("{key}: []")),
            Some(Value::List(items)) => {
                out.push(format!("{key}:"));
                out.extend(items.iter().map(|item| format!("  - {}", scalar(item))));
            }
            Some(Value::Text(s)) => out.push(format!("{key}: {}", scalar(s))),
            None => {}
        }
    }
    out.push(FENCE.to_owned());
    let gap = if page.body().starts_with('\n') { "" } else { "\n" };
    format!("{}\n{gap}{}", out.join("\n"), page.body())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_line_takes_one_space_at_most() {
        assert_eq!(key_line("title: T"), Some(("title", "T")));
        assert_eq!(key_line("title:T"), Some(("title", "T")));
        assert_eq!(key_line("title:  T"), Some(("title", " T")));
        assert_eq!(key_line("a-b_c9: x: y"), Some(("a-b_c9", "x: y")));
        assert_eq!(key_line("title :T"), None);
        assert_eq!(key_line(": x"), None);
        assert_eq!(key_line("  - item"), None);
    }

    #[test]
    fn an_item_is_a_dash_and_whitespace() {
        assert_eq!(item_of("  - a"), Some(" a"));
        assert_eq!(item_of("-\tb-c"), Some("\tb-c"));
        assert_eq!(item_of("-a"), None);
        assert_eq!(item_of("- "), Some(" "));
        assert_eq!(item_of("x - a"), None);
    }

    #[test]
    fn only_matching_outer_quotes_come_off() {
        assert_eq!(unquote("\"a\""), "a");
        assert_eq!(unquote("'a'"), "a");
        assert_eq!(unquote("'a\""), "'a\"");
        assert_eq!(unquote("\""), "\"");
        assert_eq!(unquote("\"\""), "");
        assert_eq!(unquote("\"a\\\"\""), "a\\\"");
    }

    #[test]
    fn a_value_is_quoted_as_brain_quotes_it() {
        for s in [
            "\"x", "'x", "#x", "[x", "]x", "{x", "}x", ">x", "|x", "*x", "&x", "!x", "%x", "@x", "`x", "a:b", " a",
            "a ",
        ] {
            assert!(needs_quote(s), "{s:?}");
        }
        for s in ["", "a", "a-b", "a#b", "me", "[[x]]x"] {
            assert_eq!(needs_quote(s), s.starts_with('['), "{s:?}");
        }
    }
}
