use pinax_kernel::relpath::RelPath;
use pinax_links::resolved::Files;
use schemars::JsonSchema;
use serde::Serialize;

use crate::body::{Piece, laid_out, linked};

/// A markdown file of the store as its screen shows it: `tab` is all the browser keeps of it beside its address, the
/// app's name when there is none, and a file that is no page has nothing `beside` it.
#[derive(Serialize, JsonSchema)]
pub struct PageScreen {
    pub title: String,
    pub tab: Option<String>,
    pub fields: Vec<FieldShown>,
    pub body: Vec<Piece>,
    pub beside: Beside,
}

/// A field of the page's frontmatter.
#[derive(Serialize, JsonSchema)]
pub struct FieldShown {
    pub name: String,
    pub value: Vec<Piece>,
}

/// What stands beside a page: the pages that link to it, those above it, the nearest first, and its log.
#[derive(Default, Serialize, JsonSchema)]
pub struct Beside {
    pub linked: Vec<Linked>,
    pub above: Vec<Titled>,
    pub log: Vec<Vec<Piece>>,
}

/// A page by its title.
#[derive(Serialize, JsonSchema)]
pub struct Titled {
    pub path: String,
    pub title: String,
}

/// A page that links to this one: the fields that hold the link, then the lines of its body that do.
#[derive(Serialize, JsonSchema)]
pub struct Linked {
    pub from: Titled,
    pub fields: Vec<String>,
    pub lines: Vec<String>,
}

impl Titled {
    pub fn new(path: &RelPath, title: &str) -> Titled {
        Titled { path: path.to_string(), title: title.to_owned() }
    }
}

impl FieldShown {
    pub fn new(name: String, values: &[String], files: &Files) -> FieldShown {
        let shown = values.iter().map(|value| linked(value, &files.in_field(&name, value)));
        let value = shown.collect::<Vec<_>>().join(&Piece::Text { text: ", ".to_owned() });
        FieldShown { name, value }
    }
}

pub fn logged(line: &str, files: &Files) -> Vec<Piece> {
    let entry = line.strip_prefix("- ").unwrap_or(line);
    linked(entry, &files.in_text(entry))
}

pub fn body(text: &str, title: &str, files: &Files) -> Vec<Piece> {
    let text = past_title(text, title);
    laid_out(text, &files.in_body(text))
}

fn past_title<'t>(text: &'t str, title: &str) -> &'t str {
    let opening = text.trim_start_matches(['\r', '\n']);
    let (first, rest) = opening.split_once('\n').unwrap_or((opening, ""));
    if first.strip_prefix("# ").is_some_and(|heading| heading.trim() == title.trim()) { rest } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_that_only_repeats_the_title_is_left_out() {
        for (text, past) in [
            ("\n# A b\n\ntext\n", "\ntext\n"),
            ("# A b", ""),
            ("\n# A bc\n", "\n# A bc\n"),
            ("\n## A b\n", "\n## A b\n"),
            ("text\n# A b\n", "text\n# A b\n"),
        ] {
            assert_eq!(past_title(text, "A b"), past, "{text:?}");
        }
    }

    #[test]
    fn a_fields_values_are_told_apart_and_each_link_is_its_own() {
        let files = Files::of(&[RelPath::new("projects/a.md").expect("a path")]);
        let shown = FieldShown::new("links".to_owned(), &["[[a".to_owned(), "a]]".to_owned()], &files);
        let text = |text: &str| Piece::Text { text: text.to_owned() };
        assert_eq!(shown.value, [text("[[a"), text(", "), text("a]]")]);
    }
}
