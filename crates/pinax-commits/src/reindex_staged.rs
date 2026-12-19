//! `pinax reindex --staged` (brain.py 12375–12412, `_reindex_staged`), what the pre-commit hook runs: index.md and
//! the directories' "Where they appear" column regenerated from the staged tree (the Links context's `reindex`, over
//! the index's decrypted texts), each one that changed staged through the clean filter, and its working copy updated
//! only where it held no unstaged edits. Another session's unsaved page then neither appears in the commit's
//! catalog nor trips its link gate. Nothing is printed.

use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter};
use pinax_links::generated::{Catalog, GeneratedFile, INDEX, Unreadable, reindex};

use crate::ports::Index;
use crate::writeset::{generated_files, git_refusal, stage_text};

/// The index's texts, as the store's files a reindex reads: a path the index does not hold is missing.
struct Staged(BTreeMap<RelPath, String>);

impl StoreFiles for Staged {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        self.0.get(path).map(|t| t.as_bytes().to_vec()).ok_or(ReadError::Missing)
    }
}

/// Regenerates the generated files from the staged tree of `index`, staging each that changed (never as plaintext
/// where `encrypted` says it must be ciphertext) and writing its working copy in `files` when that copy was the
/// staged one. The generated files are index.md and those `providers` give (the composition root wires them).
pub fn reindex_staged(
    providers: &[&dyn GeneratedFile],
    index: &dyn Index,
    files: &dyn StoreFiles,
    writer: &dyn StoreWriter,
    encrypted: &dyn Fn(&RelPath) -> bool,
) -> Result<(), Refusal> {
    let listed = index.listed().map_err(git_refusal)?;
    let generated = generated_files(providers);
    let wanted: BTreeSet<RelPath> =
        listed.iter().filter(|p| p.as_str().ends_with(".md")).cloned().chain(generated.iter().cloned()).collect();
    let wanted: Vec<RelPath> = wanted.into_iter().collect();
    let staged = Staged(index.staged_texts(&wanted).map_err(git_refusal)?);
    let unreadable = |Unreadable { path, error }: Unreadable| {
        Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read from the index ({error})"))
    };
    let catalog = Catalog::read(&listed, &staged).map_err(unreadable)?;
    let outcome = reindex(&catalog, &staged, providers).map_err(unreadable)?;
    let regenerated =
        std::iter::once((INDEX.clone(), outcome.index)).chain(outcome.refreshed.into_iter().map(|r| (r.path, r.text)));
    for (path, new) in regenerated {
        let was = staged.0.get(&path);
        if was == Some(&new) {
            continue;
        }
        stage_text(&path, &new, encrypted(&path), index)?;
        let working = match files.read_text(&path) {
            Ok(text) => Some(text),
            Err(ReadError::Missing) => None,
            // A working copy that cannot be read is one this run cannot know is unedited: it stays.
            Err(_) => continue,
        };
        if working.as_ref() == was {
            writer
                .write(&path, new.as_bytes())
                .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be written ({e})")))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::ports::MemoryIndex;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    const MINE: &str = "---\ntitle: Mine\nkind: project\nstatus: active\nsummary: mine\n---\n";

    #[test]
    fn the_index_is_regenerated_from_the_staged_pages_alone() {
        let files = MemoryStore::new().with(path("projects/theirs.md"), MINE.replace("Mine", "Theirs"));
        let index = MemoryIndex::new(&[], files.clone()).staging("projects/mine.md", MINE);
        reindex_staged(&[], &index, &files, &files, &|_| true).expect("reindexed");
        let staged = index.indexed("index.md").expect("index.md staged");
        assert!(staged.contains("[[mine]]") && !staged.contains("theirs"), "{staged}");
        assert_eq!(files.read_text(&path("index.md")), Ok(staged), "no working copy: it is written");
    }

    #[test]
    fn a_working_copy_with_edits_of_its_own_stays() {
        let files = MemoryStore::new().with(path("index.md"), "edited by hand\n");
        let index = MemoryIndex::new(&[("index.md", "old\n")], files.clone()).staging("projects/mine.md", MINE);
        reindex_staged(&[], &index, &files, &files, &|_| true).expect("reindexed");
        assert!(index.indexed("index.md").is_some_and(|t| t.contains("[[mine]]")));
        assert_eq!(files.read_text(&path("index.md")).as_deref(), Ok("edited by hand\n"));
    }
}
