use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::ops::Range;
use std::sync::LazyLock;

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::date::Date;
use pinax_kernel::derived::first_free;
use pinax_kernel::difflib::changes;
use pinax_kernel::finding::{Finding, Severity};
use pinax_kernel::relpath::RelPath;
use regex::Regex;

use crate::frontmatter::parse;
use crate::new::DECISIONS;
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
    coded: Regex,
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
        coded: re(r"(?m)^([ \t]*[-*][ \t]+\[[ xX]\].*)[ \t]\^(m[0-9a-z]{4})[ \t]*(\r?)$"),
    }
});

const LENGTH: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Code(String);

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "^{}", self.0)
    }
}

impl Code {
    pub fn is_named(&self, named: &str) -> bool {
        named.strip_prefix('^').unwrap_or(named) == self.0
    }

    pub(crate) fn made(of: &Milestone, taken: &BTreeSet<Code>) -> Code {
        let date = of.dated.map(|date| date.to_string()).unwrap_or_default();
        let of = format!("pinax.milestone/1\0{date}\0{}", of.text);
        let code = |id: &str| Code(format!("m{id}"));
        code(&first_free(&of, LENGTH, |id| taken.contains(&code(id))))
    }
}

pub fn uncoded(text: &str) -> Cow<'_, str> {
    if text.contains("^m") { PATTERNS.coded.replace_all(text, "$1$3") } else { Cow::Borrowed(text) }
}

pub(crate) fn coded_as(line: &str, code: &Code) -> String {
    let bare = uncoded(line);
    let (words, end) = bare.strip_suffix('\r').map_or((&*bare, ""), |words| (words, "\r"));
    format!("{words} {code}{end}")
}

