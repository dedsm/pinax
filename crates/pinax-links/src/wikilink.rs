use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::LazyLock;

use pinax_pages::page::{Page, Value, strip};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use regex::{Captures, Regex};

use crate::verbatim::lintable;

static WIKILINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\[([^\]|\n#]+)(?:#[^\]|\n]*)?(?:\|[^\]\n]*)?\]\]").expect("a valid pattern"));

static MARKDOWN_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\[[^\]\n]*\]\(<?([^)\s>]+)>?(?:\s+"[^"]*")?\)"#).expect("a valid pattern"));

static SCHEME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").expect("a valid pattern"));

pub fn wikilink_targets(text: &str) -> impl Iterator<Item = &str> {
    WIKILINK.captures_iter(text).filter_map(|c| c.get(1)).map(|m| strip(m.as_str())).filter(|t| !t.is_empty())
}

pub fn without_targets(text: &str) -> String {
    let named = WIKILINK.replace_all(text, |link: &Captures<'_>| {
        let label = link[0].split_once('|').map_or("]]", |(_, label)| label);
        format!("[[{label}")
    });
    let mut around: Vec<Range<usize>> = markdown_links(&named)
        .into_iter()
        .flat_map(|MarkdownLink { at, label, .. }| [at.start..label.start, label.end..at.end])
        .collect();
    around.sort_by_key(|part| part.start);
    let mut words = String::new();
    let mut from = 0;
    for part in around {
        words.push_str(&named[from..part.start]);
        words.push('|');
        from = part.end;
    }
    words + &named[from..]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Written {
    pub at: Range<usize>,
    pub target: String,
    pub to: Range<usize>,
    pub named: Range<usize>,
    pub label: Range<usize>,
}

impl Written {
    pub fn words<'t>(&self, text: &'t str) -> Option<&'t str> {
        Some(strip(&text[self.label.clone()])).filter(|label| !label.is_empty())
    }

    pub fn name<'t>(&self, text: &'t str) -> &'t str {
        strip(&text[self.named.clone()])
    }
}

pub(crate) fn written(text: &str) -> Vec<Written> {
    let link = |at: Range<usize>, to: Range<usize>| {
        let inner = at.start + 2..at.end - 2;
        let bar = text[inner.clone()].find('|').map_or(inner.end, |bar| inner.start + bar);
        let target = strip(&text[to.clone()]).to_owned();
        Written { at, target, to, named: inner.start..bar, label: (bar + 1).min(inner.end)..inner.end }
    };
    let found = WIKILINK.captures_iter(text).filter_map(|c| Some((c.get(0)?.range(), c.get(1)?.range())));
    found.map(|(at, to)| link(at, to)).filter(|link| !link.target.is_empty()).collect()
}

pub(crate) fn written_in_body(body: &str) -> Vec<Written> {
    let blanked = lintable(body);
    let ends = (blanked.len(), body.len());
    let starts = blanked.char_indices().zip(body.char_indices()).map(|((b, _), (t, _))| (b, t));
    let places: Vec<(usize, usize)> = starts.chain([ends]).collect();
    let place = |at: usize| places[places.partition_point(|(b, _)| *b < at)].1;
    let in_body = |at: Range<usize>| place(at.start)..place(at.end);
    let placed = |Written { at, target, to, named, label }| Written {
        at: in_body(at),
        target,
        to: in_body(to),
        named: in_body(named),
        label: in_body(label),
    };
    written(&blanked).into_iter().map(placed).collect()
}

// D-031
pub fn markdown_targets(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(caps) = MARKDOWN_LINK.captures_at(text, at) {
        let whole = caps.get(0).map_or(at..at, |m| m.range());
        if text[..whole.start].ends_with('!') {
            at = whole.start + 1;
            continue;
        }
        if let Some(target) = caps.get(1) {
            found.push(target.as_str());
        }
        at = whole.end;
    }
    found
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownLink {
    pub at: Range<usize>,
    pub label: Range<usize>,
    pub to: String,
    pub title: String,
}

pub fn as_we_read() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS
}

