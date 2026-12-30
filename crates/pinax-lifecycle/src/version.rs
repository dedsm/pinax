use std::cmp::{Ordering, Reverse};
use std::collections::BTreeSet;
use std::fmt;
use std::sync::LazyLock;

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use regex::Regex;
use semver::Version;
use serde::{Deserialize, Serialize};
use toml::value::Datetime;

use crate::{manual, notes};

pub const CLI_VERSION: i64 = 23;

pub const STAMP: RelPath = RelPath::from_static(".pinax-version");

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stamp {
    Below(Reverse<(usize, String)>),
    Number(i128),
    Above((usize, String)),
}

static GRAMMAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A([+-]?)([0-9]+(?:_[0-9]+)*)\z").expect("the stamp's grammar is a valid regex"));

impl Stamp {
    pub fn parse(text: &str) -> Option<Stamp> {
        let found = GRAMMAR.captures(text.trim())?;
        let negative = &found[1] == "-";
        let digits = found[2].replace('_', "");
        Some(match digits.parse::<u64>() {
            Ok(magnitude) if negative => Stamp::Number(-i128::from(magnitude)),
            Ok(magnitude) => Stamp::Number(i128::from(magnitude)),
            Err(_) => {
                let digits = digits.trim_start_matches('0').to_owned();
                let key = (digits.len(), digits);
                if negative { Stamp::Below(Reverse(key)) } else { Stamp::Above(key) }
            }
        })
    }

    pub fn of(v: i64) -> Stamp {
        Stamp::Number(i128::from(v))
    }

    pub fn to_i64(&self) -> Option<i64> {
        match self {
            Stamp::Number(n) => i64::try_from(*n).ok(),
            Stamp::Below(_) | Stamp::Above(_) => None,
        }
    }
}

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stamp::Number(n) => write!(f, "{n}"),
            Stamp::Below(Reverse((_, digits))) => write!(f, "-{digits}"),
            Stamp::Above((_, digits)) => f.write_str(digits),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreVersion {
    Stamped(Stamp),
    Unstamped,
    Locked,
}

pub fn store_version(files: &dyn StoreFiles) -> StoreVersion {
    match files.read_text(&STAMP) {
        Ok(text) => Stamp::parse(&text).map_or(StoreVersion::Unstamped, StoreVersion::Stamped),
        Err(ReadError::Locked) => StoreVersion::Locked,
        Err(ReadError::Missing | ReadError::NotText | ReadError::Unreadable(_)) => StoreVersion::Unstamped,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionReport {
    pub store: StoreVersion,
}

impl VersionReport {
    pub fn read(files: &dyn StoreFiles) -> VersionReport {
        VersionReport { store: store_version(files) }
    }

    pub fn current(&self) -> bool {
        self.store == StoreVersion::Stamped(Stamp::of(CLI_VERSION))
    }
}

impl fmt::Display for StoreVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreVersion::Stamped(v) => write!(f, "v{v}"),
            StoreVersion::Unstamped => f.write_str("unstamped"),
            StoreVersion::Locked => f.write_str("unknown (locked)"),
        }
    }
}

impl fmt::Display for VersionReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cli v{CLI_VERSION}, store {}", self.store)
    }
}

pub const SYNCED: RelPath = RelPath::from_static(".pinax-synced");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Build {
    pub version: Version,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Datetime>,
}

impl Build {
    pub fn running() -> Build {
        Build {
            version: env!("CARGO_PKG_VERSION").parse().expect("a package's version is a version"),
            source: option_env!("PINAX_SOURCE_DATE").map(|date| date.parse().expect("PINAX_SOURCE_DATE is a date")),
        }
    }

    pub fn that_synced(files: &dyn StoreFiles) -> Option<Build> {
        files.read_text(&SYNCED).ok().and_then(|text| toml::from_str(&text).ok())
    }

    pub fn is_newer_than(&self, other: &Build) -> bool {
        match self.version.cmp_precedence(&other.version) {
            Ordering::Equal => matches!((&self.source, &other.source), (Some(ours), Some(theirs)) if ours > theirs),
            order => order.is_gt(),
        }
    }

    pub fn text(&self) -> String {
        toml::to_string(self).expect("a version and a date are TOML")
    }
}

#[derive(Serialize, Deserialize)]
struct Told {
    told: BTreeSet<String>,
}

