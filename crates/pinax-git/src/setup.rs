//! A new store's place and repository (lifecycle's RepoSetup; brain.py's `cmd_init`, 12825–12870, and `cmd_clone`,
//! 12899–12908): whether the place is free, the directory and `git init -b main` or `git clone -q` in it, git's
//! user.signingkey as the new repository reads it, and the removal of what was made when a step fails (D-020: the new
//! store's directory is this adapter's to make and remove, beside the repository it makes in it).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use pinax_exec::run::RunOutcome;
use pinax_lifecycle::ports::{Place, RepoSetup};

use crate::repo::Repo;

impl RepoSetup for Repo {
    fn place(&self) -> Place {
        let dest = self.git.store();
        match fs::symlink_metadata(dest) {
            Err(e) if e.kind() == ErrorKind::NotFound => Place::Free,
            // A link (to nothing, or to a directory init would fill and empty through it), something that is no
            // directory, or a directory that cannot be listed, is taken: init never fills it.
            Ok(meta) if meta.is_dir() && empty(dest) => Place::Empty,
            _ => Place::Taken,
        }
    }

    fn create(&self, place: Place) -> Result<(), String> {
        // `-b main` whatever init.defaultBranch says: the manual and the tooling speak of `main`.
        self.made_in(place, &["init", "-q", "-b", "main"])
    }

    fn clone(&self, url: &str, place: Place) -> Result<(), String> {
        // `.`: git runs in the place itself; `--` so a URL can never be read as an option.
        self.made_in(place, &["clone", "-q", "--", url, "."])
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
        // The place was an empty directory: what is in it now is init's alone. A link is removed, never followed, and
        // a place that became a link is left alone.
        if !fs::symlink_metadata(dest).is_ok_and(|meta| meta.is_dir()) {
            return;
        }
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

impl Repo {
    /// Readies the place (`Free`: the directory made, those above it too; `Empty`: still an empty directory, no link),
    /// then runs git's `args` in it, which make the repository there; what failed, in a line, with whatever was made
    /// removed.
    fn made_in(&self, place: Place, args: &[&str]) -> Result<(), String> {
        let dest = self.git.store();
        let unmade = |e: std::io::Error| format!("{}: {e}", dest.display());
        match place {
            Place::Free => {
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent).map_err(unmade)?;
                }
                // `create_dir`, not `create_dir_all`: a directory that appeared since the place was looked at is
                // another's, and is refused here rather than filled and removed.
                fs::create_dir(dest).map_err(unmade)?;
            }
            Place::Empty => {
                let still = fs::symlink_metadata(dest).is_ok_and(|meta| meta.is_dir()) && empty(dest);
                if !still {
                    return Err(format!("{}: changed since it was looked at", dest.display()));
                }
            }
            Place::Taken => return Err(format!("{}: taken", dest.display())),
        }
        let made = match self.git.run(args) {
            RunOutcome::Ok(_) => Ok(()),
            RunOutcome::Unavailable(failure) if !failure.stderr.trim().is_empty() => {
                Err(failure.stderr.trim().to_owned())
            }
            other => Err(other.detail().unwrap_or("git failed").to_owned()),
        };
        if made.is_err() {
            self.remove(place == Place::Empty);
        }
        made
    }
}

/// Whether the directory at `dest` holds nothing (one that cannot be listed does not).
fn empty(dest: &Path) -> bool {
    fs::read_dir(dest).is_ok_and(|mut entries| entries.next().is_none())
}
