//! Evidence pages and their lines (brain.py 5822–5851 the line's form and `_section_lines`, 5282–5290
//! `_subject_key`, 4216–4300 `cmd_new`'s evidence branch, 6196–6288 `_after_leading_comment`, `_evidence_page_for` and
//! `cmd_evidence`, 10795–10838 the lines `pinax.evidence/1` lists).
//!
//! An evidence page (tagged `evidence`) collects dated lines about one subject: you (no `subject`, or `me`) or a person
//! (`subject` a person page; then the page is sensitive, named by a neutral id). A line reads `- YYYY-MM-DD — <what
//! happened, impact>[ — [[page]]][ (from [[person]])]`, a real date and a text holding no `[[`; `pinax evidence`
//! prepends one under the page's `## Evidence` heading (after the section's opening comment), and a line once committed
//! is never taken back (`successors`, `rules`). The section is read as the lints read a page (Links' blanking): a line
//! in a comment, a code span or a generated region is none of its lines.
//!
//! Nothing here writes: what `evidence` writes comes back as a value, the page's path and its new text.

use std::sync::LazyLock;

use pinax_kernel::date::{Date, LocalDateTime};
use pinax_kernel::py::is_space;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_pages::fields::{coerce, field};
use pinax_pages::new::{NewError, Store};
use pinax_pages::page::{Page, Value, stem, strip};
use pinax_pages::resolve::{RefIndex, link_ref, ref_target, shared_stems};
use pinax_pages::schema::{Kind, ShapeTag, Status};
use pinax_pages::shapes::ShapeCreator;
use regex::Regex;

use crate::meet::with_body;
use crate::neutral::{derive, taken};
use crate::topics::{clean, heading_range};

/// The form an evidence line takes, as refusals and findings name it.
pub const FORM: &str = "- YYYY-MM-DD — <what happened, impact>[ — [[page]]][ (from [[person]])]";

/// The heading of the section the lines are under.
const SECTION: &str = "Evidence";

/// A line's date and what follows it.
static HEAD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^- (\d{4}-\d{2}-\d{2}) — (.*)$").expect("a valid pattern"));
/// The page a line points at, last but for its source.
static PAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" — \[\[([^\[\]\n]+)\]\]$").expect("a valid pattern"));
/// The person a line came from, last.
static FROM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r" \(from \[\[([^\[\]\n]+)\]\]\)$").expect("a valid pattern"));

/// One evidence line, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub date: Date,
    /// What happened, trimmed.
    pub text: String,
    /// The reference inside the page's link, when the line points at one.
    pub page: Option<String>,
    /// The reference inside the source's link, when the line names one.
    pub from: Option<String>,
}

/// The line `line` (its trailing whitespace aside), when it has the evidence form. brain matches it with one pattern
/// whose text is lazy and holds no `[[` (a lookahead the regex crate does not have); since the text holds no `[[` and
/// each optional part holds one, the parts are unambiguous, so each is taken off the end instead.
pub fn parse(line: &str) -> Option<Line> {
    let line = line.trim_end_matches(is_space);
    let head = HEAD.captures(line)?;
    let date: Date = head[1].parse().ok()?;
    let mut rest = head.get(2).map_or("", |m| m.as_str());
    let mut take = |pattern: &Regex| {
        let found = pattern.captures(rest)?;
        let inner = found[1].to_owned();
        rest = &rest[..found.get(0).map_or(rest.len(), |m| m.start())];
        Some(inner)
    };
    let from = take(&FROM);
    let page = take(&PAGE);
    let first = rest.chars().next()?;
    if is_space(first) || rest.contains("[[") || rest.contains('\n') {
        return None;
    }
    Some(Line { date, text: strip(rest).to_owned(), page, from })
}

/// The lines under `## Evidence` in `text` that say something, each with its number in `text` (from 1), as written;
/// none without the section.
pub fn section(text: &str) -> Vec<(usize, &str)> {
    let cleaned = clean(text);
    let clean: Vec<&str> = cleaned.split('\n').collect();
    let raw: Vec<&str> = text.split('\n').collect();
    let Some((start, end)) = heading_range(&clean, SECTION) else { return Vec::new() };
    (start + 1..end).filter(|&i| !strip(clean[i]).is_empty()).map(|i| (i + 1, raw[i])).collect()
}

/// The lines under `## Evidence` in `text`, as written.
pub fn lines_of(text: &str) -> Vec<String> {
    section(text).into_iter().map(|(_, l)| l.to_owned()).collect()
}

