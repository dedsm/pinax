use std::any::Any;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_kernel::relpath::RelPath;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checkout {
    NotARepository,
    GitDoesNotRun { detail: String, remedy: String },
    NoGit(NoGit),
    NoGitDir,
    Repository { has_key: bool },
}

pub trait RepoProbe {
    fn checkout(&self) -> Checkout;

    fn crypt_config(&self) -> BTreeMap<String, String>;

    fn is_executable(&self, path: &Path) -> bool;

    fn tracked_files(&self) -> Vec<RelPath>;

    fn git_dir(&self) -> Option<PathBuf>;

    fn common_dir(&self) -> Option<PathBuf>;

    fn lock_dir(&self) -> Option<PathBuf>;

    fn has_head(&self) -> bool;

    fn blobs_at_head(&self) -> Vec<Entry>;

    fn blobs_in_index(&self) -> Vec<Entry>;

    fn stat_dirty(&self) -> Vec<RelPath>;

    fn hash_files(&self, paths: &[RelPath], cleaned: bool) -> Option<Vec<ObjectId>>;

    fn check_out_from_index(&self, paths: &[RelPath]) -> Result<(), NotCheckedOut>;

    fn blob(&self, id: &ObjectId) -> Option<Vec<u8>>;

    fn set_config(&self, key: &str, value: &str) -> Result<(), String>;

    fn is_true(&self, key: &str) -> bool;

    fn check_out_head(&self) -> Result<(), NotCheckedOut>;

    fn began_with(&self, path: &RelPath) -> bool;
}

pub use pinax_kernel::store::ObjectId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: RelPath,
    pub mode: FileMode,
    pub id: ObjectId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMode(String);

impl FileMode {
    pub fn parse(text: &str) -> Option<FileMode> {
        (text.len() == 6 && text.bytes().all(|b| (b'0'..=b'7').contains(&b))).then(|| FileMode(text.to_owned()))
    }
}

impl std::fmt::Display for FileMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub trait WordsBeside {
    fn take_away(&self) -> Result<(), String>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotWritten {
    IsThere,
    InTheStore,
    NoFolder,
    NoRoom,
    Failed(String),
}

pub trait GitCrypt {
    fn program(&self) -> Result<PathBuf, String>;

    fn smudge(&self, ciphertext: &[u8], key: Option<&Path>) -> Result<Vec<u8>, String>;

    fn read_key(&self, path: &Path) -> Result<Vec<u8>, String>;

    fn lock_checkout(&self) -> Result<(), String>;

    fn has_key(&self, path: &Path) -> bool;

    fn init(&self) -> Result<(), String>;

    fn add_gpg_user(&self, key: &str) -> Result<(), GpgError>;

    fn copy_at(&self, to: &Path, usual: &str) -> PathBuf;

    fn write_copy(&self, at: &Path, key: &[u8], replaces: bool) -> Result<(), NotWritten>;

    fn stage_key(&self, dir: &Path, data: &[u8]) -> Result<Box<dyn StagedKey>, String>;

