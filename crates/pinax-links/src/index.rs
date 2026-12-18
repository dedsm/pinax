//! index.md's generated region (brain.py 3458–3569: `_select_quarter`, `_select_horizon`, `SECTIONS`, `_parent_slug`,
//! `_index_line`, `_reindex_render`): seven sections, one line per page, `- [[ref]] — `status` · `attention` —
//! summary`, a page under its parent when its parent is in the same section, `_(none)_` for an empty section.
//!
//! Person, org, event, digest and series pages are catalogued elsewhere and never listed; a page without frontmatter
//! is not listed. A line holds no quiet marker or anything else that depends on the date or the configuration: the
//! index is committed.

use std::collections::BTreeSet;

use pinax_pages::discover;
use pinax_pages::page::{Value, strip};
use pinax_pages::resolve::ref_target;
use pinax_pages::schema::{Bucket, Horizon, ShapeTag, Status};

use crate::generated::{Catalog, Entry};

/// What reindex starts an index.md from when the store has none (brain's, its name renamed).
pub const HEAD: &str =
    "# Index — Pinax Store\n\nMaster catalog. One line per page.\n\n**▶ Current focus:** [[now]]\n\n";

/// The statuses of work not finished.
const LIVE: &[Status] = &[Status::Idea, Status::Planned, Status::Active, Status::Blocked];

/// The statuses of work put away.
const FINISHED: &[Status] = &[Status::Done, Status::Archived];

/// Which of a section's candidates it lists.
#[derive(Clone, Copy)]
enum Select {
    All,
    /// Goals reaching a quarter.
    Quarter,
    /// Goals reaching further, and every goal below one.
    Horizon,
}

/// A section: its title, the buckets its pages come from, the statuses it lists (none: every status but the
/// finished ones), and which of those it keeps.
struct Section {
    title: &'static str,
    buckets: &'static [Bucket],
    statuses: Option<&'static [Status]>,
    select: Select,
}

/// The sections, in order (brain's `SECTIONS`). archive/ pages belong in the Archive section whatever their status.
const SECTIONS: &[Section] = &[
    Section { title: "Goals (this quarter)", buckets: &[Bucket::Goals], statuses: Some(LIVE), select: Select::Quarter },
    Section {
        title: "Horizon (beyond the quarter)",
        buckets: &[Bucket::Goals],
        statuses: Some(LIVE),
        select: Select::Horizon,
    },
    Section { title: "Areas (ongoing)", buckets: &[Bucket::Areas], statuses: None, select: Select::All },
    Section { title: "Projects (end-stated)", buckets: &[Bucket::Projects], statuses: Some(LIVE), select: Select::All },
    Section { title: "Maps of Content", buckets: &[Bucket::Mocs], statuses: None, select: Select::All },
    Section { title: "Resources", buckets: &[Bucket::Resources], statuses: None, select: Select::All },
    Section {
        title: "Archive",
        buckets: &[Bucket::Goals, Bucket::Projects, Bucket::Areas, Bucket::Mocs, Bucket::Resources, Bucket::Archive],
        statuses: Some(FINISHED),
        select: Select::All,
    },
];

/// The bucket `entry` is in.
fn bucket(entry: &Entry) -> Option<Bucket> {
    discover::bucket_of(&entry.path)
}

/// Its status, as brain's `fields.get("status", "")` reads it.
fn status(entry: &Entry) -> String {
    entry.page.as_ref().and_then(|p| p.get("status")).map(|v| v.to_python_str()).unwrap_or_default()
}

/// Whether `named` is one of `statuses`.
fn among(named: &str, statuses: &[Status]) -> bool {
    statuses.iter().any(|s| s.name() == named)
}

/// Whether a section listing `statuses` lists `entry`, from `from`.
fn in_section(entry: &Entry, statuses: Option<&[Status]>, from: Bucket) -> bool {
    if entry.page.is_none() || catalogued_elsewhere(entry) {
        return false;
    }
    let status = status(entry);
    match statuses {
        // A page filed under archive/ is archived by where it is.
        Some(statuses) => from == Bucket::Archive || among(&status, statuses),
        None => !among(&status, FINISHED),
    }
}

