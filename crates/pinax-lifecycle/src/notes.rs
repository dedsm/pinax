use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use pinax_kernel::store::StoreFiles;
use regex::Regex;
use semver::Version;

use crate::version::{Build, told_by_that_synced};

static KEPT: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../../changelog.d");

const HEADING: &str = "New in Pinax since the last sync:\n";

static NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A(?:(?<release>.+)/)?(?<name>ST(?<story>[0-9]+)\.(?<kind>[a-z]+)(?:\.[0-9]+)?\.md)\z")
        .expect("a note's name is a valid regex")
});

static WAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A(?<does>Get it|Try it)(?: (?<whom>with|without) Nix)?: (?<says>\S.*)\z")
        .expect("how to get a thing is a valid regex")
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    New,
    Changed,
    Untold,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Installed {
    WithNix,
    ByTheScript { folder: PathBuf },
    ByNeither,
}

pub(crate) fn without_the_ways(item: &str) -> String {
    let lines = item.lines().map(str::trim).filter(|line| !line.is_empty() && Way::parse(line).is_none());
    lines.collect::<Vec<_>>().join(" ")
}

impl Installed {
    fn is_with_nix(&self) -> bool {
        *self == Installed::WithNix
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Way {
    does: String,
    is_with_nix: Option<bool>,
    says: String,
}

impl Way {
    fn parse(line: &str) -> Option<Way> {
        let found = WAY.captures(line)?;
        let is_with_nix = found.name("whom").map(|whom| whom.as_str() == "with");
        Some(Way { does: found["does"].to_owned(), is_with_nix, says: found["says"].to_owned() })
    }

    fn fits(&self, is_with_nix: bool) -> bool {
        self.is_with_nix.is_none_or(|with| with == is_with_nix)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub name: String,
    release: Option<Version>,
    story: u64,
    kind: Kind,
    line: String,
    ways: Vec<Way>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    NoWay,
    NotAWay,
    TwoWays,
    NotARelease,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Fault::NoWay => "a new thing, and no line says how to get or try it (`Get it: …` or `Try it: …`)",
            Fault::NotAWay => {
                "after its first line, a line that does not say how to get or try it (`Get it: …` or `Try it: …`, each \
                 `with Nix` or `without Nix` when it is for one of the two)"
            }
            Fault::TwoWays => "two lines say how to get or try it to the same person",
            Fault::NotARelease => "its folder is not named by the version of a release (`0.6.0`)",
        })
    }
}

impl Note {
    pub fn parse(path: &str, text: &str) -> Result<Option<Note>, Fault> {
        let Some(found) = NAME.captures(path) else { return Ok(None) };
        let release = found.name("release").map(|release| release.as_str().parse()).transpose();
        let release = release.map_err(|_| Fault::NotARelease)?;
        let kind = match &found["kind"] {
            "new" => Kind::New,
            "changed" => Kind::Changed,
            _ => Kind::Untold,
        };
        let mut lines = text.trim_end().lines();
        let line = lines.next().unwrap_or_default().to_owned();
        let ways = lines.map(Way::parse).collect::<Option<Vec<Way>>>().ok_or(Fault::NotAWay)?;
        if ways.is_empty() && kind == Kind::New {
            return Err(Fault::NoWay);
        }
        let is_told_twice = |is_with_nix| ways.iter().filter(|way| way.fits(is_with_nix)).count() > 1;
        if is_told_twice(true) || is_told_twice(false) {
            return Err(Fault::TwoWays);
        }
        Ok(Some(Note {
            name: found["name"].to_owned(),
            release,
            story: found["story"].parse().unwrap_or(u64::MAX),
            kind,
            line,
            ways,
        }))
    }

    pub fn ways(&self) -> impl Iterator<Item = &str> {
        self.ways.iter().map(|way| way.says.as_str())
    }

    fn newest_first(&self) -> impl Ord + '_ {
        (Reverse((self.release.is_none(), &self.release, self.story)), self.kind, &self.name)
    }

    pub fn line(&self) -> &str {
        &self.line
    }

    pub fn way(&self, installed: &Installed) -> Option<String> {
        self.ways.iter().find(|way| way.fits(installed.is_with_nix())).map(|way| format!("{}: {}", way.does, way.says))
    }

    fn told(&self, installed: &Installed) -> String {
        let way = self.way(installed).map(|way| format!("  {way}\n")).unwrap_or_default();
        format!("- {}\n{way}", self.line)
    }
}

fn read<'t>(files: impl Iterator<Item = (&'t str, &'t str)>) -> Vec<Note> {
    let notes = files.filter_map(|(path, text)| Note::parse(path, text).ok().flatten());
    let mut notes: Vec<Note> = notes.filter(|note| note.kind != Kind::Untold).collect();
    notes.sort_by(|a, b| a.newest_first().cmp(&b.newest_first()));
    notes
}

static NOTES: LazyLock<Vec<Note>> = LazyLock::new(|| {
    let files = KEPT.files().chain(KEPT.dirs().flat_map(Dir::files));
    read(files.filter_map(|file| Some((file.path().to_str()?, file.contents_utf8()?))))
});

