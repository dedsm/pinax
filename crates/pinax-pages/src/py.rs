//! What brain's frontmatter bytes rest on from Python's `str`: which characters are whitespace (`str.isspace`, and
//! `\s` in a `str` pattern), `strip`, and `repr` of a list of strings (what `str(value)` gives when `normalize` reads a
//! list where it expects text). Rust's `char::is_whitespace` differs by the four information separators, and no crate
//! gives Python's `repr`, so the few lines are written here (D-003).

/// Whether Python's `str.isspace` is true for `c`: Unicode's White_Space, and the separators U+001C–U+001F.
pub(crate) fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// `s.strip()`.
pub(crate) fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `s.lstrip()`.
pub(crate) fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

/// `s.rstrip()`.
pub(crate) fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `str(items)`: Python's `repr` of a list of strings, `['a', 'b']`.
pub(crate) fn repr_list(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| repr(s)).collect();
    format!("[{}]", inner.join(", "))
}

/// `repr(s)`: in single quotes, or double quotes when it holds a single quote and no double one; the backslash, the
/// quote, and the characters Python does not print escaped.
pub(crate) fn repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if u32::from(c) < 0x20 || (0x7f..=0xa0).contains(&u32::from(c)) => {
                out.push_str(&format!("\\x{:02x}", u32::from(c)));
            }
            c if c != ' ' && is_space(c) => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitespace_is_python_s() {
        for c in [' ', '\t', '\n', '\u{b}', '\u{c}', '\r', '\u{1c}', '\u{1f}', '\u{85}', '\u{a0}', '\u{3000}'] {
            assert!(is_space(c), "{c:?}");
        }
        for c in ['a', '\u{0}', '\u{200b}', '-'] {
            assert!(!is_space(c), "{c:?}");
        }
        assert_eq!(strip("\u{1c} a b\u{a0}"), "a b");
        assert_eq!(lstrip("  # x "), "# x ");
    }

    #[test]
    fn a_list_reads_as_python_prints_it() {
        let list = |items: &[&str]| repr_list(&items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(list(&[]), "[]");
        assert_eq!(list(&["a", "b"]), "['a', 'b']");
        assert_eq!(list(&["it's"]), "[\"it's\"]");
        assert_eq!(list(&["'\""]), "['\\'\"']");
        assert_eq!(list(&["a\\b", "\u{1}", "é"]), "['a\\\\b', '\\x01', 'é']");
    }
}
