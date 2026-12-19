//! The write set of a commit (brain.py 12083–12180: `_generated_files`, `_classify_path`, `_stageable`, `_git_add`,
//! `_stage_text`, `_covered`): the paths a commit owns, each classified before anything is staged; the staged paths
//! it does not own, which it refuses to commit; the generated files, which the staged reindex stages without anyone
//! asking and so are no one's to refuse; and a text staged without its working file, never as plaintext for a path
//! that must be encrypted.

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, is_ciphertext};
use pinax_links::directory::DIRECTORIES;
use pinax_links::generated::{GeneratedFile, INDEX};

use crate::ports::{Index, IndexError};

/// The files the staged reindex regenerates from the staged tree, which may be staged without anyone having asked:
/// index.md and the directories (the Meetings context adds its own with E31).
pub fn generated_files() -> Vec<RelPath> {
    std::iter::once(INDEX.clone()).chain(DIRECTORIES.iter().map(GeneratedFile::path)).collect()
}

/// Where a path is: what staging it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    /// In the working tree: `add -A` stages its content, or the deletion of what is gone under it.
    Tree,
    /// In the index alone, gone from the working tree: `add -A` stages its deletion.
    Index,
    /// In HEAD alone: already a staged deletion, nothing to add.
    Head,
    /// Nowhere: a typo.
    Nowhere,
}

/// Where `path` is, the working tree asked first (anything there, a directory or a file that cannot be read
/// included).
fn find(path: &RelPath, files: &dyn StoreFiles, index: &dyn Index) -> Result<Found, Refusal> {
    if !matches!(files.read_prefix(path, 0), Err(ReadError::Missing)) {
        return Ok(Found::Tree);
    }
    if index.tracks(path).map_err(git_refusal)? {
        return Ok(Found::Index);
    }
    if index.in_head(path).map_err(git_refusal)? {
        return Ok(Found::Head);
    }
    Ok(Found::Nowhere)
}

/// The paths among `paths` that `add -A` stages, every one classified first: a path that is nowhere refuses the
/// commit before anything is staged (a typo must not become a half-staged commit), and a path in HEAD alone is
/// already a staged deletion.
pub fn stageable(paths: &[RelPath], files: &dyn StoreFiles, index: &dyn Index) -> Result<Vec<RelPath>, Refusal> {
    let mut todo = Vec::new();
    let mut unknown = Vec::new();
    for path in paths {
        match find(path, files, index)? {
            Found::Tree | Found::Index => todo.push(path.clone()),
            Found::Head => {}
            Found::Nowhere => unknown.push(format!("{path}: no such path in the working tree, the index or HEAD")),
        }
    }
    if !unknown.is_empty() {
        return Err(Refusal::new(RefusalCode::BadValue, unknown.join("\n")));
    }
    Ok(todo)
}

/// Whether the staged path `staged` is one of `paths`, or under one of them.
fn covered(staged: &str, paths: &[RelPath]) -> bool {
    paths.iter().any(|p| staged == p.as_str() || staged.strip_prefix(p.as_str()).is_some_and(|r| r.starts_with('/')))
}

/// The staged paths the commit of `paths` does not own: neither among them nor a generated file.
pub fn foreign(staged: &[String], paths: &[RelPath]) -> Vec<String> {
    let generated = generated_files();
    staged
        .iter()
        .filter(|s| !covered(s, paths) && !generated.iter().any(|g| g.as_str() == s.as_str()))
        .cloned()
        .collect()
}

/// The refusal of a commit while `foreign` paths are staged.
pub fn foreign_refusal(foreign: &[String]) -> Refusal {
    Refusal::new(
        RefusalCode::ForeignStaged,
        format!(
            "other changes are already staged — most likely another session's, so they are not yours to commit:\n  \
             {}\nLeave them alone; tell the user, and commit once that session has committed (or with their \
             go-ahead).",
            foreign.join("\n  ")
        ),
    )
}

/// Stages `paths` (`add -A`); git's refusal stops the commit.
pub fn add(paths: &[RelPath], index: &dyn Index) -> Result<(), Refusal> {
    if paths.is_empty() {
        return Ok(());
    }
    index
        .add(paths)
        .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("staging failed:\n{}", e.to_string().trim())))
}

