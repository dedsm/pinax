//! Page validation (brain.py 2560–2724 and 3109–3342: `validate_page`, `_ref_findings`, the bucket rule of
//! `cmd_check`; 1665–1690 `_ref_target`, `_raw_file`; 1927 `_has_tracker_link`).
//!
//! Which files a check judges is the buckets': a file directly in a required bucket must have frontmatter; one in
//! `resources/`, or nested deeper in any bucket, is judged only when it has some. A page's findings are the field
//! registry's (`field_findings`), then the v8 schema's own: the required fields, the kind, status and attention
//! values, dates and lists, `progress` on a tracker-linked page; then the warnings for what a page's status implies,
//! the digest's pin to its raw file, a digest or event no `parent` reaches, a long summary, `updated` before
//! `created`. Across the store, `with` and `subject` must name person pages (`refers_to`); a reference no page
//! answers, or several do, is the link lint's error, not this one's.
//!
//! The rules a workspace claim (`repos`) breaks are the Workspaces context's (S13), not here.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_kernel::difflib::changes;
use pinax_kernel::finding::Finding;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;

use crate::slug::date_prefix;
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::discover;
use crate::field_findings::{field_findings, tagged, tags};
use crate::fields::{FIELDS, FieldType};
use crate::page::{Page, Value, stem, strip};
use crate::py;
use crate::resolve::{RefIndex, ref_target};
use crate::rules;
use crate::schema::{Attention, Kind, LIVE_STATUSES, ShapeTag, Status};

pub use crate::personal::personal;

/// The fields every page must have (brain's `REQUIRED`).
pub(crate) const REQUIRED: [&str; 5] = ["title", "kind", "status", "created", "updated"];

/// The kinds whose pages run from a start to a finish (brain's `TIMELINE_KINDS`).
const TIMELINE_KINDS: [Kind; 3] = [Kind::Goal, Kind::Initiative, Kind::Project];

/// The longest summary that is still one (brain's `SUMMARY_MAX`).
const SUMMARY_MAX: usize = 200;

/// The directory of captured inputs a digest compiles.
pub const RAW_DIR: &str = "raw";

/// Hosts where anything is an issue view (brain's `TRACKER_HOSTS`).
const TRACKER_HOSTS: [&str; 6] =
    ["linear.app", "atlassian.net", "app.asana.com", "app.shortcut.com", "trello.com", "youtrack.cloud"];

/// Hosts of forges, where only an issue, merge request or milestone path is a tracker's (brain's `FORGE_HOSTS`).
const FORGE_HOSTS: [&str; 3] = ["github.com", "gitlab.com", "codeberg.org"];

/// A forge's issue, pull or merge request, or milestone path (brain's `FORGE_ISSUE_PATH`).
const FORGE_ISSUE_PATH: &str = r"/(?:issues|pull|merge_requests|milestone)s?/";

/// An entry written in the manual's issue-key form, `ISSUE-123 https://…` (brain's `ISSUE_KEY_ENTRY`).
const ISSUE_KEY_ENTRY: &str = r"^[A-Z]{2,5}-\d{1,5}\b";

/// A URL in a `links` entry, its host and its path.
const URL: &str = r#"https?://([^/\s"'>)]+)(/[^\s"'>)]*)?"#;

/// Whether a check judges the file at `path`, and whether it must have frontmatter: `None` for a file outside the
/// buckets, `Some(true)` for one directly in a required bucket, `Some(false)` for one judged only when it has
/// frontmatter (in `resources/`, or nested deeper).
pub fn judged(path: &RelPath) -> Option<bool> {
    let bucket = discover::bucket_of(path)?;
    let nested = path.as_str().matches('/').count() != 1;
    Some(bucket.required() && !nested)
}

/// The pages a check of the whole store judges, among the files git sees (`listed`), in discovery's order.
pub fn pages(listed: &[RelPath]) -> Vec<RelPath> {
    discover::pages(listed)
}

/// Whether `text` parses as a date.
fn is_date(text: &str) -> bool {
    text.parse::<Date>().is_ok()
}

