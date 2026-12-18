//! Bringing the stamp and the store's version together: the note `check` gives when the store's stamp is not the
//! CLI's format (brain.py's `cmd_check`, 3327–3335) and the stamp `version --stamp` writes (`cmd_version`,
//! 3421–3428).
//!
//! The note is a verdict with its own message and remedy, never an error: a rebuild ships a new CLI before `sync`
//! runs, and the gate must not block in that window. The root only prints it. The skew and stamp-drop errors are the
//! staged gate's, with E16.

use std::fmt;

use pinax_kernel::store::{StoreWriter, WriteError};

use crate::version::{CLI_VERSION, STAMP, Stamp, StoreVersion};

/// What a store whose stamp is not the CLI's format is told to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remedy {
    /// The store is newer than this CLI: the machine has not been rebuilt.
    Rebuild,
    /// The store is behind (or never stamped): `sync` brings it to the CLI's format.
    Sync,
}

impl fmt::Display for Remedy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Remedy::Rebuild => "rebuild this machine",
            Remedy::Sync => "run `pinax sync`",
        })
    }
}

/// The note on a stamp that differs from the CLI's format. Its text is `store is <seen>, CLI expects v23 — <remedy>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StampNote {
    /// What the stamp says: `vN`, or `unstamped`.
    seen: String,
    /// What to do about it.
    pub remedy: Remedy,
}

impl fmt::Display for StampNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "store is {}, CLI expects v{CLI_VERSION} — {}", self.seen, self.remedy)
    }
}

/// The note `store` earns: none when it is at the CLI's format. A locked stamp is not drift, the version being
/// unknown rather than different (a locked store stops the check before it gets here).
pub fn note(store: &StoreVersion) -> Option<StampNote> {
    match store {
        StoreVersion::Locked => None,
        StoreVersion::Unstamped => Some(StampNote { seen: store.to_string(), remedy: Remedy::Sync }),
        StoreVersion::Stamped(v) if *v == Stamp::of(CLI_VERSION) => None,
        StoreVersion::Stamped(v) => {
            let remedy = if *v > Stamp::of(CLI_VERSION) { Remedy::Rebuild } else { Remedy::Sync };
            Some(StampNote { seen: store.to_string(), remedy })
        }
    }
}

/// What `version --stamp` prints once the stamp is written.
pub const STAMPED: &str = "stamped .pinax-version = v23";

/// Writes the stamp: the CLI's format, a whole number and a newline.
pub fn write(writer: &dyn StoreWriter) -> Result<(), WriteError> {
    writer.write(&STAMP, format!("{CLI_VERSION}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(v: StoreVersion) -> Option<String> {
        note(&v).map(|n| n.to_string())
    }

    #[test]
    fn only_a_stamp_that_differs_earns_a_note() {
        let stamped = |t: &str| StoreVersion::Stamped(Stamp::parse(t).expect("a number"));
        assert_eq!(said(stamped("23")), None);
        assert_eq!(said(StoreVersion::Locked), None);
        assert_eq!(said(stamped("22")).as_deref(), Some("store is v22, CLI expects v23 — run `pinax sync`"));
        assert_eq!(said(stamped("24")).as_deref(), Some("store is v24, CLI expects v23 — rebuild this machine"));
        assert_eq!(
            said(StoreVersion::Unstamped).as_deref(),
            Some("store is unstamped, CLI expects v23 — run `pinax sync`")
        );
    }

    #[test]
    fn the_stamped_line_names_the_clis_version() {
        assert_eq!(STAMPED, format!("stamped {STAMP} = v{CLI_VERSION}", STAMP = ".pinax-version"));
    }
}
