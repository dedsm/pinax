//! The link lint and backlinks (brain.py 1780–1790, 1862–1945 and 2211–2265: `_LINT_EXEMPT_*`, `_store_md_files`,
//! `_lint_sources`, `_link_universe`, `_link_problem`, `_link_lint`; 10621–10636: `_backlink_pages`).
//!
//! The lint is whole-store and deterministic: a link breaks when another file is deleted or renamed, so linting a
//! subset could vouch for nothing. What a link may name is every markdown file of the store (what git sees, never
//! under a hidden directory or tmp/): a bare target by its stem, which must be one file's, a path target by its path
//! without `.md`. The sources are the pages, in discovery's order, then index.md and PERSONAL.md (the owner's
//! instructions link to fact pages); a source that cannot be read is skipped, as the health and check report it, but
//! index.md or PERSONAL.md still ciphertext stops the lint (brain let `StoreLocked` reach its `main`). log.md, the
//! manual's files, raw/ and log-archive/ are never linted: their links are examples or history.
//!
//! The messages are the published text of `pinax links` and of `check` (the lint's findings), brain's words.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pinax_kernel::finding::{Finding, FindingSource, Rule};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, stem};
use pinax_pages::schema::PERSONAL_FILE;

use crate::verbatim::lintable;
use crate::wikilink::{is_external, markdown_targets, page_targets};

/// The sources linted beside the pages, in order.
pub const EXTRA_SOURCES: [RelPath; 2] = [RelPath::from_static("index.md"), PERSONAL_FILE];

/// The root's files that carry example links (the manual and the README): never linted, never rewritten by `mv`.
pub(crate) const EXAMPLE_FILES: [&str; 3] = ["AGENTS.md", "CLAUDE.md", "README.md"];

/// History whose links may outlive their targets: never linted.
const LOG_FILE: &str = "log.md";

/// Directories never linted: raw/ is immutable, log-archive/ is history.
const EXEMPT_DIRS: [&str; 2] = ["raw", "log-archive"];

/// What is wrong with one link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A wikilink no file answers (an error).
    Broken { target: String },
    /// A bare wikilink several files' stems answer, each named (an error).
    Ambiguous { target: String, matches: Vec<String> },
    /// A markdown link to a relative path (a warning).
    RelativeMarkdown { target: String },
}

/// A link's problem, and the file that holds the link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkProblem {
    pub path: RelPath,
    pub problem: Problem,
}

/// What the lint found: the errors (broken and ambiguous links) and the warnings (relative markdown links), each in
/// the sources' order, a source's targets sorted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub errors: Vec<LinkProblem>,
    pub warnings: Vec<LinkProblem>,
}

/// A source the lint had to read that is still ciphertext: index.md or PERSONAL.md.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StillCiphertext(pub RelPath);

/// The files a link may name: their stems, each with the files that have it, and their paths without `.md`.
struct Universe {
    stems: BTreeMap<String, Vec<String>>,
    paths: BTreeSet<String>,
}

impl Universe {
    /// The markdown files among `files` that are not out of the store.
    fn of(files: &[RelPath]) -> Universe {
        let mut universe = Universe { stems: BTreeMap::new(), paths: BTreeSet::new() };
        for file in files.iter().filter(|f| !discover::is_out(f)) {
            let Some(path) = file.as_str().strip_suffix(".md") else { continue };
            if universe.paths.insert(path.to_owned()) {
                universe.stems.entry(stem(file.as_str()).to_owned()).or_default().push(file.as_str().to_owned());
            }
        }
        universe
    }

    /// Why `[[target]]` does not resolve, or `None` when it does.
    fn problem(&self, target: &str) -> Option<Problem> {
        if target.contains('/') {
            return (!self.paths.contains(target)).then(|| Problem::Broken { target: target.to_owned() });
        }
        match self.stems.get(target).map(Vec::as_slice) {
            None | Some([]) => Some(Problem::Broken { target: target.to_owned() }),
            Some([_]) => None,
            Some(hits) => {
                let mut matches = hits.to_vec();
                matches.sort();
                Some(Problem::Ambiguous { target: target.to_owned(), matches })
            }
        }
    }
}

/// A file read for its links: its frontmatter, when it has some, and its text.
struct Source {
    path: RelPath,
    page: Option<Page>,
    text: String,
}

