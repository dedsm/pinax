use std::cell::OnceCell;
use std::ffi::{OsStr, OsString};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use path_clean::PathClean;
use pinax_age::passwords::Age;
use pinax_clock::fixed::{FixedClock, NowError};
use pinax_clock::system::{LocalZone, SystemClock};
use pinax_commits::post_commit::{BATCH_SSH, HOOK_PUSH_VAR};
use pinax_commits::remote::{FETCH_TIMEOUT_VAR, fetch_timeout};
use pinax_config::resolved::{Said, said_of_the_machine};
use pinax_electron::newest::OnGitHub;
use pinax_electron::release::Release;
use pinax_electron::updates::ByTheScript;
use pinax_encryption::auto_unlock::{Pinentry, auto_unlock, wanted};
use pinax_encryption::refusal::{CommandClass, refusal};
use pinax_exec::tool::{Tool, folders_of};
use pinax_fs::ledger::DiskLedger;
use pinax_fs::looks::DiskLooks;
use pinax_fs::machine::{DiskMachine, config_folder};
use pinax_fs::store::{DiskStore, is_dir, store_key};
use pinax_git::repo::{FIXED_CLOCK_COMMITS, Repo, toplevel};
use pinax_git::tasks::StoreTasks;
use pinax_git::tasks_branch::OldTasks;
use pinax_gitcrypt::cli::{GitCryptCli, Programs};
use pinax_gpg::cli::GpgCli;
use pinax_hc::herdr::Herdr;
use pinax_hc::sessions::Hc;
use pinax_kernel::clock::Clock;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::app::System;
use pinax_lifecycle::ports::{Electron, Looks, Newest, Updater};
use pinax_lifecycle::reminders::Service;
use pinax_pages::ports::PageUniverse;
use pinax_web::sessions::{On, Sessions, Spaces};

use crate::args::{Cli, Command, Invocation};
use crate::cmd::clone::CloneArgs;
use crate::cmd::init::InitArgs;
use crate::cmd::{self, Context};

pub(crate) const STORE_VAR: &str = "PINAX_DIR";

const NOW_VAR: &str = "PINAX_NOW";

pub(crate) const PAGE_VAR: &str = "PINAX_PAGE";

pub(crate) const TASK_VAR: &str = "PINAX_TASK";

const CONFIG_HOME_VAR: &str = "XDG_CONFIG_HOME";
const DATA_HOME_VAR: &str = "XDG_DATA_HOME";
const STATE_HOME_VAR: &str = "XDG_STATE_HOME";
const ZSH_HOME_VAR: &str = "ZDOTDIR";

pub(crate) const DEFAULT_STORE: &str = "pinax";

const GIT_VAR: &str = "PINAX_GIT";
const HC_VAR: &str = "PINAX_HC";
const HERDR_VAR: &str = "PINAX_HERDR";
const SYSTEMCTL_VAR: &str = "PINAX_SYSTEMCTL";
const LAUNCHCTL_VAR: &str = "PINAX_LAUNCHCTL";
const CURL_VAR: &str = "PINAX_CURL";

// D-042
const TERMINAL_VAR: &str = "HC_TERMINAL_ID";

const SKIP_VAR: &str = "SKIP_PINAX_HOOK";

const GITCRYPT_VAR: &str = "PINAX_GITCRYPT";
const GPG_VAR: &str = "PINAX_GPG";

// D-042
const GIT_EXEC_PATH_VAR: &str = "GIT_EXEC_PATH";

const INDEX_VAR: &str = "GIT_INDEX_FILE";

const SSH_VAR: &str = "GIT_SSH_COMMAND";

const ATTR_SOURCE_VAR: &str = "GIT_ATTR_SOURCE";

const BAKED_GIT: Option<&str> = option_env!("PINAX_BAKED_GIT");

const BAKED_GITCRYPT: Option<&str> = option_env!("PINAX_BAKED_GITCRYPT");
const BAKED_CURL: Option<&str> = option_env!("PINAX_BAKED_CURL");
const BAKED_GPG: Option<&str> = option_env!("PINAX_BAKED_GPG");

