//! The composition root: reads the environment once, picks the store and the clock, applies the real-store guard,
//! finds git, applies the crypt state's refusal table, and runs the verb (brain.py's `main`, `brain_dir`,
//! `_apply_store_flag`, `_clock`, `_real_store_guard`, `_tool` and `_state_refusal`).
//!
//! The order is brain's: the `--store` flag is checked (and its warning given) first, then the clock is chosen (and a
//! fixed one announced), then the store is settled and the guard applied, then the verb's class is refused by the
//! store's crypt state when the table says so, all before the verb reads anything. `pinax hook`'s store is the
//! repository git runs it in (`git rev-parse --show-toplevel` from the working directory), whatever --store or
//! PINAX_DIR say.

use std::ffi::{OsStr, OsString};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use path_clean::PathClean;
use pinax_clock::fixed::{FixedClock, NowError};
use pinax_clock::system::{LocalZone, SystemClock};
use pinax_commits::post_commit::{AUTOPUSH_VAR, BATCH_SSH, HOOK_PUSH_VAR};
use pinax_commits::remote::{FETCH_TIMEOUT_VAR, fetch_timeout};
use pinax_dstask::parse::Dstask;
use pinax_encryption::auto_unlock::{Pinentry, auto_unlock, wanted};
use pinax_encryption::refusal::{CommandClass, refusal};
use pinax_exec::tool::Tool;
use pinax_fs::ledger::DiskLedger;
use pinax_fs::machine::DiskMachine;
use pinax_fs::store::{DiskStore, store_key};
use pinax_git::repo::{FIXED_CLOCK_COMMITS, Repo, toplevel};
use pinax_gitcrypt::cli::GitCryptCli;
use pinax_gpg::cli::GpgCli;
use pinax_kernel::clock::Clock;
use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::args::{Cli, CloneArgs, Command, InitArgs, Invocation};
use crate::cmd::{self, Context};

/// The variable that names the store when `--store` does not.
const STORE_VAR: &str = "PINAX_DIR";

/// The variable that fixes the clock: the one test seam.
const NOW_VAR: &str = "PINAX_NOW";

/// The variable that names the configuration home, which holds this machine's local.toml.
const CONFIG_HOME_VAR: &str = "XDG_CONFIG_HOME";
/// The variable that names the state home, which holds the notify ledger.
const STATE_HOME_VAR: &str = "XDG_STATE_HOME";

/// The default store, under the home directory.
const DEFAULT_STORE: &str = "pinax";

/// The variable that names the git to run.
const GIT_VAR: &str = "PINAX_GIT";
/// The variable that names the dstask to run.
const DSTASK_VAR: &str = "PINAX_DSTASK";
/// The variable that names dstask's repository (`~/.dstask` without it): without PINAX_DSTASK, no repository there
/// means no dstask.
const DSTASK_REPO_VAR: &str = "DSTASK_GIT_REPO";
/// dstask's repository under the home directory, without DSTASK_GIT_REPO.
const DSTASK_REPO: &str = ".dstask";

/// The variable that names the git-crypt to run.
const GITCRYPT_VAR: &str = "PINAX_GITCRYPT";
/// The variable naming the gpg to run.
const GPG_VAR: &str = "PINAX_GPG";

/// The variable git sets for everything it runs (a hook, an alias): such a run never waits on an unlock, nor asks for
/// a PIN.
const GIT_EXEC_PATH_VAR: &str = "GIT_EXEC_PATH";

/// The variable a commit hook is given the index the commit records in.
const INDEX_VAR: &str = "GIT_INDEX_FILE";

/// The variable that names the ssh command git runs, which a push after a commit keeps (else batch mode).
const SSH_VAR: &str = "GIT_SSH_COMMAND";

/// The variable that makes git read attributes from another tree, which the encryption gate refuses (G5).
const ATTR_SOURCE_VAR: &str = "GIT_ATTR_SOURCE";

/// The git the build baked in, `PINAX_BAKED_GIT` at compile time: none in a dev build, which finds git on PATH. The
/// Nix package sets PINAX_GIT in its wrapper until E36 compiles the path in here instead.
const BAKED_GIT: Option<&str> = option_env!("PINAX_BAKED_GIT");
/// The dstask the build baked in, `PINAX_BAKED_DSTASK` at compile time: none in a dev build, which finds dstask on
/// PATH.
const BAKED_DSTASK: Option<&str> = option_env!("PINAX_BAKED_DSTASK");

