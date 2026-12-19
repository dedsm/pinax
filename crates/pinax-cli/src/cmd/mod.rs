//! The verbs, each a function over the values the root chose for it (the clock, the store and its files, the
//! machine's configuration, later the contexts' adapters), writing to the output it is given and returning the run's
//! exit status.

mod activity;
mod capture;
mod check;
mod clone;
mod commit;
mod config;
mod config_page;
mod day;
mod edit;
mod encrypt;
mod health;
mod hook;
mod hooks;
mod init;
mod json;
mod links;
mod log;
mod mv;
mod new;
mod normalize;
mod notify;
mod q;
mod reindex;
mod review;
mod rotate_log;
mod state;
mod today;
mod version;

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::Path;

use path_clean::PathClean;
use pinax_attention::ports::NotifyLedger;
use pinax_commits::hooks::problems;
use pinax_config::ports::MachineConfig;
use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_encryption::fixed::is_plaintext_path;
use pinax_encryption::ports::{GitCrypt, Keyring, RepoProbe};
use pinax_encryption::refusal::still_ciphertext;
use pinax_encryption::state::{CryptState, crypt_state};
use pinax_encryption::unlock::Unlock;
use pinax_fs::store::store_key;
use pinax_git::repo::Repo;
use pinax_kernel::clock::Clock;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, Revisions, StoreFiles, StoreWriter};
use pinax_links::directory::DIRECTORIES;
use pinax_links::generated::GeneratedFile;
use pinax_pages::fields;
use pinax_pages::ports::PageUniverse;
use pinax_pages::resolve::resolve;
use pinax_promises::ports::Tasks;
use pinax_promises::read::{Settings, read};
use pinax_promises::task::TaskRead;

use crate::args::Command;

/// What the root chose for a verb.
pub struct Context<'a> {
    /// The clock the run is on.
    pub clock: &'a dyn Clock,
    /// The run's store's path: absolute, as the root settled it.
    pub store: &'a Path,
    /// The store a bare `pinax` reaches (PINAX_DIR, else the default store), which init's first commit need not name;
    /// none without a home to find the default in.
    pub bare_store: Option<&'a Path>,
    /// The working directory, against which a path an argument names is read.
    pub cwd: &'a Path,
    /// The files of the run's store.
    pub files: &'a dyn StoreFiles,
    /// The writing of the run's store's files.
    pub writer: &'a dyn StoreWriter,
    /// The store's files a page may be among.
    pub universe: &'a dyn PageUniverse,
    /// This machine's configuration.
    pub machine: &'a dyn MachineConfig,
    /// This machine's notify ledger.
    pub ledger: &'a dyn NotifyLedger,
    /// The store's repository.
    pub repo: &'a dyn RepoProbe,
    /// The store's paths at HEAD and in the index.
    pub revisions: &'a dyn Revisions,
    /// The store's repository through the git adapter: its staged tree, and whether it opts in to fixed-clock commits.
    pub git: &'a Repo,
    /// dstask's tasks, through the dstask adapter.
    pub tasks: &'a dyn Tasks,
    /// git-crypt, which an unlock runs, and the unlock lock.
    pub gitcrypt: &'a dyn GitCrypt,
    /// gpg, which decrypts the store's GPG recipient files.
    pub keyring: &'a dyn Keyring,
    /// The home directory, which `~` names in a path an argument gives.
    pub home: Option<&'a Path>,
    /// Whether the clock is fixed (PINAX_NOW): a commit verb is then refused unless the store opts in.
    pub fixed_clock: bool,
    /// Whether GIT_ATTR_SOURCE is set: an attribute source the encryption gate refuses (G5).
    pub attr_source_set: bool,
    /// This binary's path, which a hook's shim runs; why it cannot be told, when it cannot.
    pub exe: Result<&'a Path, &'a str>,
    /// Whether the run's store is the default one (`~/pinax`), which the session hook does not name.
    pub default_store: bool,
    /// How long a fetch from the remote may take (PINAX_FETCH_TIMEOUT).
    pub fetch_timeout: std::time::Duration,
    /// PINAX_AUTOPUSH and PINAX_HOOK_PUSH, as set: whether the post-commit hook pushes.
    pub autopush: Option<&'a str>,
    pub hook_push: Option<&'a str>,
}