/// A blob of `text` for `path`, written through the filter `path` takes, and refused when it must be encrypted
/// (`encrypted`) and did not come out as ciphertext: what `place` then stages.
pub fn blob(path: &RelPath, text: &str, encrypted: bool, index: &dyn Index) -> Result<String, Refusal> {
    let blob = index
        .hash(path, text)
        .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be staged ({e})")))?;
    if encrypted && !is_ciphertext(&blob.head) {
        return Err(Refusal::new(
            RefusalCode::PlaintextStaged,
            format!(
                "{path}: the clean filter did not encrypt it — refusing to stage plaintext (pinax encrypt --status)"
            ),
        ));
    }
    Ok(blob.id)
}

/// Stages the blob `id` at `path`.
pub fn place(path: &RelPath, id: &str, index: &dyn Index) -> Result<(), Refusal> {
    index.place(path, id).map_err(|e| Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be staged ({e})")))
}

/// Stages `text` at `path` without touching its working file, never as plaintext when `encrypted` (brain's
/// `_stage_text`).
pub fn stage_text(path: &RelPath, text: &str, encrypted: bool, index: &dyn Index) -> Result<(), Refusal> {
    let id = blob(path, text, encrypted, index)?;
    place(path, &id, index)
}

/// A read or a write of the index git could not do, as a refusal; the fixed clock's own refusal as itself.
pub(crate) fn git_refusal(error: IndexError) -> Refusal {
    match error {
        IndexError::FixedClock(why) => Refusal::new(RefusalCode::FixedClockCommit, why),
        IndexError::Git(why) => Refusal::new(RefusalCode::BadValue, why),
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::ports::MemoryIndex;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    #[test]
    fn every_path_is_classified_before_any_is_staged() {
        let working = MemoryStore::new().with(path("projects/a.md"), "a");
        let index =
            MemoryIndex::new(&[("projects/gone.md", "g"), ("old.md", "o")], working).staging("projects/gone.md", "g");
        let files = MemoryStore::new().with(path("projects/a.md"), "a");
        let paths = [path("projects/a.md"), path("projects/gone.md")];
        assert_eq!(stageable(&paths, &files, &index), Ok(paths.to_vec()));
        let refused = stageable(&[path("projects/a.md"), path("nope.md"), path("x/y.md")], &files, &index);
        assert_eq!(
            refused.map_err(|r| (r.code(), r.message().to_owned())),
            Err((
                RefusalCode::BadValue,
                "nope.md: no such path in the working tree, the index or HEAD\nx/y.md: no such path in the working \
                 tree, the index or HEAD"
                    .to_owned()
            ))
        );
    }

    #[test]
    fn a_path_in_head_alone_is_already_a_deletion() {
        // `git rm`: gone from the working tree and the index.
        let index = MemoryIndex::new(&[("old.md", "o")], MemoryStore::new());
        index.add(&[path("old.md")]).expect("staged");
        assert_eq!(stageable(&[path("old.md")], &MemoryStore::new(), &index), Ok(Vec::new()));
    }

    #[test]
    fn what_a_commit_does_not_own_is_foreign() {
        let staged: Vec<String> =
            ["index.md", "mocs/people.md", "projects/a.md", "projects/ab.md", "projects2/x.md", "theirs.md"]
                .map(str::to_owned)
                .to_vec();
        assert_eq!(foreign(&staged, &[path("projects/a.md")]), ["projects/ab.md", "projects2/x.md", "theirs.md"]);
        assert_eq!(foreign(&staged, &[path("projects")]), ["projects2/x.md", "theirs.md"]);
    }

    #[test]
    fn plaintext_is_never_staged_where_it_must_be_encrypted() {
        let index = MemoryIndex::new(&[], MemoryStore::new());
        assert_eq!(stage_text(&path("log.md"), "x\n", true, &index), Ok(()));
        assert_eq!(index.indexed("log.md").as_deref(), Some("x\n"));
        let refused = stage_text(&path("plain/log.md"), "x\n", true, &index).map_err(|r| r.code());
        assert_eq!(refused, Err(RefusalCode::PlaintextStaged));
        assert_eq!(index.indexed("plain/log.md"), None);
        assert_eq!(stage_text(&path("plain/log.md"), "x\n", false, &index), Ok(()), "a plaintext path");
    }
}
