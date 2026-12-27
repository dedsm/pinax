use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use pinax_kernel::date::{Date, LocalDateTime};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub claimed_slot: Option<LocalDateTime>,
    pub claimed_at: Option<LocalDateTime>,
    pub sent: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub stores: BTreeMap<String, Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerError {
    pub path: PathBuf,
    pub kind: LedgerErrorKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerErrorKind {
    Unreadable(String),
    NotJson(String),
    NotALedger,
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

pub fn slot_text(slot: LocalDateTime) -> String {
    format!("{}T{:02}:{:02}", slot.date(), slot.hour(), slot.minute())
}

pub fn date_time(text: &str) -> Option<LocalDateTime> {
    let dt: jiff::civil::DateTime = text.parse().ok()?;
    let part = |n: i8| u8::try_from(n).ok();
    let date = Date::new(dt.year().into(), part(dt.month())?, part(dt.day())?).ok()?;
    LocalDateTime::new(date, part(dt.hour())?, part(dt.minute())?, part(dt.second())?).ok()
}

pub trait NotifyLedger {
    fn path(&self) -> PathBuf;

    fn read(&self) -> Result<Ledger, LedgerError>;

    fn update(&self, change: &mut dyn FnMut(&mut Ledger) -> bool) -> Result<(), LedgerError>;

    fn is_there(&self) -> bool;

    fn forget(&self) -> Result<(), LedgerError>;
}

pub trait Notifier {
    fn show(&self, message: &str) -> Result<(), String>;
}
