//! Links as a page writes them (brain.py 1739–1860: `WIKILINK_RE`, `MD_LINK_RE`, `SCHEME_RE`, `_ref_values`,
//! `_page_wiki_targets`).
//!
//! Internal links are `[[wikilinks]]`: `[[target]]`, `[[target#heading]]`, `[[target|label]]`; the target is a bare
//! slug, resolved store-wide by file name, or a store path without `.md`. External links have a scheme (`https:`,
//! `mailto:`, `dstask:`) and are never resolved. A markdown link (`[text](target)`, an image's `![…](…)` aside) to a
//! relative path is neither: the lint warns about it.
//!
//! A page's links are its `parent` (a bare one too: reindex nests by it), `source`, `links`, `with` and `subject`, and
//! its body outside the verbatim spans. A field is read as brain's `str()` reads it, quirks included: a list where a
//! single value belongs reads as Python prints the list.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use pinax_pages::page::{Page, Value, strip};
use regex::Regex;

use crate::verbatim::lintable;

/// A wikilink: its target captured, its heading and label read past.
static WIKILINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\[([^\]|\n#]+)(?:#[^\]|\n]*)?(?:\|[^\]\n]*)?\]\]").expect("a valid pattern"));

/// A markdown link: its target captured, without angle brackets or a title. brain's pattern opens with `(?<!!)`, so an
/// image is no link; the regex crate has no lookbehind, so `markdown_targets` skips a match a `!` comes before and
/// looks again from the next character, which is what the lookbehind does.
static MARKDOWN_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\[[^\]\n]*\]\(<?([^)\s>]+)>?(?:\s+"[^"]*")?\)"#).expect("a valid pattern"));

/// A URL scheme at the start of a target.
static SCHEME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").expect("a valid pattern"));

/// The target of each wikilink in `text`, stripped, in order; an empty one is none.
pub fn wikilink_targets(text: &str) -> impl Iterator<Item = &str> {
    WIKILINK.captures_iter(text).filter_map(|c| c.get(1)).map(|m| strip(m.as_str())).filter(|t| !t.is_empty())
}

/// The target of each markdown link in `text` that is not an image's, in order.
pub fn markdown_targets(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(caps) = MARKDOWN_LINK.captures_at(text, at) {
        let whole = caps.get(0).map_or(at..at, |m| m.range());
        if text[..whole.start].ends_with('!') {
            // `[` is one byte: the next character starts right after it.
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

/// Whether a markdown link's target is not the lint's to check: it has a scheme, or it is an anchor in the page.
pub fn is_external(target: &str) -> bool {
    SCHEME.is_match(target) || target.starts_with('#')
}

/// The text of `key` as brain reads it (`str(page.fields.get(key) or "")`): empty when the page has no truthy value.
fn field_text(page: Option<&Page>, key: &str) -> String {
    page.and_then(|p| p.get(key)).filter(|v| !v.is_falsy()).map(Value::to_python_str).unwrap_or_default()
}

/// The lines of a reference field (`_ref_values`): each item of a list, a single value as one, nothing as none.
fn ref_values(page: Option<&Page>, key: &str) -> Vec<String> {
    match page.and_then(|p| p.get(key)) {
        Some(Value::List(items)) => items.clone(),
        Some(v) if !v.is_falsy() => vec![v.to_python_str()],
        _ => Vec::new(),
    }
}

/// Every wikilink target `page` carries, in its fields and in `body` outside the verbatim spans; `page` is `None` for
/// a file without frontmatter, whose whole text is `body`.
pub fn page_targets(page: Option<&Page>, body: &str) -> BTreeSet<String> {
    let parent = field_text(page, "parent");
    let parent = strip(&parent);
    let links = match page.and_then(|p| p.get("links")) {
        Some(Value::List(items)) => items.join("\n"),
        // brain iterates the value: a text's characters, one per line, which can hold no link.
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
    // A hand-written bare `parent: hub` is still a reference: reindex nests by it, so the lint and the backlinks see
    // it too.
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
        // brain's lookbehind fails at the image's `[`, and the scan goes on from the next character.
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
    fn a_list_where_a_value_belongs_reads_as_python_prints_it() {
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
