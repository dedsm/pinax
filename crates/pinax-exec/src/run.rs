//! Running an outside program: the one place a process starts (brain.py's `_run`). A timeout is its own outcome,
//! never mistaken for empty output; a program that is missing, cannot start or exits non-zero is unavailable, with a
//! one-line detail that says why. A program may also be started and left running (`detach`): the post-commit hook's
//! activity warm.

use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdout, Stdio};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use wait_timeout::ChildExt;

/// A program to run: what it is, its arguments, where it runs, the variables it must not inherit, what it reads on
/// stdin and how long it may take.
#[derive(Clone, Debug)]
pub struct Command {
    program: OsString,
    args: Vec<OsString>,
    cwd: Option<PathBuf>,
    removed: Vec<OsString>,
    set: Vec<(OsString, OsString)>,
    stdin: Option<Vec<u8>>,
    timeout: Option<Duration>,
}

/// What running a program came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunOutcome {
    /// It ran and exited 0.
    Ok(Output),
    /// It did not start, was killed by a signal, or exited non-zero.
    Unavailable(Failure),
    /// It ran past its timeout and was killed.
    TimedOut {
        /// `<program>: timed out after <seconds>s`.
        detail: String,
    },
}

/// What a program that exited 0 printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub stdout: Vec<u8>,
    /// Its stderr, decoded as UTF-8 with what is not replaced.
    pub stderr: String,
}

/// Why a program was unavailable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// One line: `<program>: not found`, `<program>: <the system's reason>`, the first non-blank line of its stderr,
    /// or `<program>: exit <status>`.
    pub detail: String,
    /// Its exit status, when it exited; `None` when it never started or a signal ended it.
    pub exit: Option<i32>,
    /// What it printed before it failed.
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl Failure {
    /// Whether the program never ran to an exit of its own: it did not start, or a signal ended it.
    pub fn did_not_run(&self) -> bool {
        self.exit.is_none()
    }

    fn without_output(detail: String) -> Failure {
        Failure { detail, exit: None, stdout: Vec::new(), stderr: String::new() }
    }
}

impl RunOutcome {
    /// Whether the program did not run to an exit of its own: it did not start, a signal ended it, or it timed out.
    pub fn did_not_run(&self) -> bool {
        match self {
            RunOutcome::Ok(_) => false,
            RunOutcome::Unavailable(failure) => failure.did_not_run(),
            RunOutcome::TimedOut { .. } => true,
        }
    }

    /// Its stdout when it exited 0.
    pub fn ok(self) -> Option<Vec<u8>> {
        match self {
            RunOutcome::Ok(out) => Some(out.stdout),
            _ => None,
        }
    }

    /// The one line that says why it did not exit 0, `None` when it did.
    pub fn detail(&self) -> Option<&str> {
        match self {
            RunOutcome::Ok(_) => None,
            RunOutcome::Unavailable(failure) => Some(&failure.detail),
            RunOutcome::TimedOut { detail } => Some(detail),
        }
    }
}

impl Command {
    /// `program`, with no arguments, in the working directory of this process, inheriting its environment, reading
    /// nothing, with no timeout.
    pub fn new(program: impl Into<OsString>) -> Command {
        Command {
            program: program.into(),
            args: Vec::new(),
            cwd: None,
            removed: Vec::new(),
            set: Vec::new(),
            stdin: None,
            timeout: None,
        }
    }

