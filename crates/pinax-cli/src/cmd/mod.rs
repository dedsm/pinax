pub mod activity;
mod apart;
pub mod capture;
pub mod check;
pub mod clone;
pub mod commit;
pub mod config;
mod config_page;
pub mod day;
pub mod edit;
pub mod encrypt;
pub mod evidence;
pub mod find;
pub mod health;
pub mod hook;
pub mod hooks;
pub mod init;
mod json;
pub mod links;
pub mod log;
pub mod meet;
pub mod milestone;
pub mod mv;
pub mod new;
pub mod normalize;
pub mod notify;
pub mod perf;
pub mod q;
pub mod reindex;
pub mod report;
pub mod review;
pub mod rotate_log;
pub mod session;
pub mod setup;
mod state;
pub mod sync;
pub mod task;
mod tasks_kept;
mod that_day;
mod today;
pub mod uninstall;
pub mod version;
pub mod web;
pub mod workspaces;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use path_clean::PathClean;
use pinax_attention::ports::NotifyLedger;
use pinax_commits::hooks::problems;
use pinax_config::ports::MachineConfig;
use pinax_config::registry::KeysTable;
use pinax_config::resolved::{self, Resolved};
use pinax_config::switches::ContextSwitch;
use pinax_config::validate::{BuiltinFields, Unavailable};
use pinax_encryption::password::StorePassword;
use pinax_encryption::ports::{Checkout, GitCrypt, Keyring, Passwords, RepoProbe};
use pinax_encryption::refusal::still_ciphertext;
use pinax_encryption::state::{CryptState, crypt_state};
use pinax_encryption::unlock::Unlock;
use pinax_exec::tool::Tool;
use pinax_fs::home::DiskHome;
use pinax_fs::store::store_key;
use pinax_git::repo::Repo;
use pinax_kernel::clock::Clock;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, Revisions, StoreFiles, StoreWriter, WriteError};
use pinax_lifecycle::app::System;
use pinax_lifecycle::init::files;
use pinax_lifecycle::notes::Installed;
use pinax_lifecycle::ports::{Electron, Looks, Newest, PersonHome, TasksBranch, Updater};
use pinax_lifecycle::reminders::Service;
use pinax_lifecycle::tasks_move;
use pinax_lifecycle::uninstall::{PROGRAM, installed as how_installed};
use pinax_lifecycle::version::{Behind, Build, behind, store_version};
use pinax_links::directory::DIRECTORIES;
use pinax_links::generated::GeneratedFile;
use pinax_meetings::generated::MeetingsMoc;
use pinax_pages::fields;
use pinax_pages::ports::PageUniverse;
use pinax_pages::resolve::resolve;
use pinax_tasks::change::Keeper;
use pinax_tasks::file::Stamp;
use pinax_tasks::ports::Tasks;
use pinax_tasks::read::{Settings, read};
use pinax_tasks::task::TaskRead;
use pinax_views::privacy::Veil;
use pinax_web::sessions::{On, Sessions, Spaces, StoreSessions};

use crate::args::{Command, VerbsTable};

pub fn meetings_in(config: &Result<Resolved, Unavailable>) -> Result<(), Refusal> {
    let defaults = Resolved::defaults();
    pinax_meetings::sensitive::switched_on(config.as_ref().unwrap_or(&defaults).switch(ContextSwitch::Meetings))
}

pub fn template() -> Result<Vec<(RelPath, Vec<u8>)>, Refusal> {
    files(&[&KeysTable, &VerbsTable])
        .map_err(|missing| Refusal::new(RefusalCode::BadValue, format!("the manual: {missing}")))
}

fn asked(question: &str) -> Result<String, String> {
    rpassword::prompt_password(question).map_err(|why| why.to_string())
}

pub fn in_the_home(cx: &Context<'_>, path: &Path) -> String {
    let under = |home: &Path| {
        path.strip_prefix(home).or_else(|_| path.strip_prefix(store_key(home))).ok().map(Path::to_path_buf)
    };
    match cx.home.and_then(under) {
        Some(under) => format!("~/{}", under.display()),
        None => path.display().to_string(),
    }
}

