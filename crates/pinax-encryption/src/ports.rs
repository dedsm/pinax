//! The encryption context's ports: what it asks of the repository (RepoProbe, which the git adapter implements), of
//! git-crypt (GitCrypt, the git-crypt adapter's) and of gpg (Keyring, the gpg adapter's: decrypting a recipient file,
//! and nothing else). It reads a path at HEAD through the kernel's Revisions and a
//! working file through the kernel's StoreFiles.

use std::any::Any;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_kernel::relpath::RelPath;

/// The checkout the store is, as git sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checkout {
    /// No `.git` at the store's root: not a git repository at all.
    NotARepository,
    /// git did not run (it is missing, cannot start, or a signal ended it).
    GitDoesNotRun {
        /// Why, in one line (`/nonexistent/git: not found`).
        detail: String,
        /// What to do, which depends on where git was found (its variable, the build, PATH).
        remedy: String,
    },
    /// git ran and could not say where the repository is (a `.git` file that points nowhere, a broken repository).
    NoGitDir,
    /// A repository; whether this checkout's own git directory holds git-crypt's key (`git-crypt/keys/default` in
    /// `--absolute-git-dir`, not the common one: a linked worktree needs its own).
    Repository { has_key: bool },
}

/// The repository behind a store, as the crypt state reads it.
pub trait RepoProbe {
    /// The checkout the store is.
    fn checkout(&self) -> Checkout;

    /// The `filter.git-crypt.*` and `diff.git-crypt.*` keys in force, from every scope git reads, their names lower
    /// case, a key set without a value holding `""`.
    fn crypt_config(&self) -> BTreeMap<String, String>;

    /// Whether `path` names an existing regular file this user may execute.
    fn is_executable(&self, path: &Path) -> bool;

    /// The paths git tracks (the index), store-relative.
    fn tracked_files(&self) -> Vec<RelPath>;

    /// The checkout's own git directory as git names it (`rev-parse --absolute-git-dir`: a linked worktree's own);
    /// none when git cannot say.
    fn git_dir(&self) -> Option<PathBuf>;

    /// The git directory every worktree of the repository shares (`--git-common-dir`, absolute): the main
    /// checkout's; none when git cannot say.
    fn common_dir(&self) -> Option<PathBuf>;

    /// Where the checkout keeps its unlock lock: `.git` itself when it is a directory (no git run: every command
    /// asks), else the git directory git names when there is a `.git`; none when there is none.
    fn lock_dir(&self) -> Option<PathBuf>;

    /// Whether HEAD names a commit.
    fn has_head(&self) -> bool;

    /// The blobs of HEAD's tree; none when there is no HEAD or git cannot list it.
    fn blobs_at_head(&self) -> Vec<Entry>;

    /// The blobs the index holds (stage 0).
    fn blobs_in_index(&self) -> Vec<Entry>;

    /// The tracked working files whose stat data no longer matches the index (`diff-files`): changed, or merely
    /// rewritten.
    fn stat_dirty(&self) -> Vec<RelPath>;

    /// The blob id of each working file at `paths`, in order: as it is (`cleaned` false: past every filter), or as
    /// the clean filter would store it (`cleaned` true); none when git cannot say.
    fn hash_files(&self, paths: &[RelPath], cleaned: bool) -> Option<Vec<ObjectId>>;

    /// Adds the working files at `paths` to the index again (`update-index --stdin`), through the clean filter; why
    /// not, when git refuses.
    fn re_add(&self, paths: &[RelPath]) -> Result<(), String>;

    /// Puts `entries` back in the index as they were (`update-index --index-info`).
    fn restore_entries(&self, entries: &[Entry]) -> Result<(), String>;

    /// A blob's bytes as git stores them (ciphertext stays ciphertext), by its id; none when git cannot read it.
    fn blob(&self, id: &ObjectId) -> Option<Vec<u8>>;