fn nothing_said() -> Said {
    Said { store: Ok(None), fetch_timeout: None, look_for_updates: true }
}

#[derive(Clone, Debug)]
struct Environment {
    is_store_named: bool,
    store_var: Option<OsString>,
    said: Said,
    now_var: Option<OsString>,
    home: Option<PathBuf>,
    config_home: Option<PathBuf>,
    data_home: Option<PathBuf>,
    state_home: Option<PathBuf>,
    zsh_home: Option<PathBuf>,
    cwd: PathBuf,
    git_var: Option<OsString>,
    gitcrypt_var: Option<OsString>,
    gpg_var: Option<OsString>,
    hc_var: Option<OsString>,
    herdr_var: Option<OsString>,
    systemctl_var: Option<OsString>,
    launchctl_var: Option<OsString>,
    curl_var: Option<OsString>,
    terminal: Option<String>,
    started_on: Option<On>,
    path_var: Option<OsString>,
    under_git: bool,
    pinentry: Pinentry,
    index_var: Option<OsString>,
    attr_source_set: bool,
    ssh_command: Option<OsString>,
    hook_push: Option<String>,
    fetch_timeout: Option<String>,
    is_hook_skipped: bool,
    exe: Result<PathBuf, String>,
}

fn empty_store_flag() -> Refusal {
    Refusal::new(RefusalCode::MissingArgument, "--store needs a path")
}

fn bad_now(e: NowError) -> Refusal {
    Refusal::new(RefusalCode::BadValue, e.to_string())
}

fn no_home() -> Refusal {
    Refusal::new(
        RefusalCode::NoStore,
        format!(
            "no home directory, so no default store (~/{DEFAULT_STORE}): pass --store (or set {STORE_VAR}) to the \
             store you mean"
        ),
    )
}

fn real_store_guard(verb: &str, store: &Path) -> Refusal {
    Refusal::new(
        RefusalCode::RealStoreGuard,
        format!(
            "refusing `{verb}` on the default store {}: the clock is fixed ({NOW_VAR} is set) — pass --store (or set \
             {STORE_VAR}) to the store you mean, or unset {NOW_VAR} for the real one",
            store.display()
        ),
    )
}

pub(crate) fn fixed_clock_commit() -> Refusal {
    Refusal::new(
        RefusalCode::FixedClockCommit,
        format!(
            "test clock set: refusing to commit ({NOW_VAR} set; unset it — only a test store opts in, with `git config \
             {FIXED_CLOCK_COMMITS} true`)"
        ),
    )
}

enum RunClock {
    System(SystemClock),
    Fixed(FixedClock),
}

#[derive(Clone, Copy)]
enum ClockKind {
    System,
    Fixed,
}

#[derive(Debug, PartialEq, Eq)]
struct Store {
    path: PathBuf,
    is_default: bool,
    is_the_persons: bool,
}

pub fn run(Invocation { cli, verb: name }: Invocation) -> ExitCode {
    let mut env = Environment::read();
    if let Command::SessionStart(args) = &cli.command
        && env.is_hook_skipped
    {
        return ended(cmd::silent(args.agent, &mut io::stdout()).map(|()| 0));
    }
    let machine = DiskMachine::new(env.config_home.as_deref(), env.home.as_deref());
    env.said = said_of_the_machine(&machine);
    env.is_store_named = cli.store.is_some() || env.store_var.is_some();
    let hook_store = match &cli.command {
        Command::Hook(_) if is_dir(&env.cwd.join(".git")) => Some(env.cwd.clone()),
        Command::Hook(_) => toplevel(&git_tool(&env), &env.cwd),
        Command::Init(InitArgs { dir, .. }) | Command::Clone(CloneArgs { dir, .. }) => {
            dir.as_deref().map(|dir| absolute(&expand_user(dir, env.home.as_deref()), &env.cwd))
        }
        _ => None,
    };
    match prepare(&cli, &name, &env, hook_store, &mut io::stderr()) {
        Ok((clock, store)) => verb(&cli.command, &clock, &store, &env, machine),
        Err(refusal) => refused(&cli.command, &refusal),
    }
}

