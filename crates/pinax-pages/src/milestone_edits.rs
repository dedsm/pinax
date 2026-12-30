use std::ops::Range;
use std::sync::LazyLock;

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pulldown_cmark::{Event, Parser, Tag};
use regex::Regex;

use crate::frontmatter::serialize;
use crate::milestones::{Code, Milestone, SECTION, coded, has_milestones, scan, scan_in, sections};
use crate::new::{DECISIONS, Store};
use crate::page::{Page, Value, reference};
use crate::plan::Plan;
use crate::set::{EditError, INVALID, bad, errors, invalid, read};
use crate::texts::PageTexts;

static DECIDED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^##\s+{DECISIONS}\s*$")).expect("a valid pattern"));

pub struct Texts<'a> {
    pub of: &'a dyn Fn(&str) -> PageTexts,
    pub committed: &'a dyn Fn() -> Result<Option<String>, Refusal>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    Reached,
    Reopened,
}

impl Tick {
    fn is_so(self, of: &Milestone) -> bool {
        of.ticked == (self == Tick::Reached)
    }

    fn already(self, code: &Code) -> String {
        match self {
            Tick::Reached => format!("{code} is reached already"),
            Tick::Reopened => format!("{code} is not reached"),
        }
    }

    fn said(self) -> &'static str {
        match self {
            Tick::Reached => "reached",
            Tick::Reopened => "reopened",
        }
    }

    fn on(self, line: &str) -> String {
        let at = line.find('[').map_or(0, |at| at + 1);
        let mark = if self == Tick::Reached { "x" } else { " " };
        format!("{}{mark}{}", &line[..at], &line[at + 1..])
    }
}

fn told(did: &str, of: &Milestone, path: &RelPath) -> String {
    let code = of.code.as_ref().map(ToString::to_string).unwrap_or_default();
    let date = of.dated.map(|date| format!("{date} — ")).unwrap_or_default();
    format!("{did} {code} of [[{}]]: {date}{}", reference(path.as_str()), of.text)
}

pub fn milestones(page: &Page, texts: &PageTexts) -> Vec<Milestone> {
    if has_milestones(page) { scan(texts) } else { Vec::new() }
}