/// The git-crypt the build baked in, `PINAX_BAKED_GITCRYPT` at compile time: none in a dev build, which finds
/// git-crypt on PATH.
const BAKED_GITCRYPT: Option<&str> = option_env!("PINAX_BAKED_GITCRYPT");
/// The gpg the build baked in, `PINAX_BAKED_GPG` at compile time: none in a dev build, which finds gpg on PATH.
const BAKED_GPG: Option<&str> = option_env!("PINAX_BAKED_GPG");

/// What the process was started with, read once: everything below is computed from these values.
#[derive(Debug)]
struct Environment {
    /// PINAX_DIR, unset or empty meaning none.
    store_var: Option<OsString>,
    /// PINAX_NOW, unset or empty meaning the system clock.
    now_var: Option<OsString>,
    /// The home directory, which holds the default store and which `~` names.
    home: Option<PathBuf>,
    /// XDG_CONFIG_HOME, unset or empty meaning none: where local.toml is, `~/.config` without it.
    config_home: Option<PathBuf>,
    /// XDG_STATE_HOME, unset or empty meaning none: where the notify ledger is, `~/.local/state` without it.
    state_home: Option<PathBuf>,
    /// The working directory, against which a relative store path is read.
    cwd: PathBuf,
    /// PINAX_GIT, unset or empty meaning none: the git to run.
    git_var: Option<OsString>,
    /// PINAX_DSTASK, unset or empty meaning none: the dstask to run.
    dstask_var: Option<OsString>,
    /// DSTASK_GIT_REPO, unset or empty meaning none: dstask's repository.
    dstask_repo: Option<PathBuf>,
    /// PINAX_GITCRYPT, unset or empty meaning none: the git-crypt to run.
    gitcrypt_var: Option<OsString>,
    /// PINAX_GPG, unset or empty meaning none: the gpg to run.
    gpg_var: Option<OsString>,
    /// PATH's value, which git-crypt is looked up on (to name it by its absolute path) and runs with.
    path_var: Option<OsString>,
    /// Whether git runs this command (GIT_EXEC_PATH set, not empty): a hook or an alias.
    under_git: bool,
    /// Whether gpg's pinentry could ask the person for a PIN, as the environment says.
    pinentry: Pinentry,
    /// GIT_INDEX_FILE, unset or empty meaning none: the index a commit hook was given, which the staged reads keep
    /// when it is the store's own.
    index_var: Option<OsString>,
    /// Whether GIT_ATTR_SOURCE is set (and not empty).
    attr_source_set: bool,
    /// GIT_SSH_COMMAND, unset or empty meaning none.
    ssh_command: Option<OsString>,
    /// PINAX_AUTOPUSH and PINAX_HOOK_PUSH, as set: whether the post-commit hook pushes.
    autopush: Option<String>,
    hook_push: Option<String>,
    /// PINAX_FETCH_TIMEOUT, as set: how long a fetch from the remote may take.
    fetch_timeout: Option<String>,
    /// This binary's path, which a hook's shim runs; why it cannot be told, when it cannot.
    exe: Result<PathBuf, String>,
}

// Why a run stops before its verb: brain's `die` cases at the root, each a kernel Refusal with its code.

/// `--store` with an empty or blank value.
fn empty_store_flag() -> Refusal {
    Refusal::new(RefusalCode::MissingArgument, "--store needs a path")
}

/// A PINAX_NOW value outside its grammar.
fn bad_now(e: NowError) -> Refusal {
    Refusal::new(RefusalCode::BadValue, e.to_string())
}

/// No store named and no home directory to find the default one in.
fn no_home() -> Refusal {
    Refusal::new(
        RefusalCode::NoStore,
        format!(
            "no home directory, so no default store (~/{DEFAULT_STORE}): pass --store (or set {STORE_VAR}) to the \
             store you mean"
        ),
    )
}

/// The fixed clock is in force and the store is the default one.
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

/// A commit verb under the fixed clock, in a store that has not opted in to fixed-clock commits (brain's
/// `_refuse_test_clock`).
pub(crate) fn fixed_clock_commit() -> Refusal {
    Refusal::new(
        RefusalCode::FixedClockCommit,
        format!(
            "test clock set: refusing to commit ({NOW_VAR} set; unset it — only a test store opts in, with `git config \
             {FIXED_CLOCK_COMMITS} true`)"
        ),
    )
}

