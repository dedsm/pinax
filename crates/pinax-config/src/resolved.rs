//! The configuration in force for a store (brain.py's `Config`, `_config_from_texts` and `_load_config`): every key's
//! value and the layer it came from, lowest first the registry's default, the store's pinax.toml, then this
//! machine's local.toml (`layer`), with what was wrong with either file.
//!
//! A file with a problem contributes nothing, so its keys keep the layer below; local.toml's problems are its own
//! (`local_errors`), which never block a commit. A file that exists but cannot be read at all is never the defaults:
//! `load` gives `Unavailable`.
//!
//! In a check (brain.py 3150–3160), pinax.toml's problems are errors; local.toml's, and the retired keys, are
//! warnings, since this machine's file is never a commit's; a file that cannot be read at all is an error.

use std::collections::BTreeSet;
use std::path::Path;

use pinax_kernel::finding::{Finding, FindingSource, Rule, Severity};
use pinax_kernel::store::{ReadError, StoreFiles, is_ciphertext};

use crate::local;
use crate::ports::MachineConfig;
use crate::registry::{self, ConfigKey};
use crate::validate::{
    self, BuiltinFields, ConfigError, ConfigWarning, LOCAL_NAME, STORE_FILE, STORE_NAME, Unavailable,
};
use crate::value::Value;

pub use crate::layer::Layer;
pub use crate::local::NoTable;
pub use crate::registry::{DAYS, REPEATS};

/// A key in force: its value and where it came from.
#[derive(Clone, Debug)]
pub struct Entry {
    pub key: &'static ConfigKey,
    pub value: Value,
    pub source: Layer,
}

/// Two entries are equal when they hold the same key (a key is one registry entry, named once) at the same value
/// from the same layer.
impl PartialEq for Entry {
    fn eq(&self, other: &Entry) -> bool {
        (self.key.key, &self.value, self.source) == (other.key.key, &other.value, other.source)
    }
}

impl Eq for Entry {}

/// The configuration in force, and what was wrong with its files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// Every key, in the registry's order.
    entries: Vec<Entry>,
    /// pinax.toml's problems.
    errors: Vec<ConfigError>,
    /// local.toml's problems.
    local_errors: Vec<ConfigError>,
    /// The retired keys either file holds.
    warnings: Vec<ConfigWarning>,
    /// What only `config` says.
    notes: Vec<NoTable>,
}

impl Resolved {
    /// Every key at its default: no file at all.
    pub fn defaults() -> Resolved {
        let entries = registry::keys()
            .iter()
            .map(|key| Entry { key, value: key.default.clone(), source: Layer::Default })
            .collect();
        Resolved { entries, errors: Vec::new(), local_errors: Vec::new(), warnings: Vec::new(), notes: Vec::new() }
    }

    /// The configuration of the store at `store` whose pinax.toml holds `store_text` and whose machine's local.toml
    /// holds `local_text` (`None`: no such file), store paths matched as `machine` resolves them; `builtin` are the
    /// frontmatter fields built into the CLI.
    pub fn resolve(
        store_text: Option<&str>,
        local_text: Option<&str>,
        store: &Path,
        machine: &dyn MachineConfig,
        builtin: BuiltinFields<'_>,
    ) -> Resolved {
        let mut resolved = Resolved::defaults();
        if let Some(text) = store_text {
            let found = validate::validate(text, builtin);
            resolved.apply(&found.values, Layer::Store);
            resolved.errors = found.errors;
            resolved.warnings = found.warnings;
        }
        if let Some(text) = local_text {
            let layer = local::read(text, store, machine);
            if let Some(values) = &layer.values {
                resolved.apply(values, Layer::Local);
            }
            resolved.local_errors = layer.errors;
            resolved.warnings.extend(layer.warnings);
            resolved.notes = layer.notes;
        }
        resolved
    }

    /// Sets the keys `values` holds, from `layer`.
    fn apply(&mut self, values: &validate::StoreValues, layer: Layer) {
        for entry in &mut self.entries {
            if let Some(value) = values.get(entry.key.key) {
                entry.value = value.clone();
                entry.source = layer;
            }
        }
    }

