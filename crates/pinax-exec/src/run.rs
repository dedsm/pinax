use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use wait_timeout::ChildExt;

use crate::group::{Group, hold_interruptions};

#[derive(Clone, Debug)]
pub struct Command {
    program: OsString,
    args: Vec<OsString>,
    cwd: Option<PathBuf>,
    removed: Vec<OsString>,
    set: Vec<(OsString, OsString)>,
    stdin: Option<Vec<u8>>,
    timeout: Option<Duration>,
    grouped: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunOutcome {
    Ok(Output),
    Unavailable(Failure),
    TimedOut { detail: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub stdout: Vec<u8>,
    pub stderr: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub detail: String,
    pub exit: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl Failure {
    pub fn did_not_run(&self) -> bool {
        self.exit.is_none()
    }

    fn without_output(detail: String) -> Failure {
        Failure { detail, exit: None, stdout: Vec::new(), stderr: String::new() }
    }
}

impl RunOutcome {
    pub fn did_not_run(&self) -> bool {
        match self {
            RunOutcome::Ok(_) => false,
            RunOutcome::Unavailable(failure) => failure.did_not_run(),
            RunOutcome::TimedOut { .. } => true,
        }
    }

    pub fn ok(self) -> Option<Vec<u8>> {
        match self {
            RunOutcome::Ok(out) => Some(out.stdout),
            _ => None,
        }
    }

    pub fn detail(&self) -> Option<&str> {
        match self {
            RunOutcome::Ok(_) => None,
            RunOutcome::Unavailable(failure) => Some(&failure.detail),
            RunOutcome::TimedOut { detail } => Some(detail),
        }
    }
}

impl Command {
    pub fn new(program: impl Into<OsString>) -> Command {
        Command {
            program: program.into(),
            args: Vec::new(),
            cwd: None,
            removed: Vec::new(),
            set: Vec::new(),
            stdin: None,
            timeout: None,
            grouped: false,
        }
    }

    pub fn args<I, S>(mut self, args: I) -> Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args.extend(args.into_iter().map(|a| a.as_ref().to_owned()));
        self
    }

    pub fn current_dir(mut self, dir: impl Into<PathBuf>) -> Command {
        self.cwd = Some(dir.into());
        self
    }

    pub fn env_remove<I, S>(mut self, keys: I) -> Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.removed.extend(keys.into_iter().map(|k| k.as_ref().to_owned()));
        self
    }

    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Command {
        self.set.push((key.into(), value.into()));
        self
    }

    pub fn stdin(mut self, bytes: impl Into<Vec<u8>>) -> Command {
        self.stdin = Some(bytes.into());
        self
    }

    pub fn timeout(mut self, limit: Duration) -> Command {
        self.timeout = Some(limit);
        self
    }

    pub fn with_all_it_starts(mut self) -> Command {
        self.grouped = true;
        self
    }

    // D-042
    pub fn run(&self) -> RunOutcome {
        let name = Path::new(&self.program).display().to_string();
        let mut c = self.prepared();
        c.stdin(if self.stdin.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let held = match self.grouped.then(hold_interruptions).transpose() {
            Ok(held) => held,
            Err(e) => return RunOutcome::Unavailable(Failure::without_output(format!("{name}: {e}"))),
        };
        if held.is_some() {
            Group::lead(&mut c);
        }
        let mut child = match c.spawn() {
            Ok(child) => child,
            Err(e) => return RunOutcome::Unavailable(Failure::without_output(spawn_detail(&name, &e))),
        };
        let writer = self.stdin.clone().and_then(|bytes| {
            let mut pipe = child.stdin.take()?;
            Some(thread::spawn(move || drop(pipe.write_all(&bytes))))
        });
        let stdout = child.stdout.take().map(reader::<ChildStdout>);
        let stderr = child.stderr.take().map(reader::<ChildStderr>);
        let drained = || [&stdout, &stderr].into_iter().flatten().all(JoinHandle::is_finished);
        let waited = match &held {
            Some(held) => {
                let until = self.timeout.map(|limit| Instant::now() + limit);
                Group::of(&child).wait(&mut child, until, held, drained)
            }
            None => wait(&mut child, self.timeout),
        };
        let status = match waited {
            Ok(Some(status)) => status,
            Ok(None) => {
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
    pub fn detach(&self) -> Result<(), String> {
        use std::os::unix::process::CommandExt;
        let name = Path::new(&self.program).display().to_string();
        let mut c = self.prepared();
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
        c.spawn().map(drop).map_err(|e| spawn_detail(&name, &e))
    }
}

pub type Says = ChildStdin;

pub struct Heard {
    child: Child,
    stdout: ChildStdout,
}

impl Read for Heard {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.stdout.read(into)
    }
}

impl Drop for Heard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Command {
    pub fn converse(&self) -> Result<(Says, Heard), String> {
        let name = Path::new(&self.program).display().to_string();
        let mut child = self
            .prepared()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| spawn_detail(&name, &e))?;
        match (child.stdin.take(), child.stdout.take()) {
            (Some(says), Some(stdout)) => Ok((says, Heard { child, stdout })),
            _ => Err(format!("{name}: no pipes")),
        }
    }

    fn prepared(&self) -> std::process::Command {
        let mut c = std::process::Command::new(&self.program);
        c.args(&self.args);
        if let Some(dir) = &self.cwd {
            c.current_dir(dir);
        }
        for key in &self.removed {
            c.env_remove(key);
        }
        for (key, value) in &self.set {
            c.env(key, value);
        }
        c
    }
}

fn spawn_detail(name: &str, e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => format!("{name}: not found"),
        _ => format!("{name}: {e}"),
    }
}

fn wait(child: &mut Child, limit: Option<Duration>) -> io::Result<Option<std::process::ExitStatus>> {
    let Some(limit) = limit else {
        return child.wait().map(Some);
    };
    match child.wait_timeout(limit)? {
        Some(status) => Ok(Some(status)),
        None => {
            let _ = child.kill();
            child.wait()?;
            Ok(None)
        }
    }
}

fn reader<R: Read + Send + 'static>(mut pipe: R) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

fn collect(handle: JoinHandle<Vec<u8>>) -> Vec<u8> {
    handle.join().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::io::BufRead;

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
        let script = "exec >\"$1\"; read -r line; printf '%s|%s' \"$0\" \"$line\"";
        sh(script).args(["warm", fifo_arg]).detach().expect("started");
        assert_eq!(std::fs::read_to_string(&fifo).expect("its output"), "warm|");
        let missing = Command::new("/nonexistent/pinax").detach();
        assert_eq!(missing, Err("/nonexistent/pinax: not found".to_owned()));
    }

    #[test]
    fn a_program_is_spoken_to_and_heard_line_by_line_until_its_input_ends() {
        let script = "while read -r line; do echo \"heard $line\"; done; echo over";
        let (mut says, heard) = sh(script).converse().expect("started");
        let mut heard = io::BufReader::new(heard);
        for word in ["one", "two"] {
            writeln!(says, "{word}").expect("said");
            let mut line = String::new();
            heard.read_line(&mut line).expect("a line");
            assert_eq!(line, format!("heard {word}\n"));
        }
        drop(says);
        let mut rest = String::new();
        heard.read_to_string(&mut rest).expect("the rest");
        assert_eq!(rest, "over\n");
        let missing = Command::new("/nonexistent/pinax").converse().map(drop);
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
        let out = sh("printf '%s|' \"${HOME:-unset}\"; pwd").env_remove(["HOME"]).current_dir("/").run().ok();
        assert_eq!(out, Some(b"unset|/\n".to_vec()));
    }
}