/// The clock a run uses.
enum RunClock {
    System(SystemClock),
    Fixed(FixedClock),
}

/// Which clock a run is on.
#[derive(Clone, Copy)]
enum ClockKind {
    System,
    Fixed,
}

/// The store a run reaches.
#[derive(Debug, PartialEq, Eq)]
struct Store {
    /// Absolute, `~` expanded, `.` and `..` read lexically.
    path: PathBuf,
    /// Whether it is the default store's path, however it was named.
    is_default: bool,
}

/// Runs the parsed command line and returns the process's exit status.
pub fn run(Invocation { cli, verb: name }: Invocation) -> ExitCode {
    let env = Environment::read();
    // A hook works on the repository git runs it in, whatever --store or PINAX_DIR say (brain's `cmd_hook`); init
    // and clone make their store at the directory they name, when they name one.
    let hook_store = match &cli.command {
        Command::Hook(_) => toplevel(&git_tool(&env), &env.cwd),
        Command::Init(InitArgs { dir, .. }) | Command::Clone(CloneArgs { dir, .. }) => {
            dir.as_deref().map(|dir| absolute(&expand_user(dir, env.home.as_deref()), &env.cwd))
        }
        _ => None,
    };
    match prepare(&cli, &name, &env, hook_store, &mut io::stderr()) {
        Ok((clock, store)) => verb(&cli.command, &clock, &store, &env),
        Err(refusal) => {
            eprintln!("pinax: {refusal}");
            ExitCode::from(refusal.exit_status())
        }
    }
}

/// Everything before the verb: the `--store` check and its warning, the clock and its announcement, the store (the
/// hook's repository, `hook_store`, when there is one) and the guard. Notes go to `notes` (stderr).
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
                // A note that cannot be written changes nothing about the run.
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
    if matches!(clock, RunClock::Fixed(_)) && store.is_default {
        return Err(real_store_guard(verb, &store.path));
    }
    Ok((clock, store))
}

/// Runs the verb on the chosen clock and store, its output on stdout and its report on stderr, with its exit status;
/// a failure to write either is an internal error (exit 2).
fn verb(command: &Command, clock: &RunClock, store: &Store, env: &Environment) -> ExitCode {
    let (clock, clock_kind): (&dyn Clock, ClockKind) = match clock {
        RunClock::System(c) => (c, ClockKind::System),
        RunClock::Fixed(c) => (c, ClockKind::Fixed),
    };
    let files = DiskStore::new(&store.path);
    let machine = DiskMachine::new(env.config_home.as_deref(), env.home.as_deref());
    let ledger = DiskLedger::new(env.state_home.as_deref(), env.home.as_deref());
    let git = git_tool(env);
    let hook_index = env.index_var.as_deref().map(|index| (absolute(Path::new(index), &env.cwd), env.cwd.clone()));
    let fixed = matches!(clock_kind, ClockKind::Fixed);
    let bare = choose_store(None, env).ok();

    let repo = Repo::new(git, store.path.clone())
        .with_hook_index(hook_index)
        .with_fixed_clock(fixed.then(|| fixed_clock_commit().to_string()))
        .with_remote_env(remote_env(env));
    let gitcrypt = GitCryptCli::new(
        gitcrypt_tool(env),
        git_tool(env),
        store.path.clone(),
        env.path_var.clone(),
        env.cwd.clone(),
        Box::new(|| repo.local_vars()),
    );
    let gpg = GpgCli::new(Tool::find("gpg", GPG_VAR, env.gpg_var.as_deref(), BAKED_GPG));
    let dstask = Dstask::new(
        Tool::find("dstask", DSTASK_VAR, env.dstask_var.as_deref(), BAKED_DSTASK),
        env.dstask_repo.clone().or_else(|| env.home.as_ref().map(|home| home.join(DSTASK_REPO))),
    );
    let cx = Context {
        clock,
        store: &store.path,
        bare_store: bare.as_ref().map(|s| s.path.as_path()),
        cwd: &env.cwd,
        files: &files,
        writer: &files,
        universe: &repo,
        machine: &machine,
        ledger: &ledger,
        repo: &repo,
        revisions: &repo,
        git: &repo,
        tasks: &dstask,
        gitcrypt: &gitcrypt,
        keyring: &gpg,
        home: env.home.as_deref(),
        fixed_clock: fixed,
        attr_source_set: env.attr_source_set,
        exe: env.exe.as_deref().map_err(String::as_str),
        default_store: store.is_default,
        fetch_timeout: fetch_timeout(env.fetch_timeout.as_deref()),
        autopush: env.autopush.as_deref(),
        hook_push: env.hook_push.as_deref(),
    };
    // Every command first waits for an unlock another command is finishing, unless git runs it (brain's
    // `_await_unlock_in_progress`), or it makes the store, where none can be under way.
    if !env.under_git
        && !matches!(command, Command::Init(_) | Command::Clone(_))
        && let Err(refused) = cx.unlock().await_in_progress(&mut io::stderr())
    {
        eprintln!("pinax: {refused}");
        return ExitCode::from(refused.exit_status());
    }
    // A commit refuses the fixed clock first, before the store's state is looked at (brain's `_state_refusal`).
    if command.commits() && fixed && !repo.fixed_clock_commits() {
        let refused = fixed_clock_commit();
        eprintln!("pinax: {refused}");
        return ExitCode::from(refused.exit_status());
    }
    // The table, before the verb reads anything: only a class it can refuse costs a look at the repository.
    let class = command.class();
    if class != CommandClass::Other
        && let Err(refused) = admitted(command, class, &cx, env)
    {
        eprintln!("pinax: {refused}");
        return ExitCode::from(refused.exit_status());
    }
    match cmd::run(command, &cx, &mut io::stdout().lock(), &mut io::stderr().lock()) {
        Ok(status) => ExitCode::from(status),
        Err(e) => {
            eprintln!("pinax: writing the output: {e}");
            ExitCode::from(2)
        }
    }
}