    /// The same command, with `args` after the ones it has.
    pub fn args<I, S>(mut self, args: I) -> Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args.extend(args.into_iter().map(|a| a.as_ref().to_owned()));
        self
    }

    /// The same command, run in `dir`.
    pub fn current_dir(mut self, dir: impl Into<PathBuf>) -> Command {
        self.cwd = Some(dir.into());
        self
    }

    /// The same command, without the variables `keys` names in its environment.
    pub fn env_remove<I, S>(mut self, keys: I) -> Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.removed.extend(keys.into_iter().map(|k| k.as_ref().to_owned()));
        self
    }

    /// The same command, with the variable `key` set to `value` in its environment (after any removal).
    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Command {
        self.set.push((key.into(), value.into()));
        self
    }

    /// The same command, reading `bytes` on stdin.
    pub fn stdin(mut self, bytes: impl Into<Vec<u8>>) -> Command {
        self.stdin = Some(bytes.into());
        self
    }

    /// The same command, killed and reported as timed out once it has run for `limit`.
    pub fn timeout(mut self, limit: Duration) -> Command {
        self.timeout = Some(limit);
        self
    }

    /// Runs it to its end (or its timeout), its stdout and stderr captured.
    pub fn run(&self) -> RunOutcome {
        let name = Path::new(&self.program).display().to_string();
        let mut c = std::process::Command::new(&self.program);
        c.args(&self.args)
            .stdin(if self.stdin.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = &self.cwd {
            c.current_dir(dir);
        }
        for key in &self.removed {
            c.env_remove(key);
        }
        for (key, value) in &self.set {
            c.env(key, value);
        }
        let mut child = match c.spawn() {
            Ok(child) => child,
            Err(e) => return RunOutcome::Unavailable(Failure::without_output(spawn_detail(&name, &e))),
        };
        // stdin is written and stdout and stderr are read on threads of their own, so no pipe fills while the
        // others wait.
        let writer = self.stdin.clone().and_then(|bytes| {
            let mut pipe = child.stdin.take()?;
            // A program that exits without reading all of its input closes the pipe: that is its business.
            Some(thread::spawn(move || drop(pipe.write_all(&bytes))))
        });
        let stdout = child.stdout.take().map(reader::<ChildStdout>);
        let stderr = child.stderr.take().map(reader::<ChildStderr>);
        let status = match wait(&mut child, self.timeout) {
            Ok(Some(status)) => status,
            Ok(None) => {
                // Killed: a program it started may still hold the pipes, so their readers are left, not joined.
                let seconds = self.timeout.map(|t| t.as_secs_f64()).unwrap_or_default();
                return RunOutcome::TimedOut { detail: format!("{name}: timed out after {seconds}s") };
            }
            Err(e) => return RunOutcome::Unavailable(Failure::without_output(format!("{name}: {e}"))),
        };
        if let Some(w) = writer {
            let _ = w.join();
        }
        let stdout = stdout.map(collect).unwrap_or_default();
        let stderr = String::from_utf8_lossy(&stderr.map(collect).unwrap_or_default()).into_owned();
        match status.code() {
            Some(0) => RunOutcome::Ok(Output { stdout, stderr }),
            code => {
                let first = stderr.lines().map(str::trim).find(|l| !l.is_empty());
                let detail = match (first, code) {
                    (Some(line), _) => line.to_owned(),
                    (None, Some(code)) => format!("{name}: exit {code}"),
                    (None, None) => format!("{name}: killed by a signal"),
                };
                RunOutcome::Unavailable(Failure { detail, exit: code, stdout, stderr })
            }
        }
    }
}

impl Command {
    /// Starts it and leaves it running on its own: no input, its output discarded, in a process group of its own
    /// (a signal to the caller's group does not reach it), never waited for; its timeout does not apply. Why it did
    /// not start, in one line, when it did not.
    pub fn detach(&self) -> Result<(), String> {
        use std::os::unix::process::CommandExt;
        let name = Path::new(&self.program).display().to_string();
        let mut c = std::process::Command::new(&self.program);
        c.args(&self.args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
        if let Some(dir) = &self.cwd {
            c.current_dir(dir);
        }
        for key in &self.removed {
            c.env_remove(key);
        }
        for (key, value) in &self.set {
            c.env(key, value);
        }
        // Left running: the caller returns at once, and whoever it hands back to reaps nothing it did not start.
        c.spawn().map(drop).map_err(|e| spawn_detail(&name, &e))
    }
}

/// Why a program did not start, in one line: brain's `not found` for a path that names no program (or passes
/// through a file that is no directory), the system's reason otherwise.
fn spawn_detail(name: &str, e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => format!("{name}: not found"),
        _ => format!("{name}: {e}"),
    }
}

/// The child's end, waiting at most `limit`: `None` when it ran past it, in which case it has been killed and
/// reaped.
fn wait(child: &mut Child, limit: Option<Duration>) -> io::Result<Option<std::process::ExitStatus>> {
    let Some(limit) = limit else {
        return child.wait().map(Some);
    };
    match child.wait_timeout(limit)? {
        Some(status) => Ok(Some(status)),
        None => {
            // It may have ended between the wait and the kill: either way it is reaped below.
            let _ = child.kill();
            child.wait()?;
            Ok(None)
        }
    }
}

