//! The verbs, each a function over the values the root chose for it (the clock, the store and its files, the
//! machine's configuration, later the contexts' adapters), writing to the output it is given and returning the run's
//! exit status, or why it stopped (`Stop`): `run` says a refusal, or a file that could not be written, once.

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
mod evidence;
mod health;
mod hook;
mod hooks;
mod init;
mod json;
mod links;
mod log;
mod meet;
mod mv;
mod new;
mod normalize;
mod notify;
mod perf;
mod q;
mod reindex;
mod review;
mod rotate_log;
mod state;
mod today;
mod version;
mod workspaces;

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_attention::ports::NotifyLedger;
use pinax_commits::hooks::problems;
use pinax_config::ports::MachineConfig;
use pinax_config::resolved::{self, Resolved};
use pinax_config::switches::ContextSwitch;
use pinax_config::validate::{BuiltinFields, Unavailable};
use pinax_encryption::fixed::is_plaintext_path;
use pinax_encryption::ports::{Checkout, GitCrypt, Keyring, RepoProbe};
use pinax_encryption::refusal::still_ciphertext;
use pinax_encryption::state::{CryptState, crypt_state};
use pinax_encryption::unlock::Unlock;
use pinax_fs::store::store_key;
use pinax_git::repo::Repo;
use pinax_kernel::clock::Clock;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, Revisions, StoreFiles, StoreWriter, WriteError};
use pinax_links::directory::DIRECTORIES;
use pinax_links::generated::GeneratedFile;
use pinax_meetings::generated::MeetingsMoc;
use pinax_pages::fields;
use pinax_pages::ports::PageUniverse;
use pinax_pages::resolve::resolve;
use pinax_promises::ports::Tasks;
use pinax_promises::read::{Settings, read};
use pinax_promises::task::TaskRead;

use crate::args::Command;

