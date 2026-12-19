//! The black-box harness. Every test drives the pinax binary (`PINAX_BIN`, set by `scripts/dev`) in a sandbox of
//! its own: a temporary directory holding a home, a GnuPG home, a git configuration with a fixed identity, and the
//! store's path, with every other variable of the caller's environment removed. Nothing a test runs can reach the
//! person's home, keys, agents or store.
//!
//! The clock is fixed: every run sees `PINAX_NOW` (an RFC 3339 instant, `DEFAULT_NOW` unless the test sets another
//! with `Sandbox::at`), so no test races real time.
//!
//! The environment each run sees is the sandbox's alone (`env`): a test may remove a variable (`Sandbox::without`,
//! for a run with no `PINAX_DIR`, which reaches the default store) or pick the local time zone (`Sandbox::in_zone`).
//! Where the stores are is `store`: the sandbox's own (`PINAX_DIR`) and the default one under its home.
//!
//! The build's own tools are driven the same way: `archcheck` names tools/archcheck's binary (`PINAX_ARCHCHECK`),
//! `Sandbox::plant` copies a fixture tree to the store's path, and `Sandbox::tool_in` runs a program there (archcheck,
//! cargo) with the sandbox's environment and the Rust toolchain's.
//!
//! Helpers for what several tests need (an initialised store, a GnuPG key, a dstask repository) are added here, once,
//! by the epic that first needs them: git repositories (`git`) and git-crypt stores, unlocked, locked and opted in to
//! fixed-clock commits (`crypt`), the hooks installed and a bare remote with another machine's clone (`hooks`).

mod contract;
mod crypt;
mod env;
mod git;
mod hooks;
mod machine;
mod pages;
mod store;

pub use contract::golden;
pub use crypt::{BRAIN_GITATTRIBUTES, CRYPT_HEADER, GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, PAGE};
pub use hooks::HOOKS;
pub use pages::{PERSONAL, STAMP, bucket, fm};

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The instant every run sees unless the test chooses another.
pub const DEFAULT_NOW: &str = "2026-01-15T09:00:00Z";

/// One test's world.
pub struct Sandbox {
    dir: tempfile::TempDir,
    now: String,
    /// Changes to the environment every run sees, in the order the test made them: a value set, or `None` for a
    /// variable removed.
    extra: Vec<(String, Option<String>)>,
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

/// Copies the directory tree at `from` to `to`, making `to` and every directory below it. Plain recursion over
/// std::fs, for fixtures that hold only directories and regular files: no crate is worth adding for it (D-003).
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap_or_else(|e| panic!("making {}: {e}", to.display()));
    let entries = fs::read_dir(from).unwrap_or_else(|e| panic!("reading {}: {e}", from.display()));
    for entry in entries {
        let entry = entry.expect("a directory entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap_or_else(|e| panic!("copying to {}: {e}", target.display()));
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
        for d in ["home", "gnupg", "dstask"] {
            fs::create_dir_all(dir.path().join(d)).expect("a sandbox directory");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir.path().join("gnupg"), fs::Permissions::from_mode(0o700)).expect("gnupg mode");
        }
        fs::write(
            dir.path().join("gitconfig"),
            "[user]\n\tname = Pinax Test\n\temail = test@pinax.invalid\n[init]\n\tdefaultBranch = main\n\
             [commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n[advice]\n\tdetachedHead = false\n",
        )
        .expect("a git configuration");
        Sandbox { dir, now: DEFAULT_NOW.into(), extra: Vec::new() }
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

    pub fn root(&self) -> &Path {
        self.dir.path()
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
        let root = self.root();
        c.env("HOME", root.join("home"))
            .env("GNUPGHOME", root.join("gnupg"))
            .env("GIT_CONFIG_GLOBAL", root.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("DSTASK_GIT_REPO", root.join("dstask"))
            .env("PINAX_DIR", root.join("store"))
            .env("PINAX_NOW", &self.now)
            .env("TZ", "UTC")
            .env("LANG", "C.UTF-8")
            .env("TMPDIR", root);
        for (k, v) in &self.extra {
            match v {
                Some(v) => c.env(k, v),
                None => c.env_remove(k),
            };
        }
        c
    }

    /// `pinax <args>`, from the sandbox's root.
    pub fn pinax(&self, args: &[&str]) -> Run {
        self.pinax_in(self.root(), args)
    }

    /// `pinax <args>`, from `cwd`.
    pub fn pinax_in(&self, cwd: &Path, args: &[&str]) -> Run {
        let out = self.command(&bin(), cwd).args(args).output().expect("pinax runs (is PINAX_BIN built?)");
        Run::from(out)
    }

    /// `pinax <args>`, from the sandbox's root, with `key` set to `value` for this run alone.
    pub fn pinax_with_env(&self, args: &[&str], key: &str, value: &str) -> Run {
        let out = self
            .command(&bin(), self.root())
            .env(key, value)
            .args(args)
            .output()
            .expect("pinax runs (is PINAX_BIN built?)");
        Run::from(out)
    }

    /// `pinax <args>`, from the sandbox's root, with `input` on its stdin.
    pub fn pinax_with_input(&self, args: &[&str], input: &str) -> Run {
        let mut child = self
            .command(&bin(), self.root())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("pinax runs (is PINAX_BIN built?)");
        let mut stdin = child.stdin.take().expect("its stdin");
        // A run that exits without reading its input closes the pipe: that is its answer, never the test's failure.
        let _ = stdin.write_all(input.as_bytes());
        drop(stdin);
        Run::from(child.wait_with_output().expect("pinax finishes"))
    }

    /// Copies the fixture tree at `rel` (under `tests/fixtures`) to the store's path, which must not exist yet.
    #[track_caller]
    pub fn plant(&self, rel: &str) {
        let from = fixture(rel);
        assert!(from.is_dir(), "no fixture at {}", from.display());
        assert!(!self.store().exists(), "the store's path is taken");
        copy_tree(&from, &self.store());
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
        c.env("CARGO_TARGET_DIR", self.root().join("target")).env("CARGO_NET_OFFLINE", "true");
        let out = c.args(args).output().unwrap_or_else(|e| panic!("{} runs: {e}", program.display()));
        Run::from(out)
    }

    /// `git <args>` in the store, with the sandbox's environment.
    pub fn git(&self, args: &[&str]) -> Run {
        let out = self.command(Path::new("git"), &self.store()).args(args).output().expect("git runs");
        Run::from(out)
    }

    /// Writes `text` at `rel` under the store, making its directories.
    pub fn write(&self, rel: &str, text: &str) {
        self.write_bytes(rel, text.as_bytes());
    }

    /// Writes `bytes` at `rel` under the store, making its directories: a file that is not text (git-crypt's
    /// ciphertext, bytes that are not UTF-8).
    pub fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let p = self.store().join(rel);
        fs::create_dir_all(p.parent().expect("a parent")).expect("directories");
        fs::write(p, bytes).expect("a file written");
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
        fn walk(dir: &Path, rel: &str, out: &mut std::collections::BTreeMap<String, Vec<u8>>) {
            let Ok(entries) = fs::read_dir(dir) else { return };
            for entry in entries {
                let entry = entry.expect("a directory entry");
                let name = entry.file_name().to_string_lossy().into_owned();
                let path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
                if path == ".git" {
                    continue;
                }
                if entry.file_type().expect("a file type").is_dir() {
                    walk(&entry.path(), &path, out);
                } else {
                    out.insert(path, fs::read(entry.path()).expect("a file read"));
                }
            }
        }
        let mut out = std::collections::BTreeMap::new();
        walk(&self.store(), "", &mut out);
        out
    }
}
