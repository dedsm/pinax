//! The store's hooks directory (the Commits context's HooksDir; brain.py 12470–12538: `_hooks_dir`,
//! `_hooks_problems`' reads and `_install_hooks`): `.git/hooks`, or in a linked worktree (whose `.git` is a file) the
//! common git directory's, which every worktree shares; the shims in it; and where git runs hooks from
//! (`rev-parse --git-path hooks`, which a `core.hooksPath` moves). Paths are compared with their links resolved as
//! far as they exist, as Python's `os.path.realpath` resolves them.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_commits::ports::{HookFile, HooksDir};
use pinax_exec::run::RunOutcome;

use crate::repo::Repo;

/// The git config key that names the directory git runs hooks from.
const HOOKS_PATH: &str = "core.hooksPath";

impl Repo {
    /// The directory the common git directory is, as git names it (`rev-parse --git-common-dir`, from the store),
    /// none when git cannot say.
    fn common_dir(&self) -> Option<PathBuf> {
        let out = self.git.run(["rev-parse", "--git-common-dir"]).ok()?;
        let dir = String::from_utf8_lossy(&out).trim().to_owned();
        (!dir.is_empty()).then(|| self.git.store().join(dir))
    }
}

impl HooksDir for Repo {
    fn location(&self) -> PathBuf {
        let store = resolved(self.git.store());
        let git = store.join(".git");
        let common = if git.is_dir() || !git.exists() { git } else { self.common_dir().unwrap_or(git) };
        resolved(&common.join("hooks"))
    }

    fn read(&self, name: &str) -> HookFile {
        let path = self.location().join(name);
        let Ok(meta) = fs::metadata(&path) else { return HookFile::Missing };
        if !meta.is_file() {
            return HookFile::Missing;
        }
        let executable = meta.permissions().mode() & 0o111 != 0;
        HookFile::Present { executable, text: fs::read_to_string(&path).ok() }
    }

    fn exists(&self, path: &str) -> bool {
        Path::new(path).exists()
    }

    fn git_runs_from(&self) -> Result<PathBuf, String> {
        let out = self.git.run(["rev-parse", "--git-path", "hooks"]);
        let why = out.detail().map(str::to_owned).unwrap_or_default();
        let out = out.ok().ok_or(why)?;
        let path = String::from_utf8_lossy(&out).trim_end_matches('\n').to_owned();
        Ok(resolved(&self.git.store().join(path)))
    }

    fn write(&self, name: &str, text: &str, mode: u32) -> Result<(), String> {
        let dir = self.location();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(name);
        let same =
            fs::metadata(&path).is_ok_and(|m| m.is_file()) && fs::read(&path).is_ok_and(|b| b == text.as_bytes());
        if !same {
            fs::write(&path, text).map_err(|e| e.to_string())?;
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).map_err(|e| e.to_string())
    }

    fn pin(&self) -> Result<(), String> {
        let location = self.location();
        let args = [OsStr::new("config"), OsStr::new("--local"), OsStr::new(HOOKS_PATH), location.as_os_str()];
        match self.git.run(args) {
            RunOutcome::Ok(_) => Ok(()),
            RunOutcome::Unavailable(f) if !f.stderr.trim().is_empty() => Err(f.stderr),
            failed => Err(failed.detail().unwrap_or_default().to_owned()),
        }
    }
}

/// `path` with its links resolved as far as it exists (Python's non-strict `realpath`): the longest part that
/// exists resolved, the rest joined to it as it is.
fn resolved(path: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut head = path;
    loop {
        if let Ok(real) = fs::canonicalize(head) {
            return rest.iter().rev().fold(real, |p: PathBuf, part| p.join(part));
        }
        match (head.parent(), head.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                head = parent;
            }
            _ => return path.to_path_buf(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::tests::{git, repo};

    #[test]
    fn a_shim_written_pinned_and_read_back() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        let hooks = fs::canonicalize(dir.path()).expect("resolved").join(".git/hooks");
        assert_eq!(repo.location(), hooks);
        assert_eq!(repo.git_runs_from(), Ok(hooks.clone()));
        fs::remove_dir_all(&hooks).ok();
        assert_eq!(repo.read("pre-commit"), HookFile::Missing);
        repo.write("pre-commit", "#!/bin/sh\n", 0o755).expect("written");
        let mode = fs::metadata(hooks.join("pre-commit")).expect("a file").permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);
        assert_eq!(repo.read("pre-commit"), HookFile::Present { executable: true, text: Some("#!/bin/sh\n".into()) });
        fs::set_permissions(hooks.join("pre-commit"), fs::Permissions::from_mode(0o644)).expect("its mode");
        assert!(matches!(repo.read("pre-commit"), HookFile::Present { executable: false, .. }));
        repo.write("pre-commit", "#!/bin/sh\n", 0o755).expect("written again");
        assert!(matches!(repo.read("pre-commit"), HookFile::Present { executable: true, .. }), "made executable");
        git(dir.path(), &["config", "--local", "core.hooksPath", "/nonexistent-hooks"]);
        assert_eq!(repo.git_runs_from(), Ok(PathBuf::from("/nonexistent-hooks")));
        repo.pin().expect("pinned");
        assert_eq!(repo.git_runs_from(), Ok(hooks.clone()));
        assert!(repo.exists("/") && !repo.exists("/nonexistent-hooks/x"));
        fs::write(hooks.join("commit-msg"), b"\xff\xfe").expect("not UTF-8");
        assert_eq!(repo.read("commit-msg"), HookFile::Present { executable: false, text: None });
    }

    #[test]
    fn a_path_resolves_as_far_as_it_exists() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let real = fs::canonicalize(dir.path()).expect("resolved");
        assert_eq!(resolved(&dir.path().join("a/b")), real.join("a/b"));
        assert_eq!(resolved(Path::new("/nonexistent-root/x")), PathBuf::from("/nonexistent-root/x"));
    }
}