pub fn told_by_that_synced(files: &dyn StoreFiles) -> Option<BTreeSet<String>> {
    files.read_text(&SYNCED).ok().and_then(|text| toml::from_str::<Told>(&text).ok()).map(|record| record.told)
}

pub fn record() -> String {
    let told = Told { told: notes::names().into_iter().collect() };
    Build::running().text() + &toml::to_string_pretty(&told).expect("names are TOML")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Untold(pub usize);

impl fmt::Display for Untold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} new in Pinax — {}", self.0, SYNC.replace('`', ""))
    }
}

pub const SYNC: &str = "run `pinax sync`";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behind {
    Manual,
    Pinax,
}

impl Behind {
    pub fn remedy(self) -> &'static str {
        match self {
            Behind::Manual => SYNC,
            Behind::Pinax => "bring this machine up to date",
        }
    }
}

impl fmt::Display for Behind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self {
            Behind::Manual => "the store's manual is not this Pinax's",
            Behind::Pinax => "the store was synced by a newer Pinax",
        };
        write!(f, "{what} — {}", self.remedy().replace('`', ""))
    }
}

pub fn is_synced_by_newer(files: &dyn StoreFiles, running: &Build) -> bool {
    Build::that_synced(files).is_some_and(|synced| synced.is_newer_than(running))
}

