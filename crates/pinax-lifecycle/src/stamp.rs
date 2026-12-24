use std::fmt;

use pinax_kernel::store::{StoreWriter, WriteError};

use crate::version::{CLI_VERSION, STAMP, Stamp, StoreVersion};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remedy {
    Rebuild,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StampNote {
    seen: String,
    pub remedy: Remedy,
}

impl fmt::Display for StampNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "store is {}, CLI expects v{CLI_VERSION} — {}", self.seen, self.remedy)
    }
}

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

pub fn stamped_line() -> String {
    format!("stamped {STAMP} = v{CLI_VERSION}")
}

pub fn text() -> String {
    format!("{CLI_VERSION}\n")
}

pub fn write(writer: &dyn StoreWriter) -> Result<(), WriteError> {
    writer.write(&STAMP, text().as_bytes())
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
}