fn refused(command: &Command, refusal: &Refusal) -> ExitCode {
    eprintln!("pinax: {refusal}");
    match command {
        Command::SessionStart(args) => ended(cmd::broken(args.agent, &mut io::stdout()).map(|()| 0)),
        Command::Notify(args) if args.show => ended(cmd::unclaimed(args, &mut io::stderr())),
        _ => ExitCode::from(refusal.exit_status()),
    }
}

fn ended(ran: io::Result<u8>) -> ExitCode {
    match ran {
        Ok(status) => ExitCode::from(status),
        Err(e) => {
            eprintln!("pinax: writing the output: {e}");
            ExitCode::from(2)
        }
    }
}

fn prepare(
    cli: &Cli,
    verb: &str,
    env: &Environment,
    hook_store: Option<PathBuf>,
    notes: &mut dyn Write,
) -> Result<(RunClock, Store), Refusal> {
    let flag = match cli.store.as_deref() {
        Some(raw) => {
            let path = store_flag(raw, env)?;
            if let Some(var) = env.store_var.as_deref()
                && !same_path(&absolute(Path::new(var), &env.cwd), &path)
            {
                let _ = writeln!(
                    notes,
                    "warning: --store {} wins over {STORE_VAR}={}",
                    path.display(),
                    Path::new(var).display()
                );
            }
            Some(path)
        }
        None => None,
    };
    let clock = choose_clock(env)?;
    if let RunClock::Fixed(fixed) = &clock {
        let _ = writeln!(notes, "pinax: clock overridden ({NOW_VAR}, today = {})", fixed.today());
    }
    let store = choose_store(hook_store.or(flag), env)?;
    if matches!(clock, RunClock::Fixed(_)) && store.is_the_persons {
        return Err(real_store_guard(verb, &store.path));
    }
    Ok((clock, store))
}

fn verb(command: &Command, clock: &RunClock, store: &Store, env: &Environment, machine: DiskMachine) -> ExitCode {
    let mut ended = ExitCode::SUCCESS;
    in_context(clock, store, env, machine, &mut |cx| ended = done(command, cx, env));
    ended
}

