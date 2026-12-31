use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process_group};
use wait_timeout::ChildExt;

// D-103
#[derive(Clone, Debug)]
pub struct Stopper {
    grace: Duration,
    of: Arc<(Mutex<Stopping>, Condvar)>,
}

#[derive(Debug, Default)]
struct Stopping {
    is_asked: bool,
    group: Option<Pid>,
}

impl Stopper {
    pub fn giving(grace: Duration) -> Stopper {
        Stopper { grace, of: Arc::default() }
    }

    pub fn stop(&self) {
        let mut stopping = self.stopping();
        stopping.is_asked = true;
        let Some(group) = stopping.group else { return };
        for signal in [Signal::TERM, Signal::CONT] {
            let _ = kill_process_group(group, signal);
        }
        let waited = self.of.1.wait_timeout_while(stopping, self.grace, |stopping| stopping.group.is_some());
        let (stopping, _) = waited.unwrap_or_else(PoisonError::into_inner);
        if stopping.group.is_some() {
            let _ = kill_process_group(group, Signal::KILL);
        }
    }

    fn stopping(&self) -> MutexGuard<'_, Stopping> {
        self.of.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn starts(&self, c: &mut std::process::Command) -> io::Result<Child> {
        let mut stopping = self.stopping();
        if stopping.is_asked {
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        let child = c.process_group(0).spawn()?;
        stopping.group = Some(Pid::from_child(&child));
        Ok(child)
    }

    fn is_over(&self) {
        let mut stopping = self.stopping();
        if let Some(group) = stopping.group.take().filter(|_| stopping.is_asked) {
            let _ = kill_process_group(group, Signal::KILL);
        }
        self.of.1.notify_all();
    }
}

#[derive(Clone, Debug)]
pub struct Command {
    program: OsString,
    args: Vec<OsString>,
    cwd: Option<PathBuf>,
    removed: Vec<OsString>,
    set: Vec<(OsString, OsString)>,
    stdin: Option<Vec<u8>>,
    timeout: Option<Duration>,
    stopper: Option<Stopper>,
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
            stopper: None,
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

    pub fn stopped_by(mut self, stopper: &Stopper) -> Command {
        self.stopper = Some(stopper.clone());
        self
    }

