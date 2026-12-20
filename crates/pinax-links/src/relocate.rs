//! Relocation: `pinax mv PAGE DEST` (brain.py 5051–5190, `cmd_mv`, with 1808–1823 `_sub_outside_verbatim` and
//! 4808–4818 `_rewritable_files`; the modules' rewrite is not carried over), and `rename`, several pages renamed at
//! once with each link keeping its form (4926–4943 `_link_rewriter`, what `mv --neutral` rewrites with; the names
//! are the Meetings context's to pick, and N2's commit plan its hook's).
//!
//! The mechanical half of archiving or renaming a page: without it, moving a page breaks every path-qualified
//! `[[bucket/slug]]` link to it, and renaming breaks the bare ones too. In brain's order: the page may move (a bucket
//! page, or a note leaving raw/ as an event page), the destination is `<bucket>/<slug>` under the slug whitelist `new`
//! uses, nothing is there, and a rename keeps stems store-unique both ways (the new stem is no other file's, and the
//! old one was no other file's, or the rewrite would take links meant for that file). Then every link to the page is
//! rewritten store-wide, textually and outside the verbatim spans, frontmatter included: its path form always, its
//! bare form on a rename, a padded `[[ x ]]` made tight. raw/ is immutable and the root's AGENTS.md, CLAUDE.md and
//! README.md carry example links, so they never change. The moved page's `updated` is stamped; its status or kind
//! is judged against the bucket, a note and never a refusal (judgment stays with the caller).
//!
//! Everything is computed before anything is written, so a refusal leaves the store as it was (brain moved the file
//! first, and refused an invalid adoption after it). The caller writes the files, removes the old path, rebuilds
//! index.md and prints the lines.

use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_pages::discover;
use pinax_pages::event;
use pinax_pages::frontmatter::{parse, serialize};
use pinax_pages::page::{Page, Value, reference, stem};
use pinax_pages::plan::Store;
use pinax_pages::resolve::shared_stems;
use pinax_pages::schema::{Bucket, Kind, Status};
use pinax_pages::slug::Slug;
use regex::{Captures, Regex};

use crate::generated::Unreadable;
use crate::hooks::{Moving, RelocationHook, Said};
use crate::lint::EXAMPLE_FILES;
use crate::verbatim::spans;

/// The buckets' names, sorted, as brain lists them.
static BUCKETS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let mut names = Bucket::NAMES.to_vec();
    names.sort_unstable();
    names
});

/// What `mv` is asked for.
#[derive(Clone, Debug)]
pub struct Request<'a> {
    /// The page, resolved.
    pub from: RelPath,
    /// The destination as given: `<bucket>/<slug>`, `.md` optional.
    pub dest: Option<&'a str>,
    /// Whether a note leaves raw/ as an event page.
    pub event: bool,
    /// With `event`: the page it serves.
    pub parent: Option<&'a str>,
}

/// A move, computed: what to write, what to remove, and what to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relocation {
    /// The old path, to remove once the writes are done.
    pub from: RelPath,
    /// The new path.
    pub to: RelPath,
    /// Each file to write and its text: the moved page first, then each file whose links were rewritten.
    pub writes: Vec<(RelPath, String)>,
    /// The notes for stderr: a status or a kind that does not fit the bucket.
    pub notes: Vec<String>,
    /// The line for stdout: what moved, and the links rewritten.
    pub said: String,
    /// The hooks' lines, printed last.
    pub after: Said,
}

/// Why `mv` writes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelocateError {
    Refused(Refusal),
    Unreadable(Unreadable),
}

impl From<Refusal> for RelocateError {
    fn from(refusal: Refusal) -> RelocateError {
        RelocateError::Refused(refusal)
    }
}

/// A refusal with `code` saying `why`.
fn refuse(code: RefusalCode, why: String) -> RelocateError {
    RelocateError::Refused(Refusal::new(code, why))
}

