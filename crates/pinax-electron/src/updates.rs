use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, io};

use pinax_exec::run::{Command, RunOutcome, Stopper};
use pinax_exec::tool::Tool;
use pinax_lifecycle::ports::Updater;
use pinax_lifecycle::uninstall::{KEPT_BESIDE, PROGRAM};
use pinax_lifecycle::updates::{NotPut, install_script};
use semver::Version;

use crate::curl::{Curl, UNLESS_IT_STALLS};

const ERROR: &str = "ERROR: ";

const LONGEST: Duration = Duration::from_secs(900);

const ENDS_IN: Duration = Duration::from_secs(2);

const STARTS_IN: Duration = Duration::from_secs(60);

pub struct ByTheScript {
    curl: Curl,
    stopper: Stopper,
}

impl ByTheScript {
    pub fn new(curl: Tool, path: Option<OsString>) -> ByTheScript {
        ByTheScript { curl: Curl::new(curl, path), stopper: Stopper::giving(ENDS_IN) }
    }

    fn script(&self, version: &Version) -> Result<Vec<u8>, NotPut> {
        let from = install_script(version);
        let asked = UNLESS_IT_STALLS.into_iter().chain([from.as_str()]).map(str::as_ref);
        self.curl.asks(asked).map_err(NotPut::Stopped)?.ok().ok_or(NotPut::NoAnswer)
    }
}

struct Before {
    program: PathBuf,
    beside: PathBuf,
}

impl Before {
    fn of(program: PathBuf) -> io::Result<Before> {
        let beside = program.with_file_name(KEPT_BESIDE.as_str());
        let _ = fs::remove_file(&beside);
        fs::hard_link(&program, &beside).or_else(|_| fs::copy(&program, &beside).map(drop))?;
        Ok(Before { program, beside })
    }

    fn is_back(&self) {
        let _ = fs::rename(&self.beside, &self.program);
    }
}

impl Drop for Before {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.beside);
    }
}

fn why(stderr: &str) -> NotPut {
    if stderr.contains("checksum mismatch") {
        return NotPut::NotWhole;
    }
    if stderr.contains("failed to download") {
        return NotPut::NoAnswer;
    }
    let said = || stderr.lines().map(str::trim).filter(|line| !line.is_empty());
    let line = said().find_map(|line| line.strip_prefix(ERROR)).or_else(|| said().next_back());
    NotPut::Stopped(line.unwrap_or("it did not say why").to_owned())
}

impl Updater for ByTheScript {
    fn puts(&self, version: &Version, into: &Path, is_there: &dyn Fn() -> bool) -> Result<(), NotPut> {
        let script = self.script(version)?;
        let program = into.join(PROGRAM.as_str());
        let before =
            Before::of(program.clone()).map_err(|why| NotPut::Stopped(format!("{}: {why}", into.display())))?;
        let ran = Command::new("sh")
            .env("PINAX_CLI_INSTALL_DIR", into)
            .env("PINAX_CLI_NO_MODIFY_PATH", "1")
            .stdin(script)
            .timeout(LONGEST)
            .stopped_by(&self.stopper)
            .run();
        let put = match ran {
            RunOutcome::Ok(_) if is_there() => {
                match Command::new(program).args(["--version"]).stopped_by(&self.stopper).timeout(STARTS_IN).run() {
                    RunOutcome::Ok(_) => return Ok(()),
                    RunOutcome::TimedOut { detail } => NotPut::DoesNotStart(detail),
                    RunOutcome::Unavailable(failure) => NotPut::DoesNotStart(failure.detail),
                }
            }
            RunOutcome::Ok(_) => NotPut::NotWhole,
            RunOutcome::TimedOut { .. } => NotPut::NoAnswer,
            RunOutcome::Unavailable(failure) if failure.did_not_run() => NotPut::Stopped(failure.detail),
            RunOutcome::Unavailable(failure) => why(&failure.stderr),
        };
        before.is_back();
        Err(put)
    }

    fn brings_along(&self, program: &Path, from: &Version) -> Result<(), String> {
        let setup = Command::new(program).args(["setup", "--updated-from", &from.to_string()]);
        match setup.stopped_by(&self.stopper).run() {
            RunOutcome::Unavailable(failure) if failure.exit != Some(1) => Err(failure.detail),
            _ => Ok(()),
        }
    }

    fn stops(&self) {
        self.stopper.stop();
    }

    fn gives_way(&self, program: &Path, args: &[OsString], told: &str) -> String {
        Command::new(program).args(args).becomes(told.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_script_says_is_told_by_what_went_wrong() {
        let mismatch = "downloading pinax-cli\nERROR: checksum mismatch\n            want: a\n            got:  b";
        let missing = "failed to download https://example.invalid\nthis may be a standard network error";
        assert_eq!(why(mismatch), NotPut::NotWhole);
        assert_eq!(why(missing), NotPut::NoAnswer);
        for (stderr, line) in [
            ("installing\nERROR: no room left\nmore", "no room left"),
            ("one\n two \n", "two"),
            ("", "it did not say why"),
        ] {
            assert_eq!(why(stderr), NotPut::Stopped(line.to_owned()));
        }
    }

    #[test]
    fn the_program_that_was_there_is_put_back_and_nothing_is_left_beside_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let program = folder.path().join(PROGRAM.as_str());
        for is_put in [true, false] {
            fs::write(&program, "old").expect("a program");
            let before = Before::of(program.clone()).expect("kept");
            fs::write(folder.path().join("new"), "new").expect("another");
            fs::rename(folder.path().join("new"), &program).expect("in its place");
            if !is_put {
                before.is_back();
            }
            drop(before);
            assert_eq!(fs::read_to_string(&program).expect("a program"), if is_put { "new" } else { "old" });
            assert_eq!(fs::read_dir(folder.path()).expect("the folder").count(), 1);
        }
    }
}
