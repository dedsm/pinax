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

pub const MILESTONE_FORM: &str = "- [ ] YYYY-MM-DD — <text>";

struct Patterns {
    section: Regex,
    end: Regex,
    checkbox: Regex,
    dated: Regex,
    datelike: Regex,
}

macro_rules! section {
    () => {
        "Milestones"
    };
}
pub(crate) use section;

pub const SECTION: &str = section!();

static PATTERNS: LazyLock<Patterns> = LazyLock::new(|| {
    let re = |p: &str| Regex::new(p).expect("a valid pattern");
    Patterns {
        section: re(&format!(r"^##\s+{SECTION}\s*$")),
        end: re(r"^#{1,2}\s"),
        checkbox: re(r"^\s*[-*]\s+\[([ xX])\]\s*(.*)$"),
        dated: re(r"^(\d{4}-\d{2}-\d{2}) — (\S.*)$"),
        datelike: re(r"^(?:\d{4}[-/.]\d{1,2}[-/.]\d{1,2}|\d{1,2}[-/.]\d{1,2}[-/.]\d{4})(?:\D|$)"),
    }
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Milestone {
    pub line: usize,
    pub ticked: bool,
    pub text: String,
    pub dated: Option<Date>,
    pub near: Option<String>,
}

pub fn dated(words: &str) -> Option<(Date, &str)> {
    let found = PATTERNS.dated.captures(words)?;
    Some((found.get(1)?.as_str().parse().ok()?, found.get(2)?.as_str()))
}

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
        let rest = p.checkbox.captures(raw).unwrap_or(checkbox).get(2).map_or("", |m| m.as_str());
        let rest = py::rstrip(rest);
        let (dated, words) = dated(rest).map_or((None, rest), |(date, words)| (Some(date), words));
        let near = (dated.is_none() && p.datelike.is_match(rest)).then(|| py::strip(raw).to_owned());
        let text = py::strip(words).to_owned();
        found.push(Milestone { line: n + 1, ticked: !py::strip(tick).is_empty(), text, dated, near });
    }
    found
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NearMiss {
    pub line: usize,
    pub text: String,
}

impl NearMiss {
    pub fn finding(&self, path: &RelPath, severity: Severity) -> Finding {
        let why = format!(
            "milestone line not understood: {} — a dated milestone reads `{MILESTONE_FORM}`: a real date, an em dash, \
             then the text (or drop the date)",
            py::repr(&self.text)
        );
        Finding::error(rules::MILESTONE_FORM, path, why).as_severity(severity).at_line(self.line)
    }
}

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
                    text: "ship it".to_owned(),
                    dated: Some(date("2026-12-12")),
                    near: None
                },
                Milestone {
                    line: 4,
                    ticked: true,
                    text: "kick off".to_owned(),
                    dated: Some(date("2026-12-01")),
                    near: None
                },
                Milestone { line: 5, ticked: false, text: "plan".to_owned(), dated: None, near: None },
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