/// Whether the meetings and reviews context runs under `config` (its default when it cannot be read).
pub fn meetings_in(config: &Result<Resolved, Unavailable>) -> Result<(), Refusal> {
    let defaults = Resolved::defaults();
    pinax_meetings::sensitive::switched_on(config.as_ref().unwrap_or(&defaults).switch(ContextSwitch::Meetings))
}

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
    /// Where the absolute `path` is in the store, once its links are followed as far as it exists (`store_key`): its
    /// path from the store's root (empty for the root itself), or none when it is outside the store. Each caller
    /// builds `path` and says its own refusal.
    pub fn store_rel(&self, path: &Path) -> Option<PathBuf> {
        store_key(path).strip_prefix(store_key(self.store)).ok().map(Path::to_path_buf)
    }

    /// The path of the store `named` (from the working directory) is, once its links are followed; none when it is
    /// outside the store.
    pub fn in_store(&self, named: &Path) -> Option<RelPath> {
        self.store_rel(&self.cwd.join(named).clean()).as_deref().and_then(rel_path)
    }

    /// The page `named` names (a slug, or a path from the store's root or absolute): a path is read as a path of the
    /// store once its links are followed (`store_key`), and is none when that leaves the store.
    pub fn page(&self, named: &str) -> Result<RelPath, Refusal> {
        let in_store = |text: &str| self.store_rel(&self.store.join(text)).as_deref().and_then(rel_path);
        resolve(named, &in_store, self.universe, self.files)
    }

    /// The store's configuration in force (its file, layered with this machine's), or why it cannot be read.
    pub fn config(&self) -> Result<Resolved, Unavailable> {
        self.config_in(self.files)
    }

    /// The configuration in force with the store's file as `files` hold it (the staged tree, for the commit gate).
    pub fn config_in(&self, files: &dyn StoreFiles) -> Result<Resolved, Unavailable> {
        let builtin: Vec<&str> = fields::names().collect();
        resolved::load(files, self.machine, self.store, BuiltinFields(&builtin))
    }

    /// Whether the meetings and reviews context runs: refused with ContextOff when `contexts.meetings` in force (its
    /// default when the configuration cannot be read, which `check` reports) is `off`.
    pub fn meetings(&self) -> Result<(), Refusal> {
        meetings_in(&self.config())
    }

    /// The fields the store's configuration declares beside the registry's: none when it cannot be read (`check`
    /// says why).
    pub fn extra_fields(&self) -> BTreeSet<String> {
        self.config().map(|config| Resolved::extra_fields(&config)).unwrap_or_default()
    }

    /// The store a repository, or the refusal of a verb that needs one (`commit`, `hooks`).
    pub fn repository(&self) -> Result<(), Refusal> {
        if self.repo.checkout() == Checkout::NotARepository {
            return Err(Refusal::new(
                RefusalCode::NotARepository,
                format!("{} is not a git repository", self.store.display()),
            ));
        }
        Ok(())
    }

    /// The open dstask tasks, as the store's configuration lets them be read (defaults when it cannot be read: `check`
    /// says why).
    pub fn task_read(&self) -> TaskRead {
        let config = self.config().unwrap_or_else(|_| Resolved::defaults());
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

/// A path from the store's root as a path of the store: none for the root itself, and for a path that is not UTF-8
/// or no path a store file may have.
fn rel_path(rel: &Path) -> Option<RelPath> {
    rel.to_str().and_then(|rel| RelPath::new(rel).ok())
}

/// The Meetings context's generated file: the directory of series.
static MEETINGS_MOC: MeetingsMoc = MeetingsMoc;

/// The files reindex regenerates beside index.md, each context's provider, `cx` saying which contexts run (mocs/
/// meetings.md only when the meetings context does): the one list `reindex`, `reindex --staged` and `commit` (whose
/// generated files are never foreign) all read.
fn generated_files(cx: &Context<'_>) -> Vec<&'static dyn GeneratedFile> {
    let meetings = cx.meetings().is_ok().then_some(&MEETINGS_MOC as &dyn GeneratedFile);
    DIRECTORIES.iter().map(|d| d as &dyn GeneratedFile).chain(meetings).collect()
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

#[derive(Debug)]
/// Why a verb stopped short of its own exit status: `run` says it once, as `pinax: <why>`.
pub enum Stop {
    /// A refusal: exit with its code's status.
    Refused(Refusal),
    /// A failure that is no refusal (a file of the store that could not be written or removed): exit 1.
    Failed(String),
    /// What the verb prints could not be written: the root's to say.
    Output(io::Error),
}

impl From<Refusal> for Stop {
    fn from(refusal: Refusal) -> Stop {
        Stop::Refused(refusal)
    }
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Stop {
        Stop::Output(error)
    }
}

impl Stop {
    /// The file at `path` that could not be written (`what`: written, removed), and why.
    fn unwritten(path: impl std::fmt::Display, what: &str, why: &WriteError) -> Stop {
        Stop::Failed(format!("{path}: cannot be {what} ({why})"))
    }
}

/// What a verb did: its exit status, or why it stopped.
type Ran = Result<u8, Stop>;

/// Writes `text` at `path`; a file that cannot be written stops the run.
fn write(cx: &Context<'_>, path: &RelPath, text: &str) -> Result<(), Stop> {
    cx.writer.write(path, text.as_bytes()).map_err(|why| Stop::unwritten(path, "written", &why))
}

/// Applies a write set in its order: the first file that cannot be written stops the run, those before it written.
fn apply<'a>(cx: &Context<'_>, writes: impl IntoIterator<Item = (&'a RelPath, &'a str)>) -> Result<(), Stop> {
    writes.into_iter().try_for_each(|(path, text)| write(cx, path, text))
}

/// The Pages context's write set, as `apply` takes it.
fn pages_set(set: &pinax_pages::plan::WriteSet) -> impl Iterator<Item = (&RelPath, &str)> {
    set.writes().iter().map(|w| (&w.path, w.text.as_str()))
}

/// Runs `command`, writing what it prints to `out` and what it reports to `err`; its exit status.
pub fn run(command: &Command, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let ran = match command {
        Command::Today => today::run(cx.clock, out).map(|()| 0).map_err(Stop::from),
        Command::Version(args) => version::run(args, cx, out),
        Command::Config(args) => config::run(args, cx, out, err),
        Command::Encrypt(args) => encrypt::run(args, cx, out, err),
        Command::Normalize(args) => normalize::run(args, cx, out),
        Command::Links(args) => links::run(args, cx, out, err),
        Command::Check(args) => check::run(args, cx, err),
        Command::Reindex(args) => reindex::run(args, cx, out, err),
        Command::Q(args) => q::run(args, cx, out, err),
        Command::Capture(args) => capture::run(args, cx, out),
        Command::New(args) => new::run(args, cx, out),
        Command::Log(args) => log::run(args, cx, out),
        Command::RotateLog(args) => rotate_log::run(args, cx, out),
        Command::Set(args) => edit::set(args, cx, out),
        Command::Unset(args) => edit::unset(args, cx, out),
        Command::Done(args) => edit::done(args, cx, out),
        Command::Tag(args) => edit::tag(args, cx, out),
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
        Command::Where(args) => workspaces::locate(args, cx, out),
        Command::Track(args) => workspaces::track(args, cx, out),
        Command::Ignore(args) => workspaces::ignore(args, cx, out),
        Command::Snooze(args) => workspaces::snooze(args, cx, out),
        Command::Meet(args) => meet::run(args, cx, out, err),
        Command::Evidence(args) => evidence::run(args, cx, out),
        Command::Perf(args) => perf::run(args, cx, out),
    };
    match ran {
        Ok(status) => Ok(status),
        Err(Stop::Refused(refusal)) => {
            writeln!(err, "pinax: {refusal}")?;
            Ok(refusal.exit_status())
        }
        Err(Stop::Failed(why)) => {
            writeln!(err, "pinax: {why}")?;
            Ok(1)
        }
        Err(Stop::Output(error)) => Err(error),
    }
}
