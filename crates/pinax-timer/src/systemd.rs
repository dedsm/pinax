use pinax_exec::tool::Tool;
use pinax_lifecycle::ports::Timer;

use crate::{asked, done};

pub struct Systemd {
    tool: Tool,
    unit: String,
}

struct State {
    is_active: bool,
    is_enabled: bool,
}

fn state(said: &str) -> State {
    let has = |line: &str| said.lines().any(|one| one == line);
    State { is_active: has("ActiveState=active"), is_enabled: has("UnitFileState=enabled") }
}

impl Systemd {
    pub fn new(tool: Tool, name: &str) -> Systemd {
        Systemd { tool, unit: format!("{name}.timer") }
    }

    fn told(&self, args: &[&str]) -> Result<(), String> {
        done(&asked(&self.tool, &[&["--user"], args].concat()))
    }

    fn state(&self) -> Result<State, String> {
        let ran = asked(&self.tool, &["--user", "show", "--property=ActiveState,UnitFileState", &self.unit]);
        done(&ran).map_err(|why| format!("your systemd does not answer ({why})"))?;
        Ok(state(&String::from_utf8_lossy(&ran.ok().unwrap_or_default())))
    }
}

impl Timer for Systemd {
    fn is_running(&self) -> Result<bool, String> {
        self.state().map(|state| state.is_active && state.is_enabled)
    }

    fn start(&self) -> Result<(), String> {
        self.told(&["daemon-reload"])?;
        self.told(&["enable", &self.unit])?;
        self.told(&["restart", &self.unit])
    }

    fn stop(&self) -> Result<(), String> {
        let state = self.state()?;
        if state.is_active {
            self.told(&["stop", &self.unit])?;
        }
        if state.is_enabled { self.told(&["disable", &self.unit]) } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timer_runs_when_it_is_active_and_begins_with_each_session() {
        for (said, active, enabled) in [
            ("ActiveState=active\nUnitFileState=enabled\n", true, true),
            ("UnitFileState=disabled\nActiveState=active\n", true, false),
            ("ActiveState=inactive\nUnitFileState=\n", false, false),
            ("ActiveState=failed\nUnitFileState=enabled\n", false, true),
        ] {
            let state = state(said);
            assert_eq!((state.is_active, state.is_enabled), (active, enabled), "{said}");
        }
    }
}