/// Whether `page` is an evidence page.
pub fn is_evidence(page: &Page) -> bool {
    ShapeTag::Evidence.on(page)
}

/// Who an evidence page is about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    /// You: no `subject`, an empty one, or `me`.
    Me,
    /// Someone: the path of the page `subject` names, else the reference as written when it names no single page.
    Person(String),
}

/// Who the evidence page `page` is about, `index` resolving its `subject`.
pub fn subject_key(page: &Page, index: &RefIndex<'_>) -> Subject {
    match page.get("subject") {
        Some(Value::Text(subject)) if !matches!(strip(subject), "" | "me") => Subject::Person(
            index.resolve(subject).map_or_else(|| ref_target(subject).to_owned(), |(path, _)| path.to_string()),
        ),
        _ => Subject::Me,
    }
}

/// The evidence pages of `pages` about `key`, by path.
pub fn pages_of<'a>(pages: &'a [(RelPath, Page)], index: &RefIndex<'_>, key: &Subject) -> Vec<&'a (RelPath, Page)> {
    let mut mine: Vec<&(RelPath, Page)> =
        pages.iter().filter(|(_, p)| is_evidence(p) && subject_key(p, index) == *key).collect();
    mine.sort_by(|a, b| a.0.cmp(&b.0));
    mine
}

/// Whether `page` is a person page.
fn is_person(page: &Page) -> bool {
    ShapeTag::Person.on(page)
}

/// A BadValue refusal saying `why`.
fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

// ------------------------------------------------------------------ new --evidence

/// The evidence flags of `new`, as given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flags<'a> {
    /// `--evidence`.
    pub evidence: bool,
    /// `--subject`: a person, or `me`.
    pub subject: Option<&'a str>,
    /// `--perf-review`, which takes `--subject` too (`perf::asked` judges it).
    pub perf_review: bool,
}

/// The evidence page `flags` ask `new <kind>` for, created at `at` (today `today`), or none when `--evidence` is not
/// given; refused, in brain's order, when it is asked of a kind but a resource, when `--subject` comes without it, and
/// when the subject is a value its field refuses.
pub fn asked(kind: Kind, flags: &Flags<'_>, at: LocalDateTime, today: Date) -> Result<Option<Evidence>, Refusal> {
    if flags.evidence && kind != Kind::Resource {
        return Err(bad("--evidence applies to `new resource`"));
    }
    if !flags.evidence {
        if flags.subject.is_some() && !flags.perf_review {
            return Err(bad("--subject applies to --perf-review and --evidence"));
        }
        return Ok(None);
    }
    let subject = strip(flags.subject.unwrap_or_default());
    let subject = match subject {
        "" | "me" => None,
        person => {
            let f = field("subject").unwrap_or_else(|| unreachable!("subject is a field of the registry"));
            Some(coerce(f, person, today)?)
        }
    };
    Ok(Some(Evidence { subject, at }))
}

/// An evidence page to create: about the person `subject` (coerced), or about you; and when it is created.
#[derive(Clone, Debug)]
pub struct Evidence {
    subject: Option<Value>,
    at: LocalDateTime,
}

impl ShapeCreator for Evidence {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Evidence
    }

    fn default_status(&self) -> Option<Status> {
        Some(Status::Active)
    }

    fn fields(&self, _store: &Store<'_>) -> Result<Vec<(&'static str, Value)>, NewError> {
        Ok(self.subject.iter().map(|s| ("subject", s.clone())).collect())
    }

    fn slug(&self, given: &str, store: &Store<'_>) -> Result<Option<String>, NewError> {
        if self.subject.is_none() {
            if given.is_empty() {
                return Err(
                    bad("--evidence for yourself needs a slug (a page about a person takes a neutral ID)").into()
                );
            }
            return Ok(None);
        }
        if !given.is_empty() {
            return Err(bad("a sensitive page gets a neutral ID: omit the slug").into());
        }
        Ok(Some(derive(ShapeTag::Evidence.name(), self.at, &taken(store.listed))))
    }

    fn title(&self) -> Option<&'static str> {
        self.subject.is_some().then_some("Evidence")
    }

    fn starts(&self) -> bool {
        false
    }
}

// ------------------------------------------------------------------ pinax evidence "<text>"

/// What `pinax evidence` is given: its words (a person first, perhaps), and `--page`, `--from` and `--date`.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub words: &'a [String],
    pub page: Option<&'a str>,
    pub from: Option<&'a str>,
    pub date: Option<&'a str>,
}