/// Whether `entry` is listed by a directory or by its parent rather than by the index (brain's
/// `is_catalogued_elsewhere`): a shape tag catalogued elsewhere is an item of its `tags`. brain intersects the shapes
/// with `set(tags)`, which for a `tags` written as text is its characters, so such a page is never catalogued
/// elsewhere (where `has_tag`, which the directories use, finds a tag as a part of the text).
fn catalogued_elsewhere(entry: &Entry) -> bool {
    let Some(Value::List(tags)) = entry.page.as_ref().and_then(|p| p.get("tags")) else { return false };
    ShapeTag::ALL.iter().any(|shape| shape.catalogued_elsewhere() && tags.iter().any(|t| t == shape.name()))
}

/// The goal `entry`'s horizon.
fn horizon(entry: &Entry) -> Horizon {
    entry.page.as_ref().map_or(Horizon::Quarter, Horizon::of)
}

/// The bare slug of `entry`'s parent, whatever form its `parent` takes: `[[hub]]`, `[[bucket/dir/hub]]`, padded or
/// bare (brain's `_parent_slug`).
fn parent_slug(entry: &Entry) -> String {
    let value = entry.value("parent").unwrap_or_default();
    let target = ref_target(&value);
    strip(target.rsplit('/').next().unwrap_or_default()).to_owned()
}

/// The goals of `candidates` that a section keeps.
fn select(candidates: Vec<&Entry>, select: Select) -> Vec<&Entry> {
    match select {
        Select::All => candidates,
        Select::Quarter => candidates.into_iter().filter(|e| horizon(e) == Horizon::Quarter).collect(),
        Select::Horizon => {
            let mut keep: BTreeSet<&str> =
                candidates.iter().filter(|e| horizon(e) != Horizon::Quarter).map(|e| e.slug()).collect();
            loop {
                let below: Vec<&str> = candidates
                    .iter()
                    .filter(|e| !keep.contains(e.slug()) && keep.contains(parent_slug(e).as_str()))
                    .map(|e| e.slug())
                    .collect();
                if below.is_empty() {
                    break;
                }
                keep.extend(below);
            }
            candidates.into_iter().filter(|e| keep.contains(e.slug())).collect()
        }
    }
}

/// `entry`'s line, `depth` levels in.
fn line(entry: &Entry, depth: usize, catalog: &Catalog) -> String {
    let attention = entry.value("attention").map(|a| format!(" · `{a}`")).unwrap_or_default();
    let summary = entry.value("summary").or_else(|| entry.value("title")).unwrap_or_else(|| entry.slug().to_owned());
    format!(
        "{}- [[{}]] — `{}`{attention} — {summary}",
        "  ".repeat(depth),
        catalog.reference(&entry.path),
        status(entry)
    )
}

/// Appends `entry`'s line and, under it, its children's among `candidates`, `seen` the pages above it.
fn emit(
    entry: &Entry,
    depth: usize,
    seen: &BTreeSet<&str>,
    candidates: &[&Entry],
    catalog: &Catalog,
    lines: &mut Vec<String>,
) {
    lines.push(line(entry, depth, catalog));
    for child in candidates {
        if parent_slug(child) == entry.slug() && !seen.contains(child.path.as_str()) {
            let mut below = seen.clone();
            below.insert(child.path.as_str());
            emit(child, depth + 1, &below, candidates, catalog, lines);
        }
    }
}