/// Whether `host` is `known` or one of its subdomains.
fn on_host(host: &str, known: &[&str]) -> bool {
    known.iter().any(|h| host == *h || host.strip_suffix(h).is_some_and(|rest| rest.ends_with('.')))
}

/// Whether the page's `links` name an issue tracker: a system of record for its standings (brain's
/// `_has_tracker_link`).
pub fn has_tracker_link(page: &Page) -> bool {
    let Some(Value::List(links)) = page.get("links") else { return false };
    // The patterns are constants of the code, compiled once: a bad one fails loudly.
    static PATTERNS: LazyLock<[Regex; 3]> = LazyLock::new(|| {
        [ISSUE_KEY_ENTRY, URL, FORGE_ISSUE_PATH].map(|p| Regex::new(p).expect("a tracker pattern is a valid regex"))
    });
    let [key, url, issue] = &*PATTERNS;
    links.iter().map(|item| strip(item)).any(|entry| {
        key.is_match(entry)
            || url.captures_iter(entry).any(|m| {
                let host = m.get(1).map_or("", |h| h.as_str()).to_lowercase();
                let path = m.get(2).map_or("", |p| p.as_str());
                on_host(&host, &TRACKER_HOSTS) || (on_host(&host, &FORGE_HOSTS) && issue.is_match(path))
            })
    })
}

/// The raw/ markdown file a digest's `source` names, among the store's `listed` files: a path form under raw/, or a
/// stem only one file under raw/ has (brain's `_raw_file`).
pub(crate) fn raw_file(source: &str, listed: &[RelPath]) -> Option<RelPath> {
    let target = ref_target(source);
    let target = target.strip_suffix(".md").unwrap_or(target);
    if target.is_empty() {
        return None;
    }
    let under_raw = |p: &&RelPath| crate::event::is_raw(p);
    if target.contains('/') {
        let candidate = RelPath::new(&format!("{target}.md")).ok()?;
        return (under_raw(&&candidate) && listed.contains(&candidate)).then_some(candidate);
    }
    let name = format!("{target}.md");
    let mut hits = listed.iter().filter(under_raw).filter(|p| p.as_str().rsplit('/').next() == Some(name.as_str()));
    match (hits.next(), hits.next()) {
        (Some(hit), None) => Some(hit.clone()),
        _ => None,
    }
}

/// What the digests leave out and what changed under them (brain's `_undigested_raw`, the one rule for what counts
/// as digested): the raw/ markdown files among `store.listed` outside the inbox that no digest's `source` names, by
/// path; and each digest of `pages` with a `sha256` its raw file's bytes no longer have.
pub fn digests<'a>(pages: impl IntoIterator<Item = (&'a RelPath, &'a Page)>, store: Store<'_>) -> Digests {
    let mut digested = BTreeSet::new();
    let mut drifted = Vec::new();
    for (path, page) in pages {
        if !tagged(page, ShapeTag::Digest) {
            continue;
        }
        let Some(raw) = raw_file(&text_of(page, "source"), store.listed) else { continue };
        let pinned = text_of(page, "sha256");
        if !pinned.is_empty() && store.files.read_bytes(&raw).is_ok_and(|bytes| sha256_hex(&bytes) != pinned) {
            drifted.push(path.clone());
        }
        digested.insert(raw);
    }
    let mut undigested: Vec<RelPath> = store
        .listed
        .iter()
        .filter(|p| crate::event::is_raw(p) && p.as_str().ends_with(".md"))
        .filter(|p| !p.as_str().starts_with(crate::shapes::INBOX_DIR) && !digested.contains(*p))
        .cloned()
        .collect();
    undigested.sort();
    undigested.dedup();
    Digests { undigested, drifted }
}

/// The date a raw file's name at `path` opens with (`YYYY-MM-DD-`, the slug's date prefix), when it opens with one
/// that is a date: when it was captured, which a raw file undigested is aged by.
pub fn named_date(path: &RelPath) -> Option<Date> {
    let name = path.as_str().rsplit('/').next()?;
    date_prefix(name).and_then(|_| name[..10].parse().ok())
}

/// The raw files no digest compiles, and the digests whose raw file changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Digests {
    pub undigested: Vec<RelPath>,
    pub drifted: Vec<RelPath>,
}

