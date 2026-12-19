//! The notify ledger on disk (brain.py 9732–9796): `notify.json` under `$XDG_STATE_HOME/pinax/`, or
//! `~/.local/state/pinax/` without it, changed under an exclusive lock on its sibling `notify.lock` (the ledger itself
//! is replaced, so it cannot carry the lock; std's `File::lock`, D-003) and replaced whole: written beside it by
//! `tempfile` and persisted over it, so a reader sees the old file or the new one.
//!
//! The file is JSON, as brain's `json.dumps(indent=2, sort_keys=True)` writes it (serde_json's map keeps its keys
//! sorted): `{"schema": 1, "stores": {<store's real path>: {"claimed_slot", "claimed_at", "sent"}}}`, each part of an
//! entry optional. It is read here once, through serde: what is not JSON, or not that shape (`stores` an object of
//! objects, `claimed_slot` a date-time, `sent` a list of strings), is refused, never repaired. A part Pinax does not
//! hold (another key, at any level) is written back as it was.

use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use pinax_attention::ports::{Entry, Ledger, LedgerError, LedgerErrorKind, NotifyLedger, date_time, slot_text};
use serde_json::{Map, Value, json};

/// The directory under the state home that holds Pinax's files.
const DIR: &str = "pinax";

/// The ledger's name, and its lock's.
const FILE: &str = "notify.json";
const LOCK: &str = "notify.lock";

/// The ledger's schema, which a new file is written with.
const SCHEMA: i64 = 1;

/// The ledger on disk.
#[derive(Clone, Debug)]
pub struct DiskLedger {
    path: PathBuf,
}

impl DiskLedger {
    /// The ledger of the machine whose state home is `state_home` (XDG_STATE_HOME, as the composition root read it; an
    /// empty one is none) or else `.local/state` under `home` (or the working directory's, with neither).
    pub fn new(state_home: Option<&Path>, home: Option<&Path>) -> DiskLedger {
        let base = state_home
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| home.unwrap_or(Path::new("")).join(".local").join("state"));
        DiskLedger { path: base.join(DIR).join(FILE) }
    }

    fn error(&self, kind: LedgerErrorKind) -> LedgerError {
        LedgerError { path: self.path.clone(), kind }
    }

    /// The file as JSON, and the ledger it holds; a new ledger when there is no file.
    fn read_raw(&self) -> Result<(Value, Ledger), LedgerError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Ok((json!({"schema": SCHEMA, "stores": {}}), Ledger::default()));
            }
            Err(e) => return Err(self.error(LedgerErrorKind::Unreadable(e.to_string()))),
        };
        let raw: Value =
            serde_json::from_str(&text).map_err(|e| self.error(LedgerErrorKind::NotJson(e.to_string())))?;
        let ledger = ledger_of(&raw).ok_or_else(|| self.error(LedgerErrorKind::NotALedger))?;
        Ok((raw, ledger))
    }

    fn write_raw(&self, raw: &Value) -> Result<(), LedgerError> {
        let failed = |e: std::io::Error| self.error(LedgerErrorKind::Unwritable(e.to_string()));
        let dir = self.path.parent().unwrap_or(Path::new("."));
        let mut file = tempfile::Builder::new().prefix("notify.").suffix(".tmp").tempfile_in(dir).map_err(failed)?;
        let text =
            serde_json::to_string_pretty(raw).map_err(|e| self.error(LedgerErrorKind::Unwritable(e.to_string())))?;
        file.write_all(format!("{text}\n").as_bytes()).map_err(failed)?;
        file.persist(&self.path).map_err(|e| failed(e.error))?;
        Ok(())
    }
}