pub fn behind(
    template: &[(RelPath, Vec<u8>)],
    running: &Build,
    files: &dyn StoreFiles,
    present: &[RelPath],
) -> Option<Behind> {
    if !VersionReport::read(files).current() {
        return None;
    }
    if is_synced_by_newer(files, running) {
        return Some(Behind::Pinax);
    }
    let is_kept = |(path, want): &(RelPath, Vec<u8>)| !manual::is_manual(path) || manual::holds(files, path, want);
    let is_whole = template.iter().all(is_kept) && manual::retired(template, present).is_empty();
    (!is_whole).then_some(Behind::Manual)
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{CRYPT_HEADER, MemoryStore};

    use super::*;

    #[test]
    fn a_stamp_is_a_number_when_it_fits_in_64_bits() {
        let number = |t: &str| Stamp::parse(t).and_then(|s| s.to_i64());
        assert_eq!(number("23"), Some(23));
        assert_eq!(number("-0"), Some(0));
        assert_eq!(number("-9223372036854775808"), Some(i64::MIN));
        assert_eq!(number("9223372036854775807"), Some(i64::MAX));
        assert_eq!(number("9223372036854775808"), None);
        assert_eq!(number("1_000"), Some(1000));
    }

    fn stamped(bytes: &[u8]) -> MemoryStore {
        MemoryStore::new().with(STAMP, bytes)
    }

    #[test]
    fn a_whole_number_is_the_version() {
        for (bytes, want) in [
            (&b"23\n"[..], "23"),
            (b" 22 \r\n", "22"),
            (b"+24", "24"),
            (b"-1\n", "-1"),
            (b"023", "23"),
            (b"2_3", "23"),
            (b"-0", "0"),
            (b"00", "0"),
            (b"99999999999999999999\n", "99999999999999999999"),
        ] {
            let shown = match store_version(&stamped(bytes)) {
                StoreVersion::Stamped(s) => s.to_string(),
                other => format!("{other:?}"),
            };
            assert_eq!(shown, want, "{bytes:?}");
        }
    }

    #[test]
    fn stamps_order_as_numbers() {
        let s = |t: &str| Stamp::parse(t).expect("a number");
        assert!(s("99999999999999999999") > Stamp::of(CLI_VERSION));
        assert!(s("24") > s("23") && s("100") > s("99") && s("-1") < s("0") && s("-100") < s("-99"));
        assert_eq!(s("0023"), Stamp::of(23));
        assert_eq!(s("-0"), Stamp::of(0));
        assert_eq!(Stamp::of(i64::MIN).to_string(), i64::MIN.to_string());
        let (huge, huger) = (s("18446744073709551616"), s("0_100000000000000000000"));
        assert!(
            huger > s("99999999999999999999") && s("99999999999999999999") > huge && huge > s("18446744073709551615")
        );
        assert!(s("-18446744073709551616") < s("-18446744073709551615"));
        assert!(s("-100000000000000000000") < s("-99999999999999999999"));
        assert!(s("-99999999999999999999") < Stamp::of(i64::MIN));
        assert_eq!(
            (huger.to_string(), s("-0100000000000000000000").to_string()),
            ("100000000000000000000".to_owned(), "-100000000000000000000".to_owned())
        );
    }

    #[test]
    fn anything_else_is_unstamped() {
        for bytes in
            [&b""[..], b"v23", b"23.0", b"2 3", b"\xff23", b"_23", b"23_", b"2__3", b"+", b"--1", b"+-1", b"0x17"]
        {
            assert_eq!(store_version(&stamped(bytes)), StoreVersion::Unstamped, "{bytes:?}");
        }
        assert_eq!(store_version(&MemoryStore::new()), StoreVersion::Unstamped);
        let unreadable = MemoryStore::new().with_unreadable(STAMP, "Is a directory");
        assert_eq!(store_version(&unreadable), StoreVersion::Unstamped);
    }

    fn build(version: &str, source: Option<&str>) -> Build {
        Build { version: version.parse().expect("a version"), source: source.map(|s| s.parse().expect("a date")) }
    }

    #[test]
    fn of_two_pinaxes_the_newer_has_the_greater_version_then_the_later_source() {
        let (early, late) = (Some("2026-12-30T09:59:59Z"), Some("2026-12-30T10:00:00Z"));
        for (ours, theirs, is_newer) in [
            (build("0.10.0", early), build("0.9.9", late), true),
            (build("0.9.9", late), build("0.10.0", early), false),
            (build("0.5.0", early), build("0.5.0-rc.1", late), true),
            (build("0.5.0", late), build("0.5.0", early), true),
            (build("0.5.0", early), build("0.5.0", early), false),
            (build("0.5.0", late), build("0.5.0", None), false),
            (build("0.5.0", None), build("0.5.0", late), false),
            (build("0.5.1", None), build("0.5.0", late), true),
        ] {
            assert_eq!(ours.is_newer_than(&theirs), is_newer, "{ours:?} and {theirs:?}");
        }
    }

    #[test]
    fn a_record_is_read_as_it_was_written_and_one_that_cannot_be_is_none() {
        let read = |text: &str| Build::that_synced(&MemoryStore::new().with(SYNCED, text));
        for (kept, text) in [
            (build("0.5.0", None), "version = \"0.5.0\"\n"),
            (build("0.5.0", Some("2026-12-30T10:00:00Z")), "version = \"0.5.0\"\nsource = 2026-12-30T10:00:00Z\n"),
        ] {
            assert_eq!(kept.text(), text);
            assert_eq!(read(text), Some(kept));
        }
        for text in ["", "0.5.0", "version = 5", "version = \"five\"", "source = 2026-12-30T10:00:00Z"] {
            assert_eq!(read(text), None, "{text:?}");
        }
        assert_eq!(Build::that_synced(&MemoryStore::new()), None);
        assert_eq!(read(&record()), Some(Build::running()));
    }

    #[test]
    fn which_notes_were_told_is_kept_by_their_names_and_a_record_of_before_has_none() {
        let told = |text: &str| told_by_that_synced(&MemoryStore::new().with(SYNCED, text));
        assert_eq!(told(&record()), Some(notes::names().into_iter().collect()));
        assert_eq!(told("version = \"0.5.0\"\ntold = []\n"), Some(BTreeSet::new()));
        for text in ["", "version = \"0.5.0\"\n", "told = 3\n", "told = [\n"] {
            assert_eq!(told(text), None, "{text:?}");
        }
    }

    #[test]
    fn ciphertext_is_locked() {
        let mut cipher = CRYPT_HEADER.to_vec();
        cipher.extend_from_slice(b"23\n");
        assert_eq!(store_version(&stamped(&cipher)), StoreVersion::Locked);
    }

    #[test]
    fn only_the_clis_version_is_current() {
        let report = |bytes: &[u8]| VersionReport::read(&stamped(bytes));
        assert!(report(b"23\n").current());
        assert!(report(b"0_23\n").current());
        for r in [report(b"22\n"), report(b"24\n"), report(b"x"), VersionReport { store: StoreVersion::Locked }] {
            assert!(!r.current(), "{r}");
        }
    }

    #[test]
    fn the_report_is_one_line() {
        let line = |store| VersionReport { store }.to_string();
        assert_eq!(line(StoreVersion::Stamped(Stamp::of(23))), "cli v23, store v23");
        assert_eq!(line(StoreVersion::Unstamped), "cli v23, store unstamped");
        assert_eq!(line(StoreVersion::Locked), "cli v23, store unknown (locked)");
    }
}
