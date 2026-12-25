use std::collections::BTreeMap;
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::PermissionsExt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use pinax_commits::ports::IndexError;
use pinax_kernel::relpath::RelPath;

use crate::index::unlisted;
use crate::repo::Repo;
use crate::staged::Snapshot;
use crate::stands::{MODIFIED, at};

const NO_OBJECT: &str = "0000000000000000000000000000000000000000";

const A_FILE: &str = "100644";

const A_PROGRAM: &str = "100755";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Drafted {
    mode: String,
    bytes: Vec<u8>,
}

#[derive(Debug, Default)]
pub(crate) struct Draft(Mutex<BTreeMap<RelPath, Option<Drafted>>>);

pub(crate) fn of_info(entry: Option<(&str, &str)>, path: &RelPath) -> String {
    let (mode, id) = entry.unwrap_or(("0", NO_OBJECT));
    format!("{mode} {id}\t{path}\0")
}

pub(crate) fn id_of(bytes: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    format!("{:0>width$x}", hasher.finish(), width = NO_OBJECT.len())
}

impl Snapshot {
    fn holds(&mut self, path: &RelPath, entry: Option<(String, String)>) {
        let path = path.as_str();
        self.unmerged.remove(path);
        match entry {
            Some((mode, id)) => {
                self.modes.insert(path.to_owned(), mode);
                self.index.insert(path.to_owned(), id);
            }
            None => {
                self.modes.remove(path);
                self.index.remove(path);
            }
        }
    }
}

// D-067
impl Repo {
    fn drafts(&self, draft: &Draft, edits: Vec<(RelPath, Option<Drafted>)>) -> Result<(), IndexError> {
        let mut snap = (*self.snapshot().map_err(unlisted)?).clone();
        for (path, edit) in &edits {
            let entry = edit.as_ref().map(|edit| {
                let id = id_of(&edit.bytes);
                self.remember(std::iter::once((path.as_str(), id.as_str(), edit.bytes.clone())));
                (edit.mode.clone(), id)
            });
            snap.holds(path, entry);
        }
        *self.snapshot.lock().unwrap_or_else(PoisonError::into_inner) = Some(Ok(Arc::new(snap)));
        draft.0.lock().unwrap_or_else(PoisonError::into_inner).extend(edits);
        Ok(())
    }

    fn is_held(&self, path: &RelPath, edit: &Drafted) -> Result<bool, IndexError> {
        let snap = self.snapshot().map_err(unlisted)?;
        let Some((_, id)) = snap.entry(path.as_str()).filter(|(mode, _)| *mode == edit.mode) else {
            return Ok(false);
        };
        let held = self.texts_of(&[(path.as_str(), id)]);
        Ok(held.is_ok_and(|held| held.get(path.as_str()) == Some(&edit.bytes)))
    }

    pub(crate) fn drafts_files(&self, draft: &Draft, paths: &[RelPath]) -> Result<(), IndexError> {
        let snap = self.snapshot().map_err(unlisted)?;
        let (mut edits, mut others) = (Vec::new(), Vec::new());
        for path in paths {
            let file = self.git.store().join(path.as_str());
            let is_known = snap.entry(path.as_str()).is_some();
            match std::fs::symlink_metadata(&file) {
                Ok(meta) if meta.is_file() => {
                    if is_known && !self.differing(&snap).map_err(unlisted)?.contains(path.as_str()) {
                        continue;
                    }
                    let mode = if meta.permissions().mode() & 0o100 == 0 { A_FILE } else { A_PROGRAM };
                    let bytes = std::fs::read(&file).map_err(|why| IndexError::Git(format!("{path}: {why}")))?;
                    let edit = Drafted { mode: mode.to_owned(), bytes };
                    if !self.is_held(path, &edit)? {
                        edits.push((path.clone(), Some(edit)));
                    }
                }
                Err(_) if is_known => edits.push((path.clone(), None)),
                _ => others.push(path.clone()),
            }
        }
        if !others.is_empty() {
            self.stages(&others)?;
        }
        self.drafts(draft, edits)
    }

    pub(crate) fn drafts_texts(&self, draft: &Draft, texts: &[(RelPath, String)]) -> Result<(), IndexError> {
        let snap = self.snapshot().map_err(unlisted)?;
        let mut edits = Vec::new();
        for (path, text) in texts {
            let mode = snap.entry(path.as_str()).map_or(A_FILE, |(mode, _)| mode);
            let edit = Drafted { mode: mode.to_owned(), bytes: text.as_bytes().to_vec() };
            if !self.is_held(path, &edit)? {
                edits.push((path.clone(), Some(edit)));
            }
        }
        self.drafts(draft, edits)
    }

    pub(crate) fn drafts_a_removal(&self, draft: &Draft, path: &RelPath) -> Result<(), IndexError> {
        self.drafts(draft, vec![(path.clone(), None)])
    }

    fn dates_before_the_index(&self, paths: &[RelPath]) -> Result<(), IndexError> {
        let snap = self.snapshot().map_err(unlisted)?;
        let differing = self.differing(&snap).map_err(unlisted)?;
        for path in paths.iter().filter(|path| !differing.contains(path.as_str())) {
            let file = self.git.store().join(path.as_str());
            let staged_at = snap.stood.get(path).copied().flatten().map(|stood| stood[MODIFIED]);
            let Some(now) = at(&file).map(|at| at[MODIFIED]) else { continue };
            let before = if staged_at == Some(now - 1) { 2 } else { 1 };
            let moved = File::open(&file).and_then(|file| {
                let modified = file.metadata()?.modified()?;
                file.set_modified(modified - Duration::from_secs(before))
            });
            moved.map_err(|why| IndexError::Git(format!("{path}: {why}")))?;
        }
        Ok(())
    }

    pub(crate) fn settles(&self) -> Result<(), IndexError> {
        let Some(draft) = &self.draft else { return Ok(()) };
        let edits = std::mem::take(&mut *draft.0.lock().unwrap_or_else(PoisonError::into_inner));
        let is_as_its_file = |path: &RelPath, edit: &Option<Drafted>| match edit {
            Some(edit) => self.working_file(path.as_str()).is_some_and(|bytes| bytes == edit.bytes),
            None => std::fs::symlink_metadata(self.git.store().join(path.as_str())).is_err(),
        };
        let (as_files, mut others): (Vec<_>, Vec<_>) =
            edits.iter().partition(|(path, edit)| is_as_its_file(path, edit));
        if !as_files.is_empty() {
            let paths: Vec<RelPath> = as_files.iter().map(|(path, _)| (*path).clone()).collect();
            self.dates_before_the_index(&paths)?;
            self.stages(&paths).map_err(|why| IndexError::Git(format!("staging failed:\n{why}")))?;
            others.extend(as_files.into_iter().filter(|(path, edit)| !is_as_its_file(path, edit)));
        }
        if !others.is_empty() {
            let entry = |(path, edit): (&RelPath, &Option<Drafted>)| match edit {
                Some(edit) => Ok(of_info(Some((&edit.mode, &self.object_of(path, &edit.bytes)?)), path)),
                None => Ok(of_info(None, path)),
            };
            let entries = others.into_iter().map(entry).collect::<Result<String, IndexError>>()?;
            self.staging(["update-index", "-z", "--index-info"], entries.into_bytes())?;
        }
        Ok(())
    }
}
