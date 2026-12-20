//! The black-box harness. Every test drives the pinax binary (`PINAX_BIN`, set by `scripts/dev`) in a sandbox of
//! its own: a temporary directory holding a home, a GnuPG home, a git configuration with a fixed identity, and the
//! store's path, with every other variable of the caller's environment removed. Nothing a test runs can reach the
//! person's home, keys, agents or store.
//!
//! The sandbox is reached through a symbolic link (`Sandbox::root`), as macOS reaches every temporary directory
//! through `/var` → `/private/var`: the store, `HOME` and `GNUPGHOME` are given under the link, and the directory it
//! names (`Sandbox::real`) everywhere else (`TMPDIR`, the git configuration, dstask's repository). Code that resolves
//! links (git, `std::fs::canonicalize`, the real-store guard's `store_key`) then names another path on Linux too, so
//! a test shows on every platform what only macOS's CI showed before (ST18's red run, fixed in 23417d6). The link and
//! the directory are both inside the temporary directory, so a path resolved through the link stays in the sandbox.
//! `Sandbox::real` is canonical, the temporary directory resolved first, so it is what a path under the link resolves
//! to on macOS, whose temporary directory is itself behind `/var`, as on Linux.
//!
//! The clock is fixed: every run sees `PINAX_NOW` (an RFC 3339 instant, `DEFAULT_NOW` unless the test sets another
//! with `Sandbox::at`), so no test races real time.
//!
//! The environment each run sees is the sandbox's alone (`env`): a test may remove a variable (`Sandbox::without`,
//! for a run with no `PINAX_DIR`, which reaches the default store) or pick the local time zone (`Sandbox::in_zone`).
//! Where the stores are is `store`: the sandbox's own (`PINAX_DIR`) and the default one under its home.
//!
//! Every run is a `Runner` (`Sandbox::runner`: the program, the directory it runs from, what it sets beside the
//! sandbox's environment, its stdin); the named runners (`pinax`, `pinax_in`, `git_in`, `hook_in`, …) are each one
//! line over it.
//!
//! The build's own tools are driven the same way: `archcheck` names tools/archcheck's binary (`PINAX_ARCHCHECK`),
//! `Sandbox::plant` copies a fixture tree to the store's path, and `Sandbox::tool_in` runs a program there (archcheck,
//! cargo) with the sandbox's environment and the Rust toolchain's.
//!
//! A helper that builds a test's world (a repository, a file, a fixture, a clone) and fails says so: its panic begins
//! with `SETUP`, which the build loop's red step reads as a failure of the test's setup, never as the code's
//! (`.claude/skills/pinax/loop/config.json`, `red.setup`). A test's own step of setup says so the same way: a run
//! ended with `Run::set_up` in place of `Run::ok`.
//!
//! Helpers for what several tests need (an initialised store, a GnuPG key, a dstask repository) are added here, once,
//! by the epic that first needs them: git repositories (`git`) and git-crypt stores, unlocked, locked and opted in to
//! fixed-clock commits, their keys exported, a key of no store, a linked worktree and a checkout's unlock lock held by
//! the test (`crypt`), GnuPG keys of the sandbox's own and a store's key encrypted to one (`gpg`), the hooks installed
//! and a bare remote with another machine's clone (`hooks`), and a store `pinax init` made (`store`). A run may be
//! left running (`Sandbox::start`) while the test holds what it waits on, its stderr read as it comes (`Running`). The
//! briefing's workload pages and its document are `workload`'s; the directories a session starts in (git repositories
//! and folders under the home) and a store that keeps workspaces are `workspace`'s;
//! people, series and meetings, and a neutral id's shape, are `series`'s.

mod contract;
mod crypt;
mod dstask;
mod env;
mod git;
mod gpg;
mod hooks;
mod machine;
mod pages;
mod series;
mod store;
pub mod workload;
mod workspace;

pub use contract::{golden, schema};
pub use crypt::{
    BRAIN_GITATTRIBUTES, CRYPT_HEADER, GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, PAGE, git_crypt, on_path,
};
pub use dstask::task;
pub use gpg::RECIPIENTS;
pub use hooks::HOOKS;
pub use pages::{PERSONAL, STAMP, bucket, fm};
pub use series::{dated, evidence_page, is_neutral, meeting_page, meeting_with, review_page, series_page};
pub use workspace::{WORKSPACES, resolved};

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The words a failure of a test's setup begins with: the build loop's red step counts such a failure as the setup's,
/// never as red (its config's `red.setup`).
pub const SETUP: &str = "setting up the test: ";

