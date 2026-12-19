//! The state lint (brain.py 1946–2210, `_state_lint` and `_state_lint_page`): a page's body restating what a tracker
//! holds, which rots the day the tracker moves on. It catches tokens, not claims: an issue key within 60 characters of
//! a tracker status, a PR number within 40 of a PR state (either order), a tally of issues by state, a progress ratio,
//! a project's tracker status.
//!
//! Only the body is read, line by line, from the page's texts (`texts::PageTexts`, which the Links context's blanking
//! module builds: its verbatim spans and generated regions blanked, each line kept), so a line's number is its number
//! in the file. The sections where naming a status is the point (Decisions, Drift, Tracker, Execution log,
//! Wins: a `## ` heading's name before a dashed subtitle or a parenthesis), a line holding `~~` (a struck
//! supersession) and a line marked `<!-- state-ok -->` (a genuine citation) are not read. How much a reading weighs is
//! the caller's: the working tree's check warns, the commit gate refuses what a commit adds.

use std::sync::LazyLock;

use pinax_kernel::finding::{Finding, Severity};
use pinax_kernel::relpath::RelPath;
use regex::Regex;
use strum::{EnumIter, IntoEnumIterator, IntoStaticStr};

use crate::py;
use crate::rules;
use crate::texts::PageTexts;

/// A tracker's status word.
const STATUS: &str = r"\b(?:Backlog|In Progress|In Review|Done|Canceled|Cancelled|Planned|Completed|Todo|Triage)\b";

/// The sections where naming a status is the point, by their folded names.
const EXEMPT_SECTIONS: [&str; 5] = ["decisions", "drift", "tracker", "execution log", "wins"];

/// What strikes a superseded line through.
const STRIKETHROUGH: &str = "~~";

/// The mark of a genuine citation the rules would misread.
pub const ESCAPE: &str = "<!-- state-ok -->";

/// A rule of the state lint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter, IntoStaticStr)]
#[strum(serialize_all = "kebab-case")]
pub enum StateRule {
    /// An issue key next to a tracker status.
    KeyNearStatus,
    /// A PR number next to a PR state.
    PrLedger,
    /// A count of issues by state.
    IssueTally,
    /// A progress ratio.
    Ratio,
    /// A project's tracker status.
    ProjectStatus,
}

impl StateRule {
    /// Its name, as a finding prints it.
    pub fn name(self) -> &'static str {
        self.into()
    }

    /// What a reading of it is.
    pub fn why(self) -> &'static str {
        match self {
            StateRule::KeyNearStatus => "an issue key next to a tracker status",
            StateRule::PrLedger => "a PR number next to a PR state",
            StateRule::IssueTally => "a count of issues by state",
            StateRule::Ratio => "a progress ratio",
            StateRule::ProjectStatus => "a project's tracker status",
        }
    }

    /// What it matches, compiled once.
    fn pattern(self) -> &'static Pattern {
        static PATTERNS: LazyLock<Vec<Pattern>> = LazyLock::new(|| {
            let re = |p: &str| Regex::new(p).expect("a valid pattern");
            StateRule::iter()
                .map(|rule| match rule {
                    StateRule::KeyNearStatus => Pattern::Near(re(r"\b[A-Z]{2,5}-\d{1,5}\b"), re(STATUS), 60),
                    StateRule::PrLedger => Pattern::Near(
                        re(r"(?:^|\s)#\d{1,5}\b"),
                        re(r"\b(?:merged|closed|approved|open|reopened|conflicting|draft)\b"),
                        40,
                    ),
                    StateRule::IssueTally => Pattern::One(re(
                        r"(?i)\b\d+\s+(?:done|in progress|backlog|of\s+\d+\s+(?:stories|issues|PRs))\b",
                    )),
                    StateRule::Ratio => Pattern::One(re(r"(?i)\b\d+\s*(?:of|/)\s*\d+\s+(?:stories|issues|PRs|done)\b")),
                    StateRule::ProjectStatus => Pattern::One(re(&format!(r"(?i)\(?status\s+\*{{0,2}}{STATUS}"))),
                })
                .collect()
        });
        &PATTERNS[self as usize]
    }

    /// Its evidence on `line`, when the line breaks it.
    fn evidence(self, line: &str) -> Option<String> {
        let (left, right, gap) = match self.pattern() {
            Pattern::One(one) => return one.find(line).map(|m| py::strip(m.as_str()).to_owned()),
            Pattern::Near(left, right, gap) => (left, right, gap),
        };
        // Python measures the gap in characters.
        let at = |byte: usize| line[..byte].chars().count();
        left.find_iter(line).find_map(|a| {
            right.find_iter(line).find_map(|b| {
                let (a_start, a_end, b_start, b_end) = (at(a.start()), at(a.end()), at(b.start()), at(b.end()));
                let apart = a_start.max(b_start).saturating_sub(a_end.min(b_end));
                ((a.start(), a.end()) != (b.start(), b.end()) && apart <= *gap)
                    .then(|| format!("{} … {}", py::strip(a.as_str()), py::strip(b.as_str())))
            })
        })
    }
}

/// What a rule matches on a line: one pattern, or two (either first) at most so many characters apart.
enum Pattern {
    One(Regex),
    Near(Regex, Regex, usize),
}

/// A line of a page that reads like a tracker's standings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Its line in the page's text, from 1.
    pub line: usize,
    /// The rule it breaks.
    pub rule: StateRule,
    /// What the rule matched.
    pub evidence: String,
}

