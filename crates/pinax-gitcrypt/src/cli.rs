//! git-crypt run on one store (D-017): named by its absolute path, with git's directory first on PATH and without the
//! variables that would point git at another repository; and the files an unlock reads and writes beside it. The
//! store's working files are the fs adapter's to write (D-006).

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_encryption::ports::{Busy, GitCrypt, Held, StagedKey};
use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;

use crate::lock;

/// git-crypt as an unlock runs it on the store at `store`.
pub struct GitCryptCli<'a> {
    tool: Tool,
    git: Tool,
    store: PathBuf,
    path: Option<OsString>,
    cwd: PathBuf,
    // git-crypt runs git, which must find the store's repository, never a caller's.
    local_vars: Box<dyn Fn() -> Vec<OsString> + 'a>,
    // git-crypt changes what git answers (its filter's configuration, the index, the working files), and so may the
    // unlock of another command, which holds the lock this one takes or waits for.
    moved: Box<dyn Fn() + 'a>,
}

const STAGED_KEY: &str = ".pinax-key-";

impl<'a> GitCryptCli<'a> {
    /// git-crypt as `tool` finds it, with git as `git` finds it, on the store at `store`; `local_vars` gives the variables
    /// its runs must not inherit, and `moved` is called after anything that may have changed what git says of the
    /// store: each run, the unlock lock taken, and each wait for another command's unlock.
    pub fn new(
        tool: Tool,
        git: Tool,
        store: PathBuf,
        path: Option<OsString>,
        cwd: PathBuf,
        local_vars: Box<dyn Fn() -> Vec<OsString> + 'a>,
        moved: Box<dyn Fn() + 'a>,
    ) -> GitCryptCli<'a> {
        GitCryptCli { tool, git, store, path, cwd, local_vars, moved }
    }

    fn verb(&self, args: &[&str]) -> Result<(), String> {
        let program = self.program()?;
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        match self.run(&program, &args, &[]) {
            RunOutcome::Ok(_) => Ok(()),
            RunOutcome::Unavailable(failure) if !failure.stderr.trim().is_empty() => {
                Err(failure.stderr.trim().to_owned())
            }
            other => Err(other.detail().unwrap_or("git-crypt failed").to_owned()),
        }
    }

    fn run(&self, program: &Path, args: &[OsString], input: &[u8]) -> RunOutcome {
        let dirs = [Some(program.to_path_buf()), self.git.locate(self.path.as_deref(), &self.cwd)]
            .into_iter()
            .flatten()
            .filter_map(|p| p.parent().map(Path::to_path_buf));
        let path =
            std::env::join_paths(dirs.chain(self.path.iter().flat_map(std::env::split_paths))).unwrap_or_default();
        let out = Command::new(program)
            .args(args)
            .current_dir(&self.store)
            .env_remove((self.local_vars)())
            .env("PATH", path)
            .stdin(input.to_vec())
            .run();
        (self.moved)();
        out
    }
}