impl Source {
    /// The file at `path`, or why it could not be read.
    fn read(files: &dyn StoreFiles, path: &RelPath) -> Result<Source, ReadError> {
        let text = files.read_text(path)?;
        Ok(Source { path: path.clone(), page: parse(&text), text })
    }

    /// Its body: after the frontmatter, or the whole text without any.
    fn body(&self) -> &str {
        self.page.as_ref().map_or(&self.text, Page::body)
    }

    /// Every wikilink target it carries.
    fn targets(&self) -> BTreeSet<String> {
        page_targets(self.page.as_ref(), self.body())
    }
}

/// Whether the lint never reads the file at `path`.
fn is_exempt(path: &RelPath) -> bool {
    let p = path.as_str();
    EXAMPLE_FILES.contains(&p)
        || p == LOG_FILE
        || EXEMPT_DIRS.iter().any(|d| p.strip_prefix(d).is_some_and(|rest| rest.starts_with('/')))
}

/// The pages among `listed` that can be read, in discovery's order.
fn readable_pages(listed: &[RelPath], files: &dyn StoreFiles) -> Vec<Source> {
    discover::pages(listed).iter().filter_map(|p| Source::read(files, p).ok()).collect()
}

/// The error on the file at `path` when the wikilink target `target` it holds names no single markdown file among
/// `listed` (what git sees), as `check` reports it: what a writer asks of a reference it is about to save.
pub fn unresolved(listed: &[RelPath], path: &RelPath, target: &str) -> Option<Finding> {
    Universe::of(listed).problem(target).map(|problem| unresolved_finding(path, &problem))
}

/// The link lint of the store whose files are `files`, those git sees (its PageUniverse) being `listed`.
pub fn lint(listed: &[RelPath], files: &dyn StoreFiles) -> Result<Report, StillCiphertext> {
    let known = Universe::of(listed);
    let mut sources = readable_pages(listed, files);
    // Only as git sees them: the universe holds no link out of the store and no device, which a read would follow.
    for extra in EXTRA_SOURCES.into_iter().filter(|extra| listed.contains(extra)) {
        match Source::read(files, &extra) {
            Ok(source) => sources.push(source),
            Err(ReadError::Locked) => return Err(StillCiphertext(extra)),
            Err(_) => {}
        }
    }
    let mut report = Report::default();
    for source in sources.iter().filter(|s| !is_exempt(&s.path)) {
        for target in source.targets() {
            if let Some(problem) = known.problem(&target) {
                report.errors.push(LinkProblem { path: source.path.clone(), problem });
            }
        }
        for target in markdown_targets(&lintable(source.body())) {
            if !is_external(target) {
                let problem = Problem::RelativeMarkdown { target: target.to_owned() };
                report.warnings.push(LinkProblem { path: source.path.clone(), problem });
            }
        }
    }
    Ok(report)
}

/// A page that links to another, and its frontmatter when it has some.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backlink {
    pub path: RelPath,
    pub page: Option<Page>,
}

/// The pages that link to the file at `to` (by its stem or by its path), sorted by path; `to` itself is none. A page
/// that cannot be read is skipped, as the health and check report it. `listed` is the files git sees.
pub fn backlinks(to: &RelPath, listed: &[RelPath], files: &dyn StoreFiles) -> Vec<Backlink> {
    let by_stem = stem(to.as_str());
    let by_path = to.as_str().strip_suffix(".md").unwrap_or(to.as_str());
    let mut hits: Vec<Backlink> = readable_pages(listed, files)
        .into_iter()
        .filter(|s| &s.path != to)
        .filter(|s| {
            let targets = s.targets();
            targets.contains(by_stem) || targets.contains(by_path)
        })
        .map(|s| Backlink { path: s.path, page: s.page })
        .collect();
    hits.sort_by(|a, b| a.path.cmp(&b.path));
    hits
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Broken { target } => write!(f, "broken link [[{target}]] — no such page"),
            Problem::Ambiguous { target, matches } => {
                write!(f, "ambiguous link [[{target}]] — matches {}; use the path form", matches.join(", "))
            }
            Problem::RelativeMarkdown { target } => write!(
                f,
                "relative markdown link ({target}) — internal links are [[wikilinks]], external ones full URLs; a \
                 relative path breaks silently when either side moves"
            ),
        }
    }
}

impl fmt::Display for LinkProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.problem)
    }
}

/// A wikilink no file answers, or several do.
pub const UNRESOLVED_LINK: Rule = Rule::new("links.unresolved");

