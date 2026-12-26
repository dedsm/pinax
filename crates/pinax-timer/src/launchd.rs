use std::ffi::OsStr;
use std::path::PathBuf;

use pinax_exec::tool::Tool;
use pinax_lifecycle::ports::Timer;

use crate::{asked, done};

pub struct Launchd {
    tool: Tool,
    domain: String,
    target: String,
    agent: PathBuf,
}

impl Launchd {
    pub fn new(tool: Tool, name: &str, agent: PathBuf) -> Launchd {
        let domain = format!("gui/{}", rustix::process::getuid().as_raw());
        Launchd { tool, target: format!("{domain}/{name}"), domain, agent }
    }

    fn told(&self, args: &[&OsStr]) -> Result<(), String> {
        done(&asked(&self.tool, args))
    }
}

impl Timer for Launchd {
    fn is_running(&self) -> Result<bool, String> {
        let print = |what: &str| self.told(&["print", what].map(OsStr::new));
        print(&self.domain).map_err(|why| format!("your launchd does not answer ({why})"))?;
        Ok(print(&self.target).is_ok())
    }

    fn start(&self) -> Result<(), String> {
        self.stop()?;
        self.told(&["bootstrap".as_ref(), self.domain.as_ref(), self.agent.as_os_str()])
    }

    fn stop(&self) -> Result<(), String> {
        if self.is_running()? { self.told(&["bootout", &self.target].map(OsStr::new)) } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    use super::*;

    const LAUNCHCTL: &str = r#"#!/bin/sh
at=${0%/*}
[ ! -e "$at/silent" ] || { echo 'Could not find domain' >&2; exit 112; }
case $1 in
    print) case $2 in */*/*) [ -e "$at/loaded" ] || exit 113 ;; esac ;;
    bootstrap) [ ! -e "$at/loaded" ] || exit 5; echo "$2 $3" > "$at/loaded" ;;
    bootout) echo "$2" >> "$at/stopped"; rm "$at/loaded" || exit 3 ;;
esac
"#;

    fn launchd(at: &Path) -> Launchd {
        let program = at.join("launchctl");
        fs::write(&program, LAUNCHCTL).expect("a program");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("its mode");
        let tool = Tool::find("launchctl", "PINAX_LAUNCHCTL", Some(program.as_os_str()), None);
        Launchd::new(tool, "pinax-health", at.join("pinax-health.plist"))
    }

    #[test]
    fn an_agent_is_loaded_loaded_again_and_unloaded_in_the_person_s_own_session() {
        let dir = tempfile::tempdir().expect("a directory");
        let at = dir.path();
        let agent = launchd(at);
        let domain = format!("gui/{}", rustix::process::getuid().as_raw());
        assert_eq!((agent.is_running(), agent.stop()), (Ok(false), Ok(())));
        assert!(!at.join("stopped").exists(), "one that is not loaded is not unloaded");
        for _ in 0..2 {
            agent.start().expect("started");
            assert_eq!(agent.is_running(), Ok(true));
        }
        let loaded = fs::read_to_string(at.join("loaded")).expect("what is loaded");
        assert_eq!(loaded, format!("{domain} {}\n", at.join("pinax-health.plist").display()));
        agent.stop().expect("stopped");
        assert_eq!(agent.is_running(), Ok(false));
        let stopped = fs::read_to_string(at.join("stopped")).expect("what was unloaded");
        assert_eq!(stopped, format!("{domain}/pinax-health\n").repeat(2));

        fs::write(at.join("silent"), "").expect("a launchd that does not answer");
        assert_eq!(agent.is_running(), Err("your launchd does not answer (Could not find domain)".to_owned()));
        assert!(agent.start().is_err() && agent.stop().is_err());
    }
}
