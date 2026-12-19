//! Milestones (brain.py 6689–6800, `_milestone_scan` and `_milestone_findings`): the checkbox lines under a page's
//! `## Milestones` heading, to the next `#` or `##` heading (a `###` subsection stays inside). A dated one reads
//! `- [ ] YYYY-MM-DD — <text>`: a real date, an em dash, then the text. A line that starts like a date (year first or
//! last, any separator) but is not one would be passed over by every date reader in silence, so a check reports it on
//! a work page (a goal, an initiative, a project or an area).
//!
//! The page is read in two of its texts (`texts::PageTexts`, which the Links context's blanking module builds: generated
//! regions and verbatim spans are its facts), each line kept: its text with its generated regions blanked, for a
//! line's words, and that text with its verbatim spans blanked too, as the lints read it, for where the milestones
//! are. So an example in a code fence or a comment, and the CLI's own text in a generated region, is no milestone; a
//! line's number is its number in the file. A near miss comes back as a value (`NearMiss`), as the state lint hands
//! back its readings: how much it weighs is the caller's (the commit gate refuses one a commit adds, D-009).

use std::sync::LazyLock;

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::date::Date;
use pinax_kernel::finding::{Finding, Severity};
use pinax_kernel::relpath::RelPath;
use regex::Regex;

use crate::page::Page;
use crate::py;
use crate::rules;
use crate::texts::PageTexts;

/// The form a dated milestone takes.
pub const MILESTONE_FORM: &str = "- [ ] YYYY-MM-DD — <text>";

/// The patterns a scan reads with, compiled once.
struct Patterns {
    /// The section's heading.
    section: Regex,
    /// A heading that ends it.
    end: Regex,
    /// A checkbox line: its tick and what follows it.
    checkbox: Regex,
    /// A well-formed dated milestone: its date and its text.
    dated: Regex,
    /// What starts like a date: year first or year last, any separator, no digit after it (brain's `(?!\d)`, which
    /// the regex crate does not have: a match is followed by a non-digit or nothing, which is the same test).
    datelike: Regex,
}

static PATTERNS: LazyLock<Patterns> = LazyLock::new(|| {
    let re = |p: &str| Regex::new(p).expect("a valid pattern");
    Patterns {
        section: re(r"^##\s+Milestones\s*$"),
        end: re(r"^#{1,2}\s"),
        checkbox: re(r"^\s*[-*]\s+\[([ xX])\]\s*(.*)$"),
        dated: re(r"^(\d{4}-\d{2}-\d{2}) — (\S.*)$"),
        datelike: re(r"^(?:\d{4}[-/.]\d{1,2}[-/.]\d{1,2}|\d{1,2}[-/.]\d{1,2}[-/.]\d{4})(?:\D|$)"),
    }
});

/// A checkbox line under `## Milestones`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Milestone {
    /// Its line in the text, from 1.
    pub line: usize,
    /// Whether it is ticked.
    pub ticked: bool,
    /// Its date and its text, when it is a well-formed dated milestone.
    pub dated: Option<(Date, String)>,
    /// The line as written, stripped, when it starts like a date but is not a well-formed dated milestone.
    pub near: Option<String>,
}

/// Every checkbox line under `## Milestones` in a whole page, or a body, whose texts are `texts`, in line order.
pub fn scan(texts: &PageTexts) -> Vec<Milestone> {
    let (text, lintable) = (texts.blanked(), texts.lintable());
    let p = &*PATTERNS;
    let mut found = Vec::new();
    let mut inside = false;
    for (n, (raw, line)) in text.split('\n').zip(lintable.split('\n')).enumerate() {
        if p.section.is_match(line) {
            inside = true;
            continue;
        }
        if p.end.is_match(line) {
            inside = false;
            continue;
        }
        let Some(checkbox) = inside.then(|| p.checkbox.captures(line)).flatten() else { continue };
        let tick = checkbox.get(1).map_or("", |m| m.as_str());
        // What follows the tick, as written: an inline code span in it is blanked in `line` alone.
        let rest = p.checkbox.captures(raw).unwrap_or(checkbox).get(2).map_or("", |m| m.as_str());
        let rest = py::rstrip(rest);
        let dated = p.dated.captures(rest).and_then(|c| {
            let date = c.get(1)?.as_str().parse::<Date>().ok()?;
            Some((date, py::strip(c.get(2)?.as_str()).to_owned()))
        });
        let near = (dated.is_none() && p.datelike.is_match(rest)).then(|| py::strip(raw).to_owned());
        found.push(Milestone { line: n + 1, ticked: !py::strip(tick).is_empty(), dated, near });
    }
    found
}

