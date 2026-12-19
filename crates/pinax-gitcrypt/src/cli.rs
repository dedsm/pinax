//! git-crypt, run on one store: found as its tool says (PINAX_GITCRYPT > the path the build baked in > PATH) and
//! named by its absolute path; run in the store with its own directory and git's first on PATH (git-crypt runs
//! `git`), without the variables that would point git at another repository; and the files an unlock reads and
//! writes beside it (D-017): the key file `--key-file` names, a key staged in, then renamed over,
//! `git-crypt/keys/default` in a git directory (its owner's alone), and the unlock lock (`pinax/unlock.lock` in a git
//! directory). The store's working files are the fs adapter's to write (D-006).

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
    /// PATH's value, which the tools are looked up on and git-crypt runs with.
    path: Option<OsString>,
    /// The working directory, against which a tool named by a relative path is read.
    cwd: PathBuf,
    /// The variables git reads to find a repository (git's own list, from the git adapter): git-crypt runs git, which
    /// must find the store's repository, never a caller's.
    local_vars: Box<dyn Fn() -> Vec<OsString> + 'a>,
}

/// The prefix of a key staged beside where it is installed.
const STAGED_KEY: &str = ".pinax-key-";

impl<'a> GitCryptCli<'a> {
    /// git-crypt as `tool` finds it, with git as `git` finds it, on the store at `store`; `path` is PATH's value and
    /// `cwd` the working directory, read once at the composition root; `local_vars` gives the variables git-crypt's
    /// runs must not inherit.
    pub fn new(
        tool: Tool,
        git: Tool,
        store: PathBuf,
        path: Option<OsString>,
        cwd: PathBuf,
        local_vars: Box<dyn Fn() -> Vec<OsString> + 'a>,
    ) -> GitCryptCli<'a> {
        GitCryptCli { tool, git, store, path, cwd, local_vars }
    }

    /// `git-crypt <args>` in the store, run to its end; what it said on stderr (else why it did not run) when it
    /// failed.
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

    /// `git-crypt <args>` in the store, `input` on its stdin.
    fn run(&self, program: &Path, args: &[OsString], input: &[u8]) -> RunOutcome {
        let dirs = [Some(program.to_path_buf()), self.git.locate(self.path.as_deref(), &self.cwd)]
            .into_iter()
            .flatten()
            .filter_map(|p| p.parent().map(Path::to_path_buf));
        let path =
            std::env::join_paths(dirs.chain(self.path.iter().flat_map(std::env::split_paths))).unwrap_or_default();
        Command::new(program)
            .args(args)
            .current_dir(&self.store)
            .env_remove((self.local_vars)())
            .env("PATH", path)
            .stdin(input.to_vec())
            .run()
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
        lock::lock(dir, wait, on_wait)
    }

    fn await_free(
        &self,
        dir: &Path,
        wait: Duration,
        busy: &mut dyn FnMut() -> bool,
        on_wait: &mut dyn FnMut(),
    ) -> Result<(), Busy> {
        lock::await_free(dir, wait, busy, on_wait)
    }
}

/// A key staged beside where it is installed.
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
        GitCryptCli::new(tool, git, dir.to_path_buf(), None, dir.to_path_buf(), Box::new(Vec::new))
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
}
