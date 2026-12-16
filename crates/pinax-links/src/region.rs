//! Generated regions (brain.py 344–349 and 6697–6701, `GEN_REGION_RE` and `_blank_generated`): the text between
//! `<!-- BEGIN generated: <what> -->` and `<!-- END generated -->`, which the CLI writes and the author does not. The
//! link lint reads it; the lints of what the author wrote (the state lint, milestones) read a page's text with its
//! generated regions and its verbatim spans blanked, its newlines kept so no line moves (`authored`).

use std::sync::LazyLock;

use regex::Regex;

use crate::verbatim;

/// A generated region, across lines.
static REGION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<!-- BEGIN generated:[^\n]*?-->.*?<!-- END generated -->").expect("a valid pattern")
});

/// `text` with each generated region emptied of everything but its newlines.
pub fn blank(text: &str) -> String {
    REGION
        .replace_all(text, |c: &regex::Captures<'_>| c[0].chars().filter(|&ch| ch == '\n').collect::<String>())
        .into_owned()
}

/// `text` as the lints of what the author wrote read it: its generated regions and then its verbatim spans blanked,
/// each line where it was.
pub fn authored(text: &str) -> String {
    verbatim::lintable(&blank(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_keeps_its_newlines_alone() {
        let text = "intro\n<!-- BEGIN generated: x -->\nPR #12 merged\n<!-- END generated -->\nPR #13 merged\n";
        assert_eq!(blank(text), "intro\n\n\n\nPR #13 merged\n");
        assert_eq!(blank("<!-- BEGIN generated: a -->x<!-- END generated --> y"), " y");
    }

    #[test]
    fn a_marker_that_spans_lines_opens_no_region() {
        let text = "<!-- BEGIN generated:\n-->x<!-- END generated -->";
        assert_eq!(blank(text), text);
        assert_eq!(authored(text), format!("{}\n{}x{}", " ".repeat(21), " ".repeat(3), " ".repeat(22)), "two comments");
    }
}