pub fn installed(is_with_nix: bool, config: Option<PathBuf>, exe: Option<&Path>) -> Installed {
    let config = config.map(|config| DiskHome::new(&config));
    let runs = |put: &Path| put.parent().map(|at| store_key(at).join(PROGRAM.as_str())) == exe.map(store_key);
    how_installed(is_with_nix, config.as_ref().map(|config| config as &dyn PersonHome), &runs)
}

pub type Elsewhere<'a> = dyn Fn(&Path, &mut dyn FnMut(&Context<'_>)) + 'a;

pub struct Context<'a> {
    pub clock: &'a dyn Clock,
    pub store: &'a Path,
    pub is_store_named: bool,
    pub bare_store: Option<&'a Path>,
    pub store_with_no_variable: Option<&'a Path>,
    pub elsewhere: &'a Elsewhere<'a>,
    pub path: Option<&'a OsStr>,
    pub cwd: &'a Path,
    pub files: &'a dyn StoreFiles,
    pub writer: &'a dyn StoreWriter,
    pub universe: &'a dyn PageUniverse,
    pub veil: Option<&'a Veil<'a>>,
    pub machine: &'a dyn MachineConfig,
    pub ledger: &'a dyn NotifyLedger,
    pub repo: &'a dyn RepoProbe,
    pub revisions: &'a dyn Revisions,
    pub git: &'a Repo,
    pub tasks: &'a dyn Tasks,
    pub old_tasks: &'a dyn TasksBranch,
    pub gitcrypt: &'a dyn GitCrypt,
    pub keyring: &'a dyn Keyring,
    pub passwords: &'a dyn Passwords,
    pub sessions: &'a Arc<dyn Sessions>,
    pub spaces: &'a Arc<dyn Spaces>,
    pub terminal: Option<&'a str>,
    pub started_on: Option<&'a On>,
    pub home: Option<&'a Path>,
    pub config_home: Option<&'a Path>,
    pub data_home: Option<&'a Path>,
    pub zsh_home: Option<&'a Path>,
    pub timers: (Service, &'a Tool),
    pub tools_in: &'a dyn Fn() -> Vec<PathBuf>,
    pub electron: &'a Arc<dyn Electron + Send + Sync>,
    pub system: Option<System>,
    pub newest: &'a Arc<dyn Newest>,
    pub updater: &'a Arc<dyn Updater + Send + Sync>,
    pub looks: &'a Arc<dyn Looks>,
    pub installed: &'a dyn Fn() -> Installed,
    pub stdin_tty: bool,
    pub fixed_clock: bool,
    pub attr_source_set: bool,
    pub exe: Result<&'a Path, &'a str>,
    pub default_store: bool,
    pub fetch_timeout: std::time::Duration,
    pub hook_push: Option<&'a str>,
}

impl Context<'_> {
    // D-076
    pub fn whole(&self) -> Context<'_> {
        match self.veil {
            Some(veil) => Context { files: veil.files, universe: veil.universe, veil: None, ..*self },
            None => Context { ..*self },
        }
    }

    pub fn behind(&self) -> Option<Behind> {
        let whole = self.whole();
        behind(&template().ok()?, &Build::running(), whole.files, &whole.universe.files())
    }

    pub fn store_sessions(&self) -> StoreSessions {
        let store = store_key(self.store).to_string_lossy().into_owned();
        StoreSessions::new(store, self.sessions.clone(), self.spaces.clone())
    }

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

    pub fn is_shared(&self) -> bool {
        self.veil.is_some_and(|veil| !veil.is_alone())
    }

    pub fn task_read(&self) -> TaskRead {
        self.tasks_unless(false, &self.config().unwrap_or_else(|_| Resolved::defaults()))
    }

    // D-076
    pub fn tasks_unless(&self, are_left: bool, config: &Resolved) -> TaskRead {
        read(self.task_settings(config), are_left || self.is_shared(), self.tasks)
    }

    pub fn task_settings(&self, config: &Resolved) -> Settings {
        Settings::of(config, tasks_move::wait(&store_version(self.whole_files()), self.old_tasks))
    }

    // D-076
    pub fn as_it_was(&self, path: &RelPath, text: Vec<u8>) -> Option<Vec<u8>> {
        match self.veil {
            Some(veil) => veil.as_it_was(path, &text).map(String::into_bytes),
            None => Some(text),
        }
    }

    pub fn keeper(&self, config: &Resolved) -> Keeper<'_> {
        let now = self.clock.now();
        Keeper {
            settings: self.task_settings(config),
            tasks: self.tasks,
            now: Stamp::at(now, self.clock.utc_offset(now)),
        }
    }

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
            files: self.whole_files(),
            writer: self.writer,
            gitcrypt: self.gitcrypt,
            keyring: self.keyring,
            password: self.password(),
        }
    }

    pub fn password(&self) -> StorePassword<'_> {
        StorePassword {
            repo: self.repo,
            files: self.whole_files(),
            writer: self.writer,
            gitcrypt: self.gitcrypt,
            passwords: self.passwords,
            ask: if self.stdin_tty { Some(&asked) } else { None },
        }
    }

    pub fn crypt_state_without_hooks(&self) -> CryptState {
        crypt_state(self.store, self.repo, self.revisions, self.whole_files())
    }

    fn whole_files(&self) -> &dyn StoreFiles {
        self.veil.map_or(self.files, |veil| veil.files)
    }
}

