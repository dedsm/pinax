//! A page's texts as the lints of what the author wrote read them (brain.py 6697–6701 `_blank_generated`, and
//! `_lintable`, as `_state_lint` and `_milestone_scan` call them): built here, in one place, from the two facts this
//! context owns, generated regions (`region`) and verbatim spans (`verbatim`), into the one value the Pages context's
//! rules take (`PageTexts`, D-009). The text as written, then its generated regions blanked, then its verbatim spans
//! blanked too: each line where it was.

use pinax_pages::texts::PageTexts;

use crate::{region, verbatim};

/// The texts of a page written `text`.
pub fn texts(text: &str) -> PageTexts {
    let blanked = region::blank(text);
    let lintable = verbatim::lintable(&blanked);
    PageTexts::new(text.to_owned(), blanked, lintable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_are_blanked_then_verbatim_spans_each_line_kept() {
        let text = "a `x`\n<!-- BEGIN generated: g -->\nPR #1 merged\n<!-- END generated -->\nb\n";
        let t = texts(text);
        assert_eq!(t.raw(), text);
        assert_eq!(t.blanked(), "a `x`\n\n\n\nb\n");
        assert_eq!(t.lintable(), "a    \n\n\n\nb\n");
    }

    #[test]
    fn a_marker_that_spans_lines_is_two_comments() {
        let text = "<!-- BEGIN generated:\n-->x<!-- END generated -->";
        let t = texts(text);
        assert_eq!(t.blanked(), text);
        assert_eq!(t.lintable(), format!("{}\n{}x{}", " ".repeat(21), " ".repeat(3), " ".repeat(22)));
    }
}