/// A step of a test's setup that must succeed: `what` was being set up, and a failure says so (`SETUP`).
pub(crate) trait SetUp<T> {
    fn set_up(self, what: &str) -> T;
}

impl<T, E: std::fmt::Display> SetUp<T> for Result<T, E> {
    #[track_caller]
    fn set_up(self, what: &str) -> T {
        self.unwrap_or_else(|e| panic!("{SETUP}{what}: {e}"))
    }
}

impl<T> SetUp<T> for Option<T> {
    #[track_caller]
    fn set_up(self, what: &str) -> T {
        self.unwrap_or_else(|| panic!("{SETUP}{what}"))
    }
}

/// The instant every run sees unless the test chooses another.
pub const DEFAULT_NOW: &str = "2026-01-15T09:00:00Z";

/// One test's world.
pub struct Sandbox {
    /// The temporary directory, which holds the link and the directory it names; removed with the sandbox.
    _dir: tempfile::TempDir,
    /// The link every run names the sandbox by (`root`).
    link: PathBuf,
    /// The directory the link names (`real`), canonical.
    real: PathBuf,
    now: String,
    /// Changes to the environment every run sees, in the order the test made them: a value set, or `None` for a
    /// variable removed.
    extra: Vec<(String, Option<String>)>,
    /// Whether a GnuPG key was made or used here, so an agent may be running in the sandbox's GnuPG home (`gpg`).
    gpg_used: std::cell::Cell<bool>,
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        self.stop_gpg_agent();
    }
}

/// What one command did.
#[derive(Debug)]
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    fn from(out: Output) -> Run {
        Run {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    /// The run, which must have exited 0; otherwise the test fails with everything it printed.
    #[track_caller]
    pub fn ok(self) -> Run {
        assert_eq!(self.code, 0, "expected exit 0\nstdout:\n{}\nstderr:\n{}", self.stdout, self.stderr);
        self
    }

    /// The run, a step of the test's setup, which must have exited 0; otherwise the test fails in its setup (`SETUP`),
    /// with everything it printed: never red, since the code under test was not what failed.
    #[track_caller]
    pub fn set_up(self) -> Run {
        if self.code != 0 {
            panic!("{SETUP}expected exit 0, got {}\nstdout:\n{}\nstderr:\n{}", self.code, self.stdout, self.stderr);
        }
        self
    }

    /// The run, which must have exited with `code`.
    #[track_caller]
    pub fn code(self, code: i32) -> Run {
        assert_eq!(self.code, code, "expected exit {code}\nstdout:\n{}\nstderr:\n{}", self.stdout, self.stderr);
        self
    }

    /// stdout parsed as JSON; the test fails when it is not, and when it names a contract it is not valid against.
    #[track_caller]
    pub fn json(&self) -> serde_json::Value {
        let doc = serde_json::from_str(&self.stdout)
            .unwrap_or_else(|e| panic!("stdout is not JSON ({e}):\n{}\nstderr:\n{}", self.stdout, self.stderr));
        contract::validate(&doc);
        doc
    }
}

/// A pinax run left running (`Sandbox::start`): its stderr read line by line as it comes.
pub struct Running {
    child: std::process::Child,
    lines: std::sync::mpsc::Receiver<String>,
    seen: Vec<String>,
}

/// How long a test waits for a running command's next line before it fails: far past what any run here takes.
const LINE_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

impl Running {
    /// Reads its stderr until a line holds `needle`; the test fails with what it said when the run ends first or
    /// says nothing for a minute.
    #[track_caller]
    pub fn until(&mut self, needle: &str) {
        loop {
            match self.lines.recv_timeout(LINE_WAIT) {
                Ok(line) => {
                    let found = line.contains(needle);
                    self.seen.push(line);
                    if found {
                        return;
                    }
                }
                Err(_) => {
                    let _ = self.child.kill();
                    panic!("no {needle:?} on its stderr; it said:\n{}", self.seen.join("\n"));
                }
            }
        }
    }

    /// Waits for it to end: what it did, its stderr whole (the lines `until` read included).
    pub fn finish(mut self) -> Run {
        use std::io::Read;
        let mut stdout = Vec::new();
        if let Some(mut out) = self.child.stdout.take() {
            let _ = out.read_to_end(&mut stdout);
        }
        let status = self.child.wait().expect("pinax finishes");
        self.seen.extend(self.lines.iter());
        let mut stderr = self.seen.join("\n");
        if !stderr.is_empty() {
            stderr.push('\n');
        }
        Run { code: status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&stdout).into_owned(), stderr }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // A run the test let go of (it failed first) is never left behind.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The pinax binary under test.
pub fn bin() -> PathBuf {
    match std::env::var_os("PINAX_BIN") {
        Some(p) => PathBuf::from(p),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/debug/pinax"),
    }
}

/// The archcheck binary under test (tools/archcheck: `PINAX_ARCHCHECK`, set by `scripts/dev`), which must be built.
#[track_caller]
pub fn archcheck() -> PathBuf {
    let path = match std::env::var_os("PINAX_ARCHCHECK") {
        Some(p) => PathBuf::from(p),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/debug/archcheck"),
    };
    assert!(path.is_file(), "expected tools/archcheck's binary at {}", path.display());
    path
}

/// The checkout's root: the directory above the tests crate.
pub fn checkout() -> PathBuf {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR"));
    tests.parent().expect("the tests crate is inside the checkout").to_path_buf()
}

/// The fixture at `rel` under `tests/fixtures`.
pub fn fixture(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(rel)
}

/// Copies the directory tree at `from` to `to`, making `to` and every directory below it (walkdir's walk, for
/// fixtures that hold only directories and regular files).
fn copy_tree(from: &Path, to: &Path) {
    for entry in walkdir::WalkDir::new(from) {
        let entry = entry.set_up(&format!("walking {}", from.display()));
        let target = to.join(entry.path().strip_prefix(from).set_up("a path under the fixture"));
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).set_up(&format!("making {}", target.display()));
        } else {
            fs::copy(entry.path(), &target).set_up(&format!("copying to {}", target.display()));
        }
    }
}