/// The crypt state's refusal of `command`, of `class`, when it has one: a writer or page reader in a store locked for
/// want of its key unlocks it first when it may (`wanted`), and is refused as before when that does not happen or
/// does not work (brain's `_state_refusal`).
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
            store_var: nonempty(STORE_VAR),
            now_var: nonempty(NOW_VAR),
            home: std::env::home_dir().filter(|h| !h.as_os_str().is_empty()),
            config_home: nonempty(CONFIG_HOME_VAR).map(PathBuf::from),
            state_home: nonempty(STATE_HOME_VAR).map(PathBuf::from),
            // With no working directory, a relative path is read from the root: it reaches no store by accident.
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
            git_var: nonempty(GIT_VAR),
            dstask_var: nonempty(DSTASK_VAR),
            dstask_repo: nonempty(DSTASK_REPO_VAR).map(PathBuf::from),
            gitcrypt_var: nonempty(GITCRYPT_VAR),
            gpg_var: nonempty(GPG_VAR),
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
            autopush: std::env::var_os(AUTOPUSH_VAR).map(|v| v.to_string_lossy().into_owned()),
            hook_push: std::env::var_os(HOOK_PUSH_VAR).map(|v| v.to_string_lossy().into_owned()),
            fetch_timeout: std::env::var_os(FETCH_TIMEOUT_VAR).map(|v| v.to_string_lossy().into_owned()),
            exe: std::env::current_exe().map_err(|e| e.to_string()),
        }
    }

    fn default_store(&self) -> Option<PathBuf> {
        self.home.as_deref().map(|home| absolute(&home.join(DEFAULT_STORE), &self.cwd))
    }
}

/// The variables the push after a commit runs git with: PINAX_AUTOPUSH=1, so the hooks of the commits a rebase
/// replays push nothing, and the caller's GIT_SSH_COMMAND, or ssh in batch mode, so no prompt holds a hook up.
fn remote_env(env: &Environment) -> Vec<(OsString, OsString)> {
    let ssh = env.ssh_command.clone().unwrap_or_else(|| BATCH_SSH.into());
    vec![(AUTOPUSH_VAR.into(), "1".into()), (SSH_VAR.into(), ssh)]
}

/// The git-crypt to run: PINAX_GITCRYPT, else the one the build baked in, else the one on PATH.
fn gitcrypt_tool(env: &Environment) -> Tool {
    Tool::find("git-crypt", GITCRYPT_VAR, env.gitcrypt_var.as_deref(), BAKED_GITCRYPT)
}

