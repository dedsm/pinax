//! A meeting page's sections as `meet` reads and writes them (brain.py 5292–5331 `_heading_range`, `Topic`, the topic
//! patterns and `TOPICS_COMMENT`; 5332–5367 `_topic_id` and `_topics_of`; 5565–5574 `_decisions_of`; 5641–5685
//! `_topic_problem` and `_add_topic`).
//!
//! A topic is a checkbox line under `## Topics`: open, ticked (`[x]`), or struck (`~~text~~`, dropped on purpose). Its
//! identity is `<origin date>#<the first six hex of the SHA-1 of its text>`, the text trimmed and its whitespace runs
//! collapsed to one space (the `sha1_smol` crate the workspace has, D-003); a carried line (`↩ <date>#<hash> — text`)
//! keeps the identity it was carried with, whatever its words say now. A page is read on its body as written and as
//! the lints read it (`clean`: Links' blanking of generated regions and verbatim spans, each line where it was), so a
//! checkbox inside a comment, a code span or a generated region is no topic.

use std::sync::LazyLock;

use pinax_links::blanking::texts;
use regex::Regex;

/// The comment a Topics section opens with.
pub const TOPICS_COMMENT: [&str; 2] = [
    "<!-- Checkboxes: tick a topic once it has been talked through. `pinax meet` copies every still-open",
    "     topic of the series here, marked with an arrow. Drop one on purpose by striking it: - [ ] ~~text~~ -->",
];

/// A checkbox line: its box and what follows it.
static BOX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[-*]\s+\[([ xX])\]\s*(.*)$").expect("a valid pattern"));

/// A carried topic's mark: its origin date, its hash, its words.
static MARK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^↩\s*(\d{4}-\d{2}-\d{2})#([0-9a-f]{6})\s*—\s*(.*)$").expect("a valid pattern"));

/// A struck text, whole.
static STRUCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^~~(.*)~~$").expect("a valid pattern"));

/// One topic of a meeting page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    /// `<origin date>#<hash>`.
    pub id: String,
    /// Its words as the page has them now.
    pub text: String,
    pub ticked: bool,
    pub struck: bool,
    /// Whether it was carried from an earlier meeting.
    pub carried: bool,
    /// Its line in the body, from 0.
    pub line: usize,
}

/// `text` trimmed, each run of whitespace one space (Python's `' '.join(text.split())`).
pub fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The identity of a topic first raised on `date` saying `text`.
pub fn topic_id(date: &str, text: &str) -> String {
    let digest = sha1_smol::Sha1::from(collapsed(text).as_bytes()).digest().to_string();
    format!("{date}#{}", &digest[..6])
}

/// `body` as the lints read it: generated regions and verbatim spans blanked, each line where it was.
pub fn clean(body: &str) -> String {
    texts(body).lintable().to_owned()
}

/// The section `## <name>` of `clean`'s lines: its heading's line and the line its section ends before (the next `#`
/// or `##` heading, or the end).
pub fn heading_range(clean: &[&str], name: &str) -> Option<(usize, usize)> {
    // `^##\s+<name>\s*$`, matched by hand: the name changes per call, so a pattern would be compiled per lookup
    let heading = |line: &str| {
        line.strip_prefix("##").is_some_and(|rest| rest.starts_with(char::is_whitespace) && rest.trim() == name)
    };
    let start = clean.iter().position(|line| heading(line))?;
    let end = (start + 1..clean.len()).find(|&j| is_section_break(clean[j])).unwrap_or(clean.len());
    Some((start, end))
}

/// Whether `line` opens a section of its own: a `#` or a `##` heading.
fn is_section_break(line: &str) -> bool {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    (hashes == 1 || hashes == 2) && line[hashes..].starts_with(|c: char| c.is_whitespace())
}