pub(crate) fn names() -> Vec<String> {
    NOTES.iter().map(|note| note.name.clone()).collect()
}

fn untold_of<'n>(notes: &'n [Note], told: Option<&BTreeSet<String>>, running: &Version) -> Vec<&'n Note> {
    let is_untold = |note: &&Note| match told {
        Some(told) => !told.contains(&note.name),
        None => note.release.as_ref().is_none_or(|release| release == running),
    };
    notes.iter().filter(is_untold).collect()
}

pub fn untold(files: &dyn StoreFiles) -> Vec<&'static Note> {
    untold_of(&NOTES, told_by_that_synced(files).as_ref(), &Build::running().version)
}

pub fn news(untold: &[&Note], installed: &Installed) -> String {
    if untold.is_empty() {
        return String::new();
    }
    untold.iter().fold(HEADING.to_owned(), |text, note| text + &note.told(installed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        text.parse().expect("a version")
    }

    fn names(notes: &[&Note]) -> Vec<String> {
        notes.iter().map(|note| note.name.clone()).collect()
    }

    const HELD: [(&str, &str); 9] = [
        ("README.md", "# Notes\n\nHow one is written.\n"),
        ("0.9.0/ST9.new.md", "Nine.\nTry it: `a`.\n"),
        ("0.10.0/ST10.changed.md", "Ten.\n"),
        ("0.10.0/ST8.new.md", "Eight.\nGet it: b.\n"),
        ("ST100.changed.md", "A hundred, changed.\n"),
        ("ST100.new.2.md", "A hundred, new.\nGet it with Nix: c.\nTry it without Nix: d.\n"),
        ("ST99.fixed.md", "Ninety-nine.\n"),
        ("ST98.internal.md", "Ninety-eight.\n"),
        ("ST97.removed.md", "Ninety-seven.\n"),
    ];

    #[test]
    fn the_notes_are_the_new_and_the_changed_those_of_no_release_first_then_by_release_and_story() {
        let notes = read(HELD.into_iter());
        assert_eq!(
            names(&notes.iter().collect::<Vec<_>>()),
            ["ST100.new.2.md", "ST100.changed.md", "ST10.changed.md", "ST8.new.md", "ST9.new.md"]
        );
    }

    #[test]
    fn a_note_told_before_its_release_is_not_told_again_and_with_no_record_the_running_release_alone_is() {
        let notes = read(HELD.into_iter());
        let told: BTreeSet<String> = ["ST8.new.md", "ST100.changed.md"].map(str::to_owned).into();
        let running = version("0.10.0");
        assert_eq!(
            names(&untold_of(&notes, Some(&told), &running)),
            ["ST100.new.2.md", "ST10.changed.md", "ST9.new.md"]
        );
        assert_eq!(
            names(&untold_of(&notes, None, &running)),
            ["ST100.new.2.md", "ST100.changed.md", "ST10.changed.md", "ST8.new.md"]
        );
        assert!(untold_of(&notes, Some(&BTreeSet::new()), &running).len() == notes.len());
    }

    #[test]
    fn each_is_told_the_way_that_fits_how_pinax_was_installed() {
        let notes = read(HELD.into_iter());
        let first: Vec<&Note> = notes.iter().take(2).collect();
        let told = |way: &str| format!("{HEADING}- A hundred, new.\n  {way}\n- A hundred, changed.\n");
        assert_eq!(news(&first, &Installed::WithNix), told("Get it: c."));
        assert_eq!(news(&first, &Installed::ByNeither), told("Try it: d."));
        assert_eq!(news(&[], &Installed::WithNix), "");
    }

    #[test]
    fn a_note_is_refused_that_says_no_way_no_known_one_or_two_to_one_person_or_is_in_no_release_s_folder() {
        for (name, text, fault) in [
            ("ST1.new.md", "One.\n", Fault::NoWay),
            ("0.1.0/ST1.new.md", "One.", Fault::NoWay),
            ("ST1.changed.md", "One.\nAnd more.\n", Fault::NotAWay),
            ("ST1.fixed.md", "One.\nGet it: \n", Fault::NotAWay),
            ("ST1.new.md", "One.\nGet it: a.\nTry it: b.\n", Fault::TwoWays),
            ("ST1.new.md", "One.\nGet it: a.\nTry it with Nix: b.\n", Fault::TwoWays),
            ("v0.6.0/ST1.changed.md", "One.\n", Fault::NotARelease),
            ("0.6/ST1.fixed.md", "One.\n", Fault::NotARelease),
            ("0.6.0/more/ST1.changed.md", "One.\n", Fault::NotARelease),
        ] {
            assert_eq!(Note::parse(name, text), Err(fault), "{name}: {text}");
        }
    }

    #[test]
    fn every_note_pinax_holds_is_one_its_check_takes() {
        for file in KEPT.files().chain(KEPT.dirs().flat_map(Dir::files)) {
            let path = file.path().to_str().expect("a path in UTF-8");
            let read = Note::parse(path, file.contents_utf8().expect("text"));
            assert!(read.is_ok(), "{path}: {read:?}");
        }
    }
}
