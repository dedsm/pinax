#![allow(clippy::too_many_lines)]

mod app;
mod asking;
mod browser;
pub mod changing;
pub mod closed;
pub mod coded;
pub mod colours;
pub mod computer;
mod contract;
mod crypt;
pub mod day_shown;
mod desktop;
mod electron;
mod env;
mod figures;
pub mod filmed;
pub mod first_start;
pub mod found;
mod git;
mod gpg;
mod hc;
mod hearing;
mod herdr;
pub mod hidden;
mod hooks;
pub mod icon;
pub mod inbox;
pub mod lists_shown;
pub mod long_log;
mod machine;
pub mod meeting_open;
pub mod milestones_shown;
pub mod newest;
pub mod news;
pub mod noted;
mod opened;
pub mod page_read;
mod pages;
pub mod person_shown;
pub mod pictures_drawn;
pub mod prepared;
mod programs;
pub mod reading;
pub mod release;
pub mod reports;
mod request;
pub mod reviews_shown;
mod series;
pub mod session_beside;
pub mod sheets;
pub mod site;
mod starting;
pub mod store;
mod tasks;
pub mod tasks_shown;
mod timers;
pub mod typed;
pub mod updating;
pub mod waiting;
pub mod walking;
mod watched;
mod web;
pub mod web_checked;
pub mod work_changed;
pub mod workload;
mod workspace;

pub use app::{App, Covered, Desk};
pub use asking::{Asking, words};
pub use contract::{dated_by_a_version_before_23, golden, schema, schemas};
pub use crypt::{
    BRAIN_GITATTRIBUTES, BRAIN_GITIGNORE, CRYPT_HEADER, GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, PAGE, git_crypt,
    not_here, on_path,
};
pub use desktop::{Desktop, Notified};
pub use electron::{APP, Curl, ENTRY, PROGRAM, RESOURCES, WINDOW};
pub use figures::is_as_much_as;
pub use gpg::{Does, First, Part, RECIPIENTS, Stands};
pub use herdr::{HERDR_ON_PATH, Herdr};
pub use hooks::HOOKS;
pub use opened::{Opened, SEARCH_DATABASE, Stopped, is_as_git_ignores_or_filters};
pub use pages::{BRAIN_PERSONAL, GITKEEP, PERSONAL, STAMP, bucket, fm};
pub use series::{
    dated, evidence_page, is_neutral, meeting_page, meeting_with, path_of_meeting, review_page, series_page,
};
pub use store::ADOPTED_PAGES;
pub use tasks::{TASKS, TASKS_BRANCH, task};
pub use timers::{Timers, reminders_files};
pub use watched::WatchedGit;
pub use web::{Client, Heard, Serving, broken, stays_though_it_opens_no_browser, undecided};
pub use workspace::{WORKSPACES, resolved};

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub const SETUP: &str = "setting up the test: ";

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

pub const DEFAULT_NOW: &str = "2026-01-15T09:00:00Z";

pub struct Sandbox {
    _dir: tempfile::TempDir,
    link: PathBuf,
    real: PathBuf,
    now: String,
    extra: Vec<(String, Option<String>)>,
    gpg_used: std::cell::Cell<bool>,
    crypt_runs: std::cell::Cell<usize>,
    hc: Option<PathBuf>,
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        self.stop_gpg_agent();
        self.stop_hc();
    }
}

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

    #[track_caller]
    pub fn ok(self) -> Run {
        assert_eq!(self.code, 0, "expected exit 0\nstdout:\n{}\nstderr:\n{}", self.stdout, self.stderr);
        self
    }

    #[track_caller]
    pub fn set_up(self) -> Run {
        if self.code != 0 {
            panic!("{SETUP}expected exit 0, got {}\nstdout:\n{}\nstderr:\n{}", self.code, self.stdout, self.stderr);
        }
        self
    }

    #[track_caller]
    pub fn code(self, code: i32) -> Run {
        assert_eq!(self.code, code, "expected exit {code}\nstdout:\n{}\nstderr:\n{}", self.stdout, self.stderr);
        self
    }

    #[track_caller]
    pub fn json(&self) -> serde_json::Value {
        let doc = serde_json::from_str(&self.stdout)
            .unwrap_or_else(|e| panic!("stdout is not JSON ({e}):\n{}\nstderr:\n{}", self.stdout, self.stderr));
        contract::validate(&doc);
        doc
    }
}

pub struct Running {
    child: std::process::Child,
    lines: std::sync::mpsc::Receiver<String>,
    seen: Vec<String>,
}

const LINE_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

impl Running {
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