/// The region's text, between its markers, and the slugs of the pages it lists without a summary (a page once for
/// each section that lists it).
pub fn render(catalog: &Catalog) -> (String, Vec<String>) {
    let mut missing_summary = Vec::new();
    let mut blocks = Vec::new();
    for section in SECTIONS {
        let candidates: Vec<&Entry> = section
            .buckets
            .iter()
            .flat_map(|&b| {
                catalog.pages().iter().filter(move |e| bucket(e) == Some(b) && in_section(e, section.statuses, b))
            })
            .collect();
        let candidates = select(candidates, section.select);
        let present: BTreeSet<&str> = candidates.iter().map(|e| e.slug()).collect();
        missing_summary.extend(candidates.iter().filter(|e| e.value("summary").is_none()).map(|e| e.slug().to_owned()));
        let mut lines = vec![format!("## {}", section.title), String::new()];
        let mut emitted = 0;
        for entry in &candidates {
            if present.contains(parent_slug(entry).as_str()) {
                continue;
            }
            emitted += 1;
            emit(entry, 0, &BTreeSet::from([entry.path.as_str()]), &candidates, catalog, &mut lines);
        }
        if emitted == 0 {
            lines.push("_(none)_".to_owned());
        }
        blocks.push(lines.join("\n"));
    }
    (blocks.join("\n\n"), missing_summary)
}

#[cfg(test)]
mod tests {
    use pinax_kernel::relpath::RelPath;

    use super::*;

    fn entry(path: &str, fm: &str) -> Entry {
        let text = if fm.is_empty() { String::new() } else { format!("---\n{fm}\n---\n") };
        Entry::new(RelPath::new(path).expect("a path"), text)
    }

    fn section<'a>(body: &'a str, title: &str) -> Vec<&'a str> {
        let start = body.find(&format!("## {title}\n\n")).expect("the section") + title.len() + 5;
        body[start..].split("\n\n").next().unwrap_or_default().lines().collect()
    }

    #[test]
    fn a_parent_is_read_whatever_form_it_takes() {
        for parent in ["\"[[hub]]\"", "\"[[goals/dir/hub]]\"", "\" [[ hub#x|y ]] \"", "hub", "\"[[a/hub|label]]\""] {
            assert_eq!(parent_slug(&entry("projects/p.md", &format!("parent: {parent}"))), "hub", "{parent}");
        }
        assert_eq!(parent_slug(&entry("projects/p.md", "title: x")), "");
    }

    #[test]
    fn a_parent_cycle_ends_where_it_started() {
        let pages = vec![
            entry("projects/a.md", "title: A\nstatus: active\nparent: \"[[b]]\""),
            entry("projects/b.md", "title: B\nstatus: active\nparent: \"[[c]]\""),
            entry("projects/c.md", "title: C\nstatus: active\nparent: \"[[x]]\""),
            entry("projects/d.md", "title: D\nstatus: active\nparent: \"[[d]]\""),
        ];
        let catalog = Catalog::of(pages, &[]);
        let (body, missing) = render(&catalog);
        assert_eq!(
            section(&body, "Projects (end-stated)"),
            ["- [[c]] — `active` — C", "  - [[b]] — `active` — B", "    - [[a]] — `active` — A"],
            "a page that is its own parent is listed nowhere, as brain lists it"
        );
        assert_eq!(missing, ["a", "b", "c", "d"]);
    }

    #[test]
    fn a_shape_tag_written_as_text_keeps_a_page_in_the_index() {
        let pages = vec![
            entry("projects/a.md", "title: A\nstatus: active\ntags: organisation"),
            entry("projects/b.md", "title: B\nstatus: active\ntags: [org]"),
            entry("projects/c.md", "title: C\nstatus: active\ntags: [organisation]"),
        ];
        let (body, _) = render(&Catalog::of(pages, &[]));
        assert_eq!(section(&body, "Projects (end-stated)"), ["- [[a]] — `active` — A", "- [[c]] — `active` — C"]);
    }

    #[test]
    fn a_status_outside_the_schema_keeps_a_page_out_of_a_sections_list() {
        let pages = vec![
            entry("projects/a.md", "title: A\nstatus: wip"),
            entry("areas/b.md", "title: B\nstatus: wip"),
            entry("projects/c.md", "title: C"),
        ];
        let (body, _) = render(&Catalog::of(pages, &[]));
        assert_eq!(section(&body, "Projects (end-stated)"), ["_(none)_"]);
        assert_eq!(section(&body, "Areas (ongoing)"), ["- [[b]] — `wip` — B"]);
    }
}
