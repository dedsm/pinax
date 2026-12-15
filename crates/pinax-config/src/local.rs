//! This machine's local.toml (brain.py's `_config_from_texts` for the machine's file): `[stores."<absolute store
//! path>"]` tables, each holding the machine keys for the store it names.
//!
//! Every table is validated, not only this store's: a mistyped path or value is reported on every machine that reads
//! the file, never silently dropped. Only a problem in this store's own table (or a second table naming it) discards
//! that table, though: a typo under another store's path must not switch this one's machine settings back to the
//! defaults.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::ports::MachineConfig;
use crate::registry::Scope;
use crate::validate::{
    self, BuiltinFields, ConfigError, ConfigWarning, LOCAL_NAME, Place, Problem, StoreValues, check_value, flatten,
};

/// What local.toml gives this store.
#[derive(Debug, Default)]
pub(crate) struct LocalLayer {
    /// The values this store's table sets, when it has one without a problem.
    pub values: Option<StoreValues>,
    /// The file's problems, in the order found, whichever table they are in.
    pub errors: Vec<ConfigError>,
    /// The retired keys it holds.
    pub warnings: Vec<ConfigWarning>,
    /// That no table names this store.
    pub notes: Vec<NoTable>,
}

/// local.toml has no table for this store, so its machine keys keep their defaults: said by `config` alone, since a
/// machine may hold a local.toml for one store and not another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoTable {
    /// The store, as the run named it.
    store: String,
    /// The paths the file's tables name, sorted.
    named: Vec<String>,
}

impl fmt::Display for NoTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{LOCAL_NAME}: no [stores.\"{}\"] table matches this store, so its machine keys keep their defaults",
            self.store
        )?;
        if !self.named.is_empty() {
            write!(f, " (it names {})", self.named.join(", "))?;
        }
        Ok(())
    }
}

/// What local.toml, holding `text`, gives the store at `store`, matching store paths as `machine` resolves them.
pub(crate) fn read(text: &str, store: &Path, machine: &dyn MachineConfig) -> LocalLayer {
    let mut layer = LocalLayer::default();
    let table: toml::Table = match text.parse() {
        Ok(table) => table,
        Err(e) => {
            layer.errors.push(validate::syntax(LOCAL_NAME, text, &e));
            return layer;
        }
    };
    let top = Place::local();
    for name in table.keys().filter(|name| *name != "stores") {
        layer.errors.push(top.error(Problem::LocalTable { name: name.clone() }));
    }
    let empty = toml::Table::new();
    let stores = match table.get("stores") {
        None => &empty,
        Some(toml::Value::Table(stores)) => stores,
        Some(other) => {
            let got = crate::value::toml_type(other);
            layer.errors.push(top.error(Problem::NotATable { path: "stores".to_owned(), got }));
            &empty
        }
    };
    let here = machine.store_key(store);
    let mut seen: Vec<(PathBuf, &str)> = Vec::new();
    let (mut mine, mut own_errors) = (None, false);
    for (path, value) in stores {
        let named = Place::local_table(path);
        let toml::Value::Table(inner) = value else {
            layer.errors.push(named.error(Problem::TableExpected { got: crate::value::toml_type(value) }));
            continue;
        };
        let mut key = None;
        if !path.starts_with('/') {
            layer.errors.push(named.error(Problem::NotAbsolute));
        } else {
            let resolved = machine.store_key(Path::new(path));
            if let Some((_, other)) = seen.iter().find(|(k, _)| *k == resolved) {
                layer.errors.push(named.error(Problem::SameStore { other: (*other).to_owned() }));
                own_errors = own_errors || resolved == here;
                continue;
            }
            seen.push((resolved.clone(), path));
            key = Some(resolved);
        }
        let own = key.as_ref() == Some(&here);
        let place = if own { Place::local() } else { named };
        let before = layer.errors.len();
        let good = machine_values(inner, &place, &mut layer);
        if own {
            mine = Some(good);
            own_errors = own_errors || layer.errors.len() > before;
        }
    }
    match mine {
        None => {
            let mut named: Vec<String> = stores.keys().cloned().collect();
            named.sort_unstable();
            layer.notes.push(NoTable { store: store.display().to_string(), named });
        }
        Some(values) if !own_errors => layer.values = Some(values),
        Some(_) => {}
    }
    layer
}

