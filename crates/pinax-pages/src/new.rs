//! `pinax new KIND SLUG` (brain.py 3905–4362: the body skeletons and `cmd_new`, less the shape branches of series,
//! perf reviews and evidence, which E31, E33 and E34 bring): one page, schema-perfect, planned as a write set.
//!
//! In brain's order: the slug is parsed (`slug`), dated for an event, and its page refused when its path is taken or
//! when another file of the store has its stem (a bare `[[stem]]` link would be ambiguous); then the fields are made
//! (`title`, `kind`, `status`, `owner: me`, `created` and `updated` today, `started` or `finished` as the status
//! says, then what the flags give, a bare `parent` made a reference), the shape's checked and pinned
//! (`shapes::ShapeCreator`), the tags sorted once each, and the body is the title's heading over the shape's skeleton,
//! else the kind's. The page is refused when it breaks the schema (`validate`) or, for a goal, adds a horizon nesting
//! error to the store (`horizon`); otherwise the plan writes it and prints its path.
//!
//! The skeletons are store text: brain's, with its command named `pinax` (the glossary's rename table). Each section
//! says whether it is rewritten in place or appended to, so "current state" sections do not pile up.

use pinax_kernel::date::Date;
use pinax_kernel::finding::Finding;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

use crate::discover;
use crate::fields;
use crate::frontmatter::{parse, serialize};
use crate::horizon;
use crate::page::{Page, PageRef, Value};
use crate::plan::{Plan, Unreadable};
use crate::schema::{Attention, Horizon, Kind, ShapeTag, Status};
use crate::set::{self, StoreLinks};
use crate::shapes::ShapeCreator;
use crate::slug::Slug;
use crate::validate::{self, validate_page};

/// A project's or an initiative's skeleton.
const PROJECT: &str = r#"
<!-- 2-4 lines: what this is, why it matters now, and what "done" looks like. REWRITE. -->
<!-- TODO: fill -->

**Next:** <!-- one concrete action; mirror it into the `next` field -->

## Why this exists

<!-- The rationale, written once so it isn't re-litigated. Touch only if the premise changes. -->

## Current state

<!-- REWRITE IN PLACE. Never add a second dated "where it stands" section.
     Stamp what you actually checked: "verified against the code 2026-07-26",
     and mirror that date into the `verified` field. -->

## Decisions

<!-- APPEND. `### <decision> — <date>`, each with why + consequences.
     Superseded ones stay, struck through, pointing at what replaced them. -->

## Open

<!-- Questions, risks, blockers. Delete lines as they close — this section should SHRINK. -->

## Tracker

<!-- Optional. One line per external issue, locally annotated. Link, don't duplicate. -->

## Drift

<!-- Optional. Where the design doc, the tracker and the code disagree. Stamp the check date. -->

## Links & sources
"#;

/// A goal's skeleton.
const GOAL: &str = r#"
<!-- 2-4 lines: the outcome by `due`, and why it earns its place: a quarter goal is one
     of the 3-5 live slots; a half or year goal (`horizon`) is the longer outcome
     the quarter goals under it serve. REWRITE. -->
<!-- TODO: fill -->

**Next:** <!-- one concrete action; mirror it into the `next` field -->

## Why this goal

<!-- The rationale, written once so it isn't re-litigated. Touch only if the premise changes. -->

## Success criteria

<!-- REWRITE IN PLACE. Falsifiable — each line checkable true/false at `due`:
     "shipped X", "p95 under Y", not "made progress on X". -->

## Milestones

<!-- APPEND, then check off. `- [ ]` checkbox lines: review counts checked vs
     total from here at read time — never store a percentage anywhere. A dated one,
     `- [ ] 2027-03-31 — <text>` (a real date, an em dash, the text), is due like a
     `due` date: it shows in `pinax day` and goes overdue. -->

## Decisions

<!-- APPEND. `### <decision> — <date>`, each with why + consequences.
     Superseded ones stay, struck through, pointing at what replaced them. -->

## Open

<!-- Questions, risks, blockers. Delete lines as they close — this section should SHRINK. -->
"#;