    /// Sets `key` to `value` in the repository's own configuration; why not, when git refuses.
    fn set_config(&self, key: &str, value: &str) -> Result<(), String>;

    /// Whether git reads `key` as true, from every scope it reads (`config --type=bool --get`): false when it is
    /// unset, not a boolean, or git cannot say.
    fn is_true(&self, key: &str) -> bool;

    /// Checks out every path of HEAD into the index and the working tree, through the filters (`checkout -f HEAD --
    /// .`): a linked worktree made without a checkout; why not, when git refuses.
    fn check_out_head(&self) -> Result<(), String>;
}

pub use pinax_kernel::store::ObjectId;

/// A blob of a tree or of the index: its path, mode and id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: RelPath,
    pub mode: FileMode,
    pub id: ObjectId,
}

/// A blob's mode in a tree or the index, as git prints it: six octal digits (`100644`, `100755`, `120000`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMode(String);

impl FileMode {
    /// The mode `text` is, or none when it is not one.
    pub fn parse(text: &str) -> Option<FileMode> {
        (text.len() == 6 && text.bytes().all(|b| (b'0'..=b'7').contains(&b))).then(|| FileMode(text.to_owned()))
    }
}

impl std::fmt::Display for FileMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// git-crypt, as init and an unlock run it, and the unlock lock a checkout's commands take turns on.
pub trait GitCrypt {
    /// git-crypt's absolute path, what the filter must name; why it cannot be found, with the remedy.
    fn program(&self) -> Result<PathBuf, String>;

    /// `ciphertext` decrypted (`git-crypt smudge`, in the store), with the key the checkout holds or the one in the
    /// file `key`; why not, in a line, when git-crypt fails. Bytes that were not ciphertext come back as they were.
    fn smudge(&self, ciphertext: &[u8], key: Option<&Path>) -> Result<Vec<u8>, String>;

    /// The bytes of a key file (never a page); why it cannot be read.
    fn read_key(&self, path: &Path) -> Result<Vec<u8>, String>;

    /// Locks the checkout (`git-crypt lock`, in the store): the key removed from its git directory, the filter
    /// unset and the encrypted files checked out as ciphertext; what git-crypt said, when it refused.
    fn lock_checkout(&self) -> Result<(), String>;

    /// Whether a file is at `path`.
    fn has_key(&self, path: &Path) -> bool;

    /// Makes the store's key (`git-crypt init`, in the store), kept in its git directory; what git-crypt said, when it
    /// refused.
    fn init(&self) -> Result<(), String>;

    /// Encrypts the store's key to the GnuPG key `key`, as given (`git-crypt add-gpg-user --no-commit`, in the store:
    /// a recipient file under `.git-crypt/`, staged, nothing committed); what git-crypt said, when it refused.
    fn add_gpg_user(&self, key: &str) -> Result<(), String>;

    /// `data` written to a new file of its owner's alone in `dir` (made when missing), which a key is tried from
    /// before it is installed; removed when the staged key is dropped uninstalled.
    fn stage_key(&self, dir: &Path, data: &[u8]) -> Result<Box<dyn StagedKey>, String>;

    /// The unlock lock in `dir` (`pinax/unlock.lock`, made when missing), held alone: taken at once, or after
    /// `on_wait` is called and another holder lets go within `wait`. `Busy` when it did not. With no lock file to be
    /// had, held without one.
    fn lock(&self, dir: &Path, wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy>;

    /// Returns once nobody holds the unlock lock in `dir` (one that was never made is free): at once when it is
    /// free or `busy` says not to wait (the holder is still asking for the key), else after `on_wait` is called and
    /// the holder lets go within `wait`. `Busy` when it did not.
    fn await_free(
        &self,
        dir: &Path,
        wait: Duration,
        busy: &mut dyn FnMut() -> bool,
        on_wait: &mut dyn FnMut(),
    ) -> Result<(), Busy>;
}

/// gpg, as the store's GPG recipients are read: the one thing asked of it.
pub trait Keyring {
    /// `ciphertext` (a recipient file's bytes) decrypted by gpg (`gpg --quiet --decrypt`, `--batch` when `batch`),
    /// with whatever key of the person's it takes, a PIN asked by their pinentry; why not, in a line.
    fn decrypt(&self, ciphertext: &[u8], batch: bool) -> Result<Vec<u8>, String>;
}

/// A key written beside where it would be installed, not installed yet.
pub trait StagedKey {
    /// Where it is.
    fn path(&self) -> &Path;

