//! The head every contract document starts with (brain.py 10293–10311 and 10400–10406: `_store_head`, `_ui_store`,
//! `_doc_head`): its date, the time it was made, and the StoreHead, the store it read and whether it could.
//!
//! A store that is not there (no directory, or an empty one) is `off`, with the remedy that makes one, and reads
//! nothing. A locked store reads nothing either: its version is unknown, and its remedy is the state's. A plain store
//! is read, its remedy the message it refuses writers with. An unlocked store, and a directory that is no git
//! repository yet (as `day` reads it), is read with no remedy. `interrupted` is always false: brain set it the same.

use std::path::Path;

use pinax_encryption::state::CryptState;
use pinax_kernel::date::{LocalDateTime, UtcOffset};
use pinax_lifecycle::version::{CLI_VERSION, StoreVersion};
use schemars::JsonSchema;
use serde::Serialize;

/// The store's state, as the contracts publish it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum HeadState {
    Unlocked,
    Locked,
    Plain,
    Off,
}

/// The store a document read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct StoreHead {
    /// Absolute, its links resolved.
    pub path: String,
    /// The store's stamp, when it can be read and is a whole number (one too large for 64 bits, which no CLI writes,
    /// is none).
    pub version: Option<i64>,
    /// The store format this CLI writes.
    pub cli_version: i64,
    pub state: HeadState,
    pub interrupted: bool,
    pub remedy: Option<String>,
}

/// What the StoreHead is computed from: the store, when there is one, its crypt state and its stamp.
#[derive(Clone, Copy, Debug)]
pub enum Store<'a> {
    /// No directory, or an empty one.
    Absent,
    Present {
        state: &'a CryptState,
        version: &'a StoreVersion,
    },
}

impl StoreHead {
    /// The head of the store at `path` (absolute, its links resolved).
    pub fn of(path: &Path, store: Store<'_>) -> StoreHead {
        let path = path.display().to_string();
        let head = |state, version, remedy| StoreHead {
            path: path.clone(),
            version,
            cli_version: CLI_VERSION,
            state,
            interrupted: false,
            remedy,
        };
        match store {
            Store::Absent => {
                let remedy = format!("no pinax store at {path}: `pinax init` or `pinax clone <url>`");
                head(HeadState::Off, None, Some(remedy))
            }
            Store::Present { state: state @ CryptState::Locked(_), .. } => {
                head(HeadState::Locked, None, state.remedy().map(|r| r.to_string()))
            }
            Store::Present { state: state @ CryptState::Plain, version } => {
                head(HeadState::Plain, number(version), state.message())
            }
            Store::Present { state: CryptState::Off | CryptState::Unlocked, version } => {
                head(HeadState::Unlocked, number(version), None)
            }
        }
    }

    /// Whether the store's pages can be read: it is there and not locked.
    pub fn readable(&self) -> bool {
        matches!(self.state, HeadState::Unlocked | HeadState::Plain)
    }
}

/// The stamp's number, when it has one that fits.
fn number(version: &StoreVersion) -> Option<i64> {
    match version {
        StoreVersion::Stamped(stamp) => stamp.to_string().parse().ok(),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    }
}

/// When a document was made: today's date and the local time with its offset (`isoformat(timespec="seconds")`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub date: String,
    pub generated_at: String,
}

impl Made {
    /// A document made at the local date-time `now`, `offset` from UTC.
    pub fn at(now: LocalDateTime, offset: UtcOffset) -> Made {
        Made { date: now.date().to_string(), generated_at: format!("{now}{offset}") }
    }
}

#[cfg(test)]
mod tests {
    use pinax_encryption::state::{Cause, Locked};
    use pinax_kernel::date::Date;
    use pinax_lifecycle::version::Stamp;

    use super::*;

    fn head(store: Store<'_>) -> StoreHead {
        StoreHead::of(Path::new("/s"), store)
    }

    #[test]
    fn each_state_with_its_version_and_remedy() {
        let v23 = StoreVersion::Stamped(Stamp::of(23));
        let off = head(Store::Absent);
        assert_eq!((off.state, off.version, off.readable()), (HeadState::Off, None, false));
        assert_eq!(off.remedy.as_deref(), Some("no pinax store at /s: `pinax init` or `pinax clone <url>`"));
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: true });
        let h = head(Store::Present { state: &locked, version: &StoreVersion::Locked });
        assert_eq!((h.state, h.version, h.readable()), (HeadState::Locked, None, false));
        assert_eq!(h.remedy.as_deref(), Some("pinax encrypt --unlock (needs your GPG key)"));
        let h = head(Store::Present { state: &CryptState::Plain, version: &v23 });
        assert_eq!((h.state, h.version, h.readable()), (HeadState::Plain, Some(23), true));
        assert!(h.remedy.is_some_and(|r| r.starts_with("this store is not encrypted: ")));
        for state in [CryptState::Off, CryptState::Unlocked] {
            let h = head(Store::Present { state: &state, version: &v23 });
            assert_eq!((h.readable(), h.state, h.version, h.remedy), (true, HeadState::Unlocked, Some(23), None));
        }
        let h = head(Store::Present { state: &CryptState::Unlocked, version: &StoreVersion::Unstamped });
        assert_eq!(h.version, None);
    }

    #[test]
    fn made_is_the_date_and_the_local_time_with_its_offset() {
        let now = LocalDateTime::new(Date::new(2026, 1, 15).expect("a date"), 4, 5, 6).expect("a time");
        let made = Made::at(now, UtcOffset::from_seconds(-5 * 3600).expect("an offset"));
        assert_eq!(made, Made { date: "2026-01-15".into(), generated_at: "2026-01-15T04:05:06-05:00".into() });
        let odd = UtcOffset::from_seconds(5 * 3600 + 30 * 60 + 15).expect("an offset");
        assert_eq!(Made::at(now, odd).generated_at, "2026-01-15T04:05:06+05:30:15");
        assert_eq!(Made::at(now, UtcOffset::UTC).generated_at, "2026-01-15T04:05:06+00:00");
    }
}
