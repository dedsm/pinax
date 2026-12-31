use std::ffi::OsString;
use std::fs::{OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_encryption::ports::{Busy, GitCrypt, GpgError, Held, LetGo, NotWritten, StagedKey};
use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;

use crate::lock;

pub struct Programs {
    pub git_crypt: Tool,
    pub git: Tool,
    pub gpg: Tool,
}

pub struct GitCryptCli<'a> {
    programs: Programs,
    store: PathBuf,
    path: Option<OsString>,
    cwd: PathBuf,
    local_vars: Box<dyn Fn() -> Vec<OsString> + 'a>,
    moved: Box<dyn Fn() + 'a>,
}

const STAGED_KEY: &str = ".pinax-key-";

const OWNERS_ALONE: u32 = 0o600;

// D-042
const NO_GPG: &str = "gpg: No such file or directory";

impl<'a> GitCryptCli<'a> {
    // D-042
    pub fn new(
        programs: Programs,
        store: PathBuf,
        path: Option<OsString>,
        cwd: PathBuf,
        local_vars: Box<dyn Fn() -> Vec<OsString> + 'a>,
        moved: Box<dyn Fn() + 'a>,
    ) -> GitCryptCli<'a> {
        GitCryptCli { programs, store, path, cwd, local_vars, moved }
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
        let dirs = [Some(program.to_path_buf()), self.programs.git.locate(self.path.as_deref(), &self.cwd)]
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
        let tool = &self.programs.git_crypt;
        if let Some(missing) = tool.missing(self.path.as_deref()) {
            return Err(missing.to_string());
        }
        tool.locate(self.path.as_deref(), &self.cwd).ok_or_else(|| {
            format!(
                "{name} not found ({}) — {}",
                Path::new(tool.program()).display(),
                tool.remedy(),
                name = tool.name()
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

    fn add_gpg_user(&self, key: &str) -> Result<(), GpgError> {
        self.verb(&["add-gpg-user", "--no-commit", key]).map_err(|why| {
            let found_none = why.lines().any(|line| line == NO_GPG);
            match self.programs.gpg.missing(self.path.as_deref()).filter(|_| found_none) {
                Some(missing) => GpgError::NotHere(missing.to_string()),
                None => GpgError::Failed(why),
            }
        })
    }

    fn copy_at(&self, to: &Path, usual: &str) -> PathBuf {
        let file = if to.is_dir() { to.join(usual) } else { to.to_path_buf() };
        match (file.parent().and_then(|folder| folder.canonicalize().ok()), file.file_name()) {
            (Some(folder), Some(name)) => folder.join(name),
            _ => file,
        }
    }

    fn write_copy(&self, at: &Path, key: &[u8], replaces: bool) -> Result<(), NotWritten> {
        let was_there = at.is_file();
        if was_there && !replaces {
            return Err(NotWritten::IsThere);
        }
        let mut opens = OpenOptions::new();
        let opened = opens.write(true).create(true).truncate(true).mode(OWNERS_ALONE).open(at);
        let wrote = opened.and_then(|mut file| {
            if was_there {
                // D-042
                let _ = file.set_permissions(Permissions::from_mode(OWNERS_ALONE));
            }
            file.write_all(key)?;
            match file.sync_all() {
                // D-042
                Err(why) if why.kind() == ErrorKind::InvalidInput => Ok(()),
                synced => synced,
            }
        });
        wrote.map_err(|why| {
            if !was_there && at.is_file() {
                let _ = std::fs::remove_file(at);
            }
            match why.kind() {
                ErrorKind::NotFound | ErrorKind::NotADirectory => NotWritten::NoFolder,
                ErrorKind::StorageFull => NotWritten::NoRoom,
                _ => NotWritten::Failed(why.to_string()),
            }
        })
    }

    fn stage_key(&self, dir: &Path, data: &[u8]) -> Result<Box<dyn StagedKey>, String> {
        let why = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(dir).map_err(why)?;
        let mut file = tempfile::Builder::new().prefix(STAGED_KEY).tempfile_in(dir).map_err(why)?;
        file.write_all(data).map_err(why)?;
        file.as_file().sync_all().map_err(why)?;
        Ok(Box::new(Staged(file)))
    }

    fn lock(&self, dir: &Path, wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy> {
        let held = lock::lock(dir, wait, on_wait);
        (self.moved)();
        held
    }

    fn held_elsewhere(&self, dir: &Path) -> Option<LetGo> {
        lock::held_elsewhere(dir)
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

    fn programs(git_crypt: Tool) -> Programs {
        let git = Tool::find("git", "PINAX_GIT", None, None);
        Programs { git_crypt, git, gpg: Tool::find("gpg", "PINAX_GPG", None, None) }
    }

    fn gitcrypt(dir: &Path) -> GitCryptCli<'static> {
        let tool =
            Tool::find("git-crypt", "PINAX_GITCRYPT", Some(std::ffi::OsStr::new("/nonexistent/git-crypt")), None);
        GitCryptCli::new(
            programs(tool),
            dir.to_path_buf(),
            None,
            dir.to_path_buf(),
            Box::new(Vec::new),
            Box::new(|| ()),
        )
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
    fn the_lock_and_a_run_say_the_store_may_have_moved() {
        let dir = tempfile::tempdir().expect("a directory");
        let moved = std::cell::Cell::new(0);
        let program = dir.path().join("git-crypt");
        std::fs::write(&program, "#!/bin/sh\nexit 0\n").expect("written");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
        let tool = Tool::find("git-crypt", "PINAX_GITCRYPT", Some(program.as_os_str()), None);
        let at = dir.path().to_path_buf();
        let gc = GitCryptCli::new(
            programs(tool),
            at.clone(),
            None,
            at,
            Box::new(Vec::new),
            Box::new(|| moved.set(moved.get() + 1)),
        );
        let free = Duration::ZERO;
        drop(gc.lock(dir.path(), free, &mut || ()).expect("taken at once"));
        assert_eq!(moved.get(), 1, "the lock taken, whatever the wait");
        assert!(gc.init().is_ok());
        assert_eq!(moved.get(), 2, "git-crypt ran");
    }
}
