use std::fmt;
use std::path::{Path, PathBuf};

use crate::ports::MachineConfig;
use crate::registry::{self, Scope};
use crate::validate::{
    self, BuiltinFields, ConfigError, ConfigWarning, LOCAL_NAME, Place, Problem, StoreValues, check_value, flatten,
};

#[derive(Debug, Default)]
pub(crate) struct LocalLayer {
    pub values: Option<StoreValues>,
    pub errors: Vec<ConfigError>,
    pub concern: Option<ConfigError>,
    pub warnings: Vec<ConfigWarning>,
    pub notes: Vec<NoTable>,
    pub leftovers: Vec<Leftover>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leftover {
    store: String,
    name: &'static str,
    under: Vec<String>,
    header: bool,
}

impl fmt::Display for Leftover {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Leftover { store, name, under, header } = self;
        let under: Vec<String> = under.iter().map(|k| format!("`{k}`")).collect();
        let under = match under.is_empty() {
            true => String::new(),
            false => format!(" and the {} under it", under.join(", ")),
        };
        match header {
            true => write!(f, "delete [stores.\"{store}\".{name}]{under}"),
            false => write!(f, "delete `{name}`{under} from [stores.\"{store}\"]"),
        }
    }
}

fn leftovers(text: &str, store: &str, table: &toml::Table) -> Vec<Leftover> {
    let document = toml_edit::Document::parse(text).ok();
    let header = |name: &str| {
        let item = document.as_ref().and_then(|d| d.get("stores")?.get(store)?.get(name)?.as_table());
        item.is_some_and(|t| t.span().is_some() && !t.is_dotted() && !t.is_implicit())
    };
    let held = registry::CLEARED_OF_MACHINE.iter().filter_map(|&name| Some((name, table.get(name)?)));
    held.map(|(name, value)| {
        let under = value.as_table().map(|t| t.keys().cloned().collect()).unwrap_or_default();
        Leftover { store: store.to_owned(), name, under, header: header(name) }
    })
    .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoTable {
    store: String,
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

pub(crate) fn read(text: &str, store: &Path, machine: &dyn MachineConfig) -> LocalLayer {
    let mut layer = LocalLayer::default();
    let table = match validate::parse(LOCAL_NAME, text) {
        Ok(table) => table,
        Err(e) => {
            layer.concern = Some(e.clone());
            layer.errors.push(e);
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
    let mut concern = (!layer.errors.is_empty()).then_some(0);
    for (path, value) in stores {
        let named = Place::local_table(path);
        let is_elsewhere = path.starts_with('/') && machine.store_key(Path::new(path)) != here;
        let toml::Value::Table(inner) = value else {
            if !is_elsewhere {
                concern.get_or_insert(layer.errors.len());
            }
            layer.errors.push(named.error(Problem::TableExpected { got: crate::value::toml_type(value) }));
            continue;
        };
        let mut key = None;
        if !path.starts_with('/') {
            concern.get_or_insert(layer.errors.len());
            layer.errors.push(named.error(Problem::NotAbsolute));
        } else {
            let resolved = machine.store_key(Path::new(path));
            if let Some((_, other)) = seen.iter().find(|(k, _)| *k == resolved) {
                if resolved == here {
                    concern.get_or_insert(layer.errors.len());
                    own_errors = true;
                }
                layer.errors.push(named.error(Problem::SameStore { other: (*other).to_owned() }));
                continue;
            }
            seen.push((resolved.clone(), path));
            key = Some(resolved);
        }
        let own = key.as_ref() == Some(&here);
        let place = if own { Place::local() } else { named };
        let before = layer.errors.len();
        let warned = layer.warnings.len();
        let good = machine_values(inner, &place, &mut layer);
        if !own {
            layer.warnings.truncate(warned);
        }
        if own {
            layer.leftovers = leftovers(text, path, inner);
            mine = Some(good);
            if layer.errors.len() > before {
                concern.get_or_insert(before);
                own_errors = true;
            }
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
    layer.concern = concern.and_then(|first| layer.errors.get(first)).cloned();
    layer
}

fn machine_values(table: &toml::Table, place: &Place, layer: &mut LocalLayer) -> StoreValues {
    let mut flat = Vec::new();
    flatten(table, "", place, registry::CLEARED_OF_MACHINE, &mut flat, &mut layer.errors, &mut layer.warnings);
    let mut good = StoreValues::new();
    for (key, raw) in flat {
        if key.scope == Scope::Store {
            layer.errors.push(place.error(Problem::NotAMachineKey { key: key.key }));
            continue;
        }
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
    fn only_a_problem_inside_another_store_s_own_table_is_no_concern_of_this_store() {
        let concern = |text: &str| read_here(text).concern.map(|error| error.to_string());
        let sound = "[stores.\"/stores/s\".notify]\nenabled = false\n";
        let elsewhere = "[stores.\"/o\".notify]\nbogus = 1\n[stores.\"/o/.\"]\n[stores]\n\"/p\" = 1\n";
        for harmless in ["", sound, elsewhere] {
            assert_eq!(concern(harmless), None, "{harmless}");
        }
        assert_eq!(concern(&format!("{elsewhere}{sound}")), None);
        for (wrong, why) in [
            ("[web]\nagent = \"a\"\n", "local.toml: "),
            ("[stores.\"~/s\".web]\nagent = \"a\"\n", "local.toml: stores.\"~/s\": "),
            ("[stores.\"/link\".web]\nagent = \"a\"\n", "local.toml: stores.\"/"),
            ("[stores.\"/stores/s\".web]\nmine = 1\n", "local.toml: "),
        ] {
            let told = concern(&format!("{wrong}{sound}")).unwrap_or_default();
            assert!(told.starts_with(why), "{wrong} gave {told:?}");
        }
        assert!(concern("[stores").is_some());
        assert!(concern("stores = 3").is_some());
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