/// An area's skeleton.
const AREA: &str = r#"
<!-- 2-4 lines: the responsibility, and what "healthy" looks like.
     No end state — if it has one, it's a project, not an area. -->
<!-- TODO: fill -->

## The line I hold

<!-- The position you defend. Rewriting this is rare and deserves a log entry. -->

## Current state

<!-- REWRITE IN PLACE. Where adoption/health actually is, and when you last checked. -->

## Live threads

<!-- `### <thread> — <date>` per open debate: positions, who holds what, where it stands.
     Close one by moving its outcome into Decisions, then DELETE it here. -->

## Decisions

<!-- APPEND. -->

## Wins

<!-- Optional (a career area, say). APPEND: `- <date> — <what you delivered> — <evidence link>`.
     The proof you'll want at review or negotiation time, written while it's fresh. -->

## Links & sources
"#;

/// A map of content's skeleton.
const MOC: &str = r#"
<!-- What this map is for, and the rule for what belongs in it. -->
<!-- TODO: fill -->

<!-- If entries need a legend or grouping convention, state it in one line. -->

## Pages

<!-- One line per member: `- [[page]] — <its role in THIS map>` (index.md
     already carries the summary; the role is what this map adds). A real
     [[link]] only — the gate rejects links to pages that don't exist. -->

## Not here (and why)

<!-- Optional. Near-misses, so the boundary of the map is explicit. -->
"#;

/// A resource's skeleton.
const RESOURCE: &str = r#"
<!-- What this is, where it came from, and what it's useful FOR. -->
<!-- TODO: fill -->

**As of:** <date>
<!-- Reference material goes stale silently — stamp it, and mirror into `verified`. -->

## Takeaway

<!-- The compiled version. If a verbatim artifact exists, point at it; don't paraphrase it away. -->

## Relevance

<!-- Which pages consume this, and why. -->

## Source

<!-- Verbatim URL or artifact path. Never paraphrased. -->
"#;

/// A person's skeleton: a resource by kind, with a shape of its own.
const PERSON: &str = r#"
<!-- Who they are, in one line, and how you know them. -->
<!-- TODO: fill -->

- Contact: <!-- handle / email / phone — whatever exists; omit what doesn't -->

## Context

<!-- What they own, positions they hold, history worth not re-deriving.
     Keep to what you need to work with them — no PII you don't need. -->

## Where we overlap

<!-- Pages in this brain that involve them. -->

Part of [[people]].
"#;

/// An organisation's skeleton: the same idea as a person's, catalogued by mocs/orgs.md.
const ORG: &str = r#"
<!-- Who they are in one line, and your relationship (employer, client, vendor, counterparty). -->
<!-- TODO: fill -->

## Context

<!-- The facts you keep re-deriving: what they do, legal entity, size, how
     they're organised, key people ([[person]] links). REWRITE IN PLACE. -->

## Relationship

<!-- REWRITE IN PLACE. Your current terms with them, and since when. -->

## History

<!-- APPEND. `- <date> — <event> — [[page]]`, one line each; the page holds the detail. -->

Part of [[orgs]].
"#;

/// An event's skeleton: a dated note written for oneself about one occasion, frozen once it is over.
const EVENT: &str = r#"
<!-- One line: what this occasion is, when, with whom — and what it serves (the `parent`). -->
<!-- TODO: fill -->

## Before

<!-- Optional. Prep: the questions, the script, the positions going in. -->

## What happened

<!-- What was said and decided, as recorded at the time. Don't rewrite the record later —
     a correction gets its own dated line. -->

## Follow-ups

<!-- Actions → dstask; decisions → the parent's ## Decisions. Delete each line once it has moved. -->
"#;

/// A digest's skeleton: the compiled reading of one raw/ file, pinned to it by `source` and `sha256`.
const DIGEST: &str = r#"
<!-- What the source is, who produced it, and why it was kept. -->
<!-- TODO: fill -->

## Key facts

<!-- The load-bearing content with locators (§, page, clause, timestamp), so any claim can be
     checked against the source without reading all of it. Numbers, dates and terms verbatim. -->

