use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process_group, test_kill_process_group};
use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::{flag, low_level};
use wait_timeout::ChildExt;

const GLANCE: Duration = Duration::from_millis(50);
const BREATH: Duration = Duration::from_millis(1);
const GRACE: Duration = Duration::from_secs(5);

static LISTENING: OnceLock<Interruption> = OnceLock::new();

struct Interruption {
    heard: Arc<AtomicUsize>,
    ends_at_once: Arc<AtomicBool>,
}

impl Interruption {
    fn listen() -> io::Result<&'static Interruption> {
        if let Some(listening) = LISTENING.get() {
            return Ok(listening);
        }
        let listening = Interruption { heard: Arc::default(), ends_at_once: Arc::new(AtomicBool::new(true)) };
        for signal in [SIGINT, SIGTERM] {
            let number = usize::try_from(signal).map_err(io::Error::other)?;
            flag::register_conditional_default(signal, Arc::clone(&listening.ends_at_once))?;
            flag::register_usize(signal, Arc::clone(&listening.heard), number)?;
        }
        Ok(LISTENING.get_or_init(|| listening))
    }

    fn heard(&self) -> Option<i32> {
        i32::try_from(self.heard.load(Ordering::SeqCst)).ok().filter(|signal| *signal != 0)
    }
}

pub struct Held(&'static Interruption);

// D-059
pub fn hold_interruptions() -> io::Result<Held> {
    let interruption = Interruption::listen()?;
    interruption.ends_at_once.store(false, Ordering::SeqCst);
    Ok(Held(interruption))
}

impl Drop for Held {
    fn drop(&mut self) {
        self.0.ends_at_once.store(true, Ordering::SeqCst);
        if let Some(signal) = self.0.heard() {
            let _ = low_level::emulate_default_handler(signal);
        }
    }
}

pub struct Group(Pid);

impl Group {
    pub fn lead(command: &mut Command) {
        command.process_group(0);
    }

    pub fn of(leader: &Child) -> Group {
        Group(Pid::from_child(leader))
    }

    // D-059
    pub fn wait(
        &self,
        leader: &mut Child,
        until: Option<Instant>,
        held: &Held,
        drained: impl Fn() -> bool,
    ) -> io::Result<Option<ExitStatus>> {
        loop {
            let left = until.map_or(GLANCE, |until| until.saturating_duration_since(Instant::now()));
            let status = leader.wait_timeout(left.min(GLANCE))?;
            if held.0.heard().is_some() || left.is_zero() {
                return self.end(leader).map(|()| None);
            }
            match status {
                Some(status) if drained() => return Ok(Some(status)),
                Some(_) => thread::sleep(BREATH),
                None => {}
            }
        }
    }

    fn end(&self, leader: &mut Child) -> io::Result<()> {
        let _ = kill_process_group(self.0, Signal::TERM);
        let until = Instant::now() + GRACE;
        leader.wait_timeout(GRACE)?;
        while test_kill_process_group(self.0).is_ok() && Instant::now() < until {
            thread::sleep(GLANCE);
        }
        if test_kill_process_group(self.0).is_ok() {
            let _ = kill_process_group(self.0, Signal::KILL);
        }
        leader.wait().map(drop)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::run::{Command, RunOutcome};

    #[test]
    fn what_a_program_started_ends_with_it_past_the_limit() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let told = dir.path().join("told");
        let script =
            "sh -c 'trap \"echo ended > $0; exit\" TERM; echo $$ > $0.pid; while :; do sleep 0.01; done' \"$0\"; true";
        let out = Command::new("sh")
            .args(["-c", script, told.to_str().expect("UTF-8")])
            .with_all_it_starts()
            .timeout(Duration::from_millis(500))
            .run();
        assert_eq!(out, RunOutcome::TimedOut { detail: "sh: timed out after 0.5s".to_owned() });
        assert_eq!(std::fs::read_to_string(&told).expect("it was told to end"), "ended\n");
    }

    #[test]
    fn what_outlives_the_program_that_started_it_ends_at_the_limit_too() {
        let run = Command::new("sh").args(["-c", "sleep 60 & exit 0"]).with_all_it_starts();
        let out = run.timeout(Duration::from_millis(200)).run();
        assert_eq!(out, RunOutcome::TimedOut { detail: "sh: timed out after 0.2s".to_owned() });
    }

    #[test]
    fn a_grouped_program_that_ends_gives_its_output() {
        let run = Command::new("sh").args(["-c", "echo hi"]).with_all_it_starts();
        assert_eq!(run.run().ok(), Some(b"hi\n".to_vec()));
        assert_eq!(run.timeout(Duration::from_secs(60)).run().ok(), Some(b"hi\n".to_vec()));
    }
}