/// The topics of a meeting on `date` whose body is `body`, in their order.
pub fn topics_of(body: &str, date: &str) -> Vec<Topic> {
    let cleaned = clean(body);
    let raw: Vec<&str> = body.split('\n').collect();
    let clean: Vec<&str> = cleaned.split('\n').collect();
    let Some((start, end)) = heading_range(&clean, "Topics") else { return Vec::new() };
    let mut out = Vec::new();
    for (i, line) in clean.iter().enumerate().take(end).skip(start + 1) {
        if !BOX.is_match(line) {
            continue;
        }
        let Some(found) = raw.get(i).and_then(|line| BOX.captures(line)) else { continue };
        let ticked = &found[1] != " ";
        let mut content = found[2].trim().to_owned();
        let mut struck = false;
        if let Some(inner) = STRUCK.captures(&content).map(|c| c[1].trim().to_owned()) {
            struck = true;
            content = inner;
        }
        let (id, mut body) = match MARK.captures(&content) {
            Some(mark) => (Some(format!("{}#{}", &mark[1], &mark[2])), mark[3].trim().to_owned()),
            None => (None, content.clone()),
        };
        if let Some(inner) = STRUCK.captures(&body).map(|c| c[1].trim().to_owned()) {
            struck = true;
            body = inner;
        }
        if body.is_empty() {
            continue;
        }
        let carried = id.is_some();
        let id = id.unwrap_or_else(|| topic_id(date, &body));
        out.push(Topic { id, text: body, ticked, struck, carried, line: i });
    }
    out
}

/// The lines of the `## Decisions` section of `body` that say something, trimmed.
pub fn decisions_of(body: &str) -> Vec<String> {
    let cleaned = clean(body);
    let raw: Vec<&str> = body.split('\n').collect();
    let clean: Vec<&str> = cleaned.split('\n').collect();
    let Some((start, end)) = heading_range(&clean, "Decisions") else { return Vec::new() };
    (start + 1..end).filter(|&i| !clean[i].trim().is_empty()).map(|i| raw[i].trim().to_owned()).collect()
}

/// Why `topic` (collapsed) cannot be a topic line, or none when it can: nothing in it may read as the carry arrow, a
/// struck topic or a comment.
pub fn topic_problem(topic: &str) -> Option<&'static str> {
    if topic.is_empty() {
        return Some("the topic is empty");
    }
    if topic.starts_with('↩') || (topic.starts_with("~~") && topic.ends_with("~~")) {
        return Some("a topic cannot start with the carry arrow or be struck through");
    }
    if topic.contains("<!--") || topic.contains("-->") {
        return Some("a topic cannot contain an HTML comment marker");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_topic_identity_is_its_origin_date_and_the_hash_of_its_text() {
        // sha1("who signs off API contract changes")
        let id = topic_id("2026-12-09", "who signs off API contract changes");
        assert_eq!(id, "2026-12-09#dda34b");
        assert_eq!(topic_id("2026-12-09", "  who signs   off API\tcontract changes "), id);
    }

    #[test]
    fn the_reader_tells_ticked_struck_carried_and_fresh_topics_apart() {
        let text = "# T\n\n## Topics\n<!-- - [ ] in a comment -->\n- [ ] fresh\n- [x] done one\n- [ ] ↩ \
                    2026-12-02#abc123 — carried reworded\n- [ ] ↩ 2026-12-02#def456 — ~~dropped~~\n- [ ] ~~struck \
                    fresh~~\n\n## Notes\n- [ ] not a topic\n";
        let topics = topics_of(text, "2026-12-09");
        let got: Vec<(&str, &str, bool, bool, bool)> = topics
            .iter()
            .map(|t| (t.id.split('#').next().unwrap_or_default(), t.text.as_str(), t.ticked, t.struck, t.carried))
            .collect();
        assert_eq!(
            got,
            [
                ("2026-12-09", "fresh", false, false, false),
                ("2026-12-09", "done one", true, false, false),
                ("2026-12-02", "carried reworded", false, false, true),
                ("2026-12-02", "dropped", false, true, true),
                ("2026-12-09", "struck fresh", false, true, false),
            ]
        );
        assert_eq!(topics[2].id, "2026-12-02#abc123");
    }

    #[test]
    fn decisions_are_the_lines_that_say_something() {
        let text = "# T\n\n## Decisions\n<!-- APPEND -->\n- use the new API\n\n## Notes\n- no\n";
        assert_eq!(decisions_of(text), ["- use the new API"]);
    }
}
