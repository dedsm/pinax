use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag};

use super::{over, split};
use crate::topics::{NOTES, clean, heading_range, is_section_break};
use pinax_pages::frontmatter::parse;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ends {
    Heading(String),
    NeverClosed(String),
}

pub fn trimmed(text: &str) -> &str {
    let text = text.trim_end();
    let blank: usize = text.split_inclusive('\n').take_while(|line| line.trim().is_empty()).map(str::len).sum();
    &text[blank..]
}

fn section(clean: &[String]) -> Option<(usize, usize)> {
    heading_range(&clean.iter().map(String::as_str).collect::<Vec<_>>(), NOTES).map(|(from, end)| (from + 1, end))
}

pub fn notes_of(body: &str) -> String {
    let (lines, clean) = split(body);
    section(&clean).map(|(from, end)| trimmed(&lines[from..end].join("\n")).to_owned()).unwrap_or_default()
}

pub fn notes_in(text: &str) -> Option<String> {
    parse(text).map(|page| notes_of(page.body()))
}

fn is_closed(notes: &str) -> bool {
    const AFTER: &str = "## After";
    clean(&format!("{notes}\n{AFTER}\n-->")).lines().rev().nth(1) == Some(AFTER)
}

fn named(line: &str) -> String {
    let line = line.trim();
    let words = line.trim_start_matches('#');
    match line.len() - words.len() {
        0 => line.to_owned(),
        hashes => format!("{} {}", "#".repeat(hashes), words.trim()),
    }
}

fn heading(notes: &str) -> Option<&str> {
    let clean = clean(notes);
    if let Some(at) = clean.split('\n').position(is_section_break) {
        return notes.split('\n').nth(at);
    }
    let mut depth = 0;
    for (event, at) in Parser::new_ext(notes, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level: HeadingLevel::H1 | HeadingLevel::H2, .. }) if depth == 0 => {
                return notes[at].lines().next();
            }
            Event::Start(_) => depth += 1,
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    None
}

pub fn ends_the_section(notes: &str) -> Option<Ends> {
    if !is_closed(notes) {
        let lines: Vec<&str> = notes.split('\n').collect();
        let opens = (0..lines.len()).rev().find(|&n| is_closed(&lines[..n].join("\n"))).unwrap_or_default();
        return Some(Ends::NeverClosed(lines[opens].trim().to_owned()));
    }
    heading(notes).map(|line| Ends::Heading(named(line)))
}

pub(super) fn with_notes(body: &str, to: &str) -> String {
    let (mut lines, clean) = split(body);
    let to = trimmed(to);
    let Some((from, end)) = section(&clean) else {
        let gap = if body.is_empty() || body.ends_with('\n') { "" } else { "\n" };
        return if to.is_empty() { body.to_owned() } else { format!("{body}{gap}\n## Notes\n\n{to}\n") };
    };
    let says = |line: &String| !line.trim().is_empty();
    let first = lines[from..end].iter().position(says);
    let last = lines[from..end].iter().rposition(says);
    match (first.zip(last), to.is_empty()) {
        (None, true) => return body.to_owned(),
        (Some(_), true) => drop(lines.splice(from..end, [String::new()])),
        (None, false) => drop(lines.splice(from..end, [String::new(), to.to_owned(), String::new()])),
        (Some((first, last)), false) => drop(lines.splice(from + first..=from + last, [to.to_owned()])),
    }
    lines.join("\n")
}

pub(super) fn notes_back(was: &str, to: &str, text: &str) -> Option<String> {
    let (before, now) = (parse(was)?, parse(text)?);
    let (held, clean_held) = split(before.body());
    let (mut lines, clean) = split(now.body());
    let found = section(&clean);
    let (from, end) = found.filter(|(from, end)| trimmed(&lines[*from..*end].join("\n")) == trimmed(to))?;
    match section(&clean_held) {
        Some((first, last)) => drop(lines.splice(from..end, held[first..last].iter().cloned())),
        None => {
            let gap = usize::from(from > 1 && lines[from - 2].trim().is_empty());
            lines.drain(from - 1 - gap..end);
        }
    }
    Some(over(text, &now, &lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "---\ntitle: T\n---\n";

    #[test]
    fn the_blank_lines_around_the_notes_are_none_of_them() {
        assert_eq!(notes_of("## Notes\n\n    set in\n\nTwo \n\n## Odds\n"), "    set in\n\nTwo");
        assert_eq!((notes_of("## Notes\n \n"), notes_of("Only words.\n")), (String::new(), String::new()));
    }

    #[test]
    fn what_would_end_the_section_is_named_and_what_only_looks_like_it_is_not() {
        let heading = |line: &str| Some(Ends::Heading(line.to_owned()));
        assert_eq!(ends_the_section("- One\n  - Two\n\n#\tThree  \n"), heading("# Three"));
        assert_eq!(ends_the_section("<div>\n## In html\n</div>"), heading("## In html"));
        assert_eq!(ends_the_section("A\nB\n---"), heading("A"));
        let open = |line: &str| Some(Ends::NeverClosed(line.to_owned()));
        assert_eq!(ends_the_section("```\na\n```\n\n~~~sh\n```\n# b"), open("~~~sh"));
        assert_eq!(ends_the_section("<!-- a -->\nWords <!-- b\n\n# c"), open("Words <!-- b"));
        for fine in
            ["", "### A\n\n#tag\n\n---\n\n> ## In a quote", "```\n# a\n```\n`<!--` <!-- # b -->", "- a\n\n  ## b"]
        {
            assert_eq!(ends_the_section(fine), None, "{fine:?}");
        }
    }

    #[test]
    fn notes_taken_back_leave_what_was_written_around_them_since() {
        for was in ["## Notes\n\n\nOne\n\n## Odds\n", "## Notes\n\n## Odds\n", "Words.\n", "Words."] {
            let was = format!("{HEAD}{was}");
            let page = parse(&was).expect("a page");
            let now = format!("{HEAD}{}", with_notes(page.body(), "Two\n"));
            assert_eq!(notes_in(&now).as_deref(), Some("Two"));
            let since = now.replace("title: T", "title: Other");
            let want = was.replace("title: T", "title: Other");
            assert_eq!(
                notes_back(&was, "Two", &since).map(|text| text.trim_end().to_owned()),
                Some(want.trim_end().into())
            );
            assert_eq!(notes_back(&was, "Two", &now.replace("Two", "Three")), None);
        }
    }
}