    /// Every key in force, in the registry's order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    fn entry(&self, key: &str) -> &Entry {
        // Every caller names a key of the registry, which `defaults` gave an entry.
        self.entries.iter().find(|e| e.key.key == key).unwrap_or_else(|| panic!("{key} is not a configuration key"))
    }

    /// The value of `key`, a key of the registry, in force.
    pub fn value(&self, key: &str) -> &Value {
        &self.entry(key).value
    }

    /// The layer `key`'s value came from.
    pub fn source(&self, key: &str) -> Layer {
        self.entry(key).source
    }

    /// pinax.toml's problems, in the order found.
    pub fn errors(&self) -> &[ConfigError] {
        &self.errors
    }

    /// local.toml's problems, in the order found.
    pub fn local_errors(&self) -> &[ConfigError] {
        &self.local_errors
    }

    /// Both files' problems: pinax.toml's, then local.toml's.
    pub fn problems(&self) -> impl Iterator<Item = &ConfigError> {
        self.errors.iter().chain(&self.local_errors)
    }

    /// The retired keys the files hold.
    pub fn warnings(&self) -> &[ConfigWarning] {
        &self.warnings
    }

    /// What `config` says besides: local.toml names no table for this store.
    pub fn notes(&self) -> &[NoTable] {
        &self.notes
    }

    /// Whether neither file has a problem.
    pub fn ok(&self) -> bool {
        self.errors.is_empty() && self.local_errors.is_empty()
    }

    /// The frontmatter fields the store declares beside the CLI's (`schema.extra_fields`).
    pub fn extra_fields(&self) -> BTreeSet<String> {
        match self.value("schema.extra_fields") {
            Value::List(items) => items.iter().cloned().collect(),
            _ => BTreeSet::new(),
        }
    }
}

/// The configuration's rule in a check: a problem of pinax.toml or local.toml, or a file of them that cannot be read.
pub const CONFIG_RULE: Rule = Rule::new("config.file");

impl FindingSource for Resolved {
    /// pinax.toml's problems as errors, then local.toml's and the retired keys as warnings.
    fn findings(&self) -> Vec<Finding> {
        let found = |severity, text: String| Finding::bare(severity, CONFIG_RULE, text);
        let errors = self.errors.iter().map(|e| found(Severity::Error, e.to_string()));
        let local = self.local_errors.iter().map(|e| found(Severity::Warning, e.to_string()));
        let retired = self.warnings.iter().map(|w| found(Severity::Warning, w.to_string()));
        errors.chain(local).chain(retired).collect()
    }
}

impl FindingSource for Unavailable {
    /// The file that cannot be read, an error.
    fn findings(&self) -> Vec<Finding> {
        vec![Finding::bare(Severity::Error, CONFIG_RULE, self.to_string())]
    }
}