impl Default for Sandbox {
    fn default() -> Self {
        Self::new()
    }
}

impl Sandbox {
    pub fn new() -> Sandbox {
        let dir = tempfile::Builder::new().prefix("pinax-spec-").tempdir().expect("a temporary directory");
        // Short names: gpg's sockets live in GNUPGHOME, under the link, and a socket's path has a length limit (about
        // 107 bytes on Linux, 104 on macOS, whose temporary directory is long already).
        // `real` is canonical, as what a path under the link resolves to is: the temporary directory itself may sit
        // behind a link (macOS's /var is /private/var), so `real()` holds there as on Linux (P53). The link stays
        // under the temporary directory as the system names it.
        let canonical = fs::canonicalize(dir.path()).expect("a temporary directory");
        let (real, link) = (canonical.join("real"), dir.path().join("l"));
        for d in ["home", "gnupg", "dstask"] {
            fs::create_dir_all(real.join(d)).expect("a sandbox directory");
        }
        std::os::unix::fs::symlink(&real, &link).expect("a sandbox directory");
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(real.join("gnupg"), fs::Permissions::from_mode(0o700)).expect("gnupg mode");
        }
        fs::write(
            real.join("gitconfig"),
            "[user]\n\tname = Pinax Test\n\temail = test@pinax.invalid\n[init]\n\tdefaultBranch = main\n\
             [commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n[advice]\n\tdetachedHead = false\n",
        )
        .expect("a git configuration");
        Sandbox {
            _dir: dir,
            link,
            real,
            now: DEFAULT_NOW.into(),
            extra: Vec::new(),
            gpg_used: std::cell::Cell::new(false),
        }
    }

    /// The same sandbox, with the clock at `now` (RFC 3339) for every later run.
    pub fn at(mut self, now: &str) -> Sandbox {
        self.now = now.into();
        self
    }

    /// The same sandbox, with one more variable set for every later run.
    pub fn with_env(mut self, key: &str, value: &str) -> Sandbox {
        self.extra.push((key.into(), Some(value.into())));
        self
    }

    /// The sandbox as every run names it: the link (see the module's doc). The store, the home and every path a test
    /// builds from it are under the link.
    pub fn root(&self) -> &Path {
        &self.link
    }

    /// The directory the link names, canonical: what a path under `root` resolves to, on macOS as on Linux.
    pub fn real(&self) -> &Path {
        &self.real
    }

    pub fn home(&self) -> PathBuf {
        self.root().join("home")
    }

    fn command(&self, program: &Path, cwd: &Path) -> Command {
        let mut c = Command::new(program);
        c.current_dir(cwd).env_clear();
        if let Some(path) = std::env::var_os("PATH") {
            c.env("PATH", path);
        }
        // The store, the home and the GnuPG home under the link; the rest by the directory it names.
        let (root, real) = (self.root(), self.real());
        c.env("HOME", root.join("home"))
            .env("GNUPGHOME", root.join("gnupg"))
            .env("GIT_CONFIG_GLOBAL", real.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("DSTASK_GIT_REPO", real.join("dstask"))
            .env("PINAX_DIR", root.join("store"))
            .env("PINAX_NOW", &self.now)
            .env("TZ", "UTC")
            .env("LANG", "C.UTF-8")
            .env("TMPDIR", real)
            // Nobody at the desk: no terminal on stdin, no display, and a session over SSH, so no pinentry can ask and
            // a locked store never unlocks by itself (on macOS, where any local session could ask, too). A test of the
            // auto-unlock removes it and sets a display or GPG_TTY.
            .env("SSH_CONNECTION", "192.0.2.1 50000 192.0.2.2 22");
        for (k, v) in &self.extra {
            match v {
                Some(v) => c.env(k, v),
                None => c.env_remove(k),
            };
        }
        c
    }

    /// A run of `program` in the sandbox, from its root with its environment: what every runner here is built on.
    pub fn runner(&self, program: impl Into<PathBuf>) -> Runner<'_> {
        Runner { sandbox: self, program: program.into(), cwd: self.root().to_path_buf(), env: Vec::new(), input: None }
    }

    /// `pinax <args>`, from the sandbox's root.
    pub fn pinax(&self, args: &[&str]) -> Run {
        self.runner(bin()).run(args)
    }

    /// `pinax <args>`, from `cwd`.
    pub fn pinax_in(&self, cwd: &Path, args: &[&str]) -> Run {
        self.runner(bin()).cwd(cwd).run(args)
    }

    /// `pinax <args>`, from the sandbox's root, with `key` set to `value` for this run alone.
    pub fn pinax_with_env(&self, args: &[&str], key: &str, value: &str) -> Run {
        self.runner(bin()).env(&[(key, value)]).run(args)
    }

    /// `pinax <args>`, from the sandbox's root, with `env` set beside the sandbox's environment for this run alone.
    pub fn pinax_env(&self, env: &[(&str, &str)], args: &[&str]) -> Run {
        self.runner(bin()).env(env).run(args)
    }

    /// `pinax <args>`, from the sandbox's root, with `env` set beside the sandbox's environment, started and left
    /// running: a run the test watches (`Running::until`) while it holds what the run waits on.
    pub fn start(&self, env: &[(&str, &str)], args: &[&str]) -> Running {
        let runner = self.runner(bin()).env(env);
        let mut child = runner
            .command(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("{}: {e}", runner.runs()));
        let stderr = child.stderr.take().expect("its stderr");
        let (send, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::BufReader::new(stderr).lines() {
                let Ok(line) = line else { break };
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Running { child, lines, seen: Vec::new() }
    }

    /// `pinax <args>`, from the sandbox's root, with `input` on its stdin.
    pub fn pinax_with_input(&self, args: &[&str], input: &str) -> Run {
        self.runner(bin()).input(input.as_bytes()).run(args)
    }

    /// Copies the fixture tree at `rel` (under `tests/fixtures`) to the store's path, which must not exist yet.
    #[track_caller]
    pub fn plant(&self, rel: &str) {
        let from = fixture(rel);
        if !from.is_dir() {
            panic!("{SETUP}no fixture at {}", from.display());
        }
        if self.store().exists() {
            panic!("{SETUP}the store's path is taken");
        }
        copy_tree(&from, &self.store());
    }

    /// `sh -c <script>` from the sandbox's root, with the sandbox's environment, the `pinax` under test first on PATH
    /// and `env` set beside it: a procedure the shipped manual gives, run exactly as written.
    pub fn shell(&self, script: &str, env: &[(&str, &str)]) -> Run {
        let mut c = self.command(Path::new("sh"), self.root());
        let dir = bin().parent().map(Path::to_path_buf).unwrap_or_default();
        let path = std::env::var_os("PATH").unwrap_or_default();
        let path = std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&path))).expect("PATH joins");
        c.env("PATH", path);
        for (k, v) in env {
            c.env(k, v);
        }
        Run::from(c.args(["-c", script]).output().expect("sh runs"))
    }

    /// `program <args>` from `cwd`, with the sandbox's environment and what the Rust toolchain needs besides: cargo's
    /// home (where the crates were fetched; `~/.cargo` of the caller unless CARGO_HOME names another) and rustup's,
    /// a target directory of the sandbox's own (beside the store, never inside it), and no network.
    pub fn tool_in(&self, program: &Path, cwd: &Path, args: &[&str]) -> Run {
        let mut c = self.command(program, cwd);
        let caller_home = std::env::var_os("HOME").map(PathBuf::from);
        let cargo_home = std::env::var_os("CARGO_HOME")
            .map(PathBuf::from)
            .or_else(|| caller_home.as_ref().map(|h| h.join(".cargo")));
        if let Some(cargo_home) = cargo_home {
            c.env("CARGO_HOME", cargo_home);
        }
        for key in ["RUSTUP_HOME", "RUSTUP_TOOLCHAIN"] {
            if let Some(v) = std::env::var_os(key) {
                c.env(key, v);
            }
        }
        c.env("CARGO_TARGET_DIR", self.real().join("target")).env("CARGO_NET_OFFLINE", "true");
        let out = c.args(args).output().unwrap_or_else(|e| panic!("{} runs: {e}", program.display()));
        Run::from(out)
    }

    /// `git <args>` in the store, with the sandbox's environment.
    pub fn git(&self, args: &[&str]) -> Run {
        self.runner("git").cwd(&self.store()).run(args)
    }

    /// Writes `text` at `rel` under the store, making its directories.
    #[track_caller]
    pub fn write(&self, rel: &str, text: &str) {
        self.write_bytes(rel, text.as_bytes());
    }

    /// Writes `bytes` at `rel` under the store, making its directories: a file that is not text (git-crypt's
    /// ciphertext, bytes that are not UTF-8).
    #[track_caller]
    pub fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let p = self.store().join(rel);
        fs::create_dir_all(p.parent().set_up("a parent")).set_up("directories");
        fs::write(p, bytes).set_up(&format!("{rel} written"));
    }

    /// The file at `rel` under the store.
    #[track_caller]
    pub fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.store().join(rel)).unwrap_or_else(|e| panic!("reading {rel}: {e}"))
    }
}