fn in_context(
    kept: &RunClock,
    store: &Store,
    env: &Environment,
    machine: DiskMachine,
    then: &mut dyn FnMut(&Context<'_>),
) {
    let (clock, clock_kind): (&dyn Clock, ClockKind) = match kept {
        RunClock::System(c) => (c, ClockKind::System),
        RunClock::Fixed(c) => (c, ClockKind::Fixed),
    };
    let files = DiskStore::new(&store.path);
    let machine = machine.remembered_with(&files);
    let ledger = DiskLedger::new(env.state_home.as_deref(), env.home.as_deref());
    let git = git_tool(env);
    let hook_index = env.index_var.as_deref().map(|index| (absolute(Path::new(index), &env.cwd), env.cwd.clone()));
    let fixed = matches!(clock_kind, ClockKind::Fixed);
    let bare = choose_store(None, env).ok();
    let with_no_variable = store_of_the_machine(env).ok();

    let repo = Repo::new(git, store.path.clone())
        .with_copies(Arc::new(files.clone()))
        .with_path(env.path_var.clone())
        .with_hook_index(hook_index)
        .with_fixed_clock(fixed.then(|| fixed_clock_commit().to_string()))
        .with_remote_env(remote_env(env));
    let gitcrypt = GitCryptCli::new(
        Programs { git_crypt: gitcrypt_tool(env), git: git_tool(env), gpg: gpg_tool(env) },
        store.path.clone(),
        env.path_var.clone(),
        env.cwd.clone(),
        Box::new(|| repo.local_vars()),
        Box::new(|| repo.forget()),
    );
    let gpg = GpgCli::new(gpg_tool(env), env.path_var.clone());
    let tasks = StoreTasks { repo: &repo, files: &files, listed: &|| PageUniverse::files(&files) };
    let old_tasks = OldTasks::new(&repo);
    let hc = Tool::find("hc", HC_VAR, env.hc_var.as_deref(), None);
    let sessions: Arc<dyn Sessions> = Arc::new(Hc::new(hc, env.path_var.clone(), env.cwd.clone()));
    let herdr = Tool::find("herdr-app", HERDR_VAR, env.herdr_var.as_deref(), None);
    let spaces: Arc<dyn Spaces> = Arc::new(Herdr::new(herdr, env.path_var.clone(), env.cwd.clone()));
    let (service, timers) = timers(env);
    let tools_in = || folders_of(&[git_tool(env), gitcrypt_tool(env), gpg_tool(env)], env.path_var.as_deref());
    let curl = Tool::find("curl", CURL_VAR, env.curl_var.as_deref(), BAKED_CURL);
    let newest: Arc<dyn Newest> = Arc::new(OnGitHub::new(curl.clone(), env.path_var.clone()));
    let updater: Arc<dyn Updater + Send + Sync> = Arc::new(ByTheScript::new(curl.clone(), env.path_var.clone()));
    let electron: Arc<dyn Electron + Send + Sync> = Arc::new(Release::new(curl, env.path_var.clone()));
    let looks: Arc<dyn Looks> = Arc::new(DiskLooks::new(env.state_home.as_deref(), env.home.as_deref()));
    let known = OnceCell::new();
    let how_installed = || {
        let config = config_folder(env.config_home.as_deref(), env.home.as_deref());
        cmd::installed(BAKED_GIT.is_some(), config, env.exe.as_deref().ok())
    };
    let elsewhere = |path: &Path, then: &mut dyn FnMut(&Context<'_>)| {
        let machine = DiskMachine::new(env.config_home.as_deref(), env.home.as_deref());
        let env = Environment { said: said_of_the_machine(&machine), ..env.clone() };
        in_context(kept, &store_at(path.to_path_buf(), &env), &env, machine, then);
    };
    let cx = Context {
        clock,
        store: &store.path,
        is_store_named: env.is_store_named,
        bare_store: bare.as_ref().map(|s| s.path.as_path()),
        store_with_no_variable: with_no_variable.as_deref(),
        elsewhere: &elsewhere,
        path: env.path_var.as_deref(),
        cwd: &env.cwd,
        files: &files,
        writer: &files,
        universe: &files,
        veil: None,
        machine: &machine,
        ledger: &ledger,
        repo: &repo,
        revisions: &repo,
        git: &repo,
        tasks: &tasks,
        old_tasks: &old_tasks,
        gitcrypt: &gitcrypt,
        keyring: &gpg,
        passwords: &Age,
        sessions: &sessions,
        spaces: &spaces,
        terminal: env.terminal.as_deref(),
        started_on: env.started_on.as_ref(),
        home: env.home.as_deref(),
        config_home: env.config_home.as_deref(),
        data_home: env.data_home.as_deref(),
        zsh_home: env.zsh_home.as_deref(),
        timers: (service, &timers),
        tools_in: &tools_in,
        electron: &electron,
        system: System::of(std::env::consts::OS, std::env::consts::ARCH),
        newest: &newest,
        updater: &updater,
        looks: &looks,
        installed: &|| known.get_or_init(how_installed).clone(),
        stdin_tty: env.pinentry.stdin_tty,
        fixed_clock: fixed,
        attr_source_set: env.attr_source_set,
        exe: env.exe.as_deref().map_err(String::as_str),
        default_store: store.is_default,
        fetch_timeout: fetch_timeout(env.fetch_timeout().as_deref()),
        hook_push: env.hook_push.as_deref(),
    };
    then(&cx);
}

fn done(command: &Command, cx: &Context<'_>, env: &Environment) -> ExitCode {
    if !env.under_git
        && !matches!(command, Command::Init(_) | Command::Clone(_))
        && let Some(another) = cx.unlock().in_progress()
    {
        another.say(&mut io::stderr());
        let ended = another.wait();
        cx.git.forget();
        if let Err(refusal) = ended {
            return refused(command, &refusal);
        }
    }
    if command.commits() && cx.fixed_clock && !cx.git.fixed_clock_commits() {
        return refused(command, &fixed_clock_commit());
    }
    let class = command.class();
    if class != CommandClass::Other
        && let Err(refusal) = admitted(command, class, cx, env)
    {
        return refused(command, &refusal);
    }
    ended(cmd::run(command, cx, &mut io::stdout().lock(), &mut io::stderr()))
}

fn admitted(command: &Command, class: CommandClass, cx: &cmd::Context<'_>, env: &Environment) -> Result<(), Refusal> {
    let state = cx.crypt_state();
    if refusal(class, &state).is_none() {
        return Ok(());
    }
    let state = if wanted(&state, command.never_asks(), env.under_git, &env.pinentry) {
        auto_unlock(&cx.unlock(), &mut || cmd::install_hooks(cx), &mut io::stderr())?;
        cx.crypt_state()
    } else {
        state
    };
    refusal(class, &state).map_or(Ok(()), Err)
}

impl Environment {
    fn read() -> Environment {
        let nonempty = |key: &str| std::env::var_os(key).filter(|v| !v.is_empty());
        Environment {
            is_store_named: false,
            store_var: nonempty(STORE_VAR),
            said: nothing_said(),
            now_var: nonempty(NOW_VAR),
            home: std::env::home_dir().filter(|h| !h.as_os_str().is_empty()),
            config_home: nonempty(CONFIG_HOME_VAR).map(PathBuf::from),
            data_home: nonempty(DATA_HOME_VAR).map(PathBuf::from),
            state_home: nonempty(STATE_HOME_VAR).map(PathBuf::from),
            zsh_home: nonempty(ZSH_HOME_VAR).map(PathBuf::from),
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
            git_var: nonempty(GIT_VAR),
            gitcrypt_var: nonempty(GITCRYPT_VAR),
            gpg_var: nonempty(GPG_VAR),
            hc_var: nonempty(HC_VAR),
            herdr_var: nonempty(HERDR_VAR),
            systemctl_var: nonempty(SYSTEMCTL_VAR),
            launchctl_var: nonempty(LAUNCHCTL_VAR),
            curl_var: nonempty(CURL_VAR),
            terminal: nonempty(TERMINAL_VAR).and_then(|terminal| terminal.into_string().ok()),
            started_on: On::started(std::env::var(PAGE_VAR).ok(), std::env::var(TASK_VAR).ok()),
            path_var: nonempty("PATH"),
            under_git: nonempty(GIT_EXEC_PATH_VAR).is_some(),
            pinentry: Pinentry {
                stdin_tty: std::io::stdin().is_terminal(),
                gpg_tty: nonempty("GPG_TTY").is_some(),
                ssh: ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"].iter().any(|v| nonempty(v).is_some()),
                display: ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|v| nonempty(v).is_some()),
                macos: cfg!(target_os = "macos"),
            },
            index_var: nonempty(INDEX_VAR),
            attr_source_set: nonempty(ATTR_SOURCE_VAR).is_some(),
            ssh_command: nonempty(SSH_VAR),
            hook_push: std::env::var_os(HOOK_PUSH_VAR).map(|v| v.to_string_lossy().into_owned()),
            fetch_timeout: std::env::var_os(FETCH_TIMEOUT_VAR).map(|v| v.to_string_lossy().into_owned()),
            is_hook_skipped: std::env::var_os(SKIP_VAR).is_some(),
            exe: std::env::current_exe().map_err(|e| e.to_string()),
        }
    }

    fn fetch_timeout(&self) -> Option<String> {
        self.fetch_timeout.clone().or_else(|| self.said.fetch_timeout.map(|seconds| seconds.to_string()))
    }

    fn default_store(&self) -> Option<PathBuf> {
        self.home.as_deref().map(|home| absolute(&home.join(DEFAULT_STORE), &self.cwd))
    }
}

