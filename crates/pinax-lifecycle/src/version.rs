//! The store format version and the store's stamp (brain.py's `TEMPLATE_VERSION`, `VERSION_FILE`, `_parse_version`,
//! `store_version`, `_stamp_is_ciphertext` and `cmd_version`, 3345–3436).
//!
//! The stamp, `.pinax-version`, holds the format the store was last brought to, a whole number on a line. `pinax
//! version` compares it with the CLI's: `cli v23, store <shown>`, current only when the two are equal.

use std::fmt;

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

/// The store format this CLI reads and writes: brain's v22, adopted as v23.
pub const CLI_VERSION: i64 = 23;

/// The store's stamp, at its root.
pub const STAMP: RelPath = RelPath::from_static(".pinax-version");

/// What the store's stamp says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreVersion {
    /// The stamp reads as this whole number.
    Stamped(i64),
    /// No stamp, or one that is not text or not a whole number: the store reads as never stamped.
    Unstamped,
    /// The stamp is still ciphertext (a locked checkout): the version is unknown here, not missing.
    Locked,
}

/// The store's version, from its working stamp: a whole number once the whitespace around it is dropped (brain's
/// `int(text.strip())`), `Locked` when the stamp is ciphertext, `Unstamped` for anything else (missing, unreadable,
/// not UTF-8, not a number).
pub fn store_version(files: &dyn StoreFiles) -> StoreVersion {
    match files.read_text(&STAMP) {
        Ok(text) => text.trim().parse().map_or(StoreVersion::Unstamped, StoreVersion::Stamped),
        Err(ReadError::Locked) => StoreVersion::Locked,
        Err(ReadError::Missing | ReadError::NotText | ReadError::Unreadable(_)) => StoreVersion::Unstamped,
    }
}

/// The CLI's version beside the store's: what `pinax version` reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
        self.store == StoreVersion::Stamped(CLI_VERSION)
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

    fn stamped(bytes: &[u8]) -> MemoryStore {
        MemoryStore::new().with(STAMP, bytes)
    }

    #[test]
    fn a_whole_number_is_the_version() {
        for (bytes, want) in [(&b"23\n"[..], 23), (b" 22 \r\n", 22), (b"+24", 24), (b"-1\n", -1)] {
            assert_eq!(store_version(&stamped(bytes)), StoreVersion::Stamped(want), "{bytes:?}");
        }
    }

    #[test]
    fn anything_else_is_unstamped() {
        for bytes in [&b""[..], b"v23", b"23.0", b"2 3", b"\xff23", b"99999999999999999999"] {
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
        for r in [report(b"22\n"), report(b"24\n"), report(b"x"), VersionReport { store: StoreVersion::Locked }] {
            assert!(!r.current(), "{r}");
        }
    }

    #[test]
    fn the_report_is_one_line() {
        let line = |store| VersionReport { store }.to_string();
        assert_eq!(line(StoreVersion::Stamped(23)), "cli v23, store v23");
        assert_eq!(line(StoreVersion::Unstamped), "cli v23, store unstamped");
        assert_eq!(line(StoreVersion::Locked), "cli v23, store unknown (locked)");
    }
}
