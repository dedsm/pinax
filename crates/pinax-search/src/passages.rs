use std::collections::BTreeSet;

use pinax_links::generated::Entry;
use pinax_links::region;
use pinax_links::verbatim::without_comments;
use pinax_links::wikilink::as_we_read;
use pinax_pages::statelint::body_start;
use pulldown_cmark::{Event, Parser, Tag};

pub const LONGEST: usize = 240;

const CUT: char = '…';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    pub line: usize,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cut {
    pub title: String,
    pub passages: Vec<Passage>,
}

pub fn cut(entry: &Entry) -> Cut {
    let said = |key: &str| entry.value(key).unwrap_or_default();
    let summary =
        entry.page.as_ref().and_then(|page| page.key_line(SUMMARY)).map(|line| pieces(line, &said(SUMMARY), LONGEST));
    let title = said("title");
    let mut passages = of_body(entry.body(), body_start(entry.text()));
    passages.retain(|passage| passage.text.strip_prefix("# ").is_none_or(|heading| heading != title));
    Cut { title, passages: summary.into_iter().flatten().chain(passages).collect() }
}

pub fn shortened(text: &str, longest: usize) -> String {
    let whole = text.strip_suffix(CUT).filter(|_| letters(text) > longest).unwrap_or(text);
    pieces(0, whole, longest).into_iter().next().map(|first| first.text).unwrap_or_default()
}

const SUMMARY: &str = "summary";

// D-081
pub fn of_body(body: &str, first: usize) -> Vec<Passage> {
    let written = without_comments(&region::blank(body));
    let starts = starts(&written);
    let mut found: Vec<Passage> = Vec::new();
    let mut open = false;
    let mut at = 0;
    for (number, line) in written.split('\n').enumerate() {
        let text = line.split_whitespace().collect::<Vec<_>>().join(" ");
        let begins = starts.range(at..=at + line.len()).next().is_some();
        at += line.len() + 1;
        if !text.contains(char::is_alphanumeric) {
            open = false;
            continue;
        }
        match found.last_mut().filter(|last| open && !begins && letters(&last.text) + 1 + letters(&text) <= LONGEST) {
            Some(last) => {
                last.text.push(' ');
                last.text.push_str(&text);
            }
            None => found.extend(pieces(first + number, &text, LONGEST)),
        }
        open = true;
    }
    found
}

fn starts(body: &str) -> BTreeSet<usize> {
    let is_block = |tag: &Tag<'_>| {
        matches!(
            tag,
            Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::Item
                | Tag::CodeBlock(_)
                | Tag::HtmlBlock
                | Tag::TableHead
                | Tag::TableRow
        )
    };
    let blocks = Parser::new_ext(body, as_we_read()).into_offset_iter();
    blocks.filter_map(|(event, at)| matches!(event, Event::Start(tag) if is_block(&tag)).then_some(at.start)).collect()
}

fn letters(text: &str) -> usize {
    text.chars().count()
}

fn pieces(line: usize, text: &str, longest: usize) -> Vec<Passage> {
    let mut rest = text.trim();
    let mut found = Vec::new();
    while letters(rest) > longest {
        let last = rest.char_indices().nth(longest - 1).map_or(rest.len(), |(at, _)| at);
        let whole = rest[..last].rfind(char::is_whitespace).filter(|&at| at > last / 2).unwrap_or(last);
        found.push(Passage { line, text: format!("{}{CUT}", rest[..whole].trim_end()) });
        rest = rest[whole..].trim_start();
    }
    if !rest.is_empty() {
        found.push(Passage { line, text: rest.to_owned() });
    }
    found
}

#[cfg(test)]
mod tests {
    use pinax_kernel::relpath::RelPath;

    use super::*;

    fn told(body: &str) -> Vec<(usize, String)> {
        of_body(body, 1).into_iter().map(|passage| (passage.line, passage.text)).collect()
    }

    fn lines(body: &str) -> Vec<usize> {
        told(body).into_iter().map(|(line, _)| line).collect()
    }

    #[test]
    fn a_paragraph_an_item_a_heading_a_row_and_a_block_of_code_are_a_passage_each() {
        let body =
            "One\ntwo.\n\n## Three\n- four\n  five\n  - six\n\n| a | b |\n|---|---|\n| c | d |\n\n```\ne\nf\n```\n";
        let texts: Vec<String> = told(body).into_iter().map(|(_, text)| text).collect();
        assert_eq!(texts, ["One two.", "## Three", "- four five", "- six", "| a | b |", "| c | d |", "e f"]);
        assert_eq!(lines(body), [1, 4, 5, 7, 9, 11, 14]);
    }

    #[test]
    fn what_a_reader_is_not_shown_and_what_pinax_writes_are_no_passages() {
        let generated = "<!-- BEGIN generated: x -->\nnames\n<!-- END generated -->";
        let body = format!("a <!-- b\nc --> d\n\n{generated}\n\n```\n<!-- e -->\n```");
        assert_eq!(told(&body), [(1, "a d".to_owned()), (9, "<!-- e -->".to_owned())]);
    }

    #[test]
    fn a_long_passage_is_cut_between_lines_and_a_long_line_between_words() {
        let line = "word ".repeat(20);
        assert_eq!(lines(&format!("{line}\n").repeat(5)), [1, 3, 5]);
        let long = told(&"word ".repeat(100));
        assert_eq!(long.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 1, 1]);
        assert_eq!(long.iter().map(|(_, text)| text.ends_with(CUT)).collect::<Vec<_>>(), [true, true, false]);
        assert!(told(&"é".repeat(1000)).iter().all(|(_, text)| letters(text) <= LONGEST));
    }

    #[test]
    fn a_passage_is_shortened_at_a_word_and_says_once_that_it_is_cut() {
        let short = |text: &str| shortened(text, 10);
        assert_eq!(short("one two"), "one two");
        assert_eq!(short("one two th"), "one two th");
        assert_eq!(short("one two t…"), "one two t…");
        assert_eq!(short("one two three"), "one two…");
        assert_eq!(short("one two three …"), "one two…");
    }

    #[test]
    fn a_page_is_its_title_its_summary_and_its_body_each_with_its_line() {
        let text = "---\ntitle: T\nsummary: S\nnext: N\n---\n\n# T\n\nBody.\n";
        let page = cut(&Entry::new(RelPath::new("projects/p.md").expect("a path"), text.to_owned()));
        let at = |line, text: &str| Passage { line, text: text.to_owned() };
        assert_eq!(page, Cut { title: "T".to_owned(), passages: vec![at(3, "S"), at(9, "Body.")] });
    }
}
