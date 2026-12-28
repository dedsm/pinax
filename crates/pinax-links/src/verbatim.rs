// D-031

use std::ops::Range;
use std::sync::LazyLock;

use pinax_pages::page::strip;
use regex::Regex;

static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").expect("a valid pattern"));

static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]*`").expect("a valid pattern"));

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

pub fn lintable(text: &str) -> String {
    blanked(text, &spans(text))
}

fn comments(text: &str) -> Vec<Range<usize>> {
    spans(text).into_iter().filter(|s| text[s.clone()].starts_with("<!--")).collect()
}

pub fn without_comments(text: &str) -> String {
    blanked(text, &comments(text))
}

pub fn characters_but_comments(text: &str) -> usize {
    let commented: usize = comments(text).into_iter().map(|s| text[s].chars().count()).sum();
    text.chars().count() - commented
}

fn blanked(text: &str, spans: &[Range<usize>]) -> String {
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
    fn a_comment_in_a_block_of_code_is_no_comment() {
        assert_eq!(
            without_comments("x <!-- a\nb --> y\n```\n<!-- c -->\n```"),
            "x       \n      y\n```\n<!-- c -->\n```"
        );
    }

    #[test]
    fn characters_are_counted_and_not_bytes_and_those_of_a_comment_are_left_out() {
        assert_eq!(characters_but_comments("é—\n<!-- é\nb --> y"), 5);
        assert_eq!(characters_but_comments("```\n<!-- c -->\n```"), 18, "code that shows one is text");
    }

    #[test]
    fn a_fence_closes_on_its_own_character_at_least_as_long() {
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
        assert_eq!(spans("<!-- ` --> `a`"), vec![0..10]);
        assert_eq!(spans("```\n<!-- x\n```\n-->"), vec![0..14]);
    }

    #[test]
    fn characters_past_ascii_are_blanked_one_space_each() {
        assert_eq!(blanked("`é—` é"), "     é");
    }
}