fn with_codes(text: String, texts: &Texts<'_>) -> Result<String, EditError> {
    let committed = || Ok::<_, Refusal>((texts.committed)()?.iter().map(|was| (texts.of)(was)).collect());
    Ok(coded(&(texts.of)(&text), committed)?.map_or(text, |coded| coded.text))
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn end_of_item(lines: &[&str], from: usize, section: &Range<usize>) -> usize {
    let text = lines[section.clone()].join("\n");
    let start: usize = lines[section.start..from].iter().map(|line| line.len() + 1).sum();
    let starts = start..=start + indent(lines[from]);
    let is_it = |(event, span): (Event<'_>, Range<usize>)| {
        (matches!(event, Event::Start(Tag::Item)) && starts.contains(&span.start)).then_some(span.end)
    };
    let end = Parser::new(&text).into_offset_iter().find_map(is_it).unwrap_or(start + lines[from].len());
    section.start + text[..end].trim_end().split('\n').count()
}

fn paragraph(lines: &mut Vec<String>, at: usize, added: Vec<String>) {
    let is_apart = |line: Option<&String>| line.is_none_or(|line| line.is_empty());
    let before = at > 0 && !is_apart(lines.get(at - 1));
    let after = at < lines.len() && !is_apart(lines.get(at));
    let gap = |is_wanted: bool| is_wanted.then(String::new);
    lines.splice(at..at, gap(before).into_iter().chain(added).chain(gap(after)));
}

fn last_of(lines: &[&str], section: &Range<usize>) -> usize {
    section.clone().rev().find(|at| !lines[*at].trim().is_empty()).map_or(section.end, |at| at + 1)
}

fn placed(text: &str, texts: &PageTexts, date: Date, line: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut now: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
    let Some(section) = sections(texts).into_iter().next() else {
        let decided = texts.lintable().split('\n').position(|line| DECIDED.is_match(line));
        let at = decided.unwrap_or_else(|| last_of(&lines, &(0..lines.len())));
        paragraph(&mut now, at, vec![format!("## {SECTION}"), String::new(), line.to_owned()]);
        let text = now.join("\n");
        return if text.ends_with('\n') { text } else { text + "\n" };
    };
    let held = scan_in(texts, &section);
    let Some(first) = held.first().map(|of| lines[of.line - 1]) else {
        paragraph(&mut now, last_of(&lines, &section), vec![line.to_owned()]);
        return now.join("\n");
    };
    let top: Vec<&Milestone> = held.iter().filter(|of| indent(lines[of.line - 1]) == indent(first)).collect();
    let later = top.iter().find(|of| of.dated.is_some_and(|on| on > date)).map(|of| of.line - 1);
    let last = top.last().map_or(section.end, |of| end_of_item(&lines, of.line - 1, &section));
    let bullet = &first[..first.find('[').unwrap_or_default()];
    now.insert(later.unwrap_or(last), format!("{bullet}{}", line.strip_prefix("- ").unwrap_or(line)));
    now.join("\n")
}

fn written(text: String, path: &RelPath, page: &Page, store: &Store<'_>) -> Result<Plan, EditError> {
    let errors = errors(path, page, store);
    if !errors.is_empty() {
        return Err(invalid(INVALID, &errors));
    }
    let mut plan = Plan::default();
    plan.put(store.files, path.clone(), text);
    Ok(plan)
}

pub fn add(
    path: &RelPath,
    date: &str,
    words: &str,
    store: &Store<'_>,
    texts: &Texts<'_>,
    today: Date,
) -> Result<Plan, EditError> {
    let mut page = read(store.files, path)?;
    if !has_milestones(&page) {
        let (kind, of_work) = (page.text("kind").unwrap_or_default(), WORK_KINDS.join(", "));
        return Err(bad(format!("{path}: a page of kind '{kind}' has no milestones (kinds that have: {of_work})")));
    }
    let on: Date =
        date.parse().map_err(|_| bad(format!("'{date}' is no date: a milestone's is an ISO YYYY-MM-DD date")))?;
    let words = words.trim();
    if words.is_empty() || words.contains(['\n', '\r']) {
        return Err(bad("a milestone's text is one line, and not empty"));
    }
    page.set("updated", Value::Text(today.to_string()));
    let was = serialize(&page);
    let of_was = (texts.of)(&was);
    let is_it = |of: &Milestone| of.dated == Some(on) && of.text == words;
    let before = scan(&of_was);
    let placed = placed(&was, &of_was, on, &format!("- [ ] {on} — {words}"));
    let now = with_codes(placed.clone(), texts)?;
    let after = scan(&(texts.of)(&now));
    let line = placed.split('\n').zip(was.split('\n')).take_while(|(now, was)| now == was).count() + 1;
    let added = after.iter().find(|of| of.line >= line && is_it(of));
    let Some(added) = added.filter(|_| after.len() == before.len() + 1) else {
        return Err(bad(format!("a line with this text is not read as a milestone with it: '{words}'")));
    };
    let mut plan = written(now, path, &page, store)?;
    plan.say(told("added", added, path));
    Ok(plan)
}

pub fn tick(
    path: &RelPath,
    named: &str,
    to: Tick,
    store: &Store<'_>,
    texts: &Texts<'_>,
    today: Date,
) -> Result<Plan, EditError> {
    let mut page = read(store.files, path)?;
    let named = named.trim();
    let is_named = |of: &Milestone| of.code.as_ref().is_some_and(|code| code.is_named(named));
    let held = milestones(&page, &(texts.of)(&serialize(&page)));
    if !held.iter().any(is_named) {
        let mut codes: Vec<String> = Vec::new();
        for code in held.iter().filter_map(|of| of.code.as_ref()).map(ToString::to_string) {
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
        let has = if codes.is_empty() { "none".to_owned() } else { codes.join(", ") };
        let named = named.strip_prefix('^').unwrap_or(named);
        let why = format!("no milestone ^{named} in [[{}]]: it has {has}", reference(path.as_str()));
        return Err(Refusal::new(RefusalCode::NotFound, why).into());
    }
    page.set("updated", Value::Text(today.to_string()));
    let text = with_codes(serialize(&page), texts)?;
    let found = scan(&(texts.of)(&text)).into_iter().find(is_named);
    let of = found.ok_or_else(|| bad(format!("{path}: no milestone keeps the code '{named}'")))?;
    if to.is_so(&of) {
        let mut plan = Plan::default();
        plan.say(of.code.as_ref().map(|code| to.already(code)).unwrap_or_default());
        return Ok(plan);
    }
    let lines = text.split('\n').enumerate();
    let ticked = lines.map(|(at, line)| if at + 1 == of.line { to.on(line) } else { line.to_owned() });
    let ticked = ticked.collect::<Vec<_>>().join("\n");
    let mut plan = written(ticked, path, &page, store)?;
    plan.say(told(to.said(), &of, path));
    Ok(plan)
}