fn code_of(line: &str) -> Option<Code> {
    Some(Code(PATTERNS.coded.captures(line)?.get(2)?.as_str().to_owned()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Milestone {
    pub line: usize,
    pub ticked: bool,
    pub text: String,
    pub dated: Option<Date>,
    pub near: Option<String>,
    pub code: Option<Code>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub nth: usize,
    pub text: String,
    pub on: Option<Date>,
    pub reached: bool,
}

impl Milestone {
    fn reads_as(&self, other: &Milestone) -> bool {
        self.text == other.text && self.dated == other.dated
    }
}

pub fn dated(words: &str) -> Option<(Date, &str)> {
    let found = PATTERNS.dated.captures(words)?;
    Some((found.get(1)?.as_str().parse().ok()?, found.get(2)?.as_str()))
}

pub(crate) fn sections(texts: &PageTexts) -> Vec<Range<usize>> {
    let p = &*PATTERNS;
    let mut found: Vec<Range<usize>> = Vec::new();
    let mut inside = false;
    for (at, line) in texts.lintable().split('\n').enumerate() {
        if p.section.is_match(line) {
            found.push(at..at + 1);
            inside = true;
        } else if p.end.is_match(line) {
            inside = false;
        } else if inside && let Some(section) = found.last_mut() {
            section.end = at + 1;
        }
    }
    found
}

static DECIDED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^##\s+{DECISIONS}\s*$")).expect("a valid pattern"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionPlace {
    At(usize),
    Before(usize),
    Last,
}

pub fn section_place(texts: &PageTexts) -> SectionPlace {
    if let Some(section) = sections(texts).first() {
        return SectionPlace::At(section.start + 1);
    }
    let decided = texts.lintable().split('\n').position(|line| DECIDED.is_match(line));
    decided.map_or(SectionPlace::Last, |at| SectionPlace::Before(at + 1))
}

pub fn scan(texts: &PageTexts) -> Vec<Milestone> {
    sections(texts).iter().flat_map(|section| scan_in(texts, section)).collect()
}

pub(crate) fn scan_in(texts: &PageTexts, section: &Range<usize>) -> Vec<Milestone> {
    let lines = texts.blanked().split('\n').zip(texts.lintable().split('\n')).enumerate();
    lines.skip(section.start).take(section.len()).filter_map(|(at, (raw, line))| milestone(at + 1, raw, line)).collect()
}

fn milestone(line: usize, raw: &str, lintable: &str) -> Option<Milestone> {
    let p = &*PATTERNS;
    let checkbox = p.checkbox.captures(lintable)?;
    let tick = checkbox.get(1).map_or("", |m| m.as_str());
    let (code, raw) = (code_of(raw), uncoded(raw));
    let rest = p.checkbox.captures(&raw).unwrap_or(checkbox).get(2).map_or("", |m| m.as_str());
    let rest = py::rstrip(rest);
    let (dated, words) = dated(rest).map_or((None, rest), |(date, words)| (Some(date), words));
    let near = (dated.is_none() && p.datelike.is_match(rest)).then(|| py::strip(&raw).to_owned());
    let text = py::strip(words).to_owned();
    Some(Milestone { line, ticked: !py::strip(tick).is_empty(), text, dated, near, code })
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

pub fn has_milestones(page: &Page) -> bool {
    page.text("kind").is_some_and(|k| WORK_KINDS.contains(&k))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coded {
    pub text: String,
    pub given: Vec<usize>,
}

impl Coded {
    pub fn onto(&self, was: &str, file: &str) -> String {
        let (old, mut new): (Vec<&str>, Vec<&str>) = (was.split('\n').collect(), file.split('\n').collect());
        let (coded, changed) = (self.text.split('\n').collect::<Vec<_>>(), changes(&old, &new));
        for given in &self.given {
            let at = given - 1;
            let before = changed.iter().take_while(|(old, _)| old.start <= at).last();
            let stands = match before {
                Some((old, _)) if old.contains(&at) => None,
                Some((old, new)) => Some(new.end + (at - old.end)),
                None => Some(at),
            };
            if let Some(stands) = stands {
                new[stands] = coded[at];
            }
        }
        new.join("\n")
    }
}

// D-101
pub fn coded<E>(texts: &PageTexts, committed: impl FnOnce() -> Result<Vec<PageTexts>, E>) -> Result<Option<Coded>, E> {
    if !parse(texts.raw()).is_some_and(|page| has_milestones(&page)) {
        return Ok(None);
    }
    let found = scan(texts);
    let mut kept: BTreeSet<Code> = found.iter().filter_map(|of| of.code.clone()).collect();
    let holds = |code: &Code| found.iter().filter(|of| of.code.as_ref() == Some(code)).collect::<Vec<_>>();
    let repeated: Vec<&Code> = kept.iter().filter(|code| holds(code).len() > 1).collect();
    let was = if repeated.is_empty() { Vec::new() } else { committed()? };
    let was: Vec<Milestone> = was.iter().flat_map(scan).collect();
    let mut copies = BTreeSet::new();
    for code in repeated {
        let of_the_code = holds(code);
        let was = was.iter().find(|was| was.code.as_ref() == Some(code));
        let keeps = was.and_then(|was| of_the_code.iter().position(|of| of.reads_as(was))).unwrap_or_default();
        copies.extend(of_the_code.iter().enumerate().filter(|(at, _)| *at != keeps).map(|(_, of)| of.line));
    }
    let mut lines: Vec<Cow<'_, str>> = texts.raw().split('\n').map(Cow::Borrowed).collect();
    let mut given = Vec::new();
    for of in found.iter().filter(|of| of.code.is_none() || copies.contains(&of.line)) {
        let code = Code::made(of, &kept);
        let line = &mut lines[of.line - 1];
        *line = Cow::Owned(coded_as(line, &code));
        kept.insert(code);
        given.push(of.line);
    }
    Ok((!given.is_empty()).then(|| Coded { text: lines.join("\n"), given }))
}

pub fn near_misses(page: &Page, texts: &PageTexts) -> Vec<NearMiss> {
    if !has_milestones(page) {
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
                    near: None,
                    code: None
                },
                Milestone {
                    line: 4,
                    ticked: true,
                    text: "kick off".to_owned(),
                    dated: Some(date("2026-12-01")),
                    near: None,
                    code: None
                },
                Milestone { line: 5, ticked: false, text: "plan".to_owned(), dated: None, near: None, code: None },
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

    const PAGE: &str = "---\ntitle: P\nkind: project\n---\n\n## Milestones\n\n";

    fn given(text: &str, committed: Option<&str>) -> Option<Coded> {
        coded(&texts(text, text), || Ok::<_, ()>(committed.map(|text| texts(text, text)).into_iter().collect()))
            .expect("read")
    }

    #[test]
    fn a_code_ends_the_line_and_is_no_part_of_its_words() {
        for (line, words, code) in [
            ("- [ ] 2026-12-12 — ship it ^m7k2f", "ship it", Some("^m7k2f")),
            ("- [x] 2026-12-12 — ship it ^m7k2f  ", "ship it", Some("^m7k2f")),
            ("- [ ] ^m7k2f", "", Some("^m7k2f")),
            ("- [ ] ship it ^maaaa ^mbbbb", "ship it ^maaaa", Some("^mbbbb")),
            ("- [ ] ship^m7k2f", "ship^m7k2f", None),
            ("- [ ] ship ^M7K2F", "ship ^M7K2F", None),
            ("- [ ] ship ^m7k2f it", "ship ^m7k2f it", None),
        ] {
            let found = &scanned(&format!("## Milestones\n{line}\n"))[0];
            assert_eq!((found.text.as_str(), found.code.as_ref().map(ToString::to_string).as_deref()), (words, code));
        }
        assert_eq!(
            scanned("## Milestones\n- [ ] 2026-1-2 — x ^m7k2f\n")[0].near.as_deref(),
            Some("- [ ] 2026-1-2 — x")
        );
    }

    #[test]
    fn a_text_without_the_codes_it_was_given_is_the_text_it_was() {
        for body in ["- [ ] a\n", "- [ ] a  \n* [x] 2026-1-2 — b\r\n  - [ ] c", "- [ ]\n- [ ] a ^x\n", "- [ ] a\t\n"]
        {
            let text = format!("{PAGE}{body}");
            let coded = given(&text, None).expect("given codes");
            assert_eq!(uncoded(&coded.text), text);
            assert!(scan(&texts(&coded.text, &coded.text)).iter().all(|of| of.code.is_some()), "{}", coded.text);
            assert_eq!(given(&coded.text, None), None, "once");
        }
    }

    #[test]
    fn a_code_that_is_taken_is_made_again() {
        let one = given(&format!("{PAGE}- [ ] a\n"), None).expect("given");
        let two = given(&format!("{}- [ ] a\n", one.text), None).expect("given");
        assert!(two.text.starts_with(&one.text) && two.given == [9], "{}", two.text);
        let codes: BTreeSet<Option<Code>> = scan(&texts(&two.text, &two.text)).into_iter().map(|of| of.code).collect();
        assert_eq!(codes.len(), 2);
    }

    #[test]
    fn what_was_committed_is_asked_for_only_when_a_code_is_there_twice() {
        let text = format!("{PAGE}- [ ] a ^maaaa\n- [ ] b\n");
        let coded = coded(&texts(&text, &text), || Err("asked")).expect("not asked").expect("given");
        assert_eq!(coded.given, [9]);
        let twice = format!("{PAGE}- [ ] b ^maaaa\n- [ ] a ^maaaa\n");
        let was = format!("{PAGE}- [x] a ^maaaa\n");
        assert_eq!(given(&twice, Some(&was)).expect("given").given, [8]);
        assert_eq!(given(&twice, None).expect("given").given, [9]);
    }

    #[test]
    fn a_page_of_no_work_is_given_none() {
        assert_eq!(given(&format!("{}- [ ] a\n", PAGE.replace("project", "resource")), None), None);
        assert_eq!(given("## Milestones\n- [ ] a\n", None), None);
    }

    #[test]
    fn a_line_changed_since_keeps_its_own_words_and_the_others_have_their_codes() {
        let was = format!("{PAGE}- [ ] a\n- [ ] b\n- [ ] c\n");
        let coded = given(&was, None).expect("given");
        let (words, code) = (|n: usize| coded.text.split('\n').nth(n).expect("a line"), &coded.text);
        for (file, want) in [
            (was.clone(), code.clone()),
            (format!("{was}more\n"), format!("{code}more\n")),
            (was.replace("title: P\n", "title: P\nnext: x\n"), code.replace("title: P\n", "title: P\nnext: x\n")),
            (was.replace("- [ ] b", "- [ ] b2"), code.replace(words(8), "- [ ] b2")),
            (was.replace("- [ ] b\n", ""), code.replace(&format!("{}\n", words(8)), "")),
            ("theirs\n".to_owned(), "theirs\n".to_owned()),
        ] {
            assert_eq!(coded.onto(&was, &file), want, "{file}");
        }
    }
}