    #[track_caller]
    pub fn is_over(&mut self) -> bool {
        self.child.try_wait().set_up("whether it ended").is_some()
    }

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
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn bin() -> PathBuf {
    match std::env::var_os("PINAX_BIN") {
        Some(p) => PathBuf::from(p),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/debug/pinax"),
    }
}

#[track_caller]
pub fn archcheck() -> PathBuf {
    let path = match std::env::var_os("PINAX_ARCHCHECK") {
        Some(p) => PathBuf::from(p),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/debug/archcheck"),
    };
    assert!(path.is_file(), "expected tools/archcheck's binary at {}", path.display());
    path
}

#[track_caller]
pub fn xtask() -> PathBuf {
    let path = PathBuf::from(
        std::env::var_os("PINAX_XTASK")
            .expect("expected PINAX_XTASK, the epic reader scripts/dev builds: run through it"),
    );
    assert!(path.is_file(), "expected xtask's binary at {}", path.display());
    path
}

pub fn checkout() -> PathBuf {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR"));
    tests.parent().expect("the tests crate is inside the checkout").to_path_buf()
}

pub fn fixture(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(rel)
}

pub fn copy_tree(from: &Path, to: &Path) {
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
        let canonical = fs::canonicalize(dir.path()).expect("a temporary directory");
        let (real, link) = (canonical.join("real"), dir.path().join("l"));
        for d in ["home", "gnupg"] {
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
            crypt_runs: std::cell::Cell::new(0),
            hc: None,
        }
    }

    pub fn at(mut self, now: &str) -> Sandbox {
        self.now = now.into();
        self
    }

    pub fn with_env(mut self, key: &str, value: &str) -> Sandbox {
        self.extra.push((key.into(), Some(value.into())));
        self
    }

    pub fn root(&self) -> &Path {
        &self.link
    }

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
        let (root, real) = (self.root(), self.real());
        c.env("HOME", root.join("home"))
            .env("GNUPGHOME", root.join("gnupg"))
            .env("GIT_CONFIG_GLOBAL", real.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("PINAX_DIR", root.join("store"))
            .env("PINAX_HC", root.join("no-hc"))
            .env("PINAX_HERDR", root.join("no-herdr"))
            .env("PINAX_SYSTEMCTL", root.join("no-systemctl"))
            .env("PINAX_LAUNCHCTL", root.join("no-launchctl"))
            .env("PINAX_CURL", root.join("no-curl"))
            .env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={}", root.join("no-desktop").display()))
            .env("PINAX_NOW", &self.now)
            .env("TZ", "UTC")
            .env("LANG", "C.UTF-8")
            .env("TMPDIR", real)
            .env("SSH_CONNECTION", "192.0.2.1 50000 192.0.2.2 22");
        for (k, v) in &self.extra {
            match v {
                Some(v) => c.env(k, v),
                None => c.env_remove(k),
            };
        }
        c
    }

    pub fn runner(&self, program: impl Into<PathBuf>) -> Runner<'_> {
        Runner { sandbox: self, program: program.into(), cwd: self.root().to_path_buf(), env: Vec::new(), input: None }
    }

    pub fn pinax(&self, args: &[&str]) -> Run {
        self.runner(bin()).run(args)
    }

    pub fn pinax_in(&self, cwd: &Path, args: &[&str]) -> Run {
        self.runner(bin()).cwd(cwd).run(args)
    }

    pub fn pinax_with_env(&self, args: &[&str], key: &str, value: &str) -> Run {
        self.runner(bin()).env(&[(key, value)]).run(args)
    }

    pub fn pinax_env(&self, env: &[(&str, &str)], args: &[&str]) -> Run {
        self.runner(bin()).env(env).run(args)
    }

    pub fn start(&self, env: &[(&str, &str)], args: &[&str]) -> Running {
        self.runner(bin()).env(env).start(args)
    }

    pub fn pinax_with_input(&self, args: &[&str], input: &str) -> Run {
        self.runner(bin()).input(input.as_bytes()).run(args)
    }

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

    pub fn git(&self, args: &[&str]) -> Run {
        self.runner("git").cwd(&self.store()).run(args)
    }

    #[track_caller]
    pub fn write(&self, rel: &str, text: &str) {
        self.write_bytes(rel, text.as_bytes());
    }

    #[track_caller]
    pub fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let p = self.store().join(rel);
        fs::create_dir_all(p.parent().set_up("a parent")).set_up("directories");
        fs::write(p, bytes).set_up(&format!("{rel} written"));
    }

    #[track_caller]
    pub fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.store().join(rel)).unwrap_or_else(|e| panic!("reading {rel}: {e}"))
    }
}

impl Sandbox {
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

pub struct Runner<'s> {
    sandbox: &'s Sandbox,
    program: PathBuf,
    cwd: PathBuf,
    env: Vec<(String, String)>,
    input: Option<Vec<u8>>,
}

impl Runner<'_> {
    pub fn cwd(mut self, cwd: &Path) -> Self {
        self.cwd = cwd.to_path_buf();
        self
    }

    pub fn env(mut self, env: &[(&str, &str)]) -> Self {
        self.env.extend(env.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())));
        self
    }

    pub fn input(mut self, input: &[u8]) -> Self {
        self.input = Some(input.to_vec());
        self
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = self.sandbox.command(&self.program, &self.cwd);
        for (k, v) in &self.env {
            c.env(k, v);
        }
        c.args(args);
        c
    }

    fn runs(&self) -> String {
        if self.program == bin() {
            "pinax runs (is PINAX_BIN built?)".to_owned()
        } else {
            format!("{} runs", self.program.display())
        }
    }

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
        let _ = stdin.write_all(input);
        drop(stdin);
        child.wait_with_output().expect("it finishes")
    }

    pub fn run(self, args: &[&str]) -> Run {
        Run::from(self.output(args))
    }

    pub fn start(self, args: &[&str]) -> Running {
        let mut child = self
            .command(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("{}: {e}", self.runs()));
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
}