    /// Installs it at `dest`, renamed over what is there.
    fn install(self: Box<Self>, dest: &Path) -> Result<(), String>;
}

/// The unlock lock, held until it is dropped.
pub struct Held {
    /// Whether another command held it first (its unlock is over: the state says how it went).
    pub waited: bool,
    _lock: Option<Box<dyn Any>>,
}

impl Held {
    /// The lock `lock` (none when there was none to take), and whether it was waited for.
    pub fn new(waited: bool, lock: Option<Box<dyn Any>>) -> Held {
        Held { waited, _lock: lock }
    }
}

/// Another command held the unlock lock for the whole wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Busy;

#[cfg(any(test, feature = "testing"))]
pub use memory::{MemoryGitCrypt, MemoryKeyring, MemoryRepo};

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use pinax_kernel::relpath::RelPath;

    use super::{Busy, Checkout, Entry, GitCrypt, Held, Keyring, ObjectId, RepoProbe, StagedKey};

    /// A repository in memory: the RepoProbe the context's domain tests hold.
    #[derive(Clone, Debug)]
    pub struct MemoryRepo {
        checkout: Checkout,
        config: BTreeMap<String, String>,
        executables: BTreeSet<PathBuf>,
        tracked: Vec<RelPath>,
        restore_fails: Option<String>,
    }

    impl MemoryRepo {
        /// A checkout as `checkout` says, with no configuration, no executable and nothing tracked.
        pub fn new(checkout: Checkout) -> MemoryRepo {
            MemoryRepo {
                checkout,
                config: BTreeMap::new(),
                executables: BTreeSet::new(),
                tracked: Vec::new(),
                restore_fails: None,
            }
        }

        /// The same repository, with `key` set to `value`.
        pub fn with_config(mut self, key: &str, value: &str) -> MemoryRepo {
            self.config.insert(key.to_lowercase(), value.to_owned());
            self
        }

        /// The same repository, with `key` unset.
        pub fn without_config(mut self, key: &str) -> MemoryRepo {
            self.config.remove(&key.to_lowercase());
            self
        }

        /// The same repository, with an executable at `path`.
        pub fn with_executable(mut self, path: &str) -> MemoryRepo {
            self.executables.insert(PathBuf::from(path));
            self
        }

        /// The same repository, tracking `path`.
        pub fn tracking(mut self, path: RelPath) -> MemoryRepo {
            self.tracked.push(path);
            self
        }

        /// The same repository, where putting index entries back fails as `why` says.
        pub fn failing_restore(mut self, why: &str) -> MemoryRepo {
            self.restore_fails = Some(why.to_owned());
            self
        }
    }

    impl RepoProbe for MemoryRepo {
        fn checkout(&self) -> Checkout {
            self.checkout.clone()
        }

        fn crypt_config(&self) -> BTreeMap<String, String> {
            self.config.clone()
        }

        fn is_executable(&self, path: &Path) -> bool {
            self.executables.contains(path)
        }

        fn tracked_files(&self) -> Vec<RelPath> {
            self.tracked.clone()
        }

        fn git_dir(&self) -> Option<PathBuf> {
            Some(PathBuf::from("/store/.git"))
        }

        fn common_dir(&self) -> Option<PathBuf> {
            self.git_dir()
        }

        fn lock_dir(&self) -> Option<PathBuf> {
            self.git_dir()
        }

