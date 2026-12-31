use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use pinax_kernel::relpath::RelPath;
use serde::Deserialize;

use crate::manual;
use crate::ports::PersonHome;
use crate::setup::{Act, Connection, Part, Question, Said};
use crate::updates::{OfSetup, Renewed, Wants, renewed};

static SHIPPED: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../../skills");

const GEMINI: RelPath = RelPath::from_static(".gemini");

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Agent {
    ClaudeCode,
    Antigravity,
}

impl Agent {
    pub const ALL: [Agent; 2] = [Agent::ClaudeCode, Agent::Antigravity];

    pub fn id(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "claude-code",
            Agent::Antigravity => "antigravity",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "Claude Code",
            Agent::Antigravity => "Antigravity",
        }
    }

    fn is_wanted(self, home: &dyn PersonHome) -> bool {
        match self {
            Agent::ClaudeCode => true,
            Agent::Antigravity => home.holds(&GEMINI),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Marks {
    pub(crate) setup: String,
    pub(crate) home_manager: String,
}

#[derive(Deserialize)]
struct Layout {
    folder: String,
    skill: String,
    manifest: String,
    hook: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Declared {
    installed_by: Marks,
    agents: BTreeMap<String, Layout>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    installed_by: Option<String>,
    #[serde(default)]
    files: Vec<String>,
}

static DECLARED: LazyLock<Declared> =
    LazyLock::new(|| serde_json::from_str(shipped("agents.json")).expect("what is declared of each agent's folder"));

pub(crate) fn marks() -> &'static Marks {
    &DECLARED.installed_by
}

pub(crate) fn shipped(path: &str) -> &'static str {
    let file = SHIPPED.get_file(path).and_then(|file| file.contents_utf8());
    file.unwrap_or_else(|| unreachable!("skills/ holds {path}"))
}

fn filled(text: &str, pinax: &str) -> String {
    let command = shlex::try_quote(pinax).unwrap_or_else(|_| unreachable!("a path holds no NUL"));
    let escaped = serde_json::Value::from(command.as_ref()).to_string();
    text.replace("{{version}}", env!("CARGO_PKG_VERSION"))
        .replace("{{installed_by}}", &DECLARED.installed_by.setup)
        .replace("{{pinax}}", &escaped[1..escaped.len() - 1])
}

fn joined(folder: &RelPath, file: &str) -> RelPath {
    RelPath::new(&format!("{folder}/{file}")).unwrap_or_else(|_| unreachable!("{file} is in {folder}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    pub agent: Agent,
    pub path: RelPath,
    manifest: (RelPath, Vec<u8>),
    files: Vec<(RelPath, Vec<u8>)>,
}

impl Folder {
    pub fn of(agent: Agent, pinax: &str) -> Folder {
        let layout = &DECLARED.agents[agent.id()];
        let path = RelPath::new(&layout.folder).unwrap_or_else(|_| unreachable!("a folder of the home"));
        let text = |file: &str| filled(shipped(&format!("{}/{file}", agent.id())), pinax);
        let skill = |file: &str, bytes: &[u8]| (joined(&path, &format!("{}{file}", layout.skill)), bytes.to_vec());
        let templates = manual::shipped().map(|(file, bytes)| skill(&format!("templates/{file}"), bytes));
        let hook = (joined(&path, &layout.hook), text(&layout.hook).into_bytes());
        let files = [hook, skill("SKILL.md", shipped("pinax/SKILL.md").as_bytes())];
        let files: Vec<_> = files.into_iter().chain(templates).collect();
        let listed: Vec<&str> = files.iter().map(|(file, _)| &file.as_str()[path.as_str().len() + 1..]).collect();
        let manifest = text(&layout.manifest).replace("\"{{files}}\"", &serde_json::Value::from(listed).to_string());
        Folder { agent, manifest: (joined(&path, &layout.manifest), manifest.into_bytes()), files, path }
    }

    fn all(&self) -> impl DoubleEndedIterator<Item = &(RelPath, Vec<u8>)> {
        std::iter::once(&self.manifest).chain(&self.files)
    }

    fn held(&self, home: &dyn PersonHome) -> Result<Option<Manifest>, String> {
        Ok(home.read(&self.manifest.0)?.and_then(|held| serde_json::from_slice(&held).ok()))
    }

    fn dropped(&self, home: &dyn PersonHome) -> Result<Vec<RelPath>, String> {
        let listed = self.held(home)?.map_or_else(Vec::new, |held| held.files);
        let listed = listed.iter().filter_map(|file| RelPath::new(&format!("{}/{file}", self.path)).ok());
        Ok(listed.filter(|file| self.all().all(|(path, _)| path != file)).collect())
    }

    pub fn stand(&self, home: &dyn PersonHome) -> Stand {
        if home.is_free(&self.path) {
            return Stand::Free;
        }
        let marked = match self.held(home) {
            Ok(held) => held.and_then(|held| held.installed_by),
            Err(why) => return Stand::Another(why),
        };
        let marks = &DECLARED.installed_by;
        match marked {
            Some(mark) if mark == marks.setup => {
                let is_as_written =
                    |(path, bytes): &(RelPath, Vec<u8>)| home.read(path).is_ok_and(|held| held.as_ref() == Some(bytes));
                if self.all().all(is_as_written) { Stand::Current } else { Stand::Older }
            }
            Some(mark) if mark == marks.home_manager => Stand::HomeManager,
            _ => Stand::Another("pinax setup did not write it".to_owned()),
        }
    }

    fn write(&self, home: &dyn PersonHome) -> Result<(), String> {
        self.take_away(&self.dropped(home)?, home)?;
        self.all().try_for_each(|(path, bytes)| home.write(path, bytes))
    }

    fn remove(&self, home: &dyn PersonHome) -> Result<(), String> {
        let mut files = self.dropped(home)?;
        files.extend(self.all().rev().map(|(path, _)| path.clone()));
        self.take_away(&files, home)
    }

    fn take_away(&self, files: &[RelPath], home: &dyn PersonHome) -> Result<(), String> {
        files.iter().try_for_each(|file| home.remove(file))?;
        let inside: BTreeSet<RelPath> = files.iter().flat_map(|file| self.folders_to(file)).collect();
        inside.iter().rev().try_for_each(|folder| home.remove_empty(folder))
    }

    fn folders_to(&self, file: &RelPath) -> Vec<RelPath> {
        let above = Path::new(file.as_str()).ancestors().skip(1);
        let inside = above.take_while(|folder| folder.starts_with(self.path.as_str()));
        inside.filter_map(|folder| RelPath::new(folder.to_str()?).ok()).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stand {
    Free,
    Current,
    Older,
    HomeManager,
    Another(String),
}

impl Stand {
    fn connection(&self) -> Connection {
        match self {
            Stand::Free | Stand::Older => Connection::Offered,
            Stand::Current => Connection::Connected,
            Stand::HomeManager => Connection::ByHomeManager,
            Stand::Another(_) => Connection::Left,
        }
    }
}

pub struct Plan<'h> {
    act: Act,
    home: &'h dyn PersonHome,
    folders: Vec<(Folder, Stand)>,
}

impl<'h> Plan<'h> {
    pub fn new(act: Act, home: &'h dyn PersonHome, pinax: &str) -> Plan<'h> {
        let folders = Agent::ALL.into_iter().filter(|agent| agent.is_wanted(home));
        let folders = folders.map(|agent| Folder::of(agent, pinax)).map(|folder| {
            let stand = folder.stand(home);
            (folder, stand)
        });
        Plan { act, home, folders: folders.collect() }
    }

    fn line(&self, folder: &Folder, what: &str) -> String {
        format!("{}: {} — {what}", folder.agent.name(), self.home.shown(&folder.path).display())
    }

    fn changes(&self) -> impl Iterator<Item = &(Folder, Stand)> {
        self.folders.iter().filter(|(_, stand)| match self.act {
            Act::Write => stand.connection() == Connection::Offered,
            Act::Remove => matches!(stand, Stand::Current | Stand::Older),
        })
    }

    pub fn connections(&self) -> Vec<(Agent, Connection)> {
        self.folders.iter().map(|(folder, stand)| (folder.agent, stand.connection())).collect()
    }

    pub fn renews(&self, wants: &Wants<'_>) -> Vec<(Renewed, Said)> {
        let renews = |(folder, stand): &(Folder, Stand)| {
            let done = match stand {
                _ if !wants.takes(folder.agent.into()) => return None,
                Stand::Current => (Ok(()), "nothing to change"),
                Stand::Older => (folder.write(self.home), "brought up to date"),
                Stand::Free | Stand::HomeManager | Stand::Another(_) => return None,
            };
            Some(renewed(folder.agent.into(), done, |what| self.line(folder, what)))
        };
        self.folders.iter().filter_map(renews).collect()
    }

    pub fn there(&self) -> impl Iterator<Item = OfSetup> {
        let is_ours = |(_, stand): &&(Folder, Stand)| matches!(stand, Stand::Current | Stand::Older);
        self.folders.iter().filter(is_ours).map(|(folder, _)| folder.agent.into())
    }

    pub fn connects(&self) -> Vec<(Agent, Connection)> {
        let connects = |(folder, stand): &(Folder, Stand)| {
            let became = match stand.connection() {
                Connection::Offered => {
                    folder.write(self.home).map_or_else(Connection::Failed, |()| Connection::Connected)
                }
                stands => stands,
            };
            (folder.agent, became)
        };
        self.folders.iter().map(connects).collect()
    }
}

impl Part for Plan<'_> {
    fn stands(&self) -> Vec<Said> {
        let mut said = Vec::new();
        for (folder, stand) in &self.folders {
            match (self.act, stand) {
                (Act::Write, Stand::Current) => said.push(Said::Out(self.line(folder, "nothing to change"))),
                (_, Stand::HomeManager) => {
                    said.push(Said::LeftOut(self.line(folder, "left as it is: Home Manager wrote it")));
                }
                (Act::Write, Stand::Another(why)) => {
                    let what = format!("left as it is: {why}. To have pinax setup write it, take it away first");
                    said.push(Said::LeftOut(self.line(folder, &what)));
                }
                (Act::Remove, Stand::Another(why)) => {
                    said.push(Said::LeftOut(self.line(folder, &format!("left as it is: {why}"))));
                }
                _ => {}
            }
        }
        said
    }

    fn proposed(&self) -> Vec<String> {
        let what = |stand: &Stand| match (self.act, stand) {
            (Act::Remove, _) => "would be taken away",
            (Act::Write, Stand::Older) => "of another Pinax, would be brought up to date",
            (Act::Write, _) => "would be written: the skill, and the hook that tells a session of your store",
        };
        self.changes().map(|(folder, stand)| self.line(folder, what(stand))).collect()
    }

    fn is_home_manager_s(&self) -> bool {
        self.folders.iter().any(|(_, stand)| *stand == Stand::HomeManager)
    }

    fn question(&self) -> Question {
        match self.act {
            Act::Write => Question::WriteTheAgents,
            Act::Remove => Question::TakeTheAgents,
        }
    }

    fn refused(&self) -> &'static str {
        self.act.refused()
    }

    fn carry_out(&self) -> Vec<Said> {
        let done = |(folder, stand): &(Folder, Stand)| {
            let done = match self.act {
                Act::Write => folder.write(self.home),
                Act::Remove => folder.remove(self.home),
            };
            let what = match (self.act, stand) {
                (Act::Write, Stand::Older) => "brought up to date",
                (Act::Write, _) => "written",
                (Act::Remove, _) if self.home.holds(&folder.path) => {
                    "taken away, but for what pinax setup did not write"
                }
                (Act::Remove, _) => "taken away",
            };
            match done {
                Ok(()) => Said::Out(self.line(folder, what)),
                Err(why) => Said::LeftOut(self.line(folder, &format!("left out: {why}"))),
            }
        };
        self.changes().map(done).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::memory::MemoryHome;

    fn text(folder: &Folder, end: &str) -> String {
        let (_, bytes) = folder.all().find(|(path, _)| path.as_str().ends_with(end)).unwrap_or_else(|| panic!("{end}"));
        String::from_utf8(bytes.clone()).expect("text")
    }

    #[test]
    fn a_hook_runs_pinax_by_a_path_a_shell_reads_whole_in_a_file_that_is_json() {
        for agent in Agent::ALL {
            for pinax in ["/opt/pinax", "/home/a b/it's/\"pinax\""] {
                let folder = Folder::of(agent, pinax);
                let hooks: serde_json::Value = serde_json::from_str(&text(&folder, "hooks.json")).expect("JSON");
                let at = ["/hooks/SessionStart/0/hooks/0/command", "/pinax-health/SessionStart/0/command"];
                let command =
                    at.iter().find_map(|at| hooks.pointer(at)).and_then(|one| one.as_str()).expect("a command");
                assert_eq!(shlex::split(command).expect("words"), [pinax, "session-start", agent.id()]);
            }
        }
    }

    #[test]
    fn nothing_is_left_to_fill_in_what_pinax_writes_of_its_own() {
        for agent in Agent::ALL {
            let folder = Folder::of(agent, "/opt/pinax");
            for file in ["plugin.json", "hooks.json"] {
                assert!(!text(&folder, file).contains("{{"), "{agent:?} {file}");
            }
        }
    }

    fn marked(folder: &Folder, manifest: &str) -> MemoryHome {
        let home = MemoryHome::default();
        home.write(&folder.manifest.0, manifest.as_bytes()).expect("written");
        home
    }

    #[test]
    fn a_folder_is_known_by_what_its_manifest_says_of_who_wrote_it() {
        let folder = Folder::of(Agent::ClaudeCode, "/opt/pinax");
        let home = MemoryHome::default();
        assert_eq!(folder.stand(&home), Stand::Free);
        folder.write(&home).expect("written");
        assert_eq!(folder.stand(&home), Stand::Current);
        assert_eq!(Folder::of(Agent::ClaudeCode, "/opt/newer/pinax").stand(&home), Stand::Older);
        assert_eq!(folder.stand(&marked(&folder, r#"{"installedBy": "pinax setup"}"#)), Stand::Older);
        assert_eq!(folder.stand(&marked(&folder, r#"{"installedBy": "Home Manager"}"#)), Stand::HomeManager);
        for other in ["{}", "no JSON", r#"{"installedBy": "another"}"#] {
            assert!(matches!(folder.stand(&marked(&folder, other)), Stand::Another(_)), "{other}");
        }
    }

    #[test]
    fn a_listed_file_this_pinax_has_not_is_taken_away_and_none_outside_the_folder_or_not_listed() {
        let folder = Folder::of(Agent::ClaudeCode, "/opt/pinax");
        let listed = r#"{"installedBy": "pinax setup", "files": ["old.md", "../another/SKILL.md", "SKILL.md"]}"#;
        let home = marked(&folder, listed);
        let own = [joined(&folder.path, "mine.md"), RelPath::from_static(".claude/skills/another/SKILL.md")];
        for path in own.iter().chain([&joined(&folder.path, "old.md")]) {
            home.write(path, b"held").expect("written");
        }
        folder.write(&home).expect("brought up to date");
        assert_eq!(folder.stand(&home), Stand::Current);
        assert!(!home.holds(&joined(&folder.path, "old.md")) && own.iter().all(|path| home.holds(path)));
        folder.remove(&home).expect("taken away");
        assert_eq!(home.0.borrow().keys().cloned().collect::<BTreeSet<_>>(), BTreeSet::from(own));
    }
}