/// The lowercase hex sha256 of `bytes`.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The store a page is validated in: its files, and those git sees (where a digest's raw file is looked up).
#[derive(Clone, Copy)]
pub struct Store<'a> {
    pub files: &'a dyn StoreFiles,
    pub listed: &'a [RelPath],
}

/// The lines a staged commit adds to a page, by their numbers in its text, from 1 (brain's `_staged_added_lines`).
pub type Added = BTreeSet<usize>;

/// The lines `text` adds to `head`, HEAD's text of the page (brain's `_staged_added_lines`), by their numbers from
/// 1: `similar`'s insertions and replacements between the two (`changes`), every line of a page HEAD lacks.
/// Where git's indent heuristic would place a run of identical inserted lines elsewhere, a line's number may move by
/// one; which lines are added does not.
pub fn added_lines(head: Option<&str>, text: &str) -> Added {
    let Some(head) = head else {
        let lines = if text.is_empty() { 0 } else { text.split('\n').count() };
        return (1..=lines).collect();
    };
    // Each line with its newline, as git compares them: a last line that gains its newline is changed.
    let old: Vec<&str> = head.split_inclusive('\n').collect();
    let new: Vec<&str> = text.split_inclusive('\n').collect();
    changes(&old, &new).into_iter().flat_map(|(_, inserted)| inserted).map(|i| i + 1).collect()
}

/// What the page at `path` breaks, `page` being its frontmatter (none when it has none), `required` whether it must
/// have some, `extra` the fields the store declares, and `added` the lines a staged commit adds to it (none outside
/// the gate: brain's `validate_page`). Errors and warnings come in one list, each kind in brain's order.
pub fn validate_page(
    path: &RelPath,
    page: Option<&Page>,
    required: bool,
    extra: &BTreeSet<String>,
    store: Store<'_>,
    added: Option<&Added>,
) -> Vec<Finding> {
    let Some(page) = page else {
        return if required {
            vec![Finding::error(rules::MISSING_FRONTMATTER, path, "missing YAML frontmatter block")]
        } else {
            Vec::new()
        };
    };
    let mut found = field_findings(path, page, extra, added);
    schema_findings(path, page, &mut found);
    status_findings(path, page, &mut found);
    digest_findings(path, page, store, &mut found);
    if truthy(page, "summary") {
        let n = text_of(page, "summary").chars().count();
        if n > SUMMARY_MAX {
            let why = format!(
                "summary is {n} chars (>{SUMMARY_MAX}) — it has become a changelog; move detail to the body, the \
                 next move to 'next', and progress to 'progress'"
            );
            found.push(Finding::warning(rules::SUMMARY_LENGTH, path, why));
        }
    }
    let (created, updated) = (text_of(page, "created"), text_of(page, "updated"));
    if !created.is_empty() && !updated.is_empty() && is_date(&created) && is_date(&updated) && updated < created {
        found.push(Finding::warning(rules::DATE_ORDER, path, format!("updated {updated} precedes created {created}")));
    }
    found
}

/// The value of `key` as brain's `str()` reads it, empty when the page has none.
fn text_of(page: &Page, key: &str) -> String {
    page.get(key).map(Value::to_python_str).unwrap_or_default()
}

/// Whether the page has a value for `key` that Python reads as true.
fn truthy(page: &Page, key: &str) -> bool {
    page.get(key).is_some_and(|v| !v.is_falsy())
}