impl Context<'_> {
    /// The path of the store `named` (from the working directory) is, once its links are followed; none when it is
    /// outside the store.
    pub fn in_store(&self, named: &Path) -> Option<RelPath> {
        store_key(&self.cwd.join(named).clean())
            .strip_prefix(store_key(self.store))
            .ok()
            .and_then(Path::to_str)
            .and_then(|rel| RelPath::new(rel).ok())
    }

    /// The page `named` names (a slug, or a path from the store's root or absolute): a path is read as a path of the
    /// store once its links are followed (`store_key`), and is none when that leaves the store.
    pub fn page(&self, named: &str) -> Result<RelPath, Refusal> {
        let root = store_key(self.store);
        let in_store = |text: &str| {
            store_key(&self.store.join(text))
                .strip_prefix(&root)
                .ok()
                .and_then(Path::to_str)
                .and_then(|rel| RelPath::new(rel).ok())
        };
        resolve(named, &in_store, self.universe, self.files)
    }

    /// The fields the store's configuration declares beside the registry's: none when it cannot be read (`check`
    /// says why).
    pub fn extra_fields(&self) -> BTreeSet<String> {
        let builtin: Vec<&str> = fields::names().collect();
        resolved::load(self.files, self.machine, self.store, BuiltinFields(&builtin))
            .map(|config| Resolved::extra_fields(&config))
            .unwrap_or_default()
    }

    /// The open dstask tasks, as the store's configuration lets them be read (defaults when it cannot be read: `check`
    /// says why).
    pub fn task_read(&self) -> TaskRead {
        let builtin: Vec<&str> = fields::names().collect();
        let config = resolved::load(self.files, self.machine, self.store, BuiltinFields(&builtin))
            .unwrap_or_else(|_| Resolved::defaults());
        read(Settings::of(&config), false, self.tasks)
    }

    /// The store's crypt state, a locked one's hooks check judged (brain's `_crypt_state()`): a locked store whose
    /// hooks git would not run says to install them first.
    pub fn crypt_state(&self) -> CryptState {
        let state = self.crypt_state_without_hooks();
        match state {
            CryptState::Locked(_) => state.with_hooks(problems(self.git).is_empty()),
            state => state,
        }
    }

    /// An unlock of the run's store.
    pub fn unlock(&self) -> Unlock<'_> {
        Unlock {
            store: self.store,
            repo: self.repo,
            revisions: self.revisions,
            files: self.files,
            writer: self.writer,
            gitcrypt: self.gitcrypt,
            keyring: self.keyring,
        }
    }

    /// The store's crypt state, its hooks not judged (brain's `_crypt_state(hooks=False)`): what a hook itself asks.
    pub fn crypt_state_without_hooks(&self) -> CryptState {
        crypt_state(self.store, self.repo, self.revisions, self.files)
    }
}

/// The files reindex regenerates beside index.md, each context's provider: the one list `reindex`, `reindex
/// --staged` and `commit` (whose generated files are never foreign) all read.
fn generated_files() -> Vec<&'static dyn GeneratedFile> {
    DIRECTORIES.iter().map(|d| d as &dyn GeneratedFile).collect()
}

/// Whether a path of the store must be stored encrypted: any but the fixed plaintext files, in a store git-crypt
/// can be set up in (a repository; brain's `_crypt_state(...) != "off"`).
fn encrypted(state: &CryptState) -> impl Fn(&RelPath) -> bool + use<> {
    let repository = *state != CryptState::Off;
    move |path: &RelPath| repository && !is_plaintext_path(path)
}

/// A file a verb had to read and could not: still ciphertext, or why it could not be read.
fn unreadable(path: &RelPath, error: ReadError) -> Refusal {
    match error {
        ReadError::Locked => still_ciphertext(path),
        error => Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read ({error})")),
    }
}

pub use hooks::install_hooks;

/// Runs `command`, writing what it prints to `out` and what it reports to `err`; its exit status.
pub fn run(command: &Command, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match command {
        Command::Today => today::run(cx.clock, out).map(|()| 0),
        Command::Version(args) => version::run(args, cx, out, err),
        Command::Config(args) => config::run(args, cx, out, err),
        Command::Encrypt(args) => encrypt::run(args, cx, out, err),
        Command::Normalize(args) => normalize::run(args, cx, out, err),
        Command::Links(args) => links::run(args, cx, out, err),
        Command::Check(args) => check::run(args, cx, err),
        Command::Reindex(args) => reindex::run(args, cx, out, err),
        Command::Q(args) => q::run(args, cx, out, err),
        Command::Capture(args) => capture::run(args, cx, out, err),
        Command::New(args) => new::run(args, cx, out, err),
        Command::Log(args) => log::run(args, cx, out, err),
        Command::RotateLog(args) => rotate_log::run(args, cx, out, err),
        Command::Set(args) => edit::set(args, cx, out, err),
        Command::Unset(args) => edit::unset(args, cx, out, err),
        Command::Done(args) => edit::done(args, cx, out, err),
        Command::Tag(args) => edit::tag(args, cx, out, err),
        Command::Mv(args) => mv::run(args, cx, out, err),
        Command::Commit(args) => commit::run(args, cx, out, err),
        Command::Activity(args) => activity::run(args, cx, out, err),
        Command::Day(args) => day::run(args, cx, out),
        Command::Health(args) => health::run(args, cx, out, err),
        Command::Notify(args) => notify::run(args, cx, out, err),
        Command::Review(args) => review::run(args, cx, out, err),
        Command::Hooks(args) => hooks::run(args, cx, out, err),
        Command::Init(args) => init::run(args, cx, out, err),
        Command::Clone(args) => clone::run(args, cx, out, err),
        Command::Hook(args) => hook::run(args, cx, err),
    }
}