/// The configuration of the store at `store`, whose files are `files`, on the machine `machine`, `builtin` being the
/// frontmatter fields built into the CLI: pinax.toml read first, then local.toml; a file that cannot be read at all
/// stops it.
pub fn load(
    files: &dyn StoreFiles,
    machine: &dyn MachineConfig,
    store: &Path,
    builtin: BuiltinFields<'_>,
) -> Result<Resolved, Unavailable> {
    let store_text = Unavailable::text_of(STORE_NAME, files.read_text(&STORE_FILE))?;
    let local = machine.read_local().and_then(|bytes| {
        if is_ciphertext(&bytes) {
            return Err(ReadError::Locked);
        }
        String::from_utf8(bytes).map_err(|_| ReadError::NotText)
    });
    let local_text = Unavailable::text_of(LOCAL_NAME, local)?;
    Ok(Resolved::resolve(store_text.as_deref(), local_text.as_deref(), store, machine, builtin))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use pinax_kernel::store::{CRYPT_HEADER, MemoryStore};

    use super::*;
    use crate::switches::{ContextSwitch, Switch};

    const STORE: &str = "/stores/s";

    /// A machine whose local.toml is `local`, store paths resolved as written.
    struct Machine(Result<Vec<u8>, ReadError>);

    impl MachineConfig for Machine {
        fn read_local(&self) -> Result<Vec<u8>, ReadError> {
            self.0.clone()
        }

        fn store_key(&self, path: &Path) -> PathBuf {
            path.components().collect()
        }
    }

    fn none() -> Machine {
        Machine(Err(ReadError::Missing))
    }

    fn resolve(store: Option<&str>, local: Option<&str>) -> Resolved {
        Resolved::resolve(store, local, Path::new(STORE), &none(), BuiltinFields::default())
    }

    #[test]
    fn no_file_is_every_default() {
        let r = resolve(None, None);
        assert!(r.ok() && r.notes().is_empty() && r.warnings().is_empty());
        assert_eq!(r, Resolved::defaults());
        for e in r.entries() {
            assert_eq!((&e.value, e.source), (&e.key.default, Layer::Default), "{}", e.key.key);
        }
        assert_eq!(r.entries().len(), registry::keys().len());
    }

    #[test]
    fn each_layer_sets_what_it_may_and_says_so() {
        let r = resolve(
            Some("[quiet]\nordinary = 10\n[notify]\nat = \"09:00\"\ndays = [\"tue\"]\n"),
            Some("[stores.\"/stores/s\".notify]\nat = \"08:00\"\n"),
        );
        assert!(r.ok());
        assert_eq!((r.value("quiet.ordinary"), r.source("quiet.ordinary")), (&Value::Int(10), Layer::Store));
        assert_eq!((r.value("quiet.focus"), r.source("quiet.focus")), (&Value::Int(21), Layer::Default));
        assert_eq!((r.value("notify.at"), r.source("notify.at")), (&Value::Str("08:00".into()), Layer::Local));
        assert_eq!(r.source("notify.days"), Layer::Store);
        assert_eq!(Layer::Local.to_string(), "local.toml");
    }

    #[test]
    fn a_file_with_a_problem_contributes_nothing_and_the_other_still_does() {
        let r =
            resolve(Some("[quiet]\nfocus = 5\nbogus = 1\n"), Some("[stores.\"/stores/s\".tasks]\nenabled = false\n"));
        assert!(!r.ok());
        assert_eq!(r.source("quiet.focus"), Layer::Default);
        assert_eq!(r.source("tasks.enabled"), Layer::Local);
        assert_eq!((r.errors().len(), r.local_errors().len()), (1, 0));
        let r = resolve(Some("[quiet]\nfocus = 5\n"), Some("[stuff]\n"));
        assert_eq!(r.source("quiet.focus"), Layer::Store);
        let problems: Vec<String> = r.problems().map(ToString::to_string).collect();
        assert_eq!(
            problems,
            ["local.toml: stuff: unknown table — local.toml holds [stores.\"<absolute store path>\"] tables"]
        );
    }

    #[test]
    fn the_switches_are_read_from_the_values_in_force() {
        let r = resolve(Some("[contexts]\nmeetings = \"off\"\n"), None);
        assert_eq!(r.switch(ContextSwitch::Meetings), Switch::Off);
        assert_eq!(r.switch(ContextSwitch::Workspaces), Switch::Auto);
    }

    #[test]
    fn loading_reads_both_files_and_stops_on_one_that_cannot_be_read() {
        let files = MemoryStore::new().with(STORE_FILE, "[quiet]\nfocus = 5\n");
        let local = Machine(Ok(b"[stores.\"/stores/s\".notify]\nenabled = false\n".to_vec()));
        let r = load(&files, &local, Path::new(STORE), BuiltinFields::default()).expect("both read");
        assert_eq!((r.source("quiet.focus"), r.source("notify.enabled")), (Layer::Store, Layer::Local));
        assert_eq!(
            load(&MemoryStore::new(), &none(), Path::new(STORE), BuiltinFields::default()),
            Ok(Resolved::defaults())
        );
        let locked = MemoryStore::new().with(STORE_FILE, CRYPT_HEADER);
        assert_eq!(
            load(&locked, &none(), Path::new(STORE), BuiltinFields::default()),
            Err(Unavailable::Locked { file: "pinax.toml" })
        );
        let why = |machine: Machine| {
            load(&files, &machine, Path::new(STORE), BuiltinFields::default()).err().map(|e| e.to_string())
        };
        assert_eq!(
            why(Machine(Ok(CRYPT_HEADER.to_vec()))).as_deref(),
            Some("local.toml: still ciphertext — run `pinax encrypt --unlock`")
        );
        assert_eq!(why(Machine(Ok(b"\xff".to_vec()))).as_deref(), Some("local.toml: cannot be read: not UTF-8 text"));
        assert_eq!(
            why(Machine(Err(ReadError::Unreadable("Is a directory".into())))).as_deref(),
            Some("local.toml: cannot be read: Is a directory")
        );
        let unreadable = MemoryStore::new().with_unreadable(STORE_FILE, "Is a directory");
        let e = load(&unreadable, &none(), Path::new(STORE), BuiltinFields::default()).err().map(|e| e.to_string());
        assert_eq!(e.as_deref(), Some("pinax.toml: cannot be read: Is a directory"));
    }

    #[test]
    fn a_check_finds_the_store_s_errors_and_this_machine_s_warnings() {
        let files = MemoryStore::new().with(STORE_FILE, "[quiet]\nfocus = -1\n[schema]\nextra_fields = [\"mood\"]\n");
        let local = format!("[stores.\"{STORE}\".limits.focus]\nmax = 1\n");
        let config = load(&files, &Machine(Ok(local.into_bytes())), Path::new(STORE), BuiltinFields::default())
            .expect("readable");
        let severities: Vec<Severity> = config.findings().iter().map(|f| f.severity).collect();
        assert_eq!(severities, [Severity::Error, Severity::Warning]);
        assert!(config.extra_fields().is_empty(), "a file with a problem contributes nothing");
        let files = MemoryStore::new().with(STORE_FILE, "[schema]\nextra_fields = [\"mood\"]\n");
        let config = load(&files, &none(), Path::new(STORE), BuiltinFields::default()).expect("readable");
        assert_eq!(config.extra_fields(), BTreeSet::from(["mood".to_owned()]));
        let locked = MemoryStore::new().with(STORE_FILE, CRYPT_HEADER);
        let unavailable = load(&locked, &none(), Path::new(STORE), BuiltinFields::default()).expect_err("unreadable");
        assert_eq!(unavailable.findings().iter().map(Finding::is_error).collect::<Vec<_>>(), [true]);
    }
}