/// The machine keys `table`, a store's table at `place`, sets, with an error in `layer` for every other key and every
/// value off its rule (brain's `_validate_config_values` with `allowed=MACHINE_KEYS`).
fn machine_values(table: &toml::Table, place: &Place, layer: &mut LocalLayer) -> StoreValues {
    let mut flat = Vec::new();
    flatten(table, "", place, &mut flat, &mut layer.errors, &mut layer.warnings);
    let mut good = StoreValues::new();
    for (key, raw) in flat {
        if key.scope == Scope::Store {
            layer.errors.push(place.error(Problem::NotAMachineKey { key: key.key }));
            continue;
        }
        // A store's table holds machine keys only, so no frontmatter field's name reaches this check.
        match check_value(key, raw, BuiltinFields::default()) {
            Ok(value) => {
                good.insert(key.key, value);
            }
            Err(why) => layer.errors.push(place.error(Problem::BadValue { key: key.key, why })),
        }
    }
    good
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;
    use pinax_kernel::store::ReadError;

    /// A machine whose store paths resolve as written, but for trailing slashes and one link.
    struct Machine;

    impl MachineConfig for Machine {
        fn read_local(&self) -> Result<Vec<u8>, ReadError> {
            Err(ReadError::Missing)
        }

        fn store_key(&self, path: &Path) -> PathBuf {
            if path == Path::new("/link") { PathBuf::from("/stores/s") } else { path.components().collect() }
        }
    }

    const STORE: &str = "/stores/s";

    fn read_here(text: &str) -> LocalLayer {
        read(text, Path::new(STORE), &Machine)
    }

    fn errors(layer: &LocalLayer) -> Vec<String> {
        layer.errors.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn this_stores_table_sets_its_machine_keys() {
        let layer = read_here("[stores.\"/stores/s\".notify]\nat = \"08:00\"\n");
        assert_eq!(errors(&layer), Vec::<String>::new());
        assert!(layer.notes.is_empty());
        let values = layer.values.expect("this store's values");
        assert_eq!(values.get("notify.at"), Some(&Value::Str("08:00".into())));
    }

    #[test]
    fn a_link_or_a_trailing_slash_names_the_store() {
        for path in ["/link", "/stores/s/"] {
            let layer = read_here(&format!("[stores.\"{path}\".tasks]\nenabled = false\n"));
            assert!(layer.values.is_some_and(|v| v.get("tasks.enabled") == Some(&Value::Bool(false))), "{path}");
        }
    }

    #[test]
    fn a_problem_in_this_stores_table_discards_it_and_another_stores_does_not() {
        let layer = read_here("[stores.\"/stores/s\".notify]\nenabled = false\nat = \"9:30\"\n");
        assert_eq!(layer.values, None);
        assert_eq!(errors(&layer).len(), 1);
        let layer = read_here("[stores.\"/stores/s\".notify]\nenabled = false\n[stores.\"/o\".notify]\nbogus = 1\n");
        assert!(layer.values.is_some());
        assert_eq!(errors(&layer), ["local.toml: stores.\"/o\": notify.bogus: unknown key"]);
    }

    #[test]
    fn a_second_table_for_this_store_discards_both() {
        let layer =
            read_here("[stores.\"/stores/s\".notify]\nat = \"08:00\"\n[stores.\"/link\".notify]\nat = \"09:00\"\n");
        assert_eq!(layer.values, None);
        assert_eq!(errors(&layer), ["local.toml: stores.\"/link\": names the same store as stores.\"/stores/s\""]);
    }

    #[test]
    fn no_table_for_this_store_is_a_note_naming_the_others() {
        let layer = read_here("[stores.\"/z\".notify]\nat = \"08:00\"\n[stores.\"/a\"]\n");
        assert_eq!(layer.values, None);
        let notes: Vec<String> = layer.notes.iter().map(ToString::to_string).collect();
        assert_eq!(
            notes,
            ["local.toml: no [stores.\"/stores/s\"] table matches this store, so its machine keys keep their \
              defaults (it names /a, /z)"]
        );
        let layer = read_here("");
        assert_eq!(layer.notes.len(), 1);
        assert!(layer.notes[0].to_string().ends_with("keep their defaults"));
    }
}