// D-042
fn remote_env(env: &Environment) -> Vec<(OsString, OsString)> {
    let ssh = env.ssh_command.clone().unwrap_or_else(|| BATCH_SSH.into());
    vec![(SSH_VAR.into(), ssh)]
}

fn timers(env: &Environment) -> (Service, Tool) {
    if cfg!(target_os = "macos") {
        (Service::Launchd, Tool::find("launchctl", LAUNCHCTL_VAR, env.launchctl_var.as_deref(), None))
    } else {
        (Service::Systemd, Tool::find("systemctl", SYSTEMCTL_VAR, env.systemctl_var.as_deref(), None))
    }
}

fn gitcrypt_tool(env: &Environment) -> Tool {
    Tool::find("git-crypt", GITCRYPT_VAR, env.gitcrypt_var.as_deref(), BAKED_GITCRYPT)
}

fn gpg_tool(env: &Environment) -> Tool {
    Tool::find("gpg", GPG_VAR, env.gpg_var.as_deref(), BAKED_GPG)
}

fn git_tool(env: &Environment) -> Tool {
    Tool::find("git", GIT_VAR, env.git_var.as_deref(), BAKED_GIT)
}

fn store_flag(raw: &OsStr, env: &Environment) -> Result<PathBuf, Refusal> {
    if raw.to_str().is_some_and(|s| s.trim().is_empty()) {
        return Err(empty_store_flag());
    }
    Ok(absolute(&expand_user(Path::new(raw), env.home.as_deref()), &env.cwd))
}