        fn has_head(&self) -> bool {
            false
        }

        fn blobs_at_head(&self) -> Vec<Entry> {
            Vec::new()
        }

        fn blobs_in_index(&self) -> Vec<Entry> {
            Vec::new()
        }

        fn stat_dirty(&self) -> Vec<RelPath> {
            Vec::new()
        }

        fn hash_files(&self, _paths: &[RelPath], _cleaned: bool) -> Option<Vec<ObjectId>> {
            None
        }

        fn re_add(&self, _paths: &[RelPath]) -> Result<(), String> {
            Ok(())
        }

        fn restore_entries(&self, _entries: &[Entry]) -> Result<(), String> {
            self.restore_fails.clone().map_or(Ok(()), Err)
        }

        fn blob(&self, _id: &ObjectId) -> Option<Vec<u8>> {
            None
        }

        fn set_config(&self, _key: &str, _value: &str) -> Result<(), String> {
            Ok(())
        }

        fn check_out_head(&self) -> Result<(), String> {
            Ok(())
        }

        fn is_true(&self, key: &str) -> bool {
            self.config.get(&key.to_lowercase()).is_some_and(|v| v == "true")
        }
    }

    /// git-crypt in memory: a lock another command holds or not, and nothing else it can do (the unlock itself is
    /// the black-box tests').
    #[derive(Clone, Debug, Default)]
    pub struct MemoryGitCrypt {
        /// Whether another command holds the unlock lock, and whether it lets go within the wait.
        pub held: Option<bool>,
    }

    impl GitCrypt for MemoryGitCrypt {
        fn program(&self) -> Result<PathBuf, String> {
            Err("git-crypt not found".to_owned())
        }

        fn smudge(&self, _ciphertext: &[u8], _key: Option<&Path>) -> Result<Vec<u8>, String> {
            Err("no git-crypt".to_owned())
        }

        fn read_key(&self, path: &Path) -> Result<Vec<u8>, String> {
            Err(format!("{}: no such file", path.display()))
        }

        fn has_key(&self, _path: &Path) -> bool {
            false
        }

        fn lock_checkout(&self) -> Result<(), String> {
            Err("no git-crypt".to_owned())
        }

        fn init(&self) -> Result<(), String> {
            Err("no git-crypt".to_owned())
        }

        fn add_gpg_user(&self, _key: &str) -> Result<(), String> {
            Err("no git-crypt".to_owned())
        }

        fn stage_key(&self, _dir: &Path, _data: &[u8]) -> Result<Box<dyn StagedKey>, String> {
            Err("no file system".to_owned())
        }

        fn lock(&self, _dir: &Path, _wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy> {
            match self.held {
                None => Ok(Held::new(false, None)),
                Some(lets_go) => {
                    on_wait();
                    if lets_go { Ok(Held::new(true, None)) } else { Err(Busy) }
                }
            }
        }

        fn await_free(
            &self,
            _dir: &Path,
            _wait: Duration,
            busy: &mut dyn FnMut() -> bool,
            on_wait: &mut dyn FnMut(),
        ) -> Result<(), Busy> {
            match self.held {
                None => Ok(()),
                Some(_) if busy() => Ok(()),
                Some(lets_go) => {
                    on_wait();
                    if lets_go { Ok(()) } else { Err(Busy) }
                }
            }
        }
    }

    /// gpg in memory: the plaintext each ciphertext it can decrypt gives.
    #[derive(Clone, Debug, Default)]
    pub struct MemoryKeyring {
        pub opens: BTreeMap<Vec<u8>, Vec<u8>>,
    }

    impl Keyring for MemoryKeyring {
        fn decrypt(&self, ciphertext: &[u8], _batch: bool) -> Result<Vec<u8>, String> {
            self.opens.get(ciphertext).cloned().ok_or_else(|| "gpg: decryption failed: No secret key".to_owned())
        }
    }
}
