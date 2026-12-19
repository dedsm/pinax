//! Attention's port: the notify ledger, the one file outside the store that `pinax notify` and `health --notify`
//! keep (brain.py 9712–9781), as the file system adapter reads and writes it.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use pinax_kernel::date::{Date, LocalDateTime};

/// What the ledger says of one store: each part optional, as the file may hold it or not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    /// The last slot claimed.
    pub claimed_slot: Option<LocalDateTime>,
    /// When it was claimed.
    pub claimed_at: Option<LocalDateTime>,
    /// The ids of the tokens the last notification carried.
    pub sent: Option<Vec<String>>,
}

/// The ledger: each store's entry, by the store's real path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub stores: BTreeMap<String, Entry>,
}

/// Why the ledger cannot be used: never repaired silently, since a notification that stops arriving must say why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerError {
    /// The file it is about.
    pub path: PathBuf,
    pub kind: LedgerErrorKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerErrorKind {
    /// The file is there and cannot be read (why).
    Unreadable(String),
    /// The file is not JSON (the parser's why).
    NotJson(String),
    /// The file is JSON, and not a ledger.
    NotALedger,
    /// The ledger, its lock or its directory could not be written (why).
    Unwritable(String),
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path.display();
        match &self.kind {
            LedgerErrorKind::Unreadable(why) => write!(f, "{path}: cannot be read: {why}"),
            LedgerErrorKind::NotJson(why) => write!(f, "{path}: not valid JSON ({why}) — delete it to start over"),
            LedgerErrorKind::NotALedger => write!(f, "{path}: not a pinax notify state file — delete it to start over"),
            LedgerErrorKind::Unwritable(why) => write!(f, "{path}: {why}"),
        }
    }
}

impl std::error::Error for LedgerError {}

/// A slot as the ledger and the status write it: `YYYY-MM-DDTHH:MM` (brain's `isoformat(timespec="minutes")`).
pub fn slot_text(slot: LocalDateTime) -> String {
    format!("{}T{:02}:{:02}", slot.date(), slot.hour(), slot.minute())
}

/// A date-time as the ledger holds one, `YYYY-MM-DDTHH:MM[:SS]` as brain writes it and Python's `fromisoformat`
/// reads it: what the adapter parses each date-time of the file with (jiff's civil date-time parser).
pub fn date_time(text: &str) -> Option<LocalDateTime> {
    let dt: jiff::civil::DateTime = text.parse().ok()?;
    let part = |n: i8| u8::try_from(n).ok();
    let date = Date::new(dt.year().into(), part(dt.month())?, part(dt.day())?).ok()?;
    LocalDateTime::new(date, part(dt.hour())?, part(dt.minute())?, part(dt.second())?).ok()
}

/// The notify ledger.
pub trait NotifyLedger {
    /// Where it is.
    fn path(&self) -> PathBuf;

    /// The ledger as it stands, without its lock (none when the file is missing).
    fn read(&self) -> Result<Ledger, LedgerError>;

    /// Under the ledger's lock: reads it, hands it to `change`, and writes it whole when `change` says it changed it.
    /// A part of the file the ledger does not hold is written back as it was.
    fn update(&self, change: &mut dyn FnMut(&mut Ledger) -> bool) -> Result<(), LedgerError>;
}