/// The move `request` asks for, in `store` (its `listed` being the files git sees before the move), `hooks` being
/// what other contexts add, today being `today`.
pub fn relocate(
    request: &Request<'_>,
    store: &Store<'_>,
    hooks: &[&dyn RelocationHook],
    today: Date,
) -> Result<Relocation, RelocateError> {
    let from = &request.from;
    let Some(dest) = request.dest else {
        let why = "give a destination (<bucket>/<slug>), or --neutral for a sensitive page";
        return Err(refuse(RefusalCode::BadValue, why.to_owned()));
    };
    let adopting = event::is_raw(from);
    if adopting {
        event::may_leave(from, request.event)?;
    } else {
        if let Some(refusal) = hooks.iter().find_map(|h| h.refuse(from)) {
            return Err(refusal.into());
        }
        if request.event || request.parent.is_some_and(|p| !p.is_empty()) {
            let why = "--event/--parent apply only when moving a note out of raw/ (use `pinax set <page> parent …` \
                       on a page that is already one)";
            return Err(refuse(RefusalCode::BadValue, why.to_owned()));
        }
        if discover::bucket_of(from).is_none() {
            let why = format!(
                "'{from}' is not a bucket page — only pages under {} can move (index/log/raw stay put)",
                BUCKETS.join("/")
            );
            return Err(refuse(RefusalCode::BadValue, why));
        }
    }
    let (to, bucket) = destination(dest, from)?;
    if adopting && bucket != event::bucket() {
        let why = format!("an event page lives in {0}/ — use {0}/<slug>", event::bucket().dir());
        return Err(refuse(RefusalCode::BadValue, why));
    }
    if !matches!(store.files.read_prefix(&to, 0), Err(ReadError::Missing)) {
        return Err(refuse(RefusalCode::PageExists, format!("destination already exists: {to}")));
    }
    let (old, new) = (stem(from.as_str()), stem(to.as_str()));
    if new != old {
        stems_stay_unique(store.listed, from, old, new)?;
    }

    // The store as it is once the page has moved.
    let after: Vec<RelPath> = store.listed.iter().filter(|p| *p != from).cloned().chain([to.clone()]).collect();
    let old_ref = from.as_str().strip_suffix(".md").unwrap_or(from.as_str());
    let new_ref = if shared_stems(&after).contains(new) {
        to.as_str().strip_suffix(".md").unwrap_or(to.as_str())
    } else {
        reference(to.as_str())
    };
    let mut patterns = vec![link_to(old_ref)];
    if new != old {
        patterns.push(link_to(old));
    }

    let unreadable = |path: &RelPath, error| RelocateError::Unreadable(Unreadable { path: path.clone(), error });
    let moved = store.files.read_text(from).map_err(|e| unreadable(from, e))?;
    let mut rewritten: Vec<(RelPath, String)> = Vec::new();
    let mut moved_text = moved.clone();
    let mut total = 0;
    for path in rewritable(&after) {
        let text = if path == &to {
            moved.clone()
        } else {
            match store.files.read_text(path) {
                Ok(text) => text,
                Err(ReadError::Locked) => return Err(unreadable(path, ReadError::Locked)),
                Err(_) => continue,
            }
        };
        let (text, n) = patterns.iter().fold((text, 0), |(text, n), pattern| {
            let (text, k) = sub_outside_verbatim(pattern, new_ref, &text);
            (text, n + k)
        });
        if n == 0 {
            continue;
        }
        total += n;
        if path == &to {
            moved_text.clone_from(&text);
        }
        rewritten.push((path.clone(), text));
    }

    let mut page: Option<Page> = if adopting {
        let store = Store { listed: &after, ..*store };
        Some(event::adopt(&to, &moved_text, request.parent, &store, today)?)
    } else {
        parse(&moved_text)
    };
    let mut notes = Vec::new();
    if let Some(page) = page.as_mut() {
        page.set("updated", Value::Text(today.to_string()));
        moved_text = serialize(page);
        notes.extend(misfiled(page, bucket, new_ref));
    }

    let touched: Vec<RelPath> = rewritten.iter().map(|(p, _)| p.clone()).collect();
    let moving = Moving { from, to: &to, page: page.as_ref(), rewritten: &touched };
    let mut after_lines = Said::default();
    for hook in hooks {
        let said = hook.moving(&moving)?;
        after_lines.out.extend(said.out);
        after_lines.err.extend(said.err);
    }

    let said = if touched.is_empty() {
        format!("moved {from} → {to} (no links to rewrite)")
    } else {
        let names: Vec<&str> = touched.iter().map(RelPath::as_str).collect();
        format!("moved {from} → {to} ({total} link(s) rewritten in {} file(s): {})", names.len(), names.join(", "))
    };
    let writes = std::iter::once((to.clone(), moved_text)).chain(rewritten.into_iter().filter(|(p, _)| p != &to));
    Ok(Relocation { from: from.clone(), writes: writes.collect(), to, notes, said, after: after_lines })
}

/// Several pages renamed at once, computed: what to write and remove, and the links rewritten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renaming {
    /// Each file to write and its text: each renamed page at its new path, in the order given, then each other file
    /// whose links were rewritten, by path.
    pub writes: Vec<(RelPath, String)>,
    /// The old paths, to remove once the writes are done.
    pub removes: Vec<RelPath>,
    /// The files whose links were rewritten, by path, a renamed one by its new path.
    pub rewritten: Vec<RelPath>,
    /// How many links were rewritten.
    pub total: usize,
}