impl GitCrypt for GitCryptCli<'_> {
    fn program(&self) -> Result<PathBuf, String> {
        self.tool.locate(self.path.as_deref(), &self.cwd).ok_or_else(|| {
            format!(
                "{name} not found ({}) — {}",
                Path::new(self.tool.program()).display(),
                self.tool.remedy(),
                name = self.tool.name()
            )
        })
    }

    fn smudge(&self, ciphertext: &[u8], key: Option<&Path>) -> Result<Vec<u8>, String> {
        let program = self.program()?;
        let mut args = vec![OsString::from("smudge")];
        if let Some(key) = key {
            let mut flag = OsString::from("--key-file=");
            flag.push(key);
            args.push(flag);
        }
        match self.run(&program, &args, ciphertext) {
            RunOutcome::Ok(out) => Ok(out.stdout),
            other => Err(other.detail().unwrap_or("git-crypt failed").to_owned()),
        }
    }

    fn read_key(&self, path: &Path) -> Result<Vec<u8>, String> {
        // A key file, never a page: read as it is.
        std::fs::read(path).map_err(|e| e.to_string())
    }

    fn has_key(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn lock_checkout(&self) -> Result<(), String> {
        self.verb(&["lock"])
    }

    fn init(&self) -> Result<(), String> {
        self.verb(&["init"])
    }

    fn add_gpg_user(&self, key: &str) -> Result<(), String> {
        self.verb(&["add-gpg-user", "--no-commit", key])
    }

    fn stage_key(&self, dir: &Path, data: &[u8]) -> Result<Box<dyn StagedKey>, String> {
        let why = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(dir).map_err(why)?;
        // tempfile makes it its owner's alone (0600), and removes it when it is dropped uninstalled.
        let mut file = tempfile::Builder::new().prefix(STAGED_KEY).tempfile_in(dir).map_err(why)?;
        file.write_all(data).map_err(why)?;
        file.as_file().sync_all().map_err(why)?;
        Ok(Box::new(Staged(file)))
    }

    fn lock(&self, dir: &Path, wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy> {
        let held = lock::lock(dir, wait, on_wait);
        // Whoever held the lock may have unlocked the store since its state was read, waited for or not.
        (self.moved)();
        held
    }

    fn await_free(
        &self,
        dir: &Path,
        wait: Duration,
        busy: &mut dyn FnMut() -> bool,
        on_wait: &mut dyn FnMut(),
    ) -> Result<(), Busy> {
        let mut waited = false;
        let free = lock::await_free(dir, wait, busy, &mut || {
            waited = true;
            on_wait();
        });
        if waited {
            (self.moved)();
        }
        free
    }
}

struct Staged(tempfile::NamedTempFile);

impl StagedKey for Staged {
    fn path(&self) -> &Path {
        self.0.path()
    }

    fn install(self: Box<Self>, dest: &Path) -> Result<(), String> {
        self.0.persist(dest).map(drop).map_err(|e| e.error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn gitcrypt(dir: &Path) -> GitCryptCli<'static> {
        let tool =
            Tool::find("git-crypt", "PINAX_GITCRYPT", Some(std::ffi::OsStr::new("/nonexistent/git-crypt")), None);
        let git = Tool::find("git", "PINAX_GIT", None, None);
        GitCryptCli::new(tool, git, dir.to_path_buf(), None, dir.to_path_buf(), Box::new(Vec::new), Box::new(|| ()))
    }

    #[test]
    fn a_git_crypt_that_is_not_there_is_named_with_its_remedy() {
        let dir = tempfile::tempdir().expect("a directory");
        assert_eq!(
            gitcrypt(dir.path()).program(),
            Err(
                "git-crypt not found (/nonexistent/git-crypt) — set PINAX_GITCRYPT to a git-crypt that runs, or unset \
                 it for the git-crypt on PATH"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_staged_key_is_its_owners_and_gone_unless_installed() {
        let dir = tempfile::tempdir().expect("a directory");
        let keys = dir.path().join("git-crypt/keys");
        let gc = gitcrypt(dir.path());
        let staged = gc.stage_key(&keys, b"\0GITCRYPTKEY").expect("staged");
        assert_eq!(std::fs::metadata(staged.path()).expect("it").permissions().mode() & 0o777, 0o600);
        drop(staged);
        assert_eq!(std::fs::read_dir(&keys).expect("listed").count(), 0);
        let dest = keys.join("default");
        gc.stage_key(&keys, b"\0GITCRYPTKEY").expect("staged").install(&dest).expect("installed");
        assert!(gc.has_key(&dest));
        assert_eq!(gc.read_key(&dest).expect("read"), b"\0GITCRYPTKEY");
    }

    #[test]
    fn a_wait_for_another_unlock_the_lock_and_a_run_say_the_store_may_have_moved() {
        let dir = tempfile::tempdir().expect("a directory");
        let moved = std::cell::Cell::new(0);
        let program = dir.path().join("git-crypt");
        std::fs::write(&program, "#!/bin/sh\nexit 0\n").expect("written");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
        let tool = Tool::find("git-crypt", "PINAX_GITCRYPT", Some(program.as_os_str()), None);
        let git = Tool::find("git", "PINAX_GIT", None, None);
        let at = dir.path().to_path_buf();
        let gc = GitCryptCli::new(
            tool,
            git,
            at.clone(),
            None,
            at,
            Box::new(Vec::new),
            Box::new(|| moved.set(moved.get() + 1)),
        );
        let free = Duration::ZERO;
        assert_eq!(gc.await_free(dir.path(), free, &mut || false, &mut || ()), Ok(()));
        assert_eq!(moved.get(), 0, "nothing waited for");
        drop(gc.lock(dir.path(), free, &mut || ()).expect("taken at once"));
        assert_eq!(moved.get(), 1, "the lock taken, whatever the wait");
        let other = gitcrypt(dir.path()).lock(dir.path(), free, &mut || ()).expect("held by another");
        assert_eq!(gc.await_free(dir.path(), free, &mut || false, &mut || ()), Err(Busy));
        assert_eq!(moved.get(), 2, "waited");
        drop(other);
        assert!(gc.init().is_ok());
        assert_eq!(moved.get(), 3, "git-crypt ran");
    }
}
