//! Where the activity clock's cache lives (Activity's ActivityCache; brain.py 7757–7794 `_activity_cache_path`,
//! `_cache_read`, `_cache_write`): `.git/pinax/<name>` (`activity-v2.json`) under the store's git directory as git
//! names it (`rev-parse --absolute-git-dir`, so a linked worktree's own), outside the store's commits. Its content is
//! the clock's; this file only keeps it. A write goes to a temporary file beside it, then replaces it whole, so a
//! reader never sees half a file; a cache that cannot be written is gone without.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use pinax_activity::ports::ActivityCache;

use crate::repo::Repo;

/// The folder under the git directory that holds Pinax's machine state for the store.
const DIR: &str = "pinax";

impl Repo {
    /// The folder the cache files live in, when git names the store's git directory (asked once a run, by the
    /// history's probe when it ran first).
    fn cache_dir(&self) -> Option<PathBuf> {
        let git_dir = self.git_dir.get_or_init(|| {
            let out = self.git.run(["--no-optional-locks", "rev-parse", "--absolute-git-dir"]).ok()?;
            let dir = String::from_utf8_lossy(&out).trim_end_matches('\n').to_owned();
            (!dir.is_empty()).then(|| PathBuf::from(dir))
        });
        git_dir.as_ref().map(|dir| dir.join(DIR))
    }
}

impl ActivityCache for Repo {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        fs::read(self.cache_dir()?.join(name)).ok()
    }

    fn write(&self, name: &str, bytes: &[u8]) {
        let Some(dir) = self.cache_dir() else { return };
        let written = fs::create_dir_all(&dir).and_then(|()| {
            let mut file = tempfile::Builder::new().prefix(".activity-").suffix(".tmp").tempfile_in(&dir)?;
            file.write_all(bytes)?;
            file.persist(dir.join(name)).map(drop).map_err(|e| e.error)
        });
        // Gone without: the next read recomputes what the cache would have held (the temporary file is removed when
        // it is dropped).
        drop(written);
    }
}

#[cfg(test)]
mod tests {
    use pinax_exec::tool::Tool;

    use super::*;

    fn repo(dir: &std::path::Path) -> Repo {
        let git = Tool::find("git", "PINAX_GIT", None, None);
        let out = std::process::Command::new(git.program()).args(["init", "-q"]).current_dir(dir).output();
        assert!(out.is_ok_and(|o| o.status.success()), "git init");
        Repo::new(git, dir.to_path_buf())
    }

    #[test]
    fn the_cache_is_kept_whole_under_the_git_directory() {
        let dir = tempfile::tempdir().expect("a directory");
        let repo = repo(dir.path());
        assert_eq!(repo.read("activity-v2.json"), None);
        repo.write("activity-v2.json", b"{\"one\": 1}");
        repo.write("activity-v2.json", b"{}");
        assert_eq!(repo.read("activity-v2.json"), Some(b"{}".to_vec()));
        let kept: Vec<String> = fs::read_dir(dir.path().join(".git/pinax"))
            .expect("the folder")
            .map(|e| e.expect("an entry").file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(kept, ["activity-v2.json"], "no temporary file left behind");
    }

    #[test]
    fn the_git_directory_the_history_s_probe_found_is_asked_no_more() {
        use pinax_activity::ports::{History, Repository};
        let dir = tempfile::tempdir().expect("a directory");
        let repo = repo(dir.path());
        assert_eq!(repo.repository(None), Ok(Repository::Empty));
        assert_eq!(repo.git_dir.get().cloned().flatten(), Some(fs::canonicalize(dir.path().join(".git")).expect("it")));
        // Once known, the folder is taken from the run's memory, not from git again.
        let elsewhere = tempfile::tempdir().expect("a directory");
        let moved = Repo::new(Tool::find("git", "PINAX_GIT", None, None), dir.path().join("none"));
        moved.git_dir.get_or_init(|| Some(elsewhere.path().to_path_buf()));
        moved.write("activity-v2.json", b"{}");
        assert_eq!(fs::read(elsewhere.path().join("pinax/activity-v2.json")).ok(), Some(b"{}".to_vec()));
    }

    #[test]
    fn a_cache_that_cannot_be_written_is_gone_without() {
        let dir = tempfile::tempdir().expect("a directory");
        let repo = repo(dir.path());
        fs::write(dir.path().join(".git/pinax"), "a file where the folder goes").expect("written");
        repo.write("activity-v2.json", b"{}");
        assert_eq!(repo.read("activity-v2.json"), None);
        let outside = tempfile::tempdir().expect("a directory");
        let none = Repo::new(Tool::find("git", "PINAX_GIT", None, None), outside.path().join("missing"));
        none.write("activity-v2.json", b"{}");
        assert_eq!(none.read("activity-v2.json"), None);
    }
}
