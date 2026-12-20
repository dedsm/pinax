//! The pages an undecided workspace looks like, best first, and the live areas (brain.py 13534–13562 `_ws_suggest`,
//! 13589–13591): the repository's name (or the folder's) in a page's slug or title counts 10, in its `links` 5, and each
//! mention in its body 1, at most 4; a page needs 2 to be suggested (one passing mention of a common word is no lead),
//! and at most 5 are. A finished page, a MOC and the shapes catalogued elsewhere are never suggested.

use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, Value, reference, stem};
use pinax_pages::schema::{Kind, LIVE_STATUSES, ShapeTag};
use regex::Regex;

use crate::claims::{Pages, finished};
use crate::identity::{Kind as WsKind, Workspace};

/// The workspace's name as a whole word, in any case: not next to a letter or a digit.
///
/// Our own scan over the regex crate's matches (D-003): brain's pattern bounds the word with lookarounds
/// (`(?<![a-z0-9])…(?![a-z0-9])`), which the regex crate does not have; a match that fails a bound is dropped and the
/// scan resumes one character on, as Python's search and findall do. fancy-regex has lookarounds, but a second regex
/// engine (a backtracking one) for two one-character bounds costs more than these few lines; and bounding the word by
/// consuming its neighbours (`(?:^|[^a-z0-9])…`) would miss a word whose left neighbour ended the match before.
struct Word(Regex);

impl Word {
    fn new(base: &str) -> Word {
        let re = Regex::new(&format!("(?i){}", regex::escape(base)))
            .unwrap_or_else(|e| unreachable!("an escaped word is a valid pattern: {e}"));
        Word(re)
    }

    /// How many times the word stands in `text`, the matches not overlapping.
    fn count(&self, text: &str) -> usize {
        let bound = |c: Option<char>| c.is_none_or(|c| !c.is_ascii_alphanumeric());
        let (mut n, mut at) = (0, 0);
        while let Some(m) = self.0.find_at(text, at) {
            if bound(text[..m.start()].chars().next_back()) && bound(text[m.end()..].chars().next()) {
                n += 1;
                at = m.end();
            } else {
                at = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
            }
            if at > text.len() {
                break;
            }
        }
        n
    }

    fn in_text(&self, text: &str) -> bool {
        self.count(text) > 0
    }
}

/// Whether the page is catalogued somewhere other than index.md (a person, an org, an event, a digest, a series).
fn catalogued_elsewhere(page: &Page) -> bool {
    ShapeTag::ALL.iter().any(|tag| tag.catalogued_elsewhere() && tag.on(page))
}

/// The live pages that look like the workspace's home, best first: each as a link names it.
pub fn suggest(ws: &Workspace, pages: &Pages) -> Vec<String> {
    let base = if ws.kind == WsKind::Git && ws.key.starts_with("git:") {
        ws.root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    } else {
        let head = ws.key.split("//").next().unwrap_or_default().trim_end_matches('/');
        head.rsplit('/').next().unwrap_or_default().to_owned()
    };
    let base = base.to_lowercase();
    if base.chars().count() < 3 {
        return Vec::new();
    }
    let word = Word::new(&base);
    let mut scored: Vec<(usize, &str)> = pages
        .iter()
        .filter(|(path, page)| {
            !finished(path, page) && !catalogued_elsewhere(page) && page.text("kind") != Some(Kind::Moc.name())
        })
        .filter_map(|(path, page)| {
            let score = score(&word, &ws.key, path, page);
            (score >= 2).then(|| (score, reference(path.as_str())))
        })
        .collect();
    scored.sort_by(|(s1, r1), (s2, r2)| s2.cmp(s1).then_with(|| r1.cmp(r2)));
    scored.into_iter().take(5).map(|(_, r)| r.to_owned()).collect()
}

/// How much the page at `path` looks like the home of the workspace `key`, whose name is `word`.
fn score(word: &Word, key: &str, path: &RelPath, page: &Page) -> usize {
    let mut score = 0;
    let title = page.get("title").map(Value::to_python_str).unwrap_or_default();
    if word.in_text(stem(path.as_str())) || word.in_text(&title) {
        score += 10;
    }
    let links = match page.get("links") {
        Some(Value::List(items)) => items.as_slice(),
        _ => &[],
    };
    if links.iter().any(|x| word.in_text(x) || x.contains(key)) {
        score += 5;
    }
    score + word.count(page.body()).min(4)
}

/// The live areas, each as a link names it, in the store's order.
pub fn areas(pages: &Pages) -> Vec<String> {
    let live = LIVE_STATUSES.map(|s| s.name());
    pages
        .iter()
        .filter(|(_, page)| {
            page.text("kind") == Some(Kind::Area.name()) && page.text("status").is_some_and(|s| live.contains(&s))
        })
        .map(|(path, _)| reference(path.as_str()).to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::claims::tests::read;

    fn ws(key: &str, root: &str, kind: WsKind) -> Workspace {
        Workspace { key: key.to_owned(), sub: String::new(), root: PathBuf::from(root), kind }
    }

    #[test]
    fn the_word_stands_alone() {
        let w = Word::new("tool");
        assert_eq!(w.count("tool, Tools, TOOL-kit, retool, tool9, the tool."), 3);
        assert_eq!(w.count("tooltool tool"), 1);
        assert_eq!(w.count("é tool é"), 1);
        assert!(!w.in_text(""));
    }

    #[test]
    fn pages_are_ranked_by_where_the_name_stands() {
        let fm = |title: &str, kind: &str, status: &str, extra: &str, body: &str| {
            format!("---\ntitle: {title}\nkind: {kind}\nstatus: {status}\n{extra}---\n{body}")
        };
        let pages = read(&[
            ("projects/widget.md", fm("W", "project", "active", "", "")),
            ("projects/b.md", fm("The Widget", "project", "active", "", "")),
            ("projects/c.md", fm("C", "project", "active", "links:\n  - https://x/acme/widget\n", "")),
            ("projects/d.md", fm("D", "project", "active", "", "widget widget widget widget widget\n")),
            ("projects/e.md", fm("E", "project", "active", "", "a widget\n")),
            ("projects/f.md", fm("F", "project", "active", "links:\n  - see github.com/acme/widget\n", "")),
            ("projects/old-widget.md", fm("O", "project", "done", "", "")),
            ("mocs/widget-map.md", fm("M", "moc", "active", "", "")),
            ("resources/widget-x.md", fm("P", "resource", "active", "tags: [person]\n", "")),
            ("areas/a2.md", fm("A2", "area", "blocked", "", "")),
            ("areas/a1.md", fm("A1", "area", "idea", "", "")),
        ]);
        let git = ws("github.com/acme/widget", "/h/w", WsKind::Git);
        assert_eq!(suggest(&git, &pages), ["b", "widget", "c", "f", "d"]);
        // a root-commit identity goes by its folder's name; a short one by nothing
        assert_eq!(suggest(&ws("git:0123456789ab", "/h/widget", WsKind::Git), &pages).len(), 5);
        assert_eq!(suggest(&ws("~/ab", "/h/ab", WsKind::Path), &pages), Vec::<String>::new());
        assert_eq!(areas(&pages), ["a2"]);
    }
}