    // D-042
    pub fn run(&self) -> RunOutcome {
        let name = Path::new(&self.program).display().to_string();
        let mut c = self.prepared();
        c.stdin(if self.stdin.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let started = match &self.stopper {
            Some(stopper) => stopper.starts(&mut c),
            None => c.spawn(),
        };
        let ran = match started {
            Ok(child) => self.hears_out(child, &name),
            Err(e) => return RunOutcome::Unavailable(Failure::without_output(spawn_detail(&name, &e))),
        };
        if let Some(stopper) = &self.stopper {
            stopper.is_over();
        }
        ran
    }

    fn hears_out(&self, mut child: Child, name: &str) -> RunOutcome {
        let writer = self.stdin.clone().and_then(|bytes| {
            let mut pipe = child.stdin.take()?;
            Some(thread::spawn(move || drop(pipe.write_all(&bytes))))
        });
        let stdout = child.stdout.take().map(reader::<ChildStdout>);
        let stderr = child.stderr.take().map(reader::<ChildStderr>);
        let status = match wait(&mut child, self.timeout) {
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
        let until = self.stopper.as_ref().map(|stopper| Instant::now() + stopper.grace);
        let heard = |pipe: Option<Reading>| pipe.map(|reading| reading.heard_by(until)).unwrap_or_default();
        let stdout = heard(stdout);
        let stderr = String::from_utf8_lossy(&heard(stderr)).into_owned();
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
        let name = Path::new(&self.program).display().to_string();
        let mut c = self.prepared();
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
        c.spawn().map(drop).map_err(|e| spawn_detail(&name, &e))
    }
}

impl Command {
    // D-108
    pub fn becomes(&self, told: &[u8]) -> String {
        let name = Path::new(&self.program).display().to_string();
        let piped = io::pipe().and_then(|(hears, mut says)| says.write_all(told).map(|()| hears));
        match piped {
            Ok(hears) => spawn_detail(&name, &self.prepared().stdin(hears).exec()),
            Err(why) => format!("{name}: {why}"),
        }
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

const A_PIPE_HOLDS: usize = 65536;

struct Reading {
    heard: Arc<Mutex<Option<Vec<u8>>>>,
    ends: Receiver<()>,
}

fn reader<R: Read + Send + 'static>(mut pipe: R) -> Reading {
    let (ended, ends) = channel::<()>();
    let heard = Arc::new(Mutex::new(Some(Vec::new())));
    let hears = Arc::clone(&heard);
    thread::spawn(move || {
        let _ended = ended;
        let mut bytes = vec![0; A_PIPE_HOLDS];
        loop {
            let read = match pipe.read(&mut bytes) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            match &mut *hears.lock().unwrap_or_else(PoisonError::into_inner) {
                Some(heard) => heard.extend_from_slice(&bytes[..read]),
                None => break,
            }
        }
    });
    Reading { heard, ends }
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.is_let_go();
    }
}

impl Reading {
    fn is_let_go(&self) -> Vec<u8> {
        self.heard.lock().unwrap_or_else(PoisonError::into_inner).take().unwrap_or_default()
    }

    fn heard_by(self, until: Option<Instant>) -> Vec<u8> {
        let _ended = match until {
            Some(until) => self.ends.recv_timeout(until.saturating_duration_since(Instant::now())).is_err(),
            None => self.ends.recv().is_err(),
        };
        self.is_let_go()
    }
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

    fn is_begun(dir: &Path) {
        assert_eq!(std::fs::read_to_string(dir.join("begun")).expect("the pipe"), "", "it is under way");
    }

    #[test]
    fn a_program_that_is_stopped_ends_with_all_it_started_even_when_they_pay_no_heed() {
        for heed in ["", "trap '' TERM; "] {
            let dir = tempfile::tempdir().expect("a temporary directory");
            for pipe in ["begun", "held"] {
                assert!(Command::new("mkfifo").args([dir.path().join(pipe)]).run().ok().is_some(), "a FIFO");
            }
            let stopper = Stopper::giving(Duration::from_millis(50));
            let script = format!("{heed}(exec 9<>held; : >begun; read -r _ <&9) & wait");
            let command = sh(&script).current_dir(dir.path()).stopped_by(&stopper);
            let runs = thread::spawn(move || command.run());
            is_begun(dir.path());
            stopper.stop();
            assert!(runs.join().expect("it ends").did_not_run(), "{heed:?}: ended by a signal");
            assert!(sh("true").stopped_by(&stopper).run().did_not_run(), "and nothing starts after");
        }
    }

    #[test]
    fn a_program_that_ended_is_not_waited_for_by_what_it_left_talking() {
        let stopper = Stopper::giving(Duration::from_millis(50));
        let RunOutcome::Unavailable(failure) = sh("echo no >&2; sleep 20 & exit 3").stopped_by(&stopper).run() else {
            panic!("it failed");
        };
        assert_eq!((failure.exit, failure.stderr.as_str()), (Some(3), "no\n"));
        stopper.stop();
    }

    const TALKS: &str = "while echo on; do echo on >&2; done";

    const HOLDS_ON: &str = "exec 9<>never; read -r _ <&9";

    struct Left(io::BufReader<std::fs::File>);

    impl Left {
        fn by(dir: &Path) -> Left {
            let mut held = io::BufReader::new(std::fs::File::open(dir.join("held")).expect("the pipe"));
            held.read_line(&mut String::new()).expect("it is left alone");
            Left(held)
        }

        fn has_ended(mut self, which: &str) {
            let (gives, ended) = channel();
            thread::spawn(move || gives.send(self.0.read_to_string(&mut String::new()).is_ok()));
            assert_eq!(ended.recv_timeout(Duration::from_secs(20)), Ok(true), "{which}: what was left has ended");
        }
    }

    fn leaves_one(dir: &Path, heed: &str, does: &str, ends: &str) -> Command {
        assert!(Command::new("mkfifo").args([dir.join("held"), dir.join("never")]).run().ok().is_some(), "FIFOs");
        let alone = "exec 3>held; while kill -0 $$ 2>&-; do sleep 0.01; done; echo over >&3";
        sh(&format!("{heed}({alone}; {does}) & echo no >&2; {ends}")).current_dir(dir)
    }

    #[test]
    fn a_program_that_ended_is_not_waited_for_by_what_it_left_writing_which_ends_once_nobody_hears_it() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let command =
            leaves_one(dir.path(), "", TALKS, "exit 3").stopped_by(&Stopper::giving(Duration::from_millis(50)));
        let runs = thread::spawn(move || command.run());
        Left::by(dir.path()).has_ended("one nobody stopped");
        let RunOutcome::Unavailable(failure) = runs.join().expect("it ends") else { panic!("it failed") };
        assert_eq!((failure.exit, failure.stderr.lines().next()), (Some(3), Some("no")));
    }

    #[test]
    fn what_a_program_past_its_timeout_left_writing_is_not_heard_any_more() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let command = leaves_one(dir.path(), "", TALKS, "exec sleep 30").timeout(Duration::from_secs(2));
        let runs = thread::spawn(move || command.run());
        Left::by(dir.path()).has_ended("one past its timeout");
        assert!(matches!(runs.join().expect("it ends"), RunOutcome::TimedOut { .. }));
    }

    #[test]
    fn what_a_program_left_that_says_nothing_is_stopped_with_it_even_when_it_pays_no_heed() {
        for heed in ["", "trap '' TERM; "] {
            let dir = tempfile::tempdir().expect("a temporary directory");
            let stopper = Stopper::giving(Duration::from_millis(500));
            let command = leaves_one(dir.path(), heed, HOLDS_ON, "exit 3").stopped_by(&stopper);
            let runs = thread::spawn(move || command.run());
            let left = Left::by(dir.path());
            stopper.stop();
            left.has_ended(&format!("{heed:?}"));
            let RunOutcome::Unavailable(failure) = runs.join().expect("it ends") else { panic!("it failed") };
            assert_eq!(failure.exit, Some(3), "{heed:?}");
        }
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