    fn lock(&self, dir: &Path, wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy>;

    fn held_elsewhere(&self, dir: &Path) -> Option<LetGo>;
}

pub type LetGo = Box<dyn FnOnce(Duration) -> Result<(), Busy> + Send>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoGit {
    pub detail: String,
    pub remedy: String,
    pub refusal: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotCheckedOut {
    pub says: String,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GpgError {
    NotHere(String),
    Stopped(String),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyHere {
    pub fingerprint: String,
    pub name: String,
    pub address: String,
    pub opens_what_it_locks: bool,
}

pub trait Keyring {
    fn decrypt(&self, ciphertext: &[u8], batch: bool) -> Result<Vec<u8>, GpgError>;

    fn keys_here(&self) -> Vec<KeyHere>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotOpened {
    WrongPassword,
    Failed(String),
}

pub trait Passwords {
    fn lock(&self, key: &[u8], password: &str) -> Result<Vec<u8>, String>;

    fn open(&self, locked: &[u8], password: &str) -> Result<Vec<u8>, NotOpened>;

    fn is_locked(&self, bytes: &[u8]) -> bool;

    fn words(&self) -> String;

    fn guesses_log10(&self, password: &str) -> f64;
}

pub type Ask<'a> = &'a dyn Fn(&str) -> Result<String, String>;

pub trait StagedKey {
    fn path(&self) -> &Path;

    fn install(self: Box<Self>, dest: &Path) -> Result<(), String>;
}

pub struct Held {
    pub waited: bool,
    _lock: Option<Box<dyn Any>>,
}

impl Held {
    pub fn new(waited: bool, lock: Option<Box<dyn Any>>) -> Held {
        Held { waited, _lock: lock }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Busy;

#[cfg(any(test, feature = "testing"))]
pub use memory::{MemoryGitCrypt, MemoryKeyring, MemoryPasswords, MemoryRepo};

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use pinax_kernel::relpath::RelPath;

    use super::{
        Busy, Checkout, Entry, GitCrypt, GpgError, Held, KeyHere, Keyring, LetGo, NotCheckedOut, NotOpened, NotWritten,
        ObjectId, Passwords, RepoProbe, StagedKey,
    };

    #[derive(Clone, Debug)]
    pub struct MemoryRepo {
        checkout: Checkout,
        config: BTreeMap<String, String>,
        executables: BTreeSet<PathBuf>,
        tracked: Vec<RelPath>,
    }

    impl MemoryRepo {
        pub fn new(checkout: Checkout) -> MemoryRepo {
            MemoryRepo { checkout, config: BTreeMap::new(), executables: BTreeSet::new(), tracked: Vec::new() }
        }

        pub fn with_config(mut self, key: &str, value: &str) -> MemoryRepo {
            self.config.insert(key.to_lowercase(), value.to_owned());
            self
        }

        pub fn without_config(mut self, key: &str) -> MemoryRepo {
            self.config.remove(&key.to_lowercase());
            self
        }

        pub fn with_executable(mut self, path: &str) -> MemoryRepo {
            self.executables.insert(PathBuf::from(path));
            self
        }

        pub fn tracking(mut self, path: RelPath) -> MemoryRepo {
            self.tracked.push(path);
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

        fn check_out_from_index(&self, _paths: &[RelPath]) -> Result<(), NotCheckedOut> {
            Ok(())
        }

        fn blob(&self, _id: &ObjectId) -> Option<Vec<u8>> {
            None
        }

        fn set_config(&self, _key: &str, _value: &str) -> Result<(), String> {
            Ok(())
        }

        fn check_out_head(&self) -> Result<(), NotCheckedOut> {
            Ok(())
        }

        fn began_with(&self, _path: &RelPath) -> bool {
            true
        }

        fn is_true(&self, key: &str) -> bool {
            self.config.get(&key.to_lowercase()).is_some_and(|v| v == "true")
        }
    }

    #[derive(Clone, Debug, Default)]
    pub struct MemoryGitCrypt {
        pub held: Option<Duration>,
        pub locks: bool,
    }

    impl GitCrypt for MemoryGitCrypt {
        fn program(&self) -> Result<PathBuf, String> {
            if self.locks { Ok(PathBuf::from("git-crypt")) } else { Err("git-crypt not found".to_owned()) }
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
            if self.locks { Ok(()) } else { Err("no git-crypt".to_owned()) }
        }

        fn init(&self) -> Result<(), String> {
            Err("no git-crypt".to_owned())
        }

        fn add_gpg_user(&self, _key: &str) -> Result<(), GpgError> {
            Err(GpgError::Failed("no git-crypt".to_owned()))
        }

        fn copy_at(&self, to: &Path, _usual: &str) -> PathBuf {
            to.to_path_buf()
        }

        fn write_copy(&self, _at: &Path, _key: &[u8], _replaces: bool) -> Result<(), NotWritten> {
            Err(NotWritten::Failed("no file system".to_owned()))
        }

        fn stage_key(&self, _dir: &Path, _data: &[u8]) -> Result<Box<dyn StagedKey>, String> {
            Err("no file system".to_owned())
        }

        fn lock(&self, _dir: &Path, wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy> {
            match self.held {
                None => Ok(Held::new(false, None)),
                Some(held) => {
                    on_wait();
                    if held <= wait { Ok(Held::new(true, None)) } else { Err(Busy) }
                }
            }
        }

        fn held_elsewhere(&self, _dir: &Path) -> Option<LetGo> {
            let held = self.held?;
            Some(Box::new(move |wait| if held <= wait { Ok(()) } else { Err(Busy) }))
        }
    }

    #[derive(Clone, Debug, Default)]
    pub struct MemoryKeyring {
        pub opens: BTreeMap<Vec<u8>, Vec<u8>>,
        pub here: Vec<KeyHere>,
    }

    impl Keyring for MemoryKeyring {
        fn decrypt(&self, ciphertext: &[u8], _batch: bool) -> Result<Vec<u8>, GpgError> {
            let no_key = || GpgError::Failed("gpg: decryption failed: No secret key".to_owned());
            self.opens.get(ciphertext).cloned().ok_or_else(no_key)
        }

        fn keys_here(&self) -> Vec<KeyHere> {
            self.here.clone()
        }
    }

    #[derive(Clone, Debug, Default)]
    pub struct MemoryPasswords;

    const LOCKED: &str = "locked with ";

    impl Passwords for MemoryPasswords {
        fn lock(&self, key: &[u8], password: &str) -> Result<Vec<u8>, String> {
            Ok([format!("{LOCKED}{password}\n").as_bytes(), key].concat())
        }

        fn open(&self, locked: &[u8], password: &str) -> Result<Vec<u8>, NotOpened> {
            let opened = locked.strip_prefix(format!("{LOCKED}{password}\n").as_bytes());
            opened.map(<[u8]>::to_vec).ok_or(NotOpened::WrongPassword)
        }

        fn is_locked(&self, bytes: &[u8]) -> bool {
            bytes.starts_with(LOCKED.as_bytes())
        }

        fn words(&self) -> String {
            "six words chosen at random here".to_owned()
        }

        fn guesses_log10(&self, password: &str) -> f64 {
            f64::from(u32::try_from(password.len()).unwrap_or(u32::MAX))
        }
    }
}