fn choose_store(flag: Option<PathBuf>, env: &Environment) -> Result<Store, Refusal> {
    let path = match (flag, env.store_var.as_deref()) {
        (Some(path), _) => path,
        (None, Some(var)) => absolute(Path::new(var), &env.cwd),
        (None, None) => store_of_the_machine(env)?,
    };
    Ok(store_at(path, env))
}

fn store_at(path: PathBuf, env: &Environment) -> Store {
    let is = |other: Option<PathBuf>| other.is_some_and(|other| same_path(&other, &path));
    let is_default = is(env.default_store());
    let is_the_persons = is_default || is(store_of_the_machine(env).ok());
    Store { path, is_default, is_the_persons }
}

fn store_of_the_machine(env: &Environment) -> Result<PathBuf, Refusal> {
    match &env.said.store {
        Ok(Some(named)) => Ok(absolute(&expand_user(named, env.home.as_deref()), &env.cwd)),
        Ok(None) => env.default_store().ok_or_else(no_home),
        Err(why) => Err(Refusal::new(
            RefusalCode::BadValue,
            format!(
                "{why} — so the store it names is not known: mend it, or pass --store (or set {STORE_VAR}) to the store \
                 you mean"
            ),
        )),
    }
}

fn choose_clock(env: &Environment) -> Result<RunClock, Refusal> {
    let zone = LocalZone::system();
    match env.now_var.as_deref() {
        None => Ok(RunClock::System(SystemClock::new(zone))),
        Some(raw) => FixedClock::parse(&raw.to_string_lossy(), &zone).map(RunClock::Fixed).map_err(bad_now),
    }
}

pub(crate) fn expand_user(path: &Path, home: Option<&Path>) -> PathBuf {
    shellexpand::path::tilde_with_context(path, || home).into_owned()
}

// D-031
fn absolute(path: &Path, cwd: &Path) -> PathBuf {
    cwd.join(path).clean()
}

pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    store_key(a).components().eq(store_key(b).components())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(store_var: Option<&str>, home: Option<&str>) -> Environment {
        Environment {
            is_store_named: false,
            store_var: store_var.map(OsString::from),
            said: nothing_said(),
            now_var: None,
            home: home.map(PathBuf::from),
            config_home: None,
            data_home: None,
            state_home: None,
            zsh_home: None,
            cwd: PathBuf::from("/work/dir"),
            git_var: None,
            gitcrypt_var: None,
            gpg_var: None,
            hc_var: None,
            herdr_var: None,
            systemctl_var: None,
            launchctl_var: None,
            curl_var: None,
            terminal: None,
            started_on: None,
            path_var: None,
            under_git: false,
            pinentry: Pinentry::default(),
            index_var: None,
            attr_source_set: false,
            ssh_command: None,
            hook_push: None,
            fetch_timeout: None,
            is_hook_skipped: false,
            exe: Err("unknown".into()),
        }
    }

    #[test]
    fn absolute_reads_dots_and_slashes_lexically() {
        let cwd = Path::new("/work/dir");
        assert_eq!(absolute(Path::new("store"), cwd), Path::new("/work/dir/store"));
        assert_eq!(absolute(Path::new("../store/"), cwd), Path::new("/work/store"));
        assert_eq!(absolute(Path::new("/a//b/./c/"), cwd), Path::new("/a/b/c"));
        assert_eq!(absolute(Path::new("/../../a"), cwd), Path::new("/a"));
    }

    #[test]
    fn the_tilde_is_the_home_directory() {
        let home = Some(Path::new("/home/me"));
        assert_eq!(expand_user(Path::new("~"), home), Path::new("/home/me"));
        assert_eq!(expand_user(Path::new("~/s"), home), Path::new("/home/me/s"));
        assert_eq!(expand_user(Path::new("a/~"), home), Path::new("a/~"));
        assert_eq!(expand_user(Path::new("~other/s"), home), Path::new("~other/s"));
        assert_eq!(expand_user(Path::new("~/s"), None), Path::new("~/s"));
    }

    fn of(path: &str, is_default: bool, is_the_persons: bool) -> Option<Store> {
        Some(Store { path: PathBuf::from(path), is_default, is_the_persons })
    }

    #[test]
    fn the_machine_s_file_names_the_store_when_neither_the_flag_nor_the_variable_does() {
        let named = |var, store: Result<Option<PathBuf>, String>| Environment {
            said: Said { store, ..nothing_said() },
            ..env(var, Some("/home/me"))
        };
        let notes = || Ok(Some(PathBuf::from("~/notes")));
        assert_eq!(choose_store(None, &named(None, notes())).ok(), of("/home/me/notes", false, true));
        assert_eq!(choose_store(None, &named(Some("/var/store"), notes())).ok(), of("/var/store", false, false));
        let flag = || Some(PathBuf::from("/home/me/notes"));
        assert_eq!(choose_store(flag(), &named(None, notes())).ok(), of("/home/me/notes", false, true));
        let broken = || Err("local.toml: 1:1: no".to_owned());
        assert!(choose_store(None, &named(None, broken())).is_err_and(|r| r.code() == RefusalCode::BadValue));
        assert_eq!(choose_store(None, &named(Some("/var/store"), broken())).ok(), of("/var/store", false, false));
        assert!(choose_store(flag(), &named(None, broken())).is_ok());
    }

    #[test]
    fn the_flag_wins_then_the_variable_then_the_default() {
        let e = env(Some("/var/store"), Some("/home/me"));
        let flag = Some(PathBuf::from("/flag/store"));
        assert_eq!(choose_store(flag, &e).ok(), of("/flag/store", false, false));
        assert_eq!(choose_store(None, &e).ok(), of("/var/store", false, false));
        let e = env(None, Some("/home/me"));
        assert_eq!(choose_store(None, &e).ok(), of("/home/me/pinax", true, true));
    }

    #[test]
    fn the_default_path_is_the_default_store_however_it_is_named() {
        let e = env(Some("/home/me/./pinax/"), Some("/home/me"));
        assert!(choose_store(None, &e).is_ok_and(|s| s.is_default));
        let e = env(Some("/home/other/pinax"), Some("/home/me"));
        assert!(choose_store(Some(PathBuf::from("/home/me/pinax")), &e).is_ok_and(|s| s.is_default));
    }

    #[test]
    fn no_store_and_no_home_is_refused() {
        assert!(choose_store(None, &env(None, None)).is_err_and(|r| r.code() == RefusalCode::NoStore));
        assert!(choose_store(None, &env(Some("/s"), None)).is_ok_and(|s| !s.is_default));
    }

    #[test]
    fn a_blank_flag_is_refused() {
        let e = env(None, Some("/home/me"));
        for raw in ["", " ", "\t"] {
            let refused = store_flag(OsStr::new(raw), &e).map_err(|r| (r.code(), r.to_string()));
            assert_eq!(refused, Err((RefusalCode::MissingArgument, "--store needs a path".to_owned())), "{raw:?}");
        }
        assert_eq!(store_flag(OsStr::new("~/s"), &e).ok(), Some(PathBuf::from("/home/me/s")));
        assert_eq!(store_flag(OsStr::new("rel"), &e).ok(), Some(PathBuf::from("/work/dir/rel")));
    }
}