/// The pages of `renames` (each an old path and its new one, nothing yet at the new) renamed in `store`, the first
/// one's `updated` stamped `today`. Every link to one, in every rewritable file of the store as it is after the
/// renames, is rewritten outside the verbatim spans and keeps its form (brain's `_link_rewriter`): the old path form
/// becomes the new path form and the old bare stem the new stem, a padded `[[ x ]]` made tight. The caller has
/// checked that the new paths are free and their stems unique.
pub fn rename(renames: &[(RelPath, RelPath)], store: &Store<'_>, today: Date) -> Result<Renaming, RelocateError> {
    let unreadable = |path: &RelPath, error| RelocateError::Unreadable(Unreadable { path: path.clone(), error });
    let olds: Vec<&RelPath> = renames.iter().map(|(old, _)| old).collect();
    let after: Vec<RelPath> = store
        .listed
        .iter()
        .filter(|p| !olds.contains(p))
        .cloned()
        .chain(renames.iter().map(|(_, new)| new.clone()))
        .collect();
    let without_md = |p: &RelPath| p.as_str().strip_suffix(".md").unwrap_or(p.as_str()).to_owned();
    let mut patterns: Vec<(Regex, String)> = Vec::new();
    for (old, new) in renames {
        patterns.push((link_to(&without_md(old)), without_md(new)));
        patterns.push((link_to(stem(old.as_str())), stem(new.as_str()).to_owned()));
    }
    let mut moved: Vec<(RelPath, String)> = Vec::new();
    for (old, new) in renames {
        moved.push((new.clone(), store.files.read_text(old).map_err(|e| unreadable(old, e))?));
    }
    let (mut others, mut rewritten, mut total) = (Vec::new(), Vec::new(), 0);
    for path in rewritable(&after) {
        let slot = moved.iter().position(|(p, _)| p == path);
        let text = match slot {
            Some(i) => moved[i].1.clone(),
            None => match store.files.read_text(path) {
                Ok(text) => text,
                Err(ReadError::Locked) => return Err(unreadable(path, ReadError::Locked)),
                Err(_) => continue,
            },
        };
        let (text, n) = patterns.iter().fold((text, 0), |(text, n), (pattern, target)| {
            let (text, k) = sub_outside_verbatim(pattern, target, &text);
            (text, n + k)
        });
        if n == 0 {
            continue;
        }
        total += n;
        rewritten.push(path.clone());
        match slot {
            Some(i) => moved[i].1 = text,
            None => others.push((path.clone(), text)),
        }
    }
    if let Some((_, text)) = moved.first_mut()
        && let Some(mut page) = parse(text)
    {
        page.set("updated", Value::Text(today.to_string()));
        *text = serialize(&page);
    }
    let removes = olds.into_iter().cloned().collect();
    Ok(Renaming { writes: moved.into_iter().chain(others).collect(), removes, rewritten, total })
}

/// The path `dest` names and its bucket: `<bucket>/<slug>` with `.md` optional, read as a slug is (`Slug::parse`:
/// slashes at its ends, repeated ones and `.` parts read away, each part in the whitelist), of two parts or more, the
/// first a bucket.
fn destination(dest: &str, from: &RelPath) -> Result<(RelPath, Bucket), RelocateError> {
    let invalid = || {
        let why = format!("invalid destination '{dest}' — use <bucket>/<slug>, e.g. archive/{}", stem(from.as_str()));
        refuse(RefusalCode::InvalidSlug, why)
    };
    let trimmed = dest.trim_end_matches('/');
    let slug = Slug::parse(trimmed.strip_suffix(".md").unwrap_or(trimmed)).map_err(|_| invalid())?;
    let [first, _, ..] = slug.parts() else { return Err(invalid()) };
    let Some(bucket) = Bucket::of_dir(first) else {
        let names: Vec<String> = BUCKETS.iter().map(|b| format!("'{b}'")).collect();
        let why = format!("destination bucket '{first}' must be one of [{}]", names.join(", "));
        return Err(refuse(RefusalCode::BadValue, why));
    };
    let to = RelPath::new(&format!("{slug}.md")).map_err(|_| invalid())?;
    Ok((to, bucket))
}

