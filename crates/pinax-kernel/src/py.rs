//! What brain's text rests on from Python's `str`, where Pages writes it into store bytes and the contexts quote a
//! value in a message as brain does: which characters are whitespace (`str.isspace`) and `repr`. Rust's
//! `char::is_whitespace` differs by the four information separators, and no crate gives Python's `repr`, so the few
//! lines are written here, once (D-003).

/// Whether Python's `str.isspace` is true for `c`: Unicode's White_Space, and the separators U+001C–U+001F.
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// `repr(s)`: in single quotes, or double quotes when it holds a single quote and no double one; the backslash, the
/// quote, and the characters Python does not print escaped.
pub fn repr(s: &str) -> String {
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
    }

    #[test]
    fn a_string_reads_as_python_prints_it() {
        assert_eq!(repr("cat"), "'cat'");
        assert_eq!(repr("it's"), "\"it's\"");
        assert_eq!(repr("'\""), "'\\'\"'");
        assert_eq!(repr("a\\b\n\t\x01é"), "'a\\\\b\\n\\t\\x01é'");
        assert_eq!(repr("\u{7f}\u{a0}\u{3000}"), "'\\x7f\\xa0\\u3000'");
    }
}
