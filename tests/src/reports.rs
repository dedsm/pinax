use crate::computer::HALL;
use crate::{Sandbox, fm};

pub const NOW: &str = "2026-12-09T12:00:00Z";

pub const AROUND: &str = "Looked for a line of the log with grep: the search shows three lines and there were eleven.";

pub const WISH: &str = "There is no way to change the date of several milestones at once.";

pub const FAULT: &str = "A meeting that was moved is still listed under its old day.";

#[track_caller]
pub fn reported(s: &Sandbox, at: &str, args: &[&str]) -> String {
    kept(&s.pinax_with_env(&[&["report"], args].concat(), "PINAX_NOW", at).ok().stdout)
}

#[track_caller]
pub fn elsewhere(s: &Sandbox, id: &str, at: &str, text: &str) {
    s.write(&format!("reports/{id}.toml"), &format!("at = {at}\nkind = \"wish\"\ntext = \"{text}\"\n"));
    s.is_saved_as_it_is();
}

#[track_caller]
fn kept(said: &str) -> String {
    let id = said.strip_prefix("reported ").and_then(|rest| rest.split_once(": "));
    id.unwrap_or_else(|| panic!("no report: {said}")).0.to_owned()
}

#[track_caller]
pub fn asked_for() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.committed_store();
    s.write(HALL, &fm("Shelves for the hall", "project", "active", &[], ""));
    s.pinax(&["reindex"]).ok();
    s.is_saved_as_it_is();
    s.wants_reports(Some(true));
    s
}

#[track_caller]
pub fn three(s: &Sandbox) -> [String; 3] {
    let around = ["around", AROUND, "--used", "pinax find", "--instead", "grep over log.md.", "--page", "hall"];
    let fault = reported(s, "2026-12-07T09:40:00Z", &["fault", FAULT, "--used", "pinax meet --list"]);
    let wish = reported(s, "2026-12-08T16:05:00Z", &["wish", WISH]);
    [reported(s, "2026-12-09T11:20:00Z", &around), wish, fault]
}
