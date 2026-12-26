use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;
use pinax_web::sessions::{NoSpace, Spaces};
use serde::Deserialize;

const ANSWERS_WITHIN: Duration = Duration::from_secs(3);

// D-071
const NO_WINDOW: &str = "no Herdr window at";

pub struct Herdr {
    tool: Tool,
    path: Option<OsString>,
    cwd: PathBuf,
}

#[derive(Deserialize)]
struct Listed {
    spaces: Vec<Space>,
}

#[derive(Deserialize)]
struct Space {
    id: String,
    name: String,
    machine: Option<String>,
}

fn space(listed: &[u8], name: &str) -> Result<Option<String>, NoSpace> {
    let Listed { spaces } = serde_json::from_slice(listed).map_err(|_| NoSpace::NotMade)?;
    Ok(spaces.into_iter().find(|space| space.name == name && space.machine.is_none()).map(|space| space.id))
}

impl Herdr {
    pub fn new(tool: Tool, path: Option<OsString>, cwd: PathBuf) -> Herdr {
        Herdr { tool, path, cwd }
    }

    fn ask(&self, args: &[&str]) -> Result<Vec<u8>, NoSpace> {
        let program = self.tool.locate(self.path.as_deref(), &self.cwd).ok_or(NoSpace::NoProgram)?;
        match Command::new(program).args(args).timeout(ANSWERS_WITHIN).run() {
            RunOutcome::Ok(said) => Ok(said.stdout),
            RunOutcome::Unavailable(failure) if failure.stderr.contains(NO_WINDOW) => Err(NoSpace::Closed),
            RunOutcome::Unavailable(_) | RunOutcome::TimedOut { .. } => Err(NoSpace::NotMade),
        }
    }
}

impl Spaces for Herdr {
    fn named(&self, name: &str, folder: &str) -> Result<String, NoSpace> {
        if let Some(id) = space(&self.ask(&["ls"])?, name)? {
            return Ok(id);
        }
        self.ask(&["do", "space.new", "--name", name, "--folder", folder, "--focus", "false"])?;
        space(&self.ask(&["ls"])?, name)?.ok_or(NoSpace::NotMade)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_space_is_the_first_of_its_name_on_this_computer() {
        let listed = br#"{"spaces": [
            {"id": "far", "name": "Brain", "machine": "vps", "tabs": []},
            {"id": "work", "name": "Work", "machine": null},
            {"id": "own", "name": "Brain", "machine": null},
            {"id": "later", "name": "Brain", "machine": null}
        ], "recent": []}"#;
        assert_eq!(space(listed, "Brain"), Ok(Some("own".to_owned())));
        assert_eq!(space(listed, "brain"), Ok(None));
        for none in ["", "{}", "[]", r#"{"spaces": 3}"#] {
            assert_eq!(space(none.as_bytes(), "Brain"), Err(NoSpace::NotMade), "{none:?}");
        }
    }
}