## What it means here

<!-- How it bears on the parent page: the judgment the source itself doesn't hold. -->

## Not covered

<!-- Optional. What the source is silent on, so nobody assumes it answered. -->
"#;

/// The skeleton of a page of `kind`.
fn kind_skeleton(kind: Kind) -> &'static str {
    match kind {
        Kind::Goal => GOAL,
        Kind::Initiative | Kind::Project => PROJECT,
        Kind::Area => AREA,
        Kind::Moc => MOC,
        Kind::Resource => RESOURCE,
    }
}

/// A series' skeleton (brain's `_SERIES_BODY`): who it is with and what for, then its purpose and agreements.
const SERIES: &str = "
<!-- One line: who this recurring meeting is with and what it is for. -->
<!-- TODO: fill -->

## Purpose

<!-- REWRITE IN PLACE. Why the meeting exists and what a good one produces. -->

## Agreements

<!-- REWRITE IN PLACE. How you run it: cadence, who prepares, what is always on the agenda. -->

<!-- Meetings: `pinax meet <person or id>`. Last and next dates are computed from the meeting pages. -->
";

/// An evidence page's skeleton (brain's `_EVIDENCE_BODY`): the dated lines collected for one subject, newest first.
const EVIDENCE: &str = "
<!-- What this page collects, and about whom. -->

## Evidence

<!-- One line per item, newest first, prepended with `pinax evidence \"<text>\"`:
     - YYYY-MM-DD — what happened and its impact[ — [[page]]][ (from [[person]])]
     Existing lines are never edited. -->
";

/// A perf review's skeleton (brain's `_PERF_REVIEW_BODY`): what is judged, the assessment, the generated evidence and
/// the outcome.
const PERF_REVIEW: &str = "
<!-- One line: whose review, for which period. -->
<!-- TODO: fill -->

## What is judged

<!-- REWRITE IN PLACE. The criteria, each linked to its source. -->

## Assessment

<!-- Your own text, written before the review. -->

## Evidence

<!-- Generated by `pinax perf <this page> --write` until the page is done. -->

## Outcome

<!-- APPEND after the review. Agreed goals become goal pages. -->
";

/// The skeleton of a page of the shape `tag`.
fn shape_skeleton(tag: ShapeTag) -> Option<&'static str> {
    match tag {
        ShapeTag::Person => Some(PERSON),
        ShapeTag::Org => Some(ORG),
        ShapeTag::Event => Some(EVENT),
        ShapeTag::Digest => Some(DIGEST),
        ShapeTag::Series => Some(SERIES),
        ShapeTag::Evidence => Some(EVIDENCE),
        ShapeTag::PerfReview => Some(PERF_REVIEW),
    }
}

/// The tags that give their skeleton without their flag (`--tags person`, as before brain's v16).
const TAGGED_SHAPES: [ShapeTag; 3] = [ShapeTag::Person, ShapeTag::Org, ShapeTag::Event];

/// What `new` is asked for: the flags as given, an empty text being none.
#[derive(Clone, Debug)]
pub struct Request {
    pub kind: Kind,
    pub slug: Option<String>,
    pub title: Option<String>,
    pub status: Option<Status>,
    pub attention: Option<Attention>,
    pub summary: Option<String>,
    pub next: Option<String>,
    pub due: Option<String>,
    pub horizon: Option<Horizon>,
    pub parent: Option<String>,
    /// A comma list.
    pub tags: Option<String>,
}

/// The store a page is created in (the store every writer plans in).
pub use crate::plan::Store;

/// Why `new` writes nothing: a refusal with its code, or a file it had to read and could not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewError {
    Refused(Refusal),
    Unreadable(Unreadable),
}

impl From<Refusal> for NewError {
    fn from(refusal: Refusal) -> NewError {
        NewError::Refused(refusal)
    }
}

impl From<Unreadable> for NewError {
    fn from(unreadable: Unreadable) -> NewError {
        NewError::Unreadable(unreadable)
    }
}