/// A milestone line that starts like a date but is not a well-formed dated milestone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NearMiss {
    /// Its line in the page's text, from 1.
    pub line: usize,
    /// The line as written, stripped.
    pub text: String,
}

impl NearMiss {
    /// The finding of this near miss on the page at `path`, of `severity`.
    pub fn finding(&self, path: &RelPath, severity: Severity) -> Finding {
        let why = format!(
            "milestone line not understood: {} — a dated milestone reads `{MILESTONE_FORM}`: a real date, an em dash, \
             then the text (or drop the date)",
            py::repr(&self.text)
        );
        Finding::error(rules::MILESTONE_FORM, path, why).as_severity(severity).at_line(self.line)
    }
}

/// The near misses of the page with frontmatter `page` whose texts are `texts`: each milestone line that starts like
/// a date but is not a well-formed dated milestone, when the page holds work (a goal, an initiative, a project or an
/// area); none on any other page.
pub fn near_misses(page: &Page, texts: &PageTexts) -> Vec<NearMiss> {
    let works = page.text("kind").is_some_and(|k| WORK_KINDS.contains(&k));
    if !works {
        return Vec::new();
    }
    scan(texts).into_iter().filter_map(|m| Some(NearMiss { line: m.line, text: m.near? })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts of a page written `raw` and read as `lintable`, with no generated region.
    fn texts(raw: &str, lintable: &str) -> PageTexts {
        PageTexts::new(raw.to_owned(), raw.to_owned(), lintable.to_owned())
    }

    fn scanned(text: &str) -> Vec<Milestone> {
        scan(&texts(text, text))
    }

    #[test]
    fn a_dated_milestone_has_its_date_and_text() {
        let found = scanned("## Milestones\n\n- [ ] 2026-12-12 — ship it \n* [X] 2026-12-01 — kick off\n- [ ] plan\n");
        let date = |d: &str| d.parse::<Date>().expect("a date");
        assert_eq!(
            found,
            [
                Milestone {
                    line: 3,
                    ticked: false,
                    dated: Some((date("2026-12-12"), "ship it".to_owned())),
                    near: None
                },
                Milestone {
                    line: 4,
                    ticked: true,
                    dated: Some((date("2026-12-01"), "kick off".to_owned())),
                    near: None
                },
                Milestone { line: 5, ticked: false, dated: None, near: None },
            ]
        );
    }

    #[test]
    fn a_date_followed_by_a_digit_is_not_datelike() {
        for (rest, like) in [("2026-12-301 x", false), ("2026-12-3 x", true), ("1/2/2026", true), ("1/2/20261", false)]
        {
            assert_eq!(PATTERNS.datelike.is_match(rest), like, "{rest}");
        }
    }

    #[test]
    fn the_lintable_text_finds_the_box_and_the_raw_text_gives_its_words() {
        let raw = "## Milestones\n- [ ] 2026-1-2 — `x`\n";
        let lintable = "## Milestones\n- [ ] 2026-1-2 —    \n";
        assert_eq!(scan(&texts(raw, lintable))[0].near.as_deref(), Some("- [ ] 2026-1-2 — `x`"));
        assert_eq!(scan(&texts(raw, "## Milestones\n                    \n")), []);
    }
}