/// StemClash unless renaming the page at `from` from the stem `old` to `new` keeps every bare link naming one file:
/// no other markdown file has `new`, and none has `old` (a bare `[[old]]` meant for it would be taken).
fn stems_stay_unique(listed: &[RelPath], from: &RelPath, old: &str, new: &str) -> Result<(), RelocateError> {
    let others = |wanted: &str| {
        let found: Vec<&str> =
            discover::with_stem(listed, wanted).into_iter().filter(|p| *p != from).map(RelPath::as_str).collect();
        found.join(", ")
    };
    let clash = others(new);
    if !clash.is_empty() {
        let why =
            format!("renaming to '{new}' would make bare [[{new}]] links ambiguous with {clash} — pick another slug");
        return Err(refuse(RefusalCode::StemClash, why));
    }
    let shared = others(old);
    if !shared.is_empty() {
        let why = format!(
            "bare [[{old}]] links are ambiguous with {shared} — fix them to the path form first (pinax links shows \
             them)"
        );
        return Err(refuse(RefusalCode::StemClash, why));
    }
    Ok(())
}

/// A link to `target`: `[[`, padding, the target, padding, then the `]`, `|` or `#` that ends it, kept.
fn link_to(target: &str) -> Regex {
    Regex::new(&format!(r"\[\[[ \t]*{}[ \t]*([\]|#])", regex::escape(target))).expect("a valid pattern")
}

/// The files a move's rewrite may change, in the store as it is after the move: every markdown file of the store
/// (what git sees, hidden directories and `tmp/` out), by path, but raw/ and the root's example files.
fn rewritable(listed: &[RelPath]) -> Vec<&RelPath> {
    let mut files: Vec<&RelPath> =
        discover::markdown(listed).filter(|p| !EXAMPLE_FILES.contains(&p.as_str()) && !event::is_raw(p)).collect();
    files.sort_unstable_by(|a, b| a.as_str().cmp(b.as_str()));
    files.dedup();
    files
}

/// `text` with each match of `pattern` outside its verbatim spans made a link to `target`, and how many there were.
fn sub_outside_verbatim(pattern: &Regex, target: &str, text: &str) -> (String, usize) {
    let sub = |segment: &str, out: &mut String| {
        let mut n = 0;
        let replaced = pattern.replace_all(segment, |caps: &Captures<'_>| {
            n += 1;
            format!("[[{target}{}", &caps[1])
        });
        out.push_str(&replaced);
        n
    };
    let (mut out, mut n, mut last) = (String::with_capacity(text.len()), 0, 0);
    for span in spans(text) {
        if span.end <= last {
            continue;
        }
        let start = span.start.max(last);
        n += sub(&text[last..start], &mut out);
        out.push_str(&text[start..span.end]);
        last = span.end;
    }
    n += sub(&text[last..], &mut out);
    (out, n)
}

