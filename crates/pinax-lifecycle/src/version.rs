//! The store format version and the store's stamp, `.pinax-version` (brain.py's `TEMPLATE_VERSION`, `VERSION_FILE`,
//! `_parse_version`, `store_version`, `_stamp_is_ciphertext`, `cmd_version`, 3345–3436).

use std::cmp::Reverse;
use std::fmt;
use std::sync::LazyLock;

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use regex::Regex;

/// The store format this CLI reads and writes.
pub const CLI_VERSION: i64 = 23;

/// The store's stamp, at its root.
pub const STAMP: RelPath = RelPath::from_static(".pinax-version");

/// A brain store's stamp, which a store not yet adopted still holds (the glossary's rename table).
pub const BRAIN_STAMP: RelPath = RelPath::from_static(".brain-version");

/// The files a store is known by, Pinax's first: a folder holding either is a store's root.
pub static STAMPS: [RelPath; 2] = [STAMP, BRAIN_STAMP];

/// A stamp's whole number, of any size, as Python's `int` reads it: one too large for a machine integer is still a
/// version, never "unstamped". Ordered as numbers.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stamp {
    /// Below zero past 64 bits: its digits' count and its digits, the larger magnitude the smaller number.
    Below(Reverse<(usize, String)>),
    /// A number whose magnitude 64 bits hold, of either sign.
    Number(i128),
    /// Above zero past 64 bits: its digits' count and its digits.
    Above((usize, String)),
}

// Python's `int(text)` in base 10: an optional sign, then ASCII digits with single underscores between them. Python
// also takes the decimal digits of other scripts; no store writes them, so they read as no number.
static GRAMMAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A([+-]?)([0-9]+(?:_[0-9]+)*)\z").expect("the stamp's grammar is a valid regex"));

impl Stamp {
    /// The number `text` writes, as Python's `int(text.strip())` reads it: whitespace around it dropped, then
    /// `GRAMMAR`; anything else is none.
    pub fn parse(text: &str) -> Option<Stamp> {
        let found = GRAMMAR.captures(text.trim())?;
        let negative = &found[1] == "-";
        let digits = found[2].replace('_', "");
        Some(match digits.parse::<u64>() {
            Ok(magnitude) if negative => Stamp::Number(-i128::from(magnitude)),
            Ok(magnitude) => Stamp::Number(i128::from(magnitude)),
            // The digits are digits: past 64 bits is the one way std's parse refuses them.
            Err(_) => {
                let digits = digits.trim_start_matches('0').to_owned();
                let key = (digits.len(), digits);
                if negative { Stamp::Below(Reverse(key)) } else { Stamp::Above(key) }
            }
        })
    }

    /// The stamp of `v`.
    pub fn of(v: i64) -> Stamp {
        Stamp::Number(i128::from(v))
    }

    /// Its number, when it fits in 64 bits (every stamp a CLI writes does).
    pub fn to_i64(&self) -> Option<i64> {
        match self {
            Stamp::Number(n) => i64::try_from(*n).ok(),
            Stamp::Below(_) | Stamp::Above(_) => None,
        }
    }
}

/// As Python prints the number.
impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stamp::Number(n) => write!(f, "{n}"),
            Stamp::Below(Reverse((_, digits))) => write!(f, "-{digits}"),
            Stamp::Above((_, digits)) => f.write_str(digits),
        }
    }
}

/// What the store's stamp says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreVersion {
    /// The stamp reads as this whole number.
    Stamped(Stamp),
    /// No stamp, or one that is not text or not a whole number: the store reads as never stamped.
    Unstamped,
    /// The stamp is still ciphertext (a locked checkout): the version is unknown here, not missing.
    Locked,
}

/// The store's version, from its working stamp (`.pinax-version`, else a brain store's `.brain-version`): the whole
/// number it writes (`Stamp::parse`, brain's `int(text.strip())`), `Locked` when the stamp is ciphertext, `Unstamped`
/// for anything else (missing, unreadable, not UTF-8, not a number).
pub fn store_version(files: &dyn StoreFiles) -> StoreVersion {
    let read = match files.read_text(&STAMP) {
        Err(ReadError::Missing) => files.read_text(&BRAIN_STAMP),
        read => read,
    };
    match read {
        Ok(text) => Stamp::parse(&text).map_or(StoreVersion::Unstamped, StoreVersion::Stamped),
        Err(ReadError::Locked) => StoreVersion::Locked,
        Err(ReadError::Missing | ReadError::NotText | ReadError::Unreadable(_)) => StoreVersion::Unstamped,
    }
}

/// The CLI's version beside the store's: what `pinax version` reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionReport {
    /// What the store's stamp says.
    pub store: StoreVersion,
}

impl VersionReport {
    /// The report for the store `files` holds.
    pub fn read(files: &dyn StoreFiles) -> VersionReport {
        VersionReport { store: store_version(files) }
    }

    /// Whether the store is at the CLI's version: the one case `pinax version` exits 0.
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

/// `cli v23, store <shown>`.
impl fmt::Display for VersionReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cli v{CLI_VERSION}, store {}", self.store)
    }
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
        // Past 64 bits: above zero newer than every CLI, below it older, each ordered as a number and shown as one.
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

    #[test]
    fn a_brain_store_is_read_by_its_own_stamp_and_pinax_s_wins() {
        let brain = MemoryStore::new().with(BRAIN_STAMP, "22\n");
        assert_eq!(store_version(&brain), StoreVersion::Stamped(Stamp::of(22)));
        assert_eq!(store_version(&brain.with(STAMP, "23\n")), StoreVersion::Stamped(Stamp::of(23)));
        let unreadable = MemoryStore::new().with_unreadable(STAMP, "Is a directory").with(BRAIN_STAMP, "22\n");
        assert_eq!(store_version(&unreadable), StoreVersion::Unstamped, "only a missing stamp falls back");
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