/// The refusal of an empty text.
fn needs_text() -> Refusal {
    Refusal::new(
        RefusalCode::MissingArgument,
        "evidence needs some text: pinax evidence [<person>] \"<what happened, impact>\"",
    )
}

/// The one evidence page of the subject `key` (`who` as a refusal names it) among `pages`, or why there is none.
fn page_for<'a>(
    pages: &'a [(RelPath, Page)],
    index: &RefIndex<'_>,
    key: &Subject,
    who: &str,
) -> Result<&'a (RelPath, Page), Refusal> {
    match pages_of(pages, index, key).as_slice() {
        [] if *key == Subject::Me => {
            Err(bad("no evidence page for you: create one — pinax new resource <slug> --evidence"))
        }
        [] => {
            Err(bad(format!("no evidence page for {who}: create one — pinax new resource --evidence --subject {who}")))
        }
        [one] => Ok(one),
        many => Err(bad(format!(
            "two evidence pages for the same subject: {}",
            many.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>().join(", ")
        ))),
    }
}

/// `pinax evidence [<person>] "<text>"` over `pages` (the store's pages with frontmatter; `listed`, every file git
/// sees), `resolve` resolving `--page` as every command resolves a page, today being `today`: the page written and its
/// new text, its line on top of its `## Evidence` section and `updated` today; refused, in brain's order, with
/// nothing written.
pub fn prepend(
    request: &Request<'_>,
    pages: &[(RelPath, Page)],
    listed: &[RelPath],
    resolve: &dyn Fn(&str) -> Result<RelPath, Refusal>,
    today: Date,
) -> Result<(RelPath, String), Refusal> {
    if request.words.is_empty() {
        return Err(needs_text());
    }
    let index = RefIndex::of(pages);
    let mut words = request.words;
    let mut subject = None;
    if words.len() >= 2
        && let Some(person) = index.resolve(&words[0]).filter(|(_, p)| is_person(p))
    {
        subject = Some(person);
        words = &words[1..];
    }
    let text = words.join(" ");
    let text = strip(&text);
    if text.is_empty() {
        return Err(needs_text());
    }
    if text.contains('\n') || text.contains("[[") {
        return Err(bad("the text is one line without [[links]] (point at a page with --page, a person with --from)"));
    }
    let date = match request.date {
        None | Some("today") => today,
        Some(given) => given.parse().map_err(|_| bad(format!("--date '{given}' is not YYYY-MM-DD")))?,
    };
    let mut line = format!("- {date} — {text}");
    if let Some(named) = request.page {
        let path = resolve(named)?;
        if !pages.iter().any(|(p, _)| *p == path) {
            return Err(bad(format!("--page '{named}' is not a page with frontmatter")));
        }
        line.push_str(&format!(" — [[{}]]", link_ref(path.as_str(), &shared_stems(listed))));
    }
    if let Some(named) = request.from {
        let Some((source, _)) = index.resolve(named).filter(|(_, p)| is_person(p)) else {
            return Err(bad(format!("--from '{named}' is not a person page")));
        };
        line.push_str(&format!(" (from [[{}]])", stem(source.as_str())));
    }
    if parse(&line).is_none() {
        return Err(bad(format!("that does not make an evidence line ({FORM}): {line}")));
    }
    let (key, who) = match subject {
        Some((path, _)) => (Subject::Person(path.to_string()), stem(path.as_str())),
        None => (Subject::Me, "me"),
    };
    let (path, page) = page_for(pages, &index, &key, who)?;
    let mut body = insert(page.body(), &line);
    // brain leaves a line put at the file's end without its newline; a text file ends with one
    if !body.ends_with('\n') {
        body.push('\n');
    }
    let mut page = page.clone();
    page.set("updated", Value::Text(today.to_string()));
    Ok((path.clone(), with_body(&page, &body)))
}

/// Whether `line` opens a page's title: a `#` heading.
fn is_title(line: &str) -> bool {
    line.strip_prefix('#').is_some_and(|rest| rest.starts_with(char::is_whitespace))
}

/// The line after the blank lines and the opening comment (when there is one) that follow a heading at `start`, `end`
/// the section's end: where the section's own content begins.
pub(crate) fn after_leading_comment(lines: &[String], start: usize, end: usize) -> usize {
    let blank = |l: &String| strip(l).is_empty();
    let mut j = start;
    while j < end && blank(&lines[j]) {
        j += 1;
    }
    if j < end && lines[j].trim_start_matches(is_space).starts_with("<!--") && !lines[j].contains("BEGIN generated") {
        while j < end && !lines[j].contains("-->") {
            j += 1;
        }
        j = (j + 1).min(end);
        while j < end && blank(&lines[j]) {
            j += 1;
        }
    }
    j
}

