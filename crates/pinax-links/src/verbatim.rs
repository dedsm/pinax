//! Verbatim spans (brain.py's `_verbatim_spans` and `_lintable`): the regions of a page's body that are never links,
//! so a quoted example neither lints nor, later, gets rewritten by `mv`.
//!
//! A span is a code fence, an HTML comment, or inline code. Fences follow CommonMark's opening and closing rule as
//! brain reads it: a line of three or more backticks or tildes, indented by at most three spaces, opens one; it closes
//! on a line of the same character, at least as long, with nothing but whitespace after it; an unclosed fence runs to
//! the end. Then each HTML comment (`<!--` to the next `-->`, across lines) and each inline code (a backtick to the
//! next on its line) that does not start inside a span found before it is one.
//!
//! These are brain's spans, not a Markdown parser's: an indented code block is not one, a run of two backticks is an
//! empty inline code, and the scan is the regex's. pulldown-cmark reads CommonMark whole (indented code, code spans of
//! any backtick run), so its spans would differ from brain's and change what the lint reports; the scan is our own
//! (D-003).

use std::ops::Range;
use std::sync::LazyLock;

use pinax_pages::page::strip;
use regex::Regex;

/// An HTML comment, across lines.
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").expect("a valid pattern"));

/// Inline code: a backtick to the next on its line.
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]*`").expect("a valid pattern"));

/// The fence a line opens or closes, when it is one: its character and its length, and where its run ends in the
/// line. brain's `re.match(r" {0,3}(`{3,}|~{3,})", line)`.
fn fence(line: &str) -> Option<(u8, usize, usize)> {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return None;
    }
    let c = *line.as_bytes().get(indent)?;
    if c != b'`' && c != b'~' {
        return None;
    }
    let run = line[indent..].bytes().take_while(|&b| b == c).count();
    (run >= 3).then_some((c, run, indent + run))
}

/// The verbatim spans of `text`, as byte ranges, in order of their start (then their end).
pub fn spans(text: &str) -> Vec<Range<usize>> {
    let mut spans: Vec<Range<usize>> = Vec::new();
    let mut pos = 0;
    let mut open: Option<(u8, usize, usize)> = None;
    for line in text.split('\n') {
        match (open, fence(line)) {
            (None, Some((c, len, _))) => open = Some((c, len, pos)),
            (Some((c, len, start)), Some((d, run, end))) if d == c && run >= len && strip(&line[end..]).is_empty() => {
                spans.push(start..pos + line.len());
                open = None;
            }
            _ => {}
        }
        pos += line.len() + 1;
    }
    if let Some((_, _, start)) = open {
        spans.push(start..text.len());
    }
    for pattern in [&*COMMENT, &*INLINE_CODE] {
        for m in pattern.find_iter(text) {
            if !spans.iter().any(|s| s.contains(&m.start())) {
                spans.push(m.range());
            }
        }
    }
    spans.sort_by_key(|s| (s.start, s.end));
    spans
}

/// `text` with its verbatim spans blanked, each character in them but a newline made a space: an example link in
/// code or a comment never counts, and no line moves.
pub fn lintable(text: &str) -> String {
    // One walk: the spans are sorted by their start, so those begun by `i` are taken in turn, and `i` is in one of
    // them exactly when it is before the farthest end among them.
    let spans = spans(text);
    let (mut next, mut covered_to) = (0, 0);
    text.char_indices()
        .map(|(i, c)| {
            while let Some(s) = spans.get(next).filter(|s| s.start <= i) {
                covered_to = covered_to.max(s.end);
                next += 1;
            }
            if c != '\n' && i < covered_to { ' ' } else { c }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blanked(text: &str) -> String {
        lintable(text)
    }

    #[test]
    fn fences_open_and_close_by_brains_rule() {
        assert_eq!(blanked("a\n```\nb\n```\nc"), "a\n   \n \n   \nc");
        assert_eq!(blanked("~~~~\nb\n~~~\nc"), "    \n \n   \n ");
        assert_eq!(blanked("```\nb\n```x\nc\n```  \nd"), "   \n \n    \n \n     \nd");
        assert_eq!(blanked("    ```\nb"), "      `\nb", "four spaces open no fence, and two backticks are inline code");
        assert_eq!(blanked("   ~~~\nb"), "      \n ", "an unclosed fence runs to the end");
    }

    #[test]
    fn comments_and_inline_code() {
        assert_eq!(blanked("x <!-- a\nb --> y"), "x       \n      y");
        assert_eq!(blanked("x `a` y `b\nc`"), "x     y `b\nc`");
        assert_eq!(blanked("``a``"), "  a  ", "a run of two backticks is an empty inline code");
    }

    #[test]
    fn a_span_that_starts_inside_another_is_not_one() {
        // The inline code that starts inside the comment is skipped, and the scan goes on after it.
        assert_eq!(spans("<!-- ` --> `a`"), vec![0..10]);
        assert_eq!(spans("```\n<!-- x\n```\n-->"), vec![0..14]);
    }

    #[test]
    fn characters_past_ascii_are_blanked_one_space_each() {
        assert_eq!(blanked("`é—` é"), "     é");
    }
}
