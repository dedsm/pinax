use std::cmp::Reverse;
use std::fs;
use std::path::Path;

use crate::store::{SYNCED, VERSION};
use crate::{Sandbox, SetUp, checkout};

pub const NEWS: &str = "New in Pinax since the last sync:\n";

const FOLDER: &str = "changelog.d";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    pub does: String,
    pub with_nix: Option<bool>,
    pub says: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub name: String,
    pub release: Option<String>,
    pub line: String,
    pub ways: Vec<Way>,
}

impl Note {
    pub fn is_of(&self, kinds: &[&str]) -> bool {
        self.name.split('.').nth(1).is_some_and(|kind| kinds.contains(&kind))
    }

    pub fn is_of_the_running_version(&self) -> bool {
        self.release.as_deref().is_none_or(|release| release == VERSION)
    }

    pub fn way(&self) -> Option<String> {
        self.ways.iter().find(|way| way.with_nix != Some(true)).map(|way| format!("{}: {}", way.does, way.says))
    }

    fn told(&self) -> String {
        let way = self.way().map(|way| format!("  {way}\n")).unwrap_or_default();
        format!("- {}\n{way}", self.line)
    }

    fn newest_first(&self) -> impl Ord + use<> {
        let release = self.release.as_deref().map(numbers);
        let story = self.name.split('.').next().and_then(|story| story.strip_prefix("ST"));
        let story: u64 = story.and_then(|story| story.parse().ok()).set_up("a note is named by its story");
        (Reverse((release.is_none(), release, story)), !self.is_of(&["new"]), self.name.clone())
    }
}

pub fn numbers(release: &str) -> Vec<u64> {
    release.split('.').map(|part| part.parse().set_up("a release's folder")).collect()
}

fn way(line: &str) -> Way {
    let (label, says) = line.split_once(": ").set_up("a note's second line says how to get it");
    let (does, with_nix) = match label.split_once(" with") {
        Some((does, whom)) => (does, Some(whom == " Nix")),
        None => (label, None),
    };
    Way { does: does.to_owned(), with_nix, says: says.to_owned() }
}

fn notes_in(folder: &Path, release: Option<&str>) -> Vec<Note> {
    let mut notes = Vec::new();
    for entry in fs::read_dir(folder).set_up("the folder of the notes") {
        let path = entry.set_up("a note").path();
        let name = path.file_name().set_up("a name").to_string_lossy().into_owned();
        if path.is_dir() {
            notes.extend(notes_in(&path, Some(&name)));
        } else if name.starts_with("ST") {
            let text = fs::read_to_string(&path).set_up("a note's text");
            let (line, ways) = text.trim_end().split_once('\n').unwrap_or((text.trim_end(), ""));
            let ways = ways.lines().map(way).collect();
            notes.push(Note { name, release: release.map(str::to_owned), line: line.to_owned(), ways });
        }
    }
    notes
}

pub fn every_note() -> Vec<Note> {
    notes_in(&checkout().join(FOLDER), None)
}

pub fn news() -> Vec<Note> {
    let mut notes = every_note();
    notes.retain(|note| note.is_of(&["new", "changed"]));
    notes.sort_by_cached_key(Note::newest_first);
    notes
}

pub fn news_told<'n>(notes: impl IntoIterator<Item = &'n Note>) -> String {
    let told: String = notes.into_iter().map(Note::told).collect();
    if told.is_empty() { told } else { format!("{NEWS}{told}") }
}

impl Sandbox {
    #[track_caller]
    pub fn was_told<'n>(&self, notes: impl IntoIterator<Item = &'n Note>) {
        let names: Vec<String> = notes.into_iter().map(|note| format!("{:?}", note.name)).collect();
        let record = self.read(SYNCED);
        let which = record.split("told = ").next().set_up("which Pinax it was");
        self.write(SYNCED, &format!("{which}told = [{}]\n", names.join(", ")));
    }

    #[track_caller]
    pub fn told_by_name(&self) -> Vec<String> {
        let record = self.read(SYNCED);
        let (_, told) = record.split_once("told = [").unwrap_or_else(|| panic!("which notes were told: {record}"));
        told.split('"').skip(1).step_by(2).map(str::to_owned).collect()
    }
}