/// `body` with `line` on top of its `## Evidence` section, after the section's opening comment; the section added
/// under the title (or at the top) when the body has none.
fn insert(body: &str, line: &str) -> String {
    let mut raw: Vec<String> = body.split('\n').map(str::to_owned).collect();
    let cleaned = clean(body);
    let clean: Vec<&str> = cleaned.split('\n').collect();
    match heading_range(&clean, SECTION) {
        None => {
            let at = clean.iter().position(|l| is_title(l)).map_or(0, |h| h + 1);
            let section = ["", "## Evidence", "", line].map(str::to_owned);
            raw.splice(at..at, section);
            if raw.get(at + 4).is_some_and(|l| !strip(l).is_empty()) {
                raw.insert(at + 4, String::new());
            }
        }
        Some((heading, end)) => {
            let at = after_leading_comment(&raw, heading + 1, end);
            if at == heading + 1 {
                raw.splice(at..at, [String::new(), line.to_owned()]);
            } else {
                raw.insert(at, line.to_owned());
            }
        }
    }
    raw.join("\n")
}

// ------------------------------------------------------------------ pinax evidence --list

/// One line as `--list` gives it: its date, its text, and the pages its links name (when one page each does).
#[derive(Clone, Debug)]
pub struct Listed<'a> {
    pub date: Date,
    pub text: String,
    pub page: Option<&'a (RelPath, Page)>,
    pub from: Option<&'a (RelPath, Page)>,
}

/// A subject's evidence: the subject (none for you), its evidence page (the first by path, when there is one), and
/// that page's lines of the evidence form, as stored (newest first).
#[derive(Clone, Debug)]
pub struct Listing<'a> {
    pub subject: Option<&'a (RelPath, Page)>,
    pub page: Option<&'a (RelPath, Page)>,
    pub lines: Vec<Listed<'a>>,
}

/// The evidence of the subject `named` names (you, when none is named) among `pages`, `index` being theirs; refused
/// when `named` is no person page.
pub fn listing<'a>(
    pages: &'a [(RelPath, Page)],
    index: &RefIndex<'a>,
    named: Option<&str>,
) -> Result<Listing<'a>, Refusal> {
    let subject = match named.filter(|n| !n.is_empty()) {
        None => None,
        Some(named) => Some(
            index
                .resolve(named)
                .filter(|(_, p)| is_person(p))
                .ok_or_else(|| bad(format!("'{named}' is not a person page")))?,
        ),
    };
    let key = subject.map_or(Subject::Me, |(p, _)| Subject::Person(p.to_string()));
    let page = pages_of(pages, index, &key).first().copied();
    let resolve = |inner: Option<String>| inner.and_then(|r| index.resolve(ref_target(&r)));
    let lines = page
        .map(|(_, p)| {
            section(p.body())
                .into_iter()
                .filter_map(|(_, l)| parse(l))
                .map(|l| Listed { date: l.date, text: l.text, page: resolve(l.page), from: resolve(l.from) })
                .collect()
        })
        .unwrap_or_default();
    Ok(Listing { subject, page, lines })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_form_takes_its_optional_parts_off_the_end() {
        let line = parse("- 2026-12-20 — a thing — [[example-area]] (from [[pat-doe]])  ").expect("a line");
        assert_eq!(line.text, "a thing");
        assert_eq!(line.page.as_deref(), Some("example-area"));
        assert_eq!(line.from.as_deref(), Some("pat-doe"));
        for bad in [
            "- 2026-12-20 —  leading space",
            "- 2026-12-20 — a — [[x]] — [[y]]",
            "- 2026-02-30 — no such day",
            "- 2026-12-20 — (from [[p]])",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_line_goes_after_the_heading_and_its_comment() {
        assert_eq!(insert("\n# E\n\n## Evidence\n\n- old\n", "- new"), "\n# E\n\n## Evidence\n\n- new\n- old\n");
        assert_eq!(insert("## Evidence\n- old\n", "- new"), "## Evidence\n\n- new\n- old\n");
        assert_eq!(
            insert("## Evidence\n\n<!-- a\n  b -->\n", "- new"),
            "## Evidence\n\n<!-- a\n  b -->\n\n- new",
            "after the comment and the blank lines, at the section's end"
        );
        assert_eq!(insert("\n# E\n\nIntro.\n", "- new"), "\n# E\n\n## Evidence\n\n- new\n\nIntro.\n");
    }
}