/// The ledger `raw` holds, when it is one (brain's `_notify_read`).
fn ledger_of(raw: &Value) -> Option<Ledger> {
    let stores = raw.as_object()?.get("stores")?.as_object()?;
    let mut ledger = Ledger::default();
    for (key, entry) in stores {
        let entry = entry.as_object()?;
        let claimed_slot = match entry.get("claimed_slot") {
            None => None,
            Some(slot) => Some(date_time(slot.as_str()?)?),
        };
        let sent = match entry.get("sent") {
            None => None,
            Some(sent) => {
                Some(sent.as_array()?.iter().map(|s| s.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?)
            }
        };
        // claimed_at is only shown; one that is not a date-time is kept as it is and shown as none
        let claimed_at = entry.get("claimed_at").and_then(Value::as_str).and_then(date_time);
        ledger.stores.insert(key.clone(), Entry { claimed_slot, claimed_at, sent });
    }
    Some(ledger)
}

/// `ledger` written into `raw`: each entry's parts it holds set, everything else as it was.
fn merge(raw: &mut Value, ledger: &Ledger) {
    let Some(stores) = raw.get_mut("stores").and_then(Value::as_object_mut) else { return };
    for (key, entry) in &ledger.stores {
        let Some(held) = stores.entry(key.clone()).or_insert_with(|| Value::Object(Map::new())).as_object_mut() else {
            continue;
        };
        if let Some(slot) = entry.claimed_slot {
            held.insert("claimed_slot".into(), Value::String(slot_text(slot)));
        }
        if let Some(at) = entry.claimed_at {
            held.insert("claimed_at".into(), Value::String(at.to_string()));
        }
        if let Some(sent) = &entry.sent {
            held.insert("sent".into(), json!(sent));
        }
    }
}

impl NotifyLedger for DiskLedger {
    fn path(&self) -> PathBuf {
        self.path.clone()
    }

    fn read(&self) -> Result<Ledger, LedgerError> {
        self.read_raw().map(|(_, ledger)| ledger)
    }

    fn update(&self, change: &mut dyn FnMut(&mut Ledger) -> bool) -> Result<(), LedgerError> {
        let failed = |e: std::io::Error| self.error(LedgerErrorKind::Unwritable(e.to_string()));
        let dir = self.path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(dir).map_err(failed)?;
        let lock = File::options().create(true).append(true).open(dir.join(LOCK)).map_err(failed)?;
        lock.lock().map_err(failed)?;
        let (mut raw, mut ledger) = self.read_raw()?;
        if change(&mut ledger) {
            merge(&mut raw, &ledger);
            self.write_raw(&raw)?;
        }
        // the lock is released when its file is closed
        drop(lock);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ledger_is_under_the_state_home_or_else_the_homes_local_state() {
        let path = |s: Option<&str>, h: Option<&str>| DiskLedger::new(s.map(Path::new), h.map(Path::new)).path();
        assert_eq!(path(Some("/x"), Some("/h")), Path::new("/x/pinax/notify.json"));
        assert_eq!(path(Some(""), Some("/h")), Path::new("/h/.local/state/pinax/notify.json"));
        assert_eq!(path(None, Some("/h")), Path::new("/h/.local/state/pinax/notify.json"));
    }

    #[test]
    fn what_is_not_a_ledger() {
        for text in [
            "[1]",
            "{\"schema\": 1}",
            "{\"stores\": []}",
            "{\"stores\": {\"/s\": []}}",
            "{\"stores\": {\"/s\": {\"claimed_slot\": null}}}",
            "{\"stores\": {\"/s\": {\"claimed_slot\": \"next monday\"}}}",
            "{\"stores\": {\"/s\": {\"sent\": [1]}}}",
            "{\"stores\": {\"/s\": {\"sent\": \"ab\"}}}",
        ] {
            assert_eq!(ledger_of(&serde_json::from_str(text).expect("JSON")), None, "{text}");
        }
        let ledger = ledger_of(&json!({"stores": {"/s": {"claimed_slot": "2026-12-07T10:00", "claimed_at": 5}}}))
            .expect("a ledger");
        assert_eq!(ledger.stores["/s"].claimed_slot.map(|s| s.to_string()), Some("2026-12-07T10:00:00".to_owned()));
        assert_eq!(ledger.stores["/s"].claimed_at, None);
    }

    #[test]
    fn a_change_is_written_whole_with_what_it_did_not_know() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let ledger = DiskLedger::new(Some(dir.path()), None);
        fs::create_dir_all(dir.path().join("pinax")).expect("the directory");
        fs::write(ledger.path(), "{\"z\": 1, \"stores\": {\"/s\": {\"x\": true}}}").expect("the file");
        ledger
            .update(&mut |l| {
                l.stores.entry("/s".into()).or_default().sent = Some(vec!["ab".into()]);
                true
            })
            .expect("the update");
        assert_eq!(
            fs::read_to_string(ledger.path()).expect("the file"),
            "{\n  \"stores\": {\n    \"/s\": {\n      \"sent\": [\n        \"ab\"\n      ],\n      \"x\": true\n    }\n  },\n  \"z\": 1\n}\n"
        );
        ledger.update(&mut |_| false).expect("an update that changes nothing");
        let names: Vec<String> = fs::read_dir(dir.path().join("pinax"))
            .expect("the directory")
            .map(|e| e.expect("an entry").file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
    }
}