pub fn markdown_links(text: &str) -> Vec<MarkdownLink> {
    let (mut open, mut found): (Vec<MarkdownLink>, Vec<MarkdownLink>) = Default::default();
    for (event, at) in Parser::new_ext(text, as_we_read()).into_offset_iter() {
        if let Event::End(TagEnd::Link | TagEnd::Image) = event {
            found.extend(open.pop());
            continue;
        }
        for link in &mut open {
            let is_first = link.label.is_empty();
            link.label = if is_first { at.clone() } else { link.label.start..link.label.end.max(at.end) };
        }
        if let Event::Start(Tag::Link { dest_url, title, .. } | Tag::Image { dest_url, title, .. }) = event {
            let (to, title) = (dest_url.into_string(), title.into_string());
            open.push(MarkdownLink { label: at.start..at.start, at, to, title });
        }
    }
    found.sort_by_key(|link| link.at.start);
    found
}

pub fn is_external(target: &str) -> bool {
    SCHEME.is_match(target) || target.starts_with('#')
}

fn field_text(page: Option<&Page>, key: &str) -> String {
    page.and_then(|p| p.get(key)).filter(|v| !v.is_falsy()).map(Value::to_python_str).unwrap_or_default()
}

fn ref_values(page: Option<&Page>, key: &str) -> Vec<String> {
    match page.and_then(|p| p.get(key)) {
        Some(Value::List(items)) => items.clone(),
        Some(v) if !v.is_falsy() => vec![v.to_python_str()],
        _ => Vec::new(),
    }
}

const LINK_FIELDS: [&str; 5] = ["parent", "source", "links", "with", "subject"];

fn read_in_field(page: Option<&Page>, key: &str) -> String {
    match key {
        "parent" => strip(&field_text(page, key)).to_owned(),
        "source" => field_text(page, key),
        "links" => match page.and_then(|p| p.get(key)) {
            Some(Value::List(items)) => items.join("\n"),
            _ => String::new(),
        },
        _ => ref_values(page, key).join("\n"),
    }
}

fn field_targets(page: Option<&Page>, key: &str) -> Vec<String> {
    let text = read_in_field(page, key);
    if is_bare_parent(key, &text) {
        return vec![text];
    }
    wikilink_targets(&text).map(str::to_owned).collect()
}

pub(crate) fn is_bare_parent(key: &str, value: &str) -> bool {
    key == "parent" && !value.is_empty() && !value.contains("[[")
}

