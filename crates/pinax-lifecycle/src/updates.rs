use std::path::{Path, PathBuf};
use std::sync::Arc;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::newest::released;
use crate::ports::{Looks, PersonHome, Updater};
use crate::setup::Said;
use crate::uninstall::{PROGRAM, RECEIPT, receipt};

// D-108
pub const TAKES_A_SUM: &str = "sha256sum";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OfSetup {
    App,
    ClaudeCode,
    Antigravity,
    Reminders,
}

impl From<Agent> for OfSetup {
    fn from(agent: Agent) -> OfSetup {
        match agent {
            Agent::ClaudeCode => OfSetup::ClaudeCode,
            Agent::Antigravity => OfSetup::Antigravity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Renewed {
    pub part: OfSetup,
    pub why_not: Option<String>,
}

pub enum Wants<'w> {
    All,
    WhatIsLeftOf(&'w Updated),
}

impl Wants<'_> {
    pub(crate) fn takes(&self, part: OfSetup) -> bool {
        match self {
            Wants::All => true,
            Wants::WhatIsLeftOf(updated) => updated.is_left(part),
        }
    }

    pub(crate) fn is_again(&self) -> bool {
        matches!(self, Wants::WhatIsLeftOf(_))
    }
}

pub(crate) fn renewed(
    part: OfSetup,
    (done, what): (Result<(), String>, &str),
    line: impl Fn(&str) -> String,
) -> (Renewed, Said) {
    match done {
        Ok(()) => (Renewed { part, why_not: None }, Said::Out(line(what))),
        Err(why) => {
            let said = Said::LeftOut(line(&format!("left out: {why}")));
            (Renewed { part, why_not: Some(why) }, said)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Updated {
    pub from: Version,
    pub to: Version,
    pub parts: Vec<Renewed>,
}

impl Updated {
    pub fn new(from: Version, to: Version, mut parts: Vec<Renewed>) -> Updated {
        parts.sort_by_key(|one| one.part);
        Updated { from, to, parts }
    }

    pub fn is_left(&self, part: OfSetup) -> bool {
        self.parts.iter().any(|one| one.part == part && one.why_not.is_some())
    }

    pub fn is_whole(&self) -> bool {
        self.parts.iter().all(|one| one.why_not.is_none())
    }

    fn is_left_with(parts: &[OfSetup], (from, to): (&Version, &Version), why: &str) -> Updated {
        let left = |part: &OfSetup| Renewed { part: *part, why_not: Some(why.to_owned()) };
        Updated::new(from.clone(), to.clone(), parts.iter().map(left).collect())
    }

    fn takes(&mut self, again: &[Renewed]) {
        self.parts.retain_mut(|one| match again.iter().find(|now| now.part == one.part) {
            Some(now) => {
                one.clone_from(now);
                true
            }
            None => one.why_not.is_none(),
        });
    }
}

pub fn notes(looks: &dyn Looks, updated: &Updated) -> Result<(), String> {
    looks.update(&mut |looked| looked.updated.replace(updated.clone()).as_ref() != Some(updated))
}

pub fn taken(looks: &dyn Looks, running: &Version) -> Option<Updated> {
    looks.read().updated?;
    let mut taken = None;
    let _ = looks.update(&mut |looked| {
        taken = looked.updated.take();
        taken.is_some()
    });
    taken.filter(|updated| updated.to == *running)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotPut {
    NoAnswer,
    NotWhole,
    DoesNotStart(String),
    Stopped(String),
}

pub fn install_script(version: &Version) -> String {
    released(&format!("download/v{version}/pinax-cli-installer.sh"))
}

fn puts(updater: &dyn Updater, config: &dyn PersonHome, folder: &Path, version: &Version) -> Result<(), NotPut> {
    let held = || config.read(&RECEIPT).ok().flatten();
    let noted = held();
    let is_there = || receipt(config).is_some_and(|receipt| receipt.version == version.to_string());
    let put = updater.puts(version, folder, &is_there);
    if let Some(noted) = noted.filter(|noted| put.is_err() && held().as_ref() != Some(noted)) {
        let _ = config.write(&RECEIPT, &noted);
    }
    put
}

const CUT_SHORT: &str = "the update ended before it came to it";

// D-108
pub struct Work {
    pub folder: PathBuf,
    pub from: Version,
    pub to: Version,
    pub parts: Vec<OfSetup>,
}

impl Work {
    pub fn is_done(&self, by: &dyn Updater, config: &dyn PersonHome, looks: &dyn Looks) -> Result<PathBuf, NotPut> {
        let Work { folder, from, to, parts } = self;
        puts(by, config, folder, to)?;
        let left = |why: &str| notes(looks, &Updated::is_left_with(parts, (from, to), why));
        let _ = left(CUT_SHORT);
        let program = folder.join(PROGRAM.as_str());
        if let Err(why) = by.brings_along(&program, from) {
            let _ = left(&why);
        }
        Ok(program)
    }
}

pub type By = Arc<dyn Updater + Send + Sync>;

pub enum Stands {
    AsItWas,
    Busy(By),
    Failed(Version, NotPut),
    Placed { program: PathBuf, next: Option<String> },
}

struct Brought {
    updated: Updated,
    is_tried_again: bool,
}

// D-108
pub struct Updating {
    stands: Stands,
    brought: Option<Brought>,
    turns: u64,
    shown: u64,
}

impl Updating {
    pub const fn none() -> Updating {
        Updating { stands: Stands::AsItWas, brought: None, turns: 0, shown: 0 }
    }

    pub fn begins(&mut self, updated: Option<Updated>) {
        self.brought = updated.map(|updated| Brought { updated, is_tried_again: false });
    }

    pub fn stands(&self) -> &Stands {
        &self.stands
    }

    pub fn is_put(&self) -> Option<bool> {
        match self.stands {
            Stands::Busy(_) => None,
            Stands::Placed { .. } => Some(true),
            Stands::AsItWas | Stands::Failed(..) => Some(false),
        }
    }

    pub fn is_under_way(&self) -> bool {
        self.is_put() != Some(false)
    }

    pub fn starts(&mut self, by: By) -> bool {
        let starts = !self.is_under_way();
        if starts {
            self.turns_to(Stands::Busy(by));
        }
        starts
    }

    pub fn ends(&mut self, version: Version, done: Result<PathBuf, NotPut>) {
        self.turns_to(match done {
            Ok(program) => Stands::Placed { program, next: None },
            Err(why) => Stands::Failed(version, why),
        });
    }

    fn turns_to(&mut self, stands: Stands) {
        self.stands = stands;
        self.turns += 1;
    }

    pub fn is_shown_anew(&mut self) -> bool {
        std::mem::replace(&mut self.shown, self.turns) != self.turns
    }

    pub fn is_in_place(&self) -> bool {
        matches!(self.stands, Stands::Placed { next: None, .. })
    }

    pub fn gives_way(&mut self, key: String) {
        if let Stands::Placed { next: next @ None, .. } = &mut self.stands {
            *next = Some(key);
        }
    }

    pub fn next(&self) -> Option<(&Path, &str)> {
        match &self.stands {
            Stands::Placed { program, next: Some(key) } => Some((program, key)),
            _ => None,
        }
    }

    pub fn updated(&self) -> Option<&Updated> {
        self.brought.as_ref().map(|brought| &brought.updated)
    }

    pub fn tries_again(&mut self) -> Option<Updated> {
        let brought = self.brought.as_mut().filter(|brought| !brought.updated.is_whole() && !brought.is_tried_again)?;
        brought.is_tried_again = true;
        Some(brought.updated.clone())
    }

    pub fn tried(&mut self, again: &[Renewed]) {
        if let Some(brought) = &mut self.brought {
            brought.updated.takes(again);
            brought.is_tried_again = false;
            self.turns += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::newest::Looked;
    use crate::ports::memory::MemoryHome;

    struct Script {
        notes: &'static str,
        ends: Result<(), NotPut>,
        brings: Result<(), String>,
    }

    struct Runs<'h>(&'h MemoryHome, Script);

    impl Updater for Runs<'_> {
        fn puts(&self, _: &Version, into: &Path, is_there: &dyn Fn() -> bool) -> Result<(), NotPut> {
            let noted = format!(r#"{{"install_prefix":"{}","version":"{}"}}"#, into.display(), self.1.notes);
            self.0.write(&RECEIPT, noted.as_bytes()).expect("noted down");
            self.1.ends.clone()?;
            if is_there() { Ok(()) } else { Err(NotPut::NotWhole) }
        }

        fn brings_along(&self, _: &Path, _: &Version) -> Result<(), String> {
            self.1.brings.clone()
        }

        fn stops(&self) {}

        fn gives_way(&self, _: &Path, _: &[std::ffi::OsString], _: &str) -> String {
            String::new()
        }
    }

    #[derive(Default)]
    struct Kept(Mutex<Looked>);

    impl Looks for Kept {
        fn path(&self) -> PathBuf {
            PathBuf::new()
        }

        fn is_there(&self) -> bool {
            true
        }

        fn forget(&self) -> Result<(), String> {
            unreachable!("nothing is forgotten")
        }

        fn read(&self) -> Looked {
            self.0.lock().expect("unshared").clone()
        }

        fn update(&self, change: &mut dyn FnMut(&mut Looked) -> bool) -> Result<(), String> {
            change(&mut self.0.lock().expect("unshared"));
            Ok(())
        }
    }

    const FOLDER: &str = "/home/mara/tools";

    fn work() -> Work {
        let (from, to) = (Version::new(0, 7, 0), Version::new(0, 8, 0));
        Work { folder: PathBuf::from(FOLDER), from, to, parts: vec![OfSetup::Reminders, OfSetup::App] }
    }

    #[test]
    fn what_the_script_noted_down_is_as_it_was_unless_the_release_is_there() {
        let before = br#"{"install_prefix":"/home/mara/tools","version":"0.7.0"}"#;
        let full = || NotPut::Stopped("full".to_owned());
        for (notes, ends, done) in [
            ("0.8.0", Ok(()), Ok(PathBuf::from("/home/mara/tools/pinax"))),
            ("0.7.0", Ok(()), Err(NotPut::NotWhole)),
            ("0.8.0", Err(full()), Err(full())),
        ] {
            let (home, looks) = (MemoryHome::default(), Kept::default());
            home.write(&RECEIPT, before).expect("noted down");
            let is_put = done.is_ok();
            let script = Script { notes, ends, brings: Ok(()) };
            assert_eq!(work().is_done(&Runs(&home, script), &home, &looks), done);
            assert_eq!(home.read(&RECEIPT).expect("read").as_deref() != Some(&before[..]), is_put, "{notes}");
            assert_eq!(looks.read().updated.is_some(), is_put, "{notes}");
        }
    }

    #[test]
    fn a_newer_one_that_does_not_say_what_it_brought_along_has_left_all_that_was_there() {
        for (brings, why) in [(Ok(()), CUT_SHORT), (Err("killed by a signal".to_owned()), "killed by a signal")] {
            let (home, looks) = (MemoryHome::default(), Kept::default());
            let script = Script { notes: "0.8.0", ends: Ok(()), brings };
            work().is_done(&Runs(&home, script), &home, &looks).expect("in place");
            let updated = taken(&looks, &Version::new(0, 8, 0)).expect("noted");
            let left: Vec<_> = updated.parts.iter().map(|one| (one.part, one.why_not.as_deref())).collect();
            assert_eq!(left, [(OfSetup::App, Some(why)), (OfSetup::Reminders, Some(why))]);
            assert_eq!(taken(&looks, &Version::new(0, 8, 0)), None, "once");
        }
    }

    #[test]
    fn one_update_is_under_way_at_a_time_and_its_next_run_is_given_one_key() {
        let mut updating = Updating::none();
        let by = || -> By { Arc::new(Nothing) };
        updating.gives_way("early".to_owned());
        assert!(updating.next().is_none() && !updating.is_shown_anew());
        assert!(updating.starts(by()) && !updating.starts(by()));
        assert_eq!((updating.is_put(), updating.is_shown_anew(), updating.is_shown_anew()), (None, true, false));
        updating.ends(Version::new(0, 8, 0), Err(NotPut::NoAnswer));
        assert!(updating.is_put() == Some(false) && !updating.is_in_place() && updating.starts(by()));
        updating.ends(Version::new(0, 8, 0), Ok(PathBuf::from("/pinax")));
        assert!(updating.is_put() == Some(true) && updating.is_in_place() && !updating.starts(by()));
        updating.gives_way("first".to_owned());
        updating.gives_way("second".to_owned());
        assert_eq!(updating.next(), Some((Path::new("/pinax"), "first")));
        assert!(!updating.is_in_place());
    }

    struct Nothing;

    impl Updater for Nothing {
        fn puts(&self, _: &Version, _: &Path, _: &dyn Fn() -> bool) -> Result<(), NotPut> {
            unreachable!("nothing is put")
        }

        fn brings_along(&self, _: &Path, _: &Version) -> Result<(), String> {
            unreachable!("nothing is brought along")
        }

        fn stops(&self) {}

        fn gives_way(&self, _: &Path, _: &[std::ffi::OsString], _: &str) -> String {
            unreachable!("nothing is started")
        }
    }

    #[test]
    fn what_is_tried_again_takes_the_place_of_what_was_left_and_what_is_there_no_more_is_not_told() {
        let one = |part, why: Option<&str>| Renewed { part, why_not: why.map(str::to_owned) };
        let left = Some("no answer");
        let parts = vec![one(OfSetup::Reminders, left), one(OfSetup::Antigravity, left), one(OfSetup::App, None)];
        let mut updating = Updating::none();
        assert_eq!(updating.tries_again(), None);
        updating.begins(Some(Updated::new(Version::new(0, 7, 0), Version::new(0, 8, 0), parts)));
        let updated = updating.tries_again().expect("something was left");
        assert_eq!(updated.parts[0].part, OfSetup::App, "in the order they are told");
        assert!(updated.is_left(OfSetup::Reminders) && !updated.is_left(OfSetup::App));
        assert_eq!(updating.tries_again(), None, "while it is tried");
        updating.tried(&[one(OfSetup::Reminders, None)]);
        let updated = updating.updated().expect("told");
        assert!(updated.is_whole() && updated.parts.len() == 2, "{updated:?}");
        assert_eq!(updating.tries_again(), None, "nothing is left");
    }
}