/// The git to run: PINAX_GIT, else the one the build baked in, else the one on PATH.
fn git_tool(env: &Environment) -> Tool {
    Tool::find("git", GIT_VAR, env.git_var.as_deref(), BAKED_GIT)
}

/// The store `--store` names: absolute, `~` expanded; an empty or blank value is refused.
fn store_flag(raw: &OsStr, env: &Environment) -> Result<PathBuf, Refusal> {
    if raw.to_str().is_some_and(|s| s.trim().is_empty()) {
        return Err(empty_store_flag());
    }
    Ok(absolute(&expand_user(Path::new(raw), env.home.as_deref()), &env.cwd))
}

/// `--store` > PINAX_DIR > the default store, and whether the one chosen is at the default path.
fn choose_store(flag: Option<PathBuf>, env: &Environment) -> Result<Store, Refusal> {
    let default = env.default_store();
    let path = match (flag, env.store_var.as_deref(), &default) {
        (Some(path), _, _) => path,
        (None, Some(var), _) => absolute(Path::new(var), &env.cwd),
        (None, None, Some(default)) => default.clone(),
        (None, None, None) => return Err(no_home()),
    };
    let is_default = default.as_deref().is_some_and(|d| same_path(d, &path));
    Ok(Store { path, is_default })
}

/// The fixed clock PINAX_NOW names, in the zone TZ and TZDIR name, or the system clock when it is unset or empty.
fn choose_clock(env: &Environment) -> Result<RunClock, Refusal> {
    let Ok(zone) = LocalZone::from_env();
    match env.now_var.as_deref() {
        None => Ok(RunClock::System(SystemClock::new(zone))),
        Some(raw) => FixedClock::parse(&raw.to_string_lossy(), &zone).map(RunClock::Fixed).map_err(bad_now),
    }
}

/// `~` and `~/…` under `home` (Python's `expanduser`, for the current user); any other path, `~user` included, as
/// it is. The home directory is the one the environment was read with, never looked up again.
pub(crate) fn expand_user(path: &Path, home: Option<&Path>) -> PathBuf {
    shellexpand::path::tilde_with_context(path, || home).into_owned()
}

/// `path` made absolute against `cwd`, read lexically as Python's `os.path.abspath` reads it: repeated and trailing
/// slashes and `.` dropped, `..` taking off the component before it (never past the root). `std::path::absolute`
/// would keep the `..` and read the process's working directory rather than the one the environment was read with.
fn absolute(path: &Path, cwd: &Path) -> PathBuf {
    cwd.join(path).clean()
}

/// Whether two absolute paths name the same store: compared as brain's `_store_key` compares them, with symlinks
/// resolved as far as the path exists (Python's non-strict `Path.resolve`), so a link to the default store is the
/// default store and the real-store guard refuses it. The resolving is the fs adapter's: the cli reaches no file
/// system itself.
fn same_path(a: &Path, b: &Path) -> bool {
    store_key(a).components().eq(store_key(b).components())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(store_var: Option<&str>, home: Option<&str>) -> Environment {
        Environment {
            store_var: store_var.map(OsString::from),
            now_var: None,
            home: home.map(PathBuf::from),
            config_home: None,
            state_home: None,
            cwd: PathBuf::from("/work/dir"),
            git_var: None,
            dstask_var: None,
            dstask_repo: None,
            gitcrypt_var: None,
            gpg_var: None,
            path_var: None,
            under_git: false,
            pinentry: Pinentry::default(),
            index_var: None,
            attr_source_set: false,
            ssh_command: None,
            autopush: None,
            hook_push: None,
            fetch_timeout: None,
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

    #[test]
    fn the_flag_wins_then_the_variable_then_the_default() {
        let e = env(Some("/var/store"), Some("/home/me"));
        let flag = Some(PathBuf::from("/flag/store"));
        assert_eq!(choose_store(flag, &e).ok(), Some(Store { path: PathBuf::from("/flag/store"), is_default: false }));
        assert_eq!(choose_store(None, &e).ok(), Some(Store { path: PathBuf::from("/var/store"), is_default: false }));
        let e = env(None, Some("/home/me"));
        assert_eq!(
            choose_store(None, &e).ok(),
            Some(Store { path: PathBuf::from("/home/me/pinax"), is_default: true })
        );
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