/// The required fields, the kind, status and attention values, dates, lists and tracked progress.
fn schema_findings(path: &RelPath, page: &Page, found: &mut Vec<Finding>) {
    for req in REQUIRED.iter().filter(|req| !truthy(page, req)) {
        found.push(Finding::error(rules::REQUIRED_FIELD, path, format!("missing required field '{req}'")));
    }
    let names = |all: &[&str]| py::repr_list(&all.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
    let named = |key: &str, all: &[&str]| {
        page.get(key).is_some_and(|v| !matches!(v, Value::Text(t) if all.contains(&t.as_str())))
    };
    if named("kind", Kind::NAMES) {
        let why = format!("kind '{}' not in {}", text_of(page, "kind"), names(Kind::NAMES));
        found.push(Finding::error(rules::KIND, path, why));
    }
    if named("status", Status::NAMES) {
        let why = format!("status '{}' not in {}", text_of(page, "status"), names(Status::NAMES));
        found.push(Finding::error(rules::STATE_VALUE, path, why));
    }
    if truthy(page, "attention") && named("attention", Attention::NAMES) {
        let why = format!("attention '{}' not in {}", text_of(page, "attention"), names(Attention::NAMES));
        found.push(Finding::error(rules::STATE_VALUE, path, why));
    }
    // The v8 schema's date and list fields, from the registry (brain's `DATE_FIELDS`, `LIST_FIELDS`), in its order:
    // brain's named `verified` last and `repos` after `tags` and `links`, which only orders two findings of one page.
    let core = |ty: FieldType| FIELDS.iter().filter(move |f| f.core && f.ty == ty).map(|f| f.name);
    for d in core(FieldType::Date).filter(|d| truthy(page, d)) {
        let value = text_of(page, d);
        if !is_date(&value) {
            found.push(Finding::error(rules::DATE, path, format!("{d} '{value}' is not an ISO YYYY-MM-DD date")));
        }
    }
    for lf in core(FieldType::List).filter(|lf| matches!(page.get(lf), Some(Value::Text(_)))) {
        found.push(Finding::error(rules::LIST, path, format!("{lf} must be a list")));
    }
    if truthy(page, "progress") && has_tracker_link(page) {
        let why = format!(
            "'progress' on a tracker-linked page (v14) — the tracker holds the standings. Lift anything that is \
             judgment rather than a reading into the body or `next`, then `pinax unset {} progress`",
            stem(path.as_str())
        );
        found.push(Finding::error(rules::TRACKED_PROGRESS, path, why));
    }
}

/// What a page's status implies and it lacks: a timeline's dates, a live goal's `due` and `parent`.
fn status_findings(path: &RelPath, page: &Page, found: &mut Vec<Finding>) {
    let kind = page.text("kind").and_then(|k| k.parse::<Kind>().ok());
    let status = page.text("status").and_then(|s| s.parse::<Status>().ok());
    let timeline = kind.is_some_and(|k| TIMELINE_KINDS.contains(&k));
    let mut warn = |why: String| found.push(Finding::warning(rules::STATUS_IMPLIES, path, why));
    if timeline && status == Some(Status::Done) && !truthy(page, "finished") {
        warn("status done but no 'finished' date".to_owned());
    }
    if timeline && status == Some(Status::Active) && !truthy(page, "started") {
        warn("status active but no 'started' date".to_owned());
    }
    let live_goal = kind == Some(Kind::Goal) && status.is_some_and(|s| LIVE_STATUSES.contains(&s));
    if live_goal && !truthy(page, "due") {
        warn("live goal with no 'due' — due is the end of its horizon (the quarter, half or year)".to_owned());
    }
    if live_goal && !truthy(page, "parent") {
        let slug = stem(path.as_str());
        warn(format!("live goal with no 'parent' — name the area it serves (pinax set {slug} parent <area>)"));
    }
}

/// A digest's pin to the raw file it compiles, and a digest or event no `parent` reaches.
fn digest_findings(path: &RelPath, page: &Page, store: Store<'_>, found: &mut Vec<Finding>) {
    let digest = tagged(page, ShapeTag::Digest);
    if digest {
        let source = text_of(page, "source");
        let raw = raw_file(&source, store.listed);
        if !truthy(page, "source") {
            found.push(Finding::error(rules::DIGEST_PIN, path, "digest without 'source' — the raw/ file it compiles"));
        } else if raw.is_none() {
            let why = format!("digest source {source} is not a raw/ markdown file");
            found.push(Finding::error(rules::DIGEST_PIN, path, why));
        }
        let pinned = text_of(page, "sha256");
        let valid = pinned.len() == 64 && pinned.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if !valid {
            found.push(Finding::error(rules::DIGEST_PIN, path, "digest without a valid 'sha256' of its source"));
        } else if let Some(raw) = raw
            && let Ok(bytes) = store.files.read_bytes(&raw)
            && sha256_hex(&bytes) != pinned
        {
            let why = format!(
                "{raw} changed since it was digested — raw/ is immutable: restore it from git, or capture the new \
                 version as its own raw file and digest that"
            );
            found.push(Finding::warning(rules::DIGEST_DRIFT, path, why));
        }
    }
    if (digest || tagged(page, ShapeTag::Event)) && !truthy(page, "parent") {
        let what = if digest { "digest" } else { "event" };
        let why = format!("{what} with no 'parent' — it is out of index.md, so its parent is the only way to reach it");
        found.push(Finding::warning(rules::UNREACHED, path, why));
    }
}

/// The values of a reference field: a list's items, or a single value when it is not empty (brain's `_ref_values`).
pub(crate) fn ref_values(value: Option<&Value>) -> Vec<&str> {
    match value {
        Some(Value::List(items)) => items.iter().map(String::as_str).collect(),
        Some(Value::Text(v)) if !v.is_empty() => vec![v.as_str()],
        _ => Vec::new(),
    }
}

/// Whether the page's tags hold `tag`, as brain's `in` reads tags written as text (a substring).
fn carries(page: &Page, tag: ShapeTag) -> bool {
    match page.get("tags") {
        Some(Value::Text(t)) => t.contains(tag.name()),
        _ => tags(page).iter().any(|t| t == tag.name()),
    }
}

/// The errors for a `with` or `subject` that names a page without the tag its field refers to (a person), over
/// `pages`, the store's pages with frontmatter in discovery's order (brain's `_ref_findings`).
pub fn refers_to(pages: &[(RelPath, Page)]) -> Vec<Finding> {
    let index = RefIndex::of(pages);
    let mut found = Vec::new();
    for (path, page) in pages {
        for name in ["with", "subject"] {
            let Some(tag) = crate::fields::field(name).and_then(|f| f.refers_to) else { continue };
            for reference in ref_values(page.get(name)).into_iter().filter(|r| strip(r) != "me") {
                if index.resolve(reference).is_some_and(|(_, target)| !carries(target, tag)) {
                    let why = format!(
                        "'{name}' names [[{}]], which is not a {tag} page (tag {tag})",
                        ref_target(reference),
                        tag = tag.name()
                    );
                    found.push(Finding::error(rules::REFERS_TO, path, why));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::frontmatter::parse;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn said(found: &[Finding]) -> Vec<String> {
        found.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_raw_file_is_dated_by_its_name() {
        let on = |p: &str| named_date(&path(p)).map(|d| d.to_string());
        assert_eq!(on("raw/2026-11-30-notes.md").as_deref(), Some("2026-11-30"));
        assert_eq!(on("raw/2026-13-30-notes.md"), None);
        assert_eq!(on("raw/notes.md"), None);
        assert_eq!(on("raw/2026-11-30.md"), None);
    }

    #[test]
    fn the_buckets_say_what_is_judged() {
        assert_eq!(judged(&path("projects/p.md")), Some(true));
        assert_eq!(judged(&path("resources/r.md")), Some(false));
        assert_eq!(judged(&path("projects/sub/p.md")), Some(false));
        assert_eq!(judged(&path("raw/r.md")), None);
        assert_eq!(judged(&path("index.md")), None);
    }

    #[test]
    fn the_patterns_compile() {
        for p in [FORGE_ISSUE_PATH, ISSUE_KEY_ENTRY, URL] {
            assert!(Regex::new(p).is_ok(), "{p}");
        }
    }

    #[test]
    fn a_tracker_is_a_tracker_host_a_forge_issue_or_an_issue_key() {
        let linked = |entry: &str| {
            let page = parse(&format!("---\nlinks:\n  - {entry}\n---\n")).expect("a page");
            has_tracker_link(&page)
        };
        assert!(linked("https://team.linear.app/x"));
        assert!(linked("https://GitLab.com/o/r/merge_requests/3"));
        assert!(linked("see https://codeberg.org/o/r/milestones/1"));
        assert!(linked("AB-1 anything"));
        assert!(!linked("https://notlinear.app/x"));
        assert!(!linked("https://github.com/o/r/blob/main/issues.md"));
        assert!(!linked("ABCDEF-1 too long a key"));
    }

    #[test]
    fn a_reference_s_target_drops_its_brackets_label_and_heading() {
        assert_eq!(ref_target(" [[a/b|label]] "), "a/b");
        assert_eq!(ref_target("[[x#h]]"), "x");
        assert_eq!(ref_target("bare"), "bare");
    }

    #[test]
    fn a_digest_s_raw_file_is_under_raw() {
        let listed = [path("raw/a/x.md"), path("raw/y.md"), path("raw/b/y.md"), path("notes/z.md")];
        assert_eq!(raw_file("[[x]]", &listed), Some(path("raw/a/x.md")));
        assert_eq!(raw_file("[[y]]", &listed), None, "two raw files have the stem");
        assert_eq!(raw_file("[[raw/y]]", &listed), Some(path("raw/y.md")));
        assert_eq!(raw_file("[[notes/z]]", &listed), None);
        assert_eq!(raw_file("[[raw/../notes/z]]", &listed), None);
        assert_eq!(raw_file("[[]]", &listed), None);
    }

    #[test]
    fn a_digest_drifts_when_its_raw_file_changes() {
        let files = MemoryStore::new().with(path("raw/x.md"), "raw text\n");
        let listed = [path("raw/x.md")];
        let store = Store { files: &files, listed: &listed };
        let digest = |sha: &str| {
            parse(&format!(
                "---\ntitle: T\nkind: resource\nstatus: idea\ncreated: 2026-01-01\nupdated: 2026-01-01\ntags: \
                 [digest]\nparent: \"[[p]]\"\nsource: \"[[x]]\"\nsha256: {sha}\n---\n"
            ))
            .expect("a page")
        };
        let at = path("resources/d.md");
        let pinned = digest("72cb45cc2e6f9cdb33f51b8871e80e4eed2e29655e2bac0002f7f58470871382");
        assert_eq!(
            said(&validate_page(&at, Some(&pinned), false, &BTreeSet::new(), store, None)),
            Vec::<String>::new()
        );
        let drifted = digest(&"a".repeat(64));
        assert_eq!(
            said(&validate_page(&at, Some(&drifted), false, &BTreeSet::new(), store, None)),
            ["resources/d.md: raw/x.md changed since it was digested — raw/ is immutable: restore it from git, or \
              capture the new version as its own raw file and digest that"]
        );
    }

    #[test]
    fn with_names_a_person() {
        let page = |text: &str| parse(text).expect("a page");
        let pages = vec![
            (path("resources/pat.md"), page("---\ntags: [person]\n---\n")),
            (path("resources/doc.md"), page("---\ntags: person-ish\n---\n")),
            (path("resources/x.md"), page("---\ntags: [org]\n---\n")),
            (
                path("resources/s.md"),
                page("---\nwith:\n  - \"[[pat]]\"\n  - \"[[x]]\"\n  - \"[[doc]]\"\n  - \"[[nobody]]\"\n---\n"),
            ),
        ];
        assert_eq!(
            said(&refers_to(&pages)),
            ["resources/s.md: 'with' names [[x]], which is not a person page (tag person)"]
        );
    }

    #[test]
    fn the_added_lines_are_those_the_index_inserts_or_replaces() {
        assert_eq!(added_lines(None, "a\nb\n"), BTreeSet::from([1, 2, 3]), "a page HEAD lacks: every line");
        assert_eq!(added_lines(None, ""), BTreeSet::new());
        assert_eq!(added_lines(Some("a\nb\nc\n"), "a\nb\nc\n"), BTreeSet::new());
        assert_eq!(added_lines(Some("a\nb\nc\n"), "a\nx\nc\nd\n"), BTreeSet::from([2, 4]));
        assert_eq!(added_lines(Some("a\nb\nc\n"), "c\n"), BTreeSet::new(), "a deletion adds nothing");
        assert_eq!(added_lines(Some("a"), "a\n"), BTreeSet::from([1]), "a last line given its newline is changed");
    }
}
