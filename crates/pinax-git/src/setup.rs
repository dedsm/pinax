//! A new store's place and repository (lifecycle's RepoSetup, brain.py's `cmd_init`, 12825–12870): whether the place
//! is free, the directory and `git init -b main` in it, git's user.signingkey as the new repository reads it, and the
//! removal of what init made when a later step fails (D-020: the new store's directory is this adapter's to make and
//! remove, beside the repository it makes in it).

use std::fs;

use pinax_exec::run::RunOutcome;
use pinax_lifecycle::ports::{Place, RepoSetup};

use crate::repo::Repo;

impl RepoSetup for Repo {
    fn place(&self) -> Place {
        let dest = self.git.store();
        if !dest.exists() {
            // A link to nothing is something init did not make, and would remove on its way out.
            return if fs::symlink_metadata(dest).is_ok() { Place::Taken } else { Place::Free };
        }
        // Something that is no directory, or a directory that cannot be listed, is taken: init never fills it.
        match fs::read_dir(dest).map(|mut entries| entries.next().is_none()) {
            Ok(true) => Place::Empty,
            _ => Place::Taken,
        }
    }

    fn create(&self) -> Result<(), String> {
        let dest = self.git.store();
        fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
        // `-b main` whatever init.defaultBranch says: the manual and the tooling speak of `main`.
        match self.git.run(["init", "-q", "-b", "main"]) {
            RunOutcome::Ok(_) => Ok(()),
            RunOutcome::Unavailable(failure) if !failure.stderr.trim().is_empty() => {
                Err(failure.stderr.trim().to_owned())
            }
            other => Err(other.detail().unwrap_or("git failed").to_owned()),
        }
    }

    fn signing_key(&self) -> Option<String> {
        let out = self.git.run(["config", "--get", "user.signingkey"]).ok()?;
        let key = String::from_utf8_lossy(&out).trim().to_owned();
        (!key.is_empty()).then_some(key)
    }

    fn remove(&self, existed: bool) {
        let dest = self.git.store();
        if !existed {
            let _ = fs::remove_dir_all(dest);
            return;
        }
        // The place was an empty directory: what is in it now is init's alone. A link is removed, never followed.
        let Ok(entries) = fs::read_dir(dest) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let _ = match entry.file_type() {
                Ok(kind) if kind.is_dir() => fs::remove_dir_all(&path),
                _ => fs::remove_file(&path),
            };
        }
    }
}
