use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_links::generated::{GeneratedFile, INDEX};

use crate::ports::{Index, IndexError};

pub fn generated_files(providers: &[&dyn GeneratedFile]) -> Vec<RelPath> {
    std::iter::once(INDEX.clone()).chain(providers.iter().map(|p| p.path())).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    Tree,
    Index,
    Head,
    Nowhere,
}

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

fn stageable(paths: &[RelPath], files: &dyn StoreFiles, index: &dyn Index) -> Result<Vec<RelPath>, Refusal> {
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

fn covered(staged: &str, paths: &[RelPath]) -> bool {
    paths.iter().any(|p| staged == p.as_str() || staged.strip_prefix(p.as_str()).is_some_and(|r| r.starts_with('/')))
}

fn foreign(staged: &[String], paths: &[RelPath], generated: &[RelPath]) -> Vec<String> {
    staged
        .iter()
        .filter(|s| !covered(s, paths) && !generated.iter().any(|g| g.as_str() == s.as_str()))
        .cloned()
        .collect()
}

fn foreign_refusal(foreign: &[String]) -> Refusal {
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

pub(crate) fn add(paths: &[RelPath], index: &dyn Index) -> Result<(), Refusal> {
    if paths.is_empty() {
        return Ok(());
    }
    index
        .add(paths)
        .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("staging failed:\n{}", e.to_string().trim())))
}

pub fn claimed(
    paths: &[RelPath],
    generated: &[RelPath],
    files: &dyn StoreFiles,
    index: &dyn Index,
) -> Result<Vec<RelPath>, Refusal> {
    let todo = stageable(paths, files, index)?;
    let foreign = foreign(&index.staged(true).map_err(git_refusal)?, paths, generated);
    if foreign.is_empty() { Ok(todo) } else { Err(foreign_refusal(&foreign)) }
}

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
        let generated = [path("index.md"), path("mocs/people.md")];
        assert_eq!(
            foreign(&staged, &[path("projects/a.md")], &generated),
            ["projects/ab.md", "projects2/x.md", "theirs.md"]
        );
        assert_eq!(foreign(&staged, &[path("projects")], &generated), ["projects2/x.md", "theirs.md"]);
    }
}
