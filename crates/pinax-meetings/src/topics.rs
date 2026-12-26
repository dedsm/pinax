use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_links::blanking::texts;
use regex::Regex;

use crate::meet::without_the_region;

pub(crate) const TOPICS: &str = "Topics";

pub(crate) const PROMISES: &str = "Promises";

pub(crate) const NOTES: &str = "Notes";

pub(crate) const DECISIONS: &str = "Decisions";

pub const SECTIONS: [&str; 4] = [TOPICS, PROMISES, NOTES, DECISIONS];

pub const TOPICS_COMMENT: [&str; 2] = [
    "<!-- Checkboxes: tick a topic once it has been talked through. `pinax meet` copies every still-open",
    "     topic of the series here, marked with an arrow. Drop one on purpose by striking it: - [ ] ~~text~~ -->",
];

static BOX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[-*]\s+\[([ xX])\]\s*(.*)$").expect("a valid pattern"));

static MARK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^↩\s*(\d{4}-\d{2}-\d{2})#([0-9a-f]{6})\s*—\s*(.*)$").expect("a valid pattern"));

static STRUCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^~~(.*)~~$").expect("a valid pattern"));

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    pub id: String,
    pub text: String,
    pub ticked: bool,
    pub struck: bool,
    pub carried: bool,
    pub line: usize,
}

pub fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn topic_id(date: &str, text: &str) -> String {
    let digest = sha1_smol::Sha1::from(collapsed(text).as_bytes()).digest().to_string();
    format!("{date}#{}", &digest[..6])
}

pub fn clean(body: &str) -> String {
    texts(body).lintable().to_owned()
}

pub fn heading_range(clean: &[&str], name: &str) -> Option<(usize, usize)> {
    // D-031
    let heading = |line: &str| {
        line.strip_prefix("##").is_some_and(|rest| rest.starts_with(char::is_whitespace) && rest.trim() == name)
    };
    let start = clean.iter().position(|line| heading(line))?;
    let end = (start + 1..clean.len()).find(|&j| is_section_break(clean[j])).unwrap_or(clean.len());
    Some((start, end))
}

pub(crate) fn is_section_break(line: &str) -> bool {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    (hashes == 1 || hashes == 2) && line[hashes..].starts_with(|c: char| c.is_whitespace())
}

pub fn topics_of(body: &str, date: &str) -> Vec<Topic> {
    let cleaned = clean(body);
    let raw: Vec<&str> = body.split('\n').collect();
    let clean: Vec<&str> = cleaned.split('\n').collect();
    let Some((start, end)) = heading_range(&clean, TOPICS) else { return Vec::new() };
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub topic: Topic,
    pub since: Option<Date>,
    pub under: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub topics: Vec<Listed>,
    pub beside_the_topics: String,
    pub notes: String,
    pub decisions: String,
    pub rest: String,
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn under(lines: &[&str], from: usize) -> usize {
    let deep = |line: &&str| !line.trim().is_empty() && indent(line) > from;
    let is_under = |line: &&str| line.trim().is_empty() || deep(line);
    let run = lines.iter().take_while(|line| is_under(line)).count();
    lines[..run].iter().rposition(deep).map_or(0, |last| last + 1)
}

impl Listed {
    fn of(topic: Topic, line: &str, under: &[&str]) -> Listed {
        let by = indent(line) + 2;
        let dedented = |line: &&str| line.get(by.min(indent(line))..).unwrap_or_default().to_owned();
        let since = topic.id.split_once('#').filter(|_| topic.carried).and_then(|(date, _)| date.parse().ok());
        Listed { since, under: under.iter().map(dedented).collect::<Vec<_>>().join("\n"), topic }
    }
}

impl Written {
    pub fn of(body: &str, date: &str) -> Written {
        let body = without_the_region(body);
        let cleaned = clean(&body);
        let clean: Vec<&str> = cleaned.split('\n').collect();
        let lines: Vec<&str> = body.split('\n').collect();
        let [topics, notes, decisions] = [TOPICS, NOTES, DECISIONS].map(|name| heading_range(&clean, name));
        let is_apart =
            |n: &usize| [topics, notes, decisions].iter().flatten().any(|(from, to)| (*from..*to).contains(n));
        let held =
            |range: Option<(usize, usize)>| range.map(|(from, to)| lines[from + 1..to].join("\n")).unwrap_or_default();
        let rest: Vec<&str> = lines.iter().enumerate().filter(|(n, _)| !is_apart(n)).map(|(_, line)| *line).collect();
        let (from, end) = topics.map_or((0, 0), |(from, end)| (from + 1, end));
        let (mut listed, mut beside, mut at) = (Vec::new(), Vec::new(), from);
        for topic in topics_of(&body, date) {
            let line = topic.line;
            beside.extend_from_slice(&lines[at.min(line)..line]);
            let next = clean[line + 1..end].iter().position(|line| BOX.is_match(line)).map_or(end, |n| line + 1 + n);
            let under = under(&lines[line + 1..next], indent(lines[line]));
            at = line + 1 + under;
            listed.push(Listed::of(topic, lines[line], &lines[line + 1..at]));
        }
        beside.extend_from_slice(&lines[at..end]);
        Written {
            topics: listed,
            beside_the_topics: beside.join("\n"),
            notes: held(notes),
            decisions: held(decisions),
            rest: rest.join("\n"),
        }
    }
}

pub(crate) fn mark_of(line: &str) -> Option<usize> {
    BOX.captures(line)?.get(1).map(|mark| mark.start())
}

pub(crate) fn decided_range(clean: &[impl AsRef<str>]) -> Option<(usize, usize)> {
    heading_range(&clean.iter().map(AsRef::as_ref).collect::<Vec<_>>(), DECISIONS)
}

fn decided_lines(body: &str) -> impl Iterator<Item = (&str, bool)> {
    let cleaned = clean(body);
    let clean: Vec<&str> = cleaned.split('\n').collect();
    let (start, end) = decided_range(&clean).map_or((0, 0), |(start, end)| (start + 1, end));
    let says: Vec<bool> = clean.iter().map(|line| !line.trim().is_empty()).collect();
    body.split('\n').zip(says).take(end).skip(start)
}

pub fn decided(body: &str) -> String {
    decided_lines(body).map(|(line, _)| line).collect::<Vec<_>>().join("\n")
}

pub fn decisions_of(body: &str) -> Vec<String> {
    decided_lines(body).filter(|(_, says)| *says).map(|(line, _)| line.trim().to_owned()).collect()
}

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
        let held = "<!-- a\n## b -->\n- c,\n  d\n\ne";
        assert_eq!(decided(&format!("## Decisions\n{held}\n# T\n- f\n")), held, "as written, up to the next section");
        assert_eq!(decided("- c\n"), "");
    }
}