pub fn page_targets(page: Option<&Page>, body: &str) -> BTreeSet<String> {
    let fields = LINK_FIELDS.iter().flat_map(|key| field_targets(page, key));
    fields.chain(wikilink_targets(&lintable(body)).map(str::to_owned)).collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Places {
    pub fields: Vec<String>,
    pub lines: Vec<String>,
}

impl Places {
    pub fn of(page: Option<&Page>, body: &str, names: &dyn Fn(&str) -> bool) -> Places {
        let mut fields: Vec<String> = Vec::new();
        for key in page.map(Page::order).unwrap_or_default() {
            let links = LINK_FIELDS.contains(&key.as_str()) && field_targets(page, key).iter().any(|t| names(t));
            if links && !fields.contains(key) {
                fields.push(key.clone());
            }
        }
        let blanked = lintable(body);
        let lines = body.split('\n').zip(blanked.split('\n'));
        let lines = lines.filter(|(_, read)| wikilink_targets(read).any(names));
        Places { fields, lines: lines.map(|(line, _)| strip(line).to_owned()).collect() }
    }

    pub fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.lines.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;

    #[test]
    fn a_wikilinks_target_is_read_past_its_heading_and_label_and_stripped() {
        let found: Vec<&str> = wikilink_targets("[[a]] [[b#h]] [[c|l]] [[ d #h|l]] [[]] [[ ]] [[e\nf]]").collect();
        assert_eq!(found, ["a", "b", "c", "d"]);
    }

    #[test]
    fn a_text_without_its_links_targets_keeps_their_words() {
        assert_eq!(without_targets("[[a]] [[b#c]] [[d|D]] [[e#f|E]]"), "[[]] [[]] [[D]] [[E]]");
        assert_eq!(without_targets("[x](a.md) [`y`](<b c> \"t\") (d)"), "|x| |`y`| (d)");
        assert_eq!(without_targets("[![i](a.png) b](c.md)"), "||i| b|");
    }

    #[test]
    fn a_markdown_link_that_is_an_images_is_none() {
        assert_eq!(markdown_targets("[a](x.md) ![b](y.png) [c](<z.md>) [d](w.md \"T\")"), ["x.md", "z.md", "w.md"]);
        assert_eq!(markdown_targets("![a [b](c.md)"), ["c.md"]);
    }

    #[test]
    fn a_markdown_link_or_image_is_told_where_it_and_its_parts_stand() {
        let text =
            "é ![a](x.png), [*b* c](<../y z.md> \"T\"), [![e](f.png)](g.md), [h][1], [](i.md) and [d]\n\n[1]: j.md\n";
        let found = markdown_links(text);
        let told: Vec<[&str; 3]> =
            found.iter().map(|link| [&text[link.at.clone()], &text[link.label.clone()], &link.to]).collect();
        let there = [
            ["![a](x.png)", "a", "x.png"],
            ["[*b* c](<../y z.md> \"T\")", "*b* c", "../y z.md"],
            ["[![e](f.png)](g.md)", "![e](f.png)", "g.md"],
            ["![e](f.png)", "e", "f.png"],
            ["[h][1]", "h", "j.md"],
            ["[](i.md)", "", "i.md"],
        ];
        assert_eq!(told, there);
        assert_eq!(found[1].title, "T");
    }

    #[test]
    fn schemes_and_anchors_are_external() {
        for t in ["https://x", "mailto:a@b", "task:6", "#h", "a+b.c-d:x"] {
            assert!(is_external(t), "{t}");
        }
        for t in ["x.md", "../x.md", "1a:b", "./a:b"] {
            assert!(!is_external(t), "{t}");
        }
    }

    #[test]
    fn a_pages_targets_are_its_reference_fields_and_its_body() {
        let page = parse(
            "---\nparent: hub\nsource: \"[[s]]\"\nlinks:\n  - \"[[l]]\"\nwith: \"[[w]]\"\nsubject:\n  - \"[[j]]\"\n\
             title: \"[[t]]\"\n---\n[[b]] `[[code]]`\n",
        )
        .expect("a page");
        let targets = page_targets(Some(&page), page.body());
        assert_eq!(targets.into_iter().collect::<Vec<_>>(), ["b", "hub", "j", "l", "s", "w"]);
    }

    #[test]
    fn a_list_where_a_value_belongs_reads_as_its_text() {
        let page = parse("---\nparent:\n  - hub\nlinks: \"[[x]]\"\n---\n").expect("a page");
        let targets = page_targets(Some(&page), page.body());
        assert_eq!(targets.into_iter().collect::<Vec<_>>(), ["['hub']"]);
    }

    #[test]
    fn a_file_without_frontmatter_is_all_body() {
        let targets = page_targets(None, "parent: x\n[[a]]\n");
        assert_eq!(targets.into_iter().collect::<Vec<_>>(), ["a"]);
    }

    #[test]
    fn a_link_is_told_where_it_stands_in_the_body_and_its_label_as_written() {
        let body = "`é [[a]]` — [[b|the `é b` one]] [[ c#h ]] [[d| ]] [[e|`f`]]\n";
        let found = written_in_body(body);
        let told: Vec<(&str, &str, &str)> = found
            .iter()
            .map(|w| (&body[w.at.clone()], w.target.as_str(), w.words(body).unwrap_or_else(|| w.name(body))))
            .collect();
        assert_eq!(
            told,
            [
                ("[[b|the `é b` one]]", "b", "the `é b` one"),
                ("[[ c#h ]]", "c", "c#h"),
                ("[[d| ]]", "d", "d"),
                ("[[e|`f`]]", "e", "`f`"),
            ]
        );
    }

    #[test]
    fn the_places_of_a_link_are_the_fields_in_the_pages_order_then_the_lines() {
        let page = parse(
            "---\nwith:\n  - \"[[a]]\"\nparent: a\nsource: \"[[b]]\"\ntitle: \"[[a]]\"\n---\n - [[a]] `x`\n`[[a]]`\n[[b]]\n\n[[a|l]] [[a]]\n",
        )
        .expect("a page");
        let places = Places::of(Some(&page), page.body(), &|target| target == "a");
        assert_eq!(places.fields, ["with", "parent"]);
        assert_eq!(places.lines, ["- [[a]] `x`", "[[a|l]] [[a]]"]);
        assert!(Places::of(Some(&page), page.body(), &|target| target == "c").is_empty());
    }
}