/// The text given, when it is not empty (brain tests the flags for truth).
fn given_text(text: Option<&String>) -> Option<&str> {
    text.map(String::as_str).filter(|t| !t.is_empty())
}

/// A BadValue refusal saying `why`.
fn bad(why: String) -> NewError {
    NewError::Refused(Refusal::new(RefusalCode::BadValue, why))
}

/// Whether anything is at `path`: a file, ciphertext or not, a directory, anything but nothing (brain's `exists()`).
fn exists(files: &dyn StoreFiles, path: &RelPath) -> bool {
    !matches!(files.read_prefix(path, 0), Err(ReadError::Missing))
}

/// The plan that creates the page `request` asks for, of the shape `shape` when one is given, in `store`, `links`
/// answering for the Links context, today being `today`.
pub fn new(
    request: &Request,
    shape: Option<&dyn ShapeCreator>,
    store: &Store<'_>,
    links: &dyn StoreLinks,
    today: Date,
) -> Result<Plan, NewError> {
    let kind = request.kind;
    let status = request.status.or_else(|| shape.and_then(ShapeCreator::default_status)).unwrap_or(Status::Idea);
    let given = request.slug.as_deref().unwrap_or_default();
    let named = match shape {
        Some(shape) => shape.slug(given, store)?,
        None => None,
    };
    let mut slug = Slug::parse(named.as_deref().unwrap_or(given))?;
    if shape.is_some_and(ShapeCreator::dated) {
        slug = slug.dated(today);
    }
    let path = RelPath::new(&format!("{}/{slug}.md", kind.bucket().dir()))
        .map_err(|_| Refusal::new(RefusalCode::InvalidSlug, format!("invalid slug '{slug}'")))?;
    if exists(store.files, &path) {
        return Err(Refusal::new(RefusalCode::PageExists, format!("page already exists: {path}")).into());
    }
    stem_unique(store.listed, slug.stem())?;

    let title = given_text(request.title.as_ref())
        .map(str::to_owned)
        .or_else(|| shape.and_then(ShapeCreator::title).map(str::to_owned))
        .unwrap_or_else(|| slug.title());
    let mut fields: Vec<(&str, Value)> = vec![
        ("title", text(&title)),
        ("kind", text(kind.name())),
        ("status", text(status.name())),
        ("owner", text("me")),
        ("created", text(&today.to_string())),
        ("updated", text(&today.to_string())),
    ];
    match status {
        Status::Active if shape.is_none_or(ShapeCreator::starts) => fields.push(("started", text(&today.to_string()))),
        Status::Done => fields.push(("finished", text(&today.to_string()))),
        _ => {}
    }
    if let Some(horizon) = request.horizon {
        if kind != Kind::Goal {
            return Err(bad("--horizon applies to `new goal` (only a goal reaches beyond the quarter)".to_owned()));
        }
        fields.push(("horizon", text(horizon.name())));
    }
    if let Some(summary) = given_text(request.summary.as_ref()) {
        fields.push(("summary", text(summary)));
    }
    if let Some(due) = given_text(request.due.as_ref()) {
        fields.push(("due", text(due)));
    }
    if let Some(parent) = given_text(request.parent.as_ref()) {
        fields.push(("parent", Value::Text(PageRef::written(parent))));
    }
    let mut tags: Vec<String> = request
        .tags
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(|t| strip(t).to_owned())
        .filter(|t| !t.is_empty())
        .collect();
    if let Some(shape) = shape {
        let tag = shape.tag();
        if kind != Kind::Resource {
            let article = if tag.name().starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
            let why =
                format!("{} applies to `new resource` ({article} {} page is a resource)", shape.flag(), tag.name());
            return Err(bad(why));
        }
        if !tags.iter().any(|t| t == tag.name()) {
            tags.push(tag.name().to_owned());
        }
        fields.extend(shape.fields(store)?);
    }
    if let Some(attention) = request.attention {
        fields.push(("attention", text(attention.name())));
    }
    if let Some(next) = given_text(request.next.as_ref()) {
        fields.push(("next", text(next)));
    }
    if !tags.is_empty() {
        tags.sort();
        tags.dedup();
        fields.push(("tags", Value::List(tags.clone())));
    }

    let shaped =
        shape.map(ShapeCreator::tag).or_else(|| TAGGED_SHAPES.into_iter().find(|t| tags.iter().any(|x| x == t.name())));
    let skeleton = shaped.and_then(shape_skeleton).unwrap_or_else(|| kind_skeleton(kind));
    let mut page = Page::new(Vec::new(), Vec::new(), format!("# {title}\n{skeleton}"));
    for (key, value) in fields {
        page.set(key, value);
    }

    let mut errors: Vec<Finding> = validate_page(
        &path,
        Some(&page),
        true,
        store.extra,
        validate::Store { files: store.files, listed: store.listed },
        None,
    )
    .into_iter()
    .filter(Finding::is_error)
    .collect();
    if kind == Kind::Goal {
        errors.extend(horizon_added(&path, &page, store)?);
    }
    // A shape that pins a reference to a person (a series' `with`) is judged against the whole store, as `set` judges
    // one (brain's `_store_findings` when the shape pins fields).
    let refers = fields::FIELDS.iter().any(|f| f.refers_to.is_some() && page.has(f.name));
    if shape.is_some() && refers {
        errors.extend(set::store_findings(&path, &page, store, links)?);
    }
    if !errors.is_empty() {
        let said: Vec<String> = errors.iter().map(ToString::to_string).collect();
        let why = format!("refusing to write invalid page:\n  {}", said.join("\n  "));
        return Err(Refusal::new(RefusalCode::InvalidPage, why).into());
    }

    let mut plan = Plan::default();
    plan.put(store.files, path.clone(), serialize(&page));
    plan.say(path.as_str());
    Ok(plan)
}

