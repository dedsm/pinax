use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter};
use pinax_links::generated::{Catalog, GeneratedFile, INDEX, Unreadable, reindex};

use crate::ports::Index;
use crate::writeset::{generated_files, git_refusal};

struct Staged(BTreeMap<RelPath, String>);

impl StoreFiles for Staged {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        self.0.get(path).map(|t| t.as_bytes().to_vec()).ok_or(ReadError::Missing)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Regenerated {
    pub(crate) path: RelPath,
    pub(crate) text: String,
    pub(crate) file: Option<Option<String>>,
}

pub(crate) fn regenerated(
    providers: &[&dyn GeneratedFile],
    index: &dyn Index,
    files: &dyn StoreFiles,
) -> Result<Vec<Regenerated>, Refusal> {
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
    let made =
        std::iter::once((INDEX.clone(), outcome.index)).chain(outcome.refreshed.into_iter().map(|r| (r.path, r.text)));
    let anew = |(path, text): (RelPath, String)| {
        let was = staged.0.get(&path);
        if was == Some(&text) {
            return None;
        }
        let working = match files.read_text_anew(&path) {
            Ok(working) => Some(Some(working)),
            Err(ReadError::Missing) => Some(None),
            Err(_) => None,
        };
        let file = working.filter(|working| working.as_ref() == was);
        Some(Regenerated { path, text, file })
    };
    Ok(made.filter_map(anew).collect())
}

pub fn reindex_staged(
    providers: &[&dyn GeneratedFile],
    index: &dyn Index,
    files: &dyn StoreFiles,
    writer: &dyn StoreWriter,
) -> Result<(), Refusal> {
    let made = regenerated(providers, index, files)?;
    for Regenerated { path, text, .. } in made.iter().filter(|made| made.file.is_some()) {
        writer
            .write(path, text.as_bytes())
            .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be written ({e})")))?;
    }
    let texts: Vec<(RelPath, String)> = made.into_iter().map(|made| (made.path, made.text)).collect();
    index.place(&texts).map_err(git_refusal)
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
        reindex_staged(&[], &index, &files, &files).expect("reindexed");
        let staged = index.indexed("index.md").expect("index.md staged");
        assert!(staged.contains("[[mine]]") && !staged.contains("theirs"), "{staged}");
        assert_eq!(files.read_text(&path("index.md")), Ok(staged), "no working copy: it is written");
    }

    #[test]
    fn a_working_copy_with_edits_of_its_own_stays() {
        let files = MemoryStore::new().with(path("index.md"), "edited by hand\n");
        let index = MemoryIndex::new(&[("index.md", "old\n")], files.clone()).staging("projects/mine.md", MINE);
        reindex_staged(&[], &index, &files, &files).expect("reindexed");
        assert!(index.indexed("index.md").is_some_and(|t| t.contains("[[mine]]")));
        assert_eq!(files.read_text(&path("index.md")).as_deref(), Ok("edited by hand\n"));
    }
}