/// Reads `pipe` to its end on a thread of its own.
fn reader<R: Read + Send + 'static>(mut pipe: R) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        // A read that fails part way keeps what came before it.
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

/// What a reader read; nothing when its thread panicked.
fn collect(handle: JoinHandle<Vec<u8>>) -> Vec<u8> {
    handle.join().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(script: &str) -> Command {
        Command::new("sh").args(["-c", script])
    }

    #[test]
    fn a_detached_program_runs_on_its_own_and_a_missing_one_says_so() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let fifo = dir.path().join("fifo");
        let fifo_arg = fifo.to_str().expect("UTF-8");
        assert!(Command::new("mkfifo").args([fifo_arg]).run().ok().is_some(), "a FIFO");
        // Its stdin is empty and its stdout no pipe of ours: it reads nothing and writes only where it is told.
        let script = "exec >\"$1\"; read -r line; printf '%s|%s' \"$0\" \"$line\"";
        sh(script).args(["warm", fifo_arg]).detach().expect("started");
        // Reading the FIFO waits for the program to write it and close it: no sleep.
        assert_eq!(std::fs::read_to_string(&fifo).expect("its output"), "warm|");
        let missing = Command::new("/nonexistent/pinax").detach();
        assert_eq!(missing, Err("/nonexistent/pinax: not found".to_owned()));
    }

    #[test]
    fn a_program_that_exits_0_is_ok_with_its_output() {
        assert_eq!(
            sh("echo hi; echo note >&2").run(),
            RunOutcome::Ok(Output { stdout: b"hi\n".to_vec(), stderr: "note\n".to_owned() })
        );
    }

    #[test]
    fn it_reads_its_input() {
        assert_eq!(sh("tr a-z A-Z").stdin("abc\n").run().ok(), Some(b"ABC\n".to_vec()));
    }

    #[test]
    fn a_non_zero_exit_is_unavailable_with_its_detail_and_its_output() {
        let RunOutcome::Unavailable(f) = sh("echo out; echo >&2; echo '  boom  ' >&2; echo more >&2; exit 3").run()
        else {
            panic!("unavailable");
        };
        assert_eq!((f.detail.as_str(), f.exit, f.stdout.as_slice()), ("boom", Some(3), &b"out\n"[..]));
        assert!(f.stderr.contains("more") && !f.did_not_run());
        let RunOutcome::Unavailable(f) = sh("exit 4").run() else { panic!("unavailable") };
        assert_eq!(f.detail, "sh: exit 4");
    }

    #[test]
    fn a_missing_program_is_unavailable_and_never_ran() {
        let out = Command::new("/nonexistent/pinax-test-binary").run();
        assert_eq!(out.detail(), Some("/nonexistent/pinax-test-binary: not found"));
        assert!(out.did_not_run());
        let out = Command::new("pinax-test-binary-on-no-path").run();
        assert_eq!(out.detail(), Some("pinax-test-binary-on-no-path: not found"));
    }

    #[test]
    fn a_program_past_its_timeout_is_killed_and_timed_out() {
        // A real process killed at a short timeout: the one case the binary cannot show (the story's E40).
        let out = sh("exec sleep 30").timeout(Duration::from_millis(50)).run();
        assert_eq!(out, RunOutcome::TimedOut { detail: "sh: timed out after 0.05s".to_owned() });
        assert!(out.did_not_run() && out.clone().ok().is_none());
    }

    #[test]
    fn a_program_inside_its_timeout_is_ok() {
        assert_eq!(sh("echo quick").timeout(Duration::from_secs(60)).run().ok(), Some(b"quick\n".to_vec()));
    }

    #[test]
    fn removed_variables_are_not_inherited_and_the_directory_is_its_own() {
        // HOME is set wherever the tests run (scripts/dev's sandbox sets its own); PATH stays, to find sh.
        let out = sh("printf '%s|' \"${HOME:-unset}\"; pwd").env_remove(["HOME"]).current_dir("/").run().ok();
        assert_eq!(out, Some(b"unset|/\n".to_vec()));
    }
}
