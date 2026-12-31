use std::collections::BTreeSet;
use std::ops::Range;

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pulldown_cmark::{Event, Parser, Tag};

use crate::change::{PutBack, UPDATED};
use crate::frontmatter::{parse, serialize};
use crate::milestones::{
    Code, Milestone, SECTION, SectionPlace, Shown, coded, coded_as, dated, has_milestones, scan, scan_in,
    section_place, sections,
};
use crate::new::Store;
use crate::page::{Page, Value, reference};
use crate::plan::Plan;
use crate::set::{EditError, INVALID, bad, errors, invalid, read};
use crate::texts::PageTexts;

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
        let at = match section_place(texts) {
            SectionPlace::At(line) | SectionPlace::Before(line) => line - 1,
            SectionPlace::Last => last_of(&lines, &(0..lines.len())),
        };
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

fn is_valid(path: &RelPath, page: &Page, store: &Store<'_>) -> Result<(), EditError> {
    let errors = errors(path, page, store);
    if errors.is_empty() { Ok(()) } else { Err(invalid(INVALID, &errors)) }
}

struct Added {
    text: String,
    nth: usize,
}

fn added(was: &str, on: Date, words: &str, texts_of: &dyn Fn(&str) -> PageTexts) -> Result<Added, EditError> {
    let of_was = texts_of(was);
    let text = placed(was, &of_was, on, &format!("- [ ] {on} — {words}"));
    let line = text.split('\n').zip(was.split('\n')).take_while(|(now, was)| now == was).count() + 1;
    let after = scan(&texts_of(&text));
    let is_it = |of: &Milestone| of.line >= line && of.dated == Some(on) && of.text == words;
    let nth = after.iter().position(is_it).filter(|_| after.len() == scan(&of_was).len() + 1);
    let nth = nth.ok_or_else(|| bad(format!("a line with this text is not read as a milestone with it: '{words}'")))?;
    Ok(Added { text, nth })
}

fn written(text: String, path: &RelPath, page: &Page, store: &Store<'_>) -> Result<Plan, EditError> {
    is_valid(path, page, store)?;
    let mut plan = Plan::default();
    plan.put(store.files, path.clone(), text);
    Ok(plan)
}

