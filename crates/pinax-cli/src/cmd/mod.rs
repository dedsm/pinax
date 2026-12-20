//! The verbs: each a function over the values the root chose for it, returning the exit status or why it stopped.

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
mod sync;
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

pub fn meetings_in(config: &Result<Resolved, Unavailable>) -> Result<(), Refusal> {
    let defaults = Resolved::defaults();
    pinax_meetings::sensitive::switched_on(config.as_ref().unwrap_or(&defaults).switch(ContextSwitch::Meetings))
}

pub struct Context<'a> {
    pub clock: &'a dyn Clock,
    pub store: &'a Path,
    // The store a bare `pinax` reaches, which init's first commit need not name.
    pub bare_store: Option<&'a Path>,
    pub cwd: &'a Path,
    pub files: &'a dyn StoreFiles,
    pub writer: &'a dyn StoreWriter,
    pub universe: &'a dyn PageUniverse,
    pub machine: &'a dyn MachineConfig,
    pub ledger: &'a dyn NotifyLedger,
    pub repo: &'a dyn RepoProbe,
    pub revisions: &'a dyn Revisions,
    pub git: &'a Repo,
    pub tasks: &'a dyn Tasks,
    pub gitcrypt: &'a dyn GitCrypt,
    pub keyring: &'a dyn Keyring,
    pub home: Option<&'a Path>,
    // XDG_CONFIG_HOME and XDG_STATE_HOME, as the root read them: where brain kept this machine's files.
    pub config_home: Option<&'a Path>,
    pub state_home: Option<&'a Path>,
    pub fixed_clock: bool,
    pub attr_source_set: bool,
    pub exe: Result<&'a Path, &'a str>,
    pub default_store: bool,
    pub fetch_timeout: std::time::Duration,
    pub autopush: Option<&'a str>,
    pub hook_push: Option<&'a str>,
}

impl Context<'_> {
    pub fn store_rel(&self, path: &Path) -> Option<PathBuf> {
        store_key(path).strip_prefix(store_key(self.store)).ok().map(Path::to_path_buf)
    }

    pub fn in_store(&self, named: &Path) -> Option<RelPath> {
        self.store_rel(&self.cwd.join(named).clean()).as_deref().and_then(rel_path)
    }

    pub fn page(&self, named: &str) -> Result<RelPath, Refusal> {
        let in_store = |text: &str| self.store_rel(&self.store.join(text)).as_deref().and_then(rel_path);
        resolve(named, &in_store, self.universe, self.files)
    }

    pub fn config(&self) -> Result<Resolved, Unavailable> {
        self.config_in(self.files)
    }

    pub fn config_in(&self, files: &dyn StoreFiles) -> Result<Resolved, Unavailable> {
        let builtin: Vec<&str> = fields::names().collect();
        resolved::load(files, self.machine, self.store, BuiltinFields(&builtin))
    }

    pub fn meetings(&self) -> Result<(), Refusal> {
        meetings_in(&self.config())
    }

    pub fn extra_fields(&self) -> BTreeSet<String> {
        self.config().map(|config| Resolved::extra_fields(&config)).unwrap_or_default()
    }

    pub fn repository(&self) -> Result<(), Refusal> {
        if self.repo.checkout() == Checkout::NotARepository {
            return Err(Refusal::new(
                RefusalCode::NotARepository,
                format!("{} is not a git repository", self.store.display()),
            ));
        }
        Ok(())
    }

    pub fn task_read(&self) -> TaskRead {
        let config = self.config().unwrap_or_else(|_| Resolved::defaults());
        read(Settings::of(&config), false, self.tasks)
    }

    // brain's `_crypt_state()`: a locked store whose hooks git would not run says to install them first.
    pub fn crypt_state(&self) -> CryptState {
        let state = self.crypt_state_without_hooks();
        match state {
            CryptState::Locked(_) => state.with_hooks(problems(self.git).is_empty()),
            state => state,
        }
    }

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

    // brain's `_crypt_state(hooks=False)`: what a hook itself asks.
    pub fn crypt_state_without_hooks(&self) -> CryptState {
        crypt_state(self.store, self.repo, self.revisions, self.files)
    }
}

fn rel_path(rel: &Path) -> Option<RelPath> {
    rel.to_str().and_then(|rel| RelPath::new(rel).ok())
}

static MEETINGS_MOC: MeetingsMoc = MeetingsMoc;

// The one list `reindex`, `reindex --staged` and `commit` read (whose generated files are never foreign).
fn generated_files(cx: &Context<'_>) -> Vec<&'static dyn GeneratedFile> {
    let meetings = cx.meetings().is_ok().then_some(&MEETINGS_MOC as &dyn GeneratedFile);
    DIRECTORIES.iter().map(|d| d as &dyn GeneratedFile).chain(meetings).collect()
}

// brain's `_crypt_state(...) != "off"`.
fn encrypted(state: &CryptState) -> impl Fn(&RelPath) -> bool + use<> {
    let repository = *state != CryptState::Off;
    move |path: &RelPath| repository && !is_plaintext_path(path)
}

fn unreadable(path: &RelPath, error: ReadError) -> Refusal {
    match error {
        ReadError::Locked => still_ciphertext(path),
        error => Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read ({error})")),
    }
}

pub use hooks::install_hooks;

#[derive(Debug)]
// `run` says a Stop once, as `pinax: <why>`.
pub enum Stop {
    Refused(Refusal),
    Failed(String),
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
    fn unwritten(path: impl std::fmt::Display, what: &str, why: &WriteError) -> Stop {
        Stop::Failed(format!("{path}: cannot be {what} ({why})"))
    }
}

type Ran = Result<u8, Stop>;

fn write(cx: &Context<'_>, path: &RelPath, text: &str) -> Result<(), Stop> {
    cx.writer.write(path, text.as_bytes()).map_err(|why| Stop::unwritten(path, "written", &why))
}

fn apply<'a>(cx: &Context<'_>, writes: impl IntoIterator<Item = (&'a RelPath, &'a str)>) -> Result<(), Stop> {
    writes.into_iter().try_for_each(|(path, text)| write(cx, path, text))
}

fn pages_set(set: &pinax_pages::plan::WriteSet) -> impl Iterator<Item = (&RelPath, &str)> {
    set.writes().iter().map(|w| (&w.path, w.text.as_str()))
}

pub fn run(command: &Command, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let ran = match command {
        Command::Today => today::run(cx.clock, out).map(|()| 0).map_err(Stop::from),
        Command::Version(args) => version::run(args, cx, out),
        Command::Sync(args) => sync::run(args, cx, out, err),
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