/// A frontmatter value of text.
fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

/// Python's `str.strip()`.
fn strip(s: &str) -> &str {
    crate::page::strip(s)
}

/// StemClash when a markdown file of the store (what git sees, or a walk finds; hidden directories and `tmp/` out)
/// already has the stem `wanted`: the stems are store-unique, as `mv` keeps them, so a bare link names one page.
fn stem_unique(listed: &[RelPath], wanted: &str) -> Result<(), Refusal> {
    let clash: Vec<&str> = discover::with_stem(listed, wanted).into_iter().map(RelPath::as_str).collect();
    if clash.is_empty() {
        return Ok(());
    }
    let why = format!(
        "a page named '{wanted}' already exists ({}) — bare [[{wanted}]] links would be ambiguous; pick another slug, \
         or `pinax mv` the old page first",
        clash.join(", ")
    );
    Err(Refusal::new(RefusalCode::StemClash, why))
}

/// The horizon nesting errors saving the goal `page` at `path` would add to the store: what is already wrong there
/// does not block a new page (brain's `_horizon_findings`).
fn horizon_added(path: &RelPath, page: &Page, store: &Store<'_>) -> Result<Vec<Finding>, NewError> {
    Ok(horizon::added(&on_disk(store)?, path, page))
}

/// The store's pages with frontmatter, read from the working tree in discovery's order, for a writer's check over
/// the whole store: a page that cannot be read (still ciphertext, not text) is Unreadable, never passed over, so the
/// check never vouches for a page it could not see.
pub(crate) fn on_disk(store: &Store<'_>) -> Result<Vec<(RelPath, Page)>, Unreadable> {
    let mut pages = Vec::new();
    for p in discover::pages(store.listed) {
        let read = match store.files.read_text(&p) {
            Ok(read) => read,
            Err(ReadError::Missing) => continue,
            Err(error) => return Err(Unreadable { path: p, error }),
        };
        if let Some(found) = parse(&read) {
            pages.push((p, found));
        }
    }
    Ok(pages)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::shapes::{DigestOf, Event, Person};

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn today() -> Date {
        "2026-01-15".parse().expect("a date")
    }

    fn ask(kind: Kind, slug: Option<&str>) -> Request {
        Request {
            kind,
            slug: slug.map(str::to_owned),
            title: None,
            status: None,
            attention: None,
            summary: None,
            next: None,
            due: None,
            horizon: None,
            parent: None,
            tags: None,
        }
    }

    /// The plan for `request` in a store of `files`, each listed.
    fn plan(request: &Request, shape: Option<&dyn ShapeCreator>, files: &[(&str, &[u8])]) -> Result<Plan, NewError> {
        let listed: Vec<RelPath> = files.iter().map(|(p, _)| path(p)).collect();
        let files = files.iter().fold(MemoryStore::new(), |store, (p, bytes)| store.with(path(p), *bytes));
        let files = &files;
        let extra = BTreeSet::new();
        new(request, shape, &Store { files, listed: &listed, extra: &extra }, &NoLinks, today())
    }

    /// A Links context with nothing to say: the shapes here pin no reference to a person.
    struct NoLinks;

    impl StoreLinks for NoLinks {
        fn unresolved(&self, _: &RelPath, _: &str) -> Option<Finding> {
            None
        }

        fn cycles_through(&self, _: &[(RelPath, Page)], _: &RelPath) -> Vec<Finding> {
            Vec::new()
        }
    }

    fn refused(result: Result<Plan, NewError>) -> (RefusalCode, String) {
        match result {
            Err(NewError::Refused(r)) => (r.code(), r.to_string()),
            other => panic!("not refused: {other:?}"),
        }
    }

    #[test]
    fn the_plan_creates_one_page_and_prints_its_path() {
        let plan = plan(&ask(Kind::Project, Some("p")), None, &[]).expect("a plan");
        assert_eq!(plan.created(), [path("projects/p.md")]);
        assert_eq!(plan.out(), ["projects/p.md"]);
        let [write] = plan.set().writes() else { panic!("one write") };
        assert!(write.text.starts_with("---\ntitle: P\nkind: project\nstatus: idea\nowner: me\n"), "{}", write.text);
        assert!(write.text.ends_with("## Links & sources\n"));
    }

    #[test]
    fn each_refusal_has_its_code() {
        let files: &[(&str, &[u8])] = &[("projects/p.md", b"x"), ("areas/q.md", b"x")];
        let code = |request: &Request, shape: Option<&dyn ShapeCreator>| refused(plan(request, shape, files)).0;
        assert_eq!(code(&ask(Kind::Project, Some("../p")), None), RefusalCode::InvalidSlug);
        assert_eq!(code(&ask(Kind::Area, None), None), RefusalCode::InvalidSlug);
        assert_eq!(code(&ask(Kind::Project, Some("p")), None), RefusalCode::PageExists);
        assert_eq!(code(&ask(Kind::Project, Some("q")), None), RefusalCode::StemClash);
        assert_eq!(code(&ask(Kind::Area, Some("a")), Some(&Person)), RefusalCode::BadValue);
        let horizon = Request { horizon: Some(Horizon::Year), ..ask(Kind::Area, Some("h")) };
        assert_eq!(code(&horizon, None), RefusalCode::BadValue);
        let due = Request { due: Some("soon".to_owned()), ..ask(Kind::Project, Some("d")) };
        assert_eq!(code(&due, None), RefusalCode::InvalidPage);
    }

    #[test]
    fn an_event_is_dated_and_done() {
        let plan = plan(&ask(Kind::Resource, Some("standup")), Some(&Event), &[]).expect("a plan");
        assert_eq!(plan.out(), ["resources/2026-01-15-standup.md"]);
        let text = &plan.set().writes()[0].text;
        assert!(
            text.contains("\nstatus: done\n") && text.contains("\nfinished: 2026-01-15\ntags: [event]\n"),
            "{text}"
        );
    }

    #[test]
    fn a_digest_of_a_raw_file_still_ciphertext_is_unreadable() {
        let mut cipher = pinax_kernel::store::CRYPT_HEADER.to_vec();
        cipher.push(1);
        let got =
            plan(&ask(Kind::Resource, Some("d")), Some(&DigestOf("raw/r.md".to_owned())), &[("raw/r.md", &cipher)]);
        assert_eq!(got, Err(NewError::Unreadable(Unreadable { path: path("raw/r.md"), error: ReadError::Locked })));
    }
}