fn with_line(text: &str, nth: usize, to: impl Fn(&str) -> String) -> String {
    let line = |(at, line): (usize, &str)| if at + 1 == nth { to(line) } else { line.to_owned() };
    text.split('\n').enumerate().map(line).collect::<Vec<_>>().join("\n")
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
    let Added { text, nth } = added(&serialize(&page), on, words, texts.of)?;
    let now = with_codes(text, texts)?;
    let found = scan(&(texts.of)(&now));
    let added = found.get(nth).ok_or_else(|| bad(format!("{path}: no milestone is read where this one was added")))?;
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
    let ticked = with_line(&text, of.line, |line| to.on(line));
    let mut plan = written(ticked, path, &page, store)?;
    plan.say(told(to.said(), &of, path));
    Ok(plan)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineChange {
    Ticked(Tick),
    Dated(Date),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub in_the_file: usize,
    pub in_the_commit: usize,
    pub code: Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Astray {
    ChangedSince,
    NotCommitted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Made {
    Ticked(Tick),
    Dated { was: Option<Date>, now: Date },
    Added { on: Date, text: String, block: Vec<String>, at: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineReplaced {
    code: Code,
    made: Made,
    updated: [Option<Value>; 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineChanged {
    pub text: String,
    pub replaced: LineReplaced,
}

fn reads_as(shown: &Shown, of: &Milestone) -> bool {
    of.text == shown.text && of.dated == shown.on && of.ticked == shown.reached
}

fn among(shown: &Shown, held: &[Milestone], may_be: impl Fn(&Milestone) -> bool) -> Option<usize> {
    let same = held.iter().enumerate().filter(|(_, of)| reads_as(shown, of) && may_be(of));
    let same: Vec<usize> = same.map(|(at, _)| at).collect();
    match same[..] {
        [only] => Some(only),
        _ => same.into_iter().find(|at| *at == shown.nth),
    }
}

pub fn stands(shown: &Shown, file: &[Milestone], committed: &[Milestone]) -> Result<Standing, Astray> {
    let in_the_file = among(shown, file, |_| true).ok_or(Astray::ChangedSince)?;
    let of = &file[in_the_file];
    let coded = of.code.as_ref().and_then(|code| committed.iter().position(|was| was.code.as_ref() == Some(code)));
    let in_the_commit = match coded {
        Some(at) => Some(at).filter(|at| reads_as(shown, &committed[*at])),
        None => among(shown, committed, |was| was.code.is_none() || of.code.is_none()),
    };
    let in_the_commit = in_the_commit.ok_or(Astray::NotCommitted)?;
    let code = of.code.as_ref().or(committed[in_the_commit].code.as_ref()).cloned();
    let code = code.unwrap_or_else(|| Code::made(of, &codes(file, committed)));
    Ok(Standing { in_the_file, in_the_commit, code })
}

fn codes(file: &[Milestone], committed: &[Milestone]) -> BTreeSet<Code> {
    file.iter().chain(committed).filter_map(|of| of.code.clone()).collect()
}

pub fn code_of_a_new(on: Date, text: &str, file: &[Milestone], committed: &[Milestone]) -> Code {
    let text = text.to_owned();
    let of = Milestone { line: 0, ticked: false, text, dated: Some(on), near: None, code: None };
    Code::made(&of, &codes(file, committed))
}

impl LineChange {
    fn on(self, line: &str) -> String {
        match self {
            LineChange::Ticked(to) => to.on(line),
            LineChange::Dated(to) => redated(line, Some(to)),
        }
    }

    fn of(self, was: &Milestone) -> Milestone {
        match self {
            LineChange::Ticked(to) => Milestone { ticked: to == Tick::Reached, ..was.clone() },
            LineChange::Dated(to) => Milestone { dated: Some(to), near: None, ..was.clone() },
        }
    }
}

fn redated(line: &str, to: Option<Date>) -> String {
    let (mark, rest) = line.split_at(line.find(']').map_or(0, |at| at + 1));
    let words = rest.trim_start();
    let gap = &rest[..rest.len() - words.len()];
    let words = dated(words).map_or(words, |(_, words)| words);
    let on = to.map(|to| format!("{to} — ")).unwrap_or_default();
    format!("{mark}{gap}{on}{words}")
}

fn stamped(path: &RelPath, store: &Store<'_>, today: Date) -> Result<(Page, Option<Value>), EditError> {
    let mut page = read(store.files, path)?;
    let was = page.get(UPDATED).cloned();
    page.set(UPDATED, Value::Text(today.to_string()));
    Ok((page, was))
}

fn line_changed(text: String, code: &Code, made: Made, was: Option<Value>) -> LineChanged {
    let now = parse(&text).and_then(|page| page.get(UPDATED).cloned());
    LineChanged { text, replaced: LineReplaced { code: code.clone(), made, updated: [was, now] } }
}

pub fn change_line(
    (nth, code): (usize, &Code),
    to: LineChange,
    path: &RelPath,
    store: &Store<'_>,
    texts_of: &dyn Fn(&str) -> PageTexts,
    today: Date,
) -> Result<LineChanged, EditError> {
    let (page, updated) = stamped(path, store, today)?;
    let text = serialize(&page);
    let held = scan(&texts_of(&text));
    let of = held.get(nth).ok_or_else(|| bad(format!("{path}: its milestones are not read as they were")))?;
    let now = with_line(&text, of.line, |line| coded_as(&to.on(line), code));
    let want = Milestone { code: Some(code.clone()), ..to.of(of) };
    if scan(&texts_of(&now)).get(nth) != Some(&want) {
        return Err(bad(format!("a line with this change is not read as a milestone with it: '{}'", of.text)));
    }
    is_valid(path, &page, store)?;
    let made = match to {
        LineChange::Ticked(to) => Made::Ticked(to),
        LineChange::Dated(now) => Made::Dated { was: of.dated, now },
    };
    Ok(line_changed(now, code, made, updated))
}

pub fn add_line(
    (on, words, code): (Date, &str, &Code),
    path: &RelPath,
    store: &Store<'_>,
    texts_of: &dyn Fn(&str) -> PageTexts,
    today: Date,
) -> Result<LineChanged, EditError> {
    let (page, updated) = stamped(path, store, today)?;
    let was = serialize(&page);
    let Added { text, nth } = added(&was, on, words, texts_of)?;
    let line = scan(&texts_of(&text)).get(nth).map_or(0, |of| of.line);
    let now = with_line(&text, line, |line| coded_as(line, code));
    is_valid(path, &page, store)?;
    let (was, lines): (Vec<&str>, Vec<&str>) = (was.split('\n').collect(), now.split('\n').collect());
    let from = was.iter().zip(&lines).take_while(|(was, now)| was == now).count();
    let block = lines[from..from + (lines.len() - was.len())].iter().map(|line| (*line).to_owned()).collect();
    let made = Made::Added { on, text: words.to_owned(), block, at: line - 1 - from };
    Ok(line_changed(now, code, made, updated))
}

impl Made {
    fn is_so(&self, of: &Milestone) -> bool {
        match self {
            Made::Ticked(to) => to.is_so(of),
            Made::Dated { now, .. } => of.dated == Some(*now),
            Made::Added { on, text, .. } => !of.ticked && of.dated == Some(*on) && of.text == *text,
        }
    }
}

fn taken_out(text: &str, texts: &PageTexts, of: &Milestone, (block, at): (&[String], usize)) -> Option<String> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    let nth = of.line - 1;
    let section = sections(texts).into_iter().find(|section| section.contains(&nth))?;
    if end_of_item(&lines, nth, &section) != of.line {
        return None;
    }
    let says = |lines: &[&str]| lines.iter().filter(|line| !line.trim().is_empty()).count();
    let whole = nth.checked_sub(at).map(|from| from..from + block.len());
    let whole = whole.filter(|at| {
        let stands = lines.get(at.clone()).unwrap_or_default();
        stands == block && (says(stands) == 1 || says(&lines[section.clone()]) == says(stands))
    });
    lines.drain(whole.unwrap_or(nth..of.line));
    Some(lines.join("\n"))
}

pub fn put_line_back(
    replaced: &LineReplaced,
    path: &RelPath,
    store: &Store<'_>,
    texts_of: &dyn Fn(&str) -> PageTexts,
) -> Result<PutBack, EditError> {
    let LineReplaced { code, made, updated: [was, now] } = replaced;
    let mut page = read(store.files, path)?;
    if page.get(UPDATED) == now.as_ref() {
        match was {
            Some(was) => page.set(UPDATED, was.clone()),
            None => drop(page.remove(UPDATED)),
        }
    }
    let text = serialize(&page);
    let texts = texts_of(&text);
    let held = scan(&texts);
    let Some(of) = held.iter().find(|of| of.code.as_ref() == Some(code) && made.is_so(of)) else {
        return Ok(PutBack::ChangedSince);
    };
    let back = match made {
        Made::Ticked(Tick::Reached) => Some(with_line(&text, of.line, |line| Tick::Reopened.on(line))),
        Made::Ticked(Tick::Reopened) => Some(with_line(&text, of.line, |line| Tick::Reached.on(line))),
        Made::Dated { was, .. } => Some(with_line(&text, of.line, |line| redated(line, *was))),
        Made::Added { block, at, .. } => taken_out(&text, &texts, of, (block, *at)),
    };
    let Some(back) = back else { return Ok(PutBack::ChangedSince) };
    is_valid(path, &page, store)?;
    Ok(PutBack::Text(back))
}
