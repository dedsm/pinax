//! The directories, mocs/people.md and mocs/orgs.md (brain.py 3615–3731: `DIRECTORIES`, `PEOPLE_COL_RE`,
//! `_table_cells`, `_directory_render`): their tables are the author's, but the "Where they appear" column is a
//! projection of the link graph, which reindex regenerates in every table that has one. A row whose first cell links
//! a page carrying the directory's tag gets the pages that link to it (by its slug or its path), sorted, or `—`; a
//! row without such a page keeps what is typed.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use pinax_kernel::relpath::RelPath;
use pinax_pages::schema::ShapeTag;
use regex::Regex;

use crate::generated::{Catalog, Entry, GeneratedFile};
use crate::wikilink::{page_targets, wikilink_targets};

/// The people directory's path.
const PEOPLE: RelPath = RelPath::from_static("mocs/people.md");

/// The organisations directory's path.
const ORGS: RelPath = RelPath::from_static("mocs/orgs.md");

/// The meetings directory's path: the Meetings context generates it.
const MEETINGS: RelPath = RelPath::from_static("mocs/meetings.md");

/// The directories, each with the tag its rows' pages carry.
pub static DIRECTORIES: [Directory; 2] =
    [Directory { path: PEOPLE, tag: ShapeTag::Person }, Directory { path: ORGS, tag: ShapeTag::Org }];

/// The generated files whose links are no appearances: each directory links the pages of its entries' (an org's row
/// lists its people), and so does the meetings directory, which the Meetings context generates; counting them would
/// put one projection into another.
pub(crate) const NOT_APPEARANCES: [RelPath; 3] = [PEOPLE, ORGS, MEETINGS];

/// A header cell of the generated column.
static COLUMN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)where\s+they\s+appear").expect("a valid pattern"));

/// A table's separator row.
static SEPARATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\s|:-]+$").expect("a valid pattern"));

/// A wikilink inside a cell, whose pipes are no cell's.
static WIKILINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[[^\]\n]*\]\]").expect("a valid pattern"));

/// A directory MOC, and the tag its rows' pages carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directory {
    pub path: RelPath,
    pub tag: ShapeTag,
}

/// The cells of a table row, split on its pipes: a pipe inside a `[[wiki|link]]` and an escaped one (`\|`) split
/// nothing, and come back as they were when the cells are joined with `|`.
fn cells(row: &str) -> Vec<String> {
    let masked = row.replace("\\|", "\u{1}");
    let masked = WIKILINK.replace_all(&masked, |c: &regex::Captures<'_>| c[0].replace('|', "\u{0}"));
    masked.split('|').map(|c| c.replace('\u{0}', "|").replace('\u{1}', "\\|")).collect()
}

impl Directory {
    /// The appearances of each page carrying the tag, by its path without `.md`; and those pages by their slug.
    fn appearances<'a>(&self, catalog: &'a Catalog) -> (BTreeMap<String, String>, BTreeMap<&'a str, Vec<String>>) {
        let tag = self.tag.name();
        let listed: Vec<&Entry> = catalog.pages().iter().filter(|e| e.has_tag(tag)).collect();
        let sources: Vec<(&Entry, _)> = catalog
            .pages()
            .iter()
            .filter(|e| !NOT_APPEARANCES.contains(&e.path))
            .map(|e| (e, page_targets(e.page.as_ref(), e.body())))
            .collect();
        let mut by_slug: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let mut cells = BTreeMap::new();
        for entry in listed {
            let path = entry.path.as_str().strip_suffix(".md").unwrap_or(entry.path.as_str());
            let mut refs: Vec<&str> = sources
                .iter()
                .filter(|(s, targets)| {
                    s.path != entry.path && (targets.contains(entry.slug()) || targets.contains(path))
                })
                .map(|(s, _)| catalog.reference(&s.path))
                .collect();
            refs.sort_unstable();
            let cell = if refs.is_empty() {
                "—".to_owned()
            } else {
                refs.iter().map(|r| format!("[[{r}]]")).collect::<Vec<_>>().join(", ")
            };
            by_slug.entry(entry.slug()).or_default().push(path.to_owned());
            cells.insert(path.to_owned(), cell);
        }
        (cells, by_slug)
    }
}

impl GeneratedFile for Directory {
    fn path(&self) -> RelPath {
        self.path.clone()
    }

    fn render(&self, catalog: &Catalog, old: &str) -> Option<String> {
        let (appearances, by_slug) = self.appearances(catalog);
        let mut found = false;
        let mut column = None;
        let mut lines: Vec<String> = old.split('\n').map(str::to_owned).collect();
        for line in &mut lines {
            if !line.trim_start().starts_with('|') {
                column = None;
                continue;
            }
            let mut row = cells(line);
            let Some(at) = column else {
                column = row.iter().position(|c| COLUMN.is_match(c));
                found |= column.is_some();
                continue;
            };
            if SEPARATOR.is_match(line) || at >= row.len() || row.len() < 2 {
                continue;
            }
            let Some(target) = wikilink_targets(&row[1]).next() else { continue };
            let path = if target.contains('/') {
                Some(target.to_owned()).filter(|t| appearances.contains_key(t))
            } else {
                match by_slug.get(target).map(Vec::as_slice) {
                    Some([only]) => Some(only.clone()),
                    _ => None,
                }
            };
            let Some(cell) = path.and_then(|p| appearances.get(&p)) else { continue };
            row[at] = format!(" {cell} ");
            *line = row.join("|");
        }
        found.then(|| lines.join("\n"))
    }

    fn refreshed(&self) -> String {
        format!("refreshed 'Where they appear' in {}", self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rows_cells_keep_a_links_pipe_and_an_escaped_one() {
        let row = "| [[pat|Pat]] | a \\| b | c |";
        let split = cells(row);
        assert_eq!(split, ["", " [[pat|Pat]] ", " a \\| b ", " c ", ""]);
        assert_eq!(split.join("|"), row);
    }

    #[test]
    fn the_column_is_found_in_any_case_and_spacing() {
        for header in ["Where they appear", "where THEY  appear", "WHERE\tthey appear (generated)"] {
            assert!(COLUMN.is_match(header), "{header}");
        }
        assert!(!COLUMN.is_match("Where they work"));
    }
}