/// The notes on a page moved into `bucket` that does not belong there: archive/ holds finished work, and any other
/// bucket the pages of its kind.
fn misfiled(page: &Page, bucket: Bucket, reference: &str) -> Option<String> {
    let python = |key: &str| page.get(key).map_or_else(|| "None".to_owned(), Value::to_python_str);
    if bucket == Bucket::Archive {
        let status = python("status");
        let finished = [Status::Done, Status::Archived].iter().any(|s| s.name() == status);
        return (!finished).then(|| {
            format!("note: status is '{status}' — archive/ holds finished work; pinax set {reference} status archived")
        });
    }
    let kind = page.get("kind").filter(|v| !v.is_falsy())?.to_python_str();
    let home = kind.parse::<Kind>().ok().map(Kind::bucket);
    (home != Some(bucket)).then(|| {
        let home = home.map_or("None", Bucket::dir);
        format!("note: kind '{kind}' pages normally live in {home}/ — moved anyway")
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn today() -> Date {
        "2026-01-15".parse().expect("a date")
    }

    /// The move of `from` to `dest` in a store of `files`, each listed.
    fn moved(
        from: &str,
        dest: &str,
        files: &[(&str, &str)],
        hooks: &[&dyn RelocationHook],
    ) -> Result<Relocation, RelocateError> {
        let listed: Vec<RelPath> = files.iter().map(|(p, _)| path(p)).collect();
        let store = files.iter().fold(MemoryStore::new(), |store, (p, text)| store.with(path(p), *text));
        let extra = BTreeSet::new();
        let request = Request { from: path(from), dest: Some(dest), event: false, parent: None };
        relocate(&request, &Store { files: &store, listed: &listed, extra: &extra }, hooks, today())
    }

    #[test]
    fn links_are_rewritten_outside_the_verbatim_spans_only() {
        let link = link_to("a");
        let text = "[[a]] `[[a]]` [[ a |x]] <!-- [[a]] -->\n```\n[[a#h]]\n```\n[[a#h]] [[ab]]";
        assert_eq!(
            sub_outside_verbatim(&link, "b/c", text),
            ("[[b/c]] `[[a]]` [[b/c|x]] <!-- [[a]] -->\n```\n[[a#h]]\n```\n[[b/c#h]] [[ab]]".to_owned(), 3)
        );
        assert_eq!(sub_outside_verbatim(&link_to("a.b"), "c", "[[axb]] [[a.b]]"), ("[[axb]] [[c]]".to_owned(), 1));
    }

    #[test]
    fn a_rename_plans_the_moved_page_first_then_each_file_it_rewrote() {
        let page =
            "---\ntitle: A\nkind: project\nstatus: done\nowner: me\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n";
        let files = [("projects/a.md", page), ("log.md", "[[a]]\n"), ("raw/r.md", "[[a]]\n"), ("README.md", "[[a]]")];
        let plan = moved("projects/a.md", "archive/b", &files, &[]).expect("a move");
        let written: Vec<&str> = plan.writes.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(written, ["archive/b.md", "log.md"]);
        assert!(plan.writes[0].1.contains("\nupdated: 2026-01-15\n"));
        assert_eq!(plan.said, "moved projects/a.md → archive/b.md (1 link(s) rewritten in 1 file(s): log.md)");
        assert_eq!((plan.from.as_str(), plan.notes.len()), ("projects/a.md", 0));
    }

    #[test]
    fn each_refusal_has_its_code() {
        let files = [("projects/a.md", "# a\n"), ("areas/b.md", "# b\n"), ("archive/a.md", "# a\n"), ("index.md", "")];
        let code = |from: &str, dest: &str| match moved(from, dest, &files, &[]) {
            Err(RelocateError::Refused(r)) => r.code(),
            other => panic!("not refused: {other:?}"),
        };
        assert_eq!(code("projects/a.md", "a"), RefusalCode::InvalidSlug);
        assert_eq!(code("projects/a.md", "tmp/a"), RefusalCode::BadValue);
        assert_eq!(code("projects/a.md", "archive/a"), RefusalCode::PageExists);
        assert_eq!(code("projects/a.md", "projects/b"), RefusalCode::StemClash);
        assert_eq!(code("index.md", "projects/i"), RefusalCode::BadValue);
    }

    #[test]
    fn a_page_still_ciphertext_is_unreadable() {
        let mut cipher = String::from_utf8(pinax_kernel::store::CRYPT_HEADER.to_vec()).expect("ASCII");
        cipher.push('x');
        let files = [("projects/a.md", "# a\n"), ("projects/z.md", cipher.as_str())];
        let got = moved("projects/a.md", "projects/b", &files, &[]);
        assert_eq!(
            got,
            Err(RelocateError::Unreadable(Unreadable { path: path("projects/z.md"), error: ReadError::Locked }))
        );
    }

    struct Hook;

    impl RelocationHook for Hook {
        fn refuse(&self, from: &RelPath) -> Option<Refusal> {
            (from.as_str() == "projects/no.md").then(|| Refusal::new(RefusalCode::BadValue, "no".to_owned()))
        }

        fn moving(&self, moving: &Moving<'_>) -> Result<Said, Refusal> {
            if moving.to.as_str() == "projects/never.md" {
                return Err(Refusal::new(RefusalCode::BadValue, "never".to_owned()));
            }
            let (old, new) = (stem(moving.from.as_str()), stem(moving.to.as_str()));
            let titled = moving.page.and_then(|p| p.text("title")).unwrap_or_default();
            let rewritten: Vec<&str> = moving.rewritten.iter().map(RelPath::as_str).collect();
            Ok(Said { out: vec![format!("{old} → {new}: {titled}")], err: vec![rewritten.join(", ")] })
        }
    }

    #[test]
    fn a_hook_sees_the_move_before_it_is_written_and_may_refuse_it_or_speak_after_it() {
        let page =
            "---\ntitle: A\nkind: project\nstatus: idea\nowner: me\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n";
        let files = [("projects/a.md", page), ("projects/no.md", page), ("log.md", "[[a]]\n")];
        let refused = moved("projects/no.md", "projects/yes", &files, &[&Hook]);
        assert!(matches!(refused, Err(RelocateError::Refused(r)) if r.to_string() == "no"));
        let refused = moved("projects/a.md", "projects/never", &files, &[&Hook]);
        assert!(matches!(refused, Err(RelocateError::Refused(r)) if r.to_string() == "never"));
        let said = moved("projects/a.md", "projects/b", &files, &[&Hook]).expect("a move").after;
        assert_eq!((said.out, said.err), (vec!["a → b: A".to_owned()], vec!["log.md".to_owned()]));
    }
}