impl Sandbox {
    /// Every file under the store but those in `.git`, by its path from the store's root, with its bytes: what a test
    /// compares before and after a run to see exactly which files it wrote. A store that does not exist holds none.
    pub fn tree(&self) -> std::collections::BTreeMap<String, Vec<u8>> {
        let store = self.store();
        if !store.is_dir() {
            return std::collections::BTreeMap::new();
        }
        let top_git = |e: &walkdir::DirEntry| e.depth() == 1 && e.file_name() == ".git";
        walkdir::WalkDir::new(&store)
            .min_depth(1)
            .into_iter()
            .filter_entry(|e| !top_git(e))
            .map(|entry| entry.expect("a directory entry"))
            .filter(|entry| !entry.file_type().is_dir())
            .map(|entry| {
                let rel = entry.path().strip_prefix(&store).expect("a path under the store");
                (rel.to_string_lossy().into_owned(), fs::read(entry.path()).expect("a file read"))
            })
            .collect()
    }
}

/// A run of a program in the sandbox (`Sandbox::runner`): from the sandbox's root unless `cwd` names another
/// directory, with the sandbox's environment and what `env` sets beside it, and `input` on its stdin when given.
pub struct Runner<'s> {
    sandbox: &'s Sandbox,
    program: PathBuf,
    cwd: PathBuf,
    env: Vec<(String, String)>,
    input: Option<Vec<u8>>,
}

