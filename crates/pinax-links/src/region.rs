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

/// The marker that opens the region `pinax reindex` writes in index.md (brain's `GEN_BEGIN`, renamed).
pub const BEGIN: &str = "<!-- BEGIN generated: run `pinax reindex` — hand edits here are overwritten -->";

/// The marker brain wrote where `BEGIN` goes: recognised as the region's opening, and rewritten as `BEGIN`.
pub const BRAIN_BEGIN: &str = "<!-- BEGIN generated: run `brain reindex` — hand edits here are overwritten -->";

/// The marker that closes a generated region (brain's `GEN_END`).
pub const END: &str = "<!-- END generated -->";

/// `text` with the region `BEGIN` (or `BRAIN_BEGIN`) opens holding `body`, between `BEGIN` and `END`, each a blank
/// line apart (brain's `_reindex_render`, 3571–3585). Everything before the opening marker and after the `END` that
/// closes it is kept, the blank lines around the region made one; a text without a whole region (no opening marker,
/// or none closed after it) keeps all it has and gets the region at its end.
///
/// The region closes at the first `END` after its opening marker, where brain took the text's first `END`: another
/// generated region written before the index's would have duplicated the index's region at every run.
pub fn rewrite(text: &str, body: &str) -> String {
    let region = format!("{BEGIN}\n\n{body}\n\n{END}");
    let opened = [BEGIN, BRAIN_BEGIN].into_iter().filter_map(|m| text.find(m).map(|at| (at, m.len()))).min();
    let whole = opened.and_then(|(at, len)| text[at + len..].find(END).map(|end| (at, at + len + end + END.len())));
    match whole {
        Some((start, end)) => {
            let before = text[..start].trim_end_matches('\n');
            let after = text[end..].trim_start_matches('\n');
            if after.trim().is_empty() {
                format!("{before}\n\n{region}\n")
            } else {
                format!("{before}\n\n{region}\n\n{after}")
            }
        }
        None => format!("{}\n\n{region}\n", text.trim_end_matches('\n')),
    }
}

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
    fn the_region_is_rewritten_between_the_first_opening_marker_and_the_end_after_it() {
        let region = format!("{BEGIN}\n\nnew\n\n{END}");
        assert_eq!(rewrite(&format!("a\n\n\n{BEGIN}\nold\n{END}\n\n\nb\n"), "new"), format!("a\n\n{region}\n\nb\n"));
        assert_eq!(rewrite(&format!("a\n{BRAIN_BEGIN}\nold\n{END}\n \n"), "new"), format!("a\n\n{region}\n"));
        let both = format!("{BRAIN_BEGIN}\nx\n{END}\n{BEGIN}\ny\n{END}");
        assert_eq!(rewrite(&both, "new"), format!("\n\n{region}\n\n{BEGIN}\ny\n{END}"), "the first marker opens it");
        let early = format!("a\n{END}\n{BEGIN}\nold\n{END}\nb");
        assert_eq!(rewrite(&early, "new"), format!("a\n{END}\n\n{region}\n\nb"), "an END before it closes nothing");
    }

    #[test]
    fn a_text_without_a_whole_region_keeps_everything_and_gets_one_at_its_end() {
        let region = format!("{BEGIN}\n\nnew\n\n{END}");
        assert_eq!(rewrite("a\n\n", "new"), format!("a\n\n{region}\n"));
        assert_eq!(rewrite(&format!("a\n{BEGIN}\nb"), "new"), format!("a\n{BEGIN}\nb\n\n{region}\n"));
        assert_eq!(rewrite(&format!("{END}\na"), "new"), format!("{END}\na\n\n{region}\n"));
        assert_eq!(rewrite("", "new"), format!("\n\n{region}\n"));
    }

    #[test]
    fn a_marker_that_spans_lines_opens_no_region() {
        let text = "<!-- BEGIN generated:\n-->x<!-- END generated -->";
        assert_eq!(blank(text), text);
        assert_eq!(authored(text), format!("{}\n{}x{}", " ".repeat(21), " ".repeat(3), " ".repeat(22)), "two comments");
    }
}
