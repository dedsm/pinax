//! The store format version and the store's stamp (brain.py's `TEMPLATE_VERSION`, `VERSION_FILE`, `_parse_version`,
//! `store_version`, `_stamp_is_ciphertext` and `cmd_version`, 3345–3436).
//!
//! The stamp, `.pinax-version`, holds the format the store was last brought to, a whole number on a line. `pinax
//! version` compares it with the CLI's: `cli v23, store <shown>`, current only when the two are equal.

use std::cmp::Ordering;
use std::fmt;

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

/// The store format this CLI reads and writes: brain's v22, adopted as v23.
pub const CLI_VERSION: i64 = 23;

/// The store's stamp, at its root.
pub const STAMP: RelPath = RelPath::from_static(".pinax-version");

/// A stamp's whole number, of any size, as Python's `int` reads brain's: a stamp too large for a machine integer is
/// still a version (newer than the CLI), never "unstamped". Ordered as numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// Below zero (never for zero itself).
    negative: bool,
    /// The decimal digits, without leading zeros (`0` for zero).
    digits: String,
}

impl Stamp {
    /// The number `text` writes, as Python's `int(text.strip())` reads it in base 10: whitespace around it dropped,
    /// an optional sign, ASCII digits with single underscores between them, leading zeros allowed; anything else is
    /// none. Python also takes the decimal digits of other scripts; no store writes them, so they read as no number.
    /// A grammar this small is written here rather than taken from a big-number crate (D-003): only its order is
    /// needed.
    pub fn parse(text: &str) -> Option<Stamp> {
        let t = text.trim();
        let (negative, body) = match t.as_bytes().first() {
            Some(b'-') => (true, &t[1..]),
            Some(b'+') => (false, &t[1..]),
            _ => (false, t),
        };
        if body.is_empty()
            || body.split('_').any(|group| group.is_empty() || !group.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        let digits: String = body.chars().filter(|c| *c != '_').skip_while(|c| *c == '0').collect();
        if digits.is_empty() {
            return Some(Stamp { negative: false, digits: "0".to_owned() });
        }
        Some(Stamp { negative, digits })
    }

    /// The stamp of `v`.
    pub fn of(v: i64) -> Stamp {
        Stamp { negative: v < 0, digits: v.unsigned_abs().to_string() }
    }

    /// Its number, when it fits in 64 bits (every stamp a CLI writes does).
    pub fn to_i64(&self) -> Option<i64> {
        let magnitude: u64 = self.digits.parse().ok()?;
        if self.negative { 0i64.checked_sub_unsigned(magnitude) } else { i64::try_from(magnitude).ok() }
    }
}

impl Ord for Stamp {
    fn cmp(&self, other: &Stamp) -> Ordering {
        // Without leading zeros, a longer run of digits is the larger magnitude.
        let magnitude = self.digits.len().cmp(&other.digits.len()).then_with(|| self.digits.cmp(&other.digits));
        match (self.negative, other.negative) {
            (false, false) => magnitude,
            (true, true) => magnitude.reverse(),
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
        }
    }
}

impl PartialOrd for Stamp {
    fn partial_cmp(&self, other: &Stamp) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            f.write_str("-")?;
        }
        f.write_str(&self.digits)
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

/// The store's version, from its working stamp: the whole number it writes (`Stamp::parse`, brain's
/// `int(text.strip())`), `Locked` when the stamp is ciphertext, `Unstamped` for anything else (missing, unreadable,
/// not UTF-8, not a number).
pub fn store_version(files: &dyn StoreFiles) -> StoreVersion {
    match files.read_text(&STAMP) {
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
