use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

static REGION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<!-- BEGIN generated:[^\n]*?-->.*?<!-- END generated -->").expect("a valid pattern")
});

pub const BEGIN: &str = "<!-- BEGIN generated: run `pinax reindex` — hand edits here are overwritten -->";

pub const END: &str = "<!-- END generated -->";

pub fn rewrite(text: &str, body: &str) -> String {
    let region = format!("{BEGIN}\n\n{body}\n\n{END}");
    let body_of = |at: usize| at + BEGIN.len();
    let whole =
        text.find(BEGIN).and_then(|at| text[body_of(at)..].find(END).map(|end| (at, body_of(at) + end + END.len())));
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

pub fn spans(text: &str) -> Vec<Range<usize>> {
    REGION.find_iter(text).map(|region| region.range()).collect()
}

pub fn left_out(text: &str) -> String {
    REGION.replace_all(text, "").into_owned()
}

pub fn blank(text: &str) -> String {
    REGION
        .replace_all(text, |c: &regex::Captures<'_>| c[0].chars().filter(|&ch| ch == '\n').collect::<String>())
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_keeps_its_newlines_alone() {
        let text = "intro\n<!-- BEGIN generated: x -->\nPR #12 merged\n<!-- END generated -->\nPR #13 merged\n";
        assert_eq!(blank(text), "intro\n\n\n\nPR #13 merged\n");
        assert_eq!(blank("<!-- BEGIN generated: a -->x<!-- END generated --> y"), " y");
        assert_eq!(left_out(text), "intro\n\nPR #13 merged\n", "and none when it is left out");
    }

    #[test]
    fn the_region_is_rewritten_between_the_first_opening_marker_and_the_end_after_it() {
        let region = format!("{BEGIN}\n\nnew\n\n{END}");
        assert_eq!(rewrite(&format!("a\n\n\n{BEGIN}\nold\n{END}\n\n\nb\n"), "new"), format!("a\n\n{region}\n\nb\n"));
        assert_eq!(rewrite(&format!("a\n{BEGIN}\nold\n{END}\n \n"), "new"), format!("a\n\n{region}\n"));
        let both = format!("{BEGIN}\nx\n{END}\n{BEGIN}\ny\n{END}");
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
    }
}