impl Reading {
    /// The finding of this reading on the page at `path`, of `severity`.
    pub fn finding(&self, path: &RelPath, severity: Severity) -> Finding {
        let message = format!(
            "state reading [{}] — {}: {}. The tracker holds the standings; this page holds the design. Cite the id \
             without the status, move it under `## Tracker`, or mark a genuine citation with {ESCAPE}",
            self.rule.name(),
            self.rule.why(),
            py::repr(&self.evidence)
        );
        Finding::error(rules::STATE_READING, path, message).as_severity(severity).at_line(self.line)
    }
}

/// The comparable name of a section heading: what comes before a dashed subtitle or a parenthesis, folded.
fn section_name(heading: &str) -> String {
    static SUBTITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+[—–-]\s+|\s*\(").expect("a valid pattern"));
    let name = SUBTITLE.split(heading).next().unwrap_or_default();
    py::strip(name).to_lowercase()
}

/// The section heading `line` is, `## ` and not deeper, by its name.
fn heading(line: &str) -> Option<&str> {
    static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^##\s+(.*?)\s*$").expect("a valid pattern"));
    if line.starts_with("###") {
        return None;
    }
    HEADING.captures(line).and_then(|c| c.get(1)).map(|m| m.as_str())
}

/// The first line of the body of `text`, a whole page: the line after the frontmatter's closing `---`, or 1.
fn body_start(text: &str) -> usize {
    if !text.starts_with("---\n") {
        return 1;
    }
    match text.get(3..).and_then(|rest| rest.find("\n---")) {
        Some(end) => text[..3 + end + 4].matches('\n').count() + 2,
        None => 1,
    }
}

/// Every state reading in the body of a whole page whose texts are `texts`, in line order and, on a line, in the
/// rules' order: a rule matches the text as the lints read it, and the text as written holds a line's marks.
pub fn readings(texts: &PageTexts) -> Vec<Reading> {
    let (text, lintable) = (texts.raw(), texts.lintable());
    let start = body_start(text);
    let mut found = Vec::new();
    let mut section = String::new();
    for (n, (raw, line)) in text.split('\n').zip(lintable.split('\n')).enumerate() {
        let n = n + 1;
        if let Some(name) = heading(line) {
            section = section_name(name);
            continue;
        }
        if n < start
            || EXEMPT_SECTIONS.contains(&section.as_str())
            || raw.contains(STRIKETHROUGH)
            || raw.contains(ESCAPE)
        {
            continue;
        }
        found.extend(
            StateRule::iter()
                .filter_map(|rule| rule.evidence(line).map(|evidence| Reading { line: n, rule, evidence })),
        );
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts of a page written `raw` and read as `lintable`, with no generated region.
    fn texts(raw: &str, lintable: &str) -> PageTexts {
        PageTexts::new(raw.to_owned(), raw.to_owned(), lintable.to_owned())
    }

    fn rules(text: &str) -> Vec<(usize, &'static str)> {
        readings(&texts(text, text)).into_iter().map(|r| (r.line, r.rule.name())).collect()
    }

    #[test]
    fn the_body_starts_after_the_frontmatter() {
        assert_eq!(body_start("---\na: 1\n---\nbody"), 4);
        assert_eq!(body_start("no frontmatter"), 1);
        assert_eq!(body_start("---\nnever closed\n"), 1);
        assert_eq!(rules("---\nnext: STO-1 Done\n---\nSTO-2 is Done\n"), [(4, "key-near-status")]);
    }

    #[test]
    fn a_section_is_named_before_its_subtitle() {
        assert_eq!(section_name("Status — production-capable (verified 2026-08-17)"), "status");
        assert_eq!(section_name("Execution log (2026)"), "execution log");
        assert_eq!(section_name("Tracker - ids"), "tracker");
        assert_eq!(section_name("Well-known"), "well-known");
        assert_eq!(heading("### Deeper"), None);
        assert_eq!(heading("##  Wins  "), Some("Wins"));
    }

    #[test]
    fn a_pair_s_evidence_names_the_left_first() {
        assert_eq!(StateRule::KeyNearStatus.evidence("Done: STO-4"), Some("STO-4 … Done".to_owned()));
        assert_eq!(StateRule::PrLedger.evidence("closed #9"), Some("#9 … closed".to_owned()));
        assert_eq!(StateRule::ProjectStatus.evidence("STATUS done"), Some("STATUS done".to_owned()));
    }

    #[test]
    fn the_lintable_text_decides_what_is_read_and_the_raw_text_what_is_marked() {
        let raw = "PR #1 merged <!-- x -->\nPR #2 merged <!-- state-ok -->\n";
        let lintable = "PR #1 merged           \nPR #2 merged                  \n";
        let found: Vec<usize> = readings(&texts(raw, lintable)).into_iter().map(|r| r.line).collect();
        assert_eq!(found, [1]);
    }

    #[test]
    fn a_reading_s_finding_quotes_its_evidence_as_python_does() {
        let path = RelPath::new("projects/p.md").expect("a path");
        let reading = Reading { line: 3, rule: StateRule::Ratio, evidence: "it's 1/2 done".to_owned() };
        let finding = reading.finding(&path, Severity::Warning);
        assert!(!finding.is_error());
        assert!(
            finding
                .to_string()
                .starts_with("projects/p.md:3: state reading [ratio] — a progress ratio: \"it's 1/2 done\". ")
        );
    }
}