impl Runner<'_> {
    /// The same run, from `cwd`.
    pub fn cwd(mut self, cwd: &Path) -> Self {
        self.cwd = cwd.to_path_buf();
        self
    }

    /// The same run, with `env` set beside the sandbox's environment.
    pub fn env(mut self, env: &[(&str, &str)]) -> Self {
        self.env.extend(env.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())));
        self
    }

    /// The same run, with `input` on its stdin.
    pub fn input(mut self, input: &[u8]) -> Self {
        self.input = Some(input.to_vec());
        self
    }

    /// The command it runs with `args`.
    fn command(&self, args: &[&str]) -> Command {
        let mut c = self.sandbox.command(&self.program, &self.cwd);
        for (k, v) in &self.env {
            c.env(k, v);
        }
        c.args(args);
        c
    }

    /// What a failure to start it says: for the binary under test, that it may not be built (the loop's red step
    /// reads it as the setup's failure).
    fn runs(&self) -> String {
        if self.program == bin() {
            "pinax runs (is PINAX_BIN built?)".to_owned()
        } else {
            format!("{} runs", self.program.display())
        }
    }

    /// What it did with `args`, its output's bytes as written.
    pub fn output(self, args: &[&str]) -> Output {
        let mut c = self.command(args);
        let Some(input) = &self.input else {
            return c.output().unwrap_or_else(|e| panic!("{}: {e}", self.runs()));
        };
        let mut child = c
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("{}: {e}", self.runs()));
        let mut stdin = child.stdin.take().expect("its stdin");
        // A run that exits without reading its input closes the pipe: that is its answer, never the test's failure.
        let _ = stdin.write_all(input);
        drop(stdin);
        child.wait_with_output().expect("it finishes")
    }

    /// What it did with `args`.
    pub fn run(self, args: &[&str]) -> Run {
        Run::from(self.output(args))
    }
}