fn rel_path(rel: &Path) -> Option<RelPath> {
    rel.to_str().and_then(|rel| RelPath::new(rel).ok())
}

static MEETINGS_MOC: MeetingsMoc = MeetingsMoc;

fn generated_files(cx: &Context<'_>) -> Vec<&'static dyn GeneratedFile> {
    let meetings = cx.meetings().is_ok().then_some(&MEETINGS_MOC as &dyn GeneratedFile);
    DIRECTORIES.iter().map(|d| d as &dyn GeneratedFile).chain(meetings).collect()
}

fn unreadable(path: &RelPath, error: ReadError) -> Refusal {
    match error {
        ReadError::Locked => still_ciphertext(path),
        error => Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read ({error})")),
    }
}

pub use hooks::install_hooks;
pub use notify::unclaimed;
pub use session::{broken, silent};

#[derive(Debug)]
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
        Command::Task(args) => task::run(args, cx, out, err),
        Command::Report(args) => report::run(args, cx, out, err),
        Command::Today => today::run(cx.clock, out).map(|()| 0).map_err(Stop::from),
        Command::Version(args) => version::run(args, cx, out),
        Command::Sync(args) => sync::run(args, cx, out, err),
        Command::Config(args) => config::run(args, cx, out, err),
        Command::Encrypt(args) => encrypt::run(args, cx, out, err),
        Command::Normalize(args) => normalize::run(args, cx, out),
        Command::Links(args) => links::run(args, cx, out, err),
        Command::Check(args) => check::run(args, cx, err),
        Command::Reindex(args) => reindex::run(args, cx, out, err),
        Command::Find(args) => find::run(args, cx, out, err),
        Command::Q(args) => q::run(args, cx, out, err),
        Command::Capture(args) => capture::run(args, cx, out),
        Command::New(args) => new::run(args, cx, out),
        Command::Log(args) => log::run(args, cx, out),
        Command::RotateLog(args) => rotate_log::run(args, cx, out),
        Command::Set(args) => edit::set(args, cx, out),
        Command::Unset(args) => edit::unset(args, cx, out),
        Command::Done(args) => edit::done(args, cx, out),
        Command::Milestone(args) => milestone::run(args, cx, out),
        Command::Tag(args) => edit::tag(args, cx, out),
        Command::Mv(args) => mv::run(args, cx, out, err),
        Command::Commit(args) => commit::run(args, cx, out, err),
        Command::Activity(args) => activity::run(args, cx, out, err),
        Command::Day(args) => day::run(args, cx, out),
        Command::Web(args) => web::run(args, cx, out),
        Command::Health(args) => health::run(args, cx, out, err),
        Command::Notify(args) => notify::run(args, cx, out, err),
        Command::Review(args) => review::run(args, cx, out, err),
        Command::Hooks(args) => hooks::run(args, cx, out, err),
        Command::Init(args) => init::run(args, cx, out, err),
        Command::Clone(args) => clone::run(args, cx, out, err),
        Command::Hook(args) => hook::run(args, cx, err),
        Command::Setup(args) => setup::run(args, cx, out, err),
        Command::Uninstall(args) => uninstall::run(args, cx, out, err),
        Command::SessionStart(args) => session::start(args, cx, out),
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
