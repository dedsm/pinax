use std::collections::BTreeSet;
use std::sync::LazyLock;

use pinax_pages::page::{Page, Value, strip};
use regex::Regex;

use crate::verbatim::lintable;

static WIKILINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\[([^\]|\n#]+)(?:#[^\]|\n]*)?(?:\|[^\]\n]*)?\]\]").expect("a valid pattern"));

static MARKDOWN_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\[[^\]\n]*\]\(<?([^)\s>]+)>?(?:\s+"[^"]*")?\)"#).expect("a valid pattern"));

static SCHEME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").expect("a valid pattern"));

pub fn wikilink_targets(text: &str) -> impl Iterator<Item = &str> {
    WIKILINK.captures_iter(text).filter_map(|c| c.get(1)).map(|m| strip(m.as_str())).filter(|t| !t.is_empty())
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

pub fn page_targets(page: Option<&Page>, body: &str) -> BTreeSet<String> {
    let parent = field_text(page, "parent");
    let parent = strip(&parent);
    let links = match page.and_then(|p| p.get("links")) {
        Some(Value::List(items)) => items.join("\n"),
        Some(Value::Text(s)) => s.chars().map(String::from).collect::<Vec<_>>().join("\n"),
        None => String::new(),
    };
    let text = [
        parent.to_owned(),
        field_text(page, "source"),
        links,
        ref_values(page, "with").join("\n"),
        ref_values(page, "subject").join("\n"),
        lintable(body),
    ]
    .join("\n");
    let mut targets: BTreeSet<String> = wikilink_targets(&text).map(str::to_owned).collect();
    if !parent.is_empty() && !parent.contains("[[") {
        targets.insert(parent.to_owned());
    }
    targets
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
    fn a_markdown_link_that_is_an_images_is_none() {
        assert_eq!(markdown_targets("[a](x.md) ![b](y.png) [c](<z.md>) [d](w.md \"T\")"), ["x.md", "z.md", "w.md"]);
        assert_eq!(markdown_targets("![a [b](c.md)"), ["c.md"]);
    }

    #[test]
    fn schemes_and_anchors_are_external() {
        for t in ["https://x", "mailto:a@b", "dstask:6", "#h", "a+b.c-d:x"] {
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
}