/// The error of a link in the file at `path` that names no single file.
fn unresolved_finding(path: &RelPath, problem: &Problem) -> Finding {
    Finding::error(UNRESOLVED_LINK, path, problem.to_string())
}

/// A markdown link to a relative path.
pub const RELATIVE_LINK: Rule = Rule::new("links.relative");

impl FindingSource for Report {
    /// The errors, then the warnings, as `check` reports them.
    fn findings(&self) -> Vec<Finding> {
        let errors = self.errors.iter().map(|p| unresolved_finding(&p.path, &p.problem));
        let warnings = self.warnings.iter().map(|p| Finding::warning(RELATIVE_LINK, &p.path, p.problem.to_string()));
        errors.chain(warnings).collect()
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{CRYPT_HEADER, MemoryStore};

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn store(files: &[(&str, &str)]) -> (Vec<RelPath>, MemoryStore) {
        let universe = files.iter().map(|(p, _)| path(p)).collect();
        let store = files.iter().fold(MemoryStore::new(), |s, (p, t)| s.with(path(p), *t));
        (universe, store)
    }

    fn said(files: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
        let (universe, store) = store(files);
        let report = lint(&universe, &store).expect("linted");
        let text = |ps: &[LinkProblem]| ps.iter().map(ToString::to_string).collect();
        (text(&report.errors), text(&report.warnings))
    }

    #[test]
    fn a_bare_target_needs_one_stem_and_a_path_target_its_path() {
        let files = [
            ("projects/l.md", "[[dup]] [[a]] [[projects/dup]] [[x/dup]] [[a.b]] [[.md]]\n"),
            ("projects/dup.md", ""),
            ("areas/dup.md", ""),
            ("raw/a.md", ""),
            ("raw/a.b.md", ""),
            ("projects/.md", ""),
        ];
        let (errors, warnings) = said(&files);
        assert_eq!(
            errors,
            [
                "projects/l.md: ambiguous link [[dup]] — matches areas/dup.md, projects/dup.md; use the path form",
                "projects/l.md: broken link [[x/dup]] — no such page",
            ]
        );
        assert!(warnings.is_empty());
    }

    #[test]
    fn exempt_sources_and_extra_sources() {
        assert!(is_exempt(&path("raw/x.md")) && is_exempt(&path("log-archive/2025.md")) && is_exempt(&path("log.md")));
        assert!(
            !is_exempt(&path("rawx/x.md")) && !is_exempt(&path("projects/log.md")) && !is_exempt(&path("index.md"))
        );
        let (errors, _) = said(&[("index.md", "[[i]]"), ("PERSONAL.md", "---\nparent: p\n---\n")]);
        assert_eq!(
            errors,
            ["index.md: broken link [[i]] — no such page", "PERSONAL.md: broken link [[p]] — no such page"]
        );
    }

    #[test]
    fn index_still_ciphertext_stops_the_lint_and_a_page_is_skipped() {
        let mut cipher = CRYPT_HEADER.to_vec();
        cipher.extend_from_slice(b"x");
        let universe = vec![path("projects/c.md"), path("index.md")];
        let files = MemoryStore::new().with(path("projects/c.md"), cipher.clone());
        assert_eq!(lint(&universe, &files), Ok(Report::default()));
        let files = files.with(path("index.md"), cipher);
        assert_eq!(lint(&universe, &files), Err(StillCiphertext(path("index.md"))));
    }

    #[test]
    fn relative_markdown_links_warn_outside_verbatim_spans() {
        let (errors, warnings) = said(&[("projects/l.md", "[a](b.md) `[c](d.md)` [e](https://x) [f](#g)\n")]);
        assert!(errors.is_empty());
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].starts_with("projects/l.md: relative markdown link (b.md) — internal links are"));
    }

    #[test]
    fn backlinks_by_stem_or_path_sorted_and_never_the_page_itself() {
        let (universe, store) = store(&[
            ("projects/p.md", "[[p]]"),
            ("projects/z.md", "[[projects/p]]"),
            ("areas/a.md", "[[p|x]]"),
            ("goals/g.md", "[[q]]"),
            ("index.md", "[[p]]"),
        ]);
        let found: Vec<String> =
            backlinks(&path("projects/p.md"), &universe, &store).into_iter().map(|b| b.path.to_string()).collect();
        assert_eq!(found, ["areas/a.md", "projects/z.md"]);
    }
}
