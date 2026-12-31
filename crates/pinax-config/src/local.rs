use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::store::ReadError;

use crate::ports::MachineConfig;
use crate::registry::{self, Scope};
use crate::validate::{
    self, BuiltinFields, ConfigError, ConfigWarning, LOCAL_NAME, Place, Problem, StoreValues, Unavailable, check_value,
    flatten,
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

const STORE: &str = "store";
const FETCH_TIMEOUT: &str = "fetch_timeout";
const LOOK_FOR_UPDATES: &str = "look_for_updates";
const BEFORE_THE_STORES: [&str; 3] = [STORE, FETCH_TIMEOUT, LOOK_FOR_UPDATES];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub store: Result<Option<PathBuf>, String>,
    pub fetch_timeout: Option<u32>,
    pub look_for_updates: bool,
}

pub fn said_of_the_machine(machine: &dyn MachineConfig) -> Said {
    let read = machine.read_local().and_then(|bytes| String::from_utf8(bytes).map_err(|_| ReadError::NotText));
    let text = Unavailable::text_of(LOCAL_NAME, read).map_err(|why| why.to_string());
    let table = text.and_then(|text| {
        validate::parse(LOCAL_NAME, text.as_deref().unwrap_or_default()).map_err(|why| why.to_string())
    });
    match table {
        Err(why) => Said { store: Err(why), fetch_timeout: None, look_for_updates: false },
        Ok(table) => Said {
            store: store_of(&table).map_err(|why| why.to_string()),
            fetch_timeout: fetch_timeout_of(&table).ok().flatten(),
            look_for_updates: looks_for_updates(&table).unwrap_or(false),
        },
    }
}

fn edited(machine: &dyn MachineConfig) -> Result<toml_edit::DocumentMut, String> {
    let text = match machine.read_local() {
        Err(ReadError::Missing) => String::new(),
        read => {
            let read = read.and_then(|bytes| String::from_utf8(bytes).map_err(|_| ReadError::NotText));
            read.map_err(|why| why.to_string())?
        }
    };
    text.parse().map_err(|why: toml_edit::TomlError| why.message().to_owned())
}

pub fn can_be_edited(machine: &dyn MachineConfig) -> Result<(), String> {
    edited(machine)?;
    machine.can_be_written()
}

// D-100
pub fn name_the_store(machine: &dyn MachineConfig, place: &str) -> Result<(), String> {
    writes(machine, STORE, place.into())
}

// D-106
pub fn look_for_updates(machine: &dyn MachineConfig, is_on: bool) -> Result<(), String> {
    can_be_edited(machine)?;
    writes(machine, LOOK_FOR_UPDATES, is_on.into())
}

pub(crate) fn put(table: &mut dyn toml_edit::TableLike, name: &str, mut said: toml_edit::Value) {
    match table.get_mut(name).and_then(toml_edit::Item::as_value_mut) {
        Some(held) => {
            *said.decor_mut() = held.decor().clone();
            *held = said;
        }
        None => drop(table.insert(name, toml_edit::Item::Value(said))),
    }
}

fn writes(machine: &dyn MachineConfig, name: &str, said: toml_edit::Value) -> Result<(), String> {
    let mut document = edited(machine)?;
    put(document.as_table_mut(), name, said);
    machine.write_local(document.to_string().as_bytes())
}

fn store_of(table: &toml::Table) -> Result<Option<PathBuf>, ConfigError> {
    let Some(value) = table.get(STORE) else { return Ok(None) };
    let path = value.as_str().filter(|text| text.starts_with('/') || text.starts_with("~/"));
    path.map(|text| Some(PathBuf::from(text))).ok_or_else(|| Place::local().error(Problem::NotAPath { name: STORE }))
}

fn fetch_timeout_of(table: &toml::Table) -> Result<Option<u32>, ConfigError> {
    let Some(value) = table.get(FETCH_TIMEOUT) else { return Ok(None) };
    let seconds = value.as_integer().and_then(|seconds| u32::try_from(seconds).ok());
    seconds.map(Some).ok_or_else(|| Place::local().error(Problem::NotSeconds { name: FETCH_TIMEOUT }))
}

fn looks_for_updates(table: &toml::Table) -> Result<bool, ConfigError> {
    let Some(value) = table.get(LOOK_FOR_UPDATES) else { return Ok(true) };
    value.as_bool().ok_or_else(|| Place::local().error(Problem::NotASwitch { name: LOOK_FOR_UPDATES }))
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
    for name in table.keys().filter(|name| *name != "stores" && !BEFORE_THE_STORES.contains(&name.as_str())) {
        layer.errors.push(top.error(Problem::LocalTable { name: name.clone() }));
    }
    layer.errors.extend(store_of(&table).err());
    layer.errors.extend(fetch_timeout_of(&table).err());
    layer.errors.extend(looks_for_updates(&table).err());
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
        None if stores.is_empty() && BEFORE_THE_STORES.iter().any(|name| table.contains_key(*name)) => {}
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

    struct Machine;

    impl MachineConfig for Machine {
        fn read_local(&self) -> Result<Vec<u8>, ReadError> {
            Err(ReadError::Missing)
        }

        fn can_be_written(&self) -> Result<(), String> {
            Err("nothing is written here".to_owned())
        }

        fn write_local(&self, _bytes: &[u8]) -> Result<(), String> {
            self.can_be_written()
        }

        fn store_key(&self, path: &Path) -> PathBuf {
            if path == Path::new("/link") { PathBuf::from("/stores/s") } else { path.components().collect() }
        }
    }

    const HERE: &str = "/stores/s";

    struct Holds(Result<&'static str, ReadError>);

    impl MachineConfig for Holds {
        fn read_local(&self) -> Result<Vec<u8>, ReadError> {
            self.0.clone().map(|text| text.as_bytes().to_vec())
        }

        fn can_be_written(&self) -> Result<(), String> {
            Err("nothing is written here".to_owned())
        }

        fn write_local(&self, _bytes: &[u8]) -> Result<(), String> {
            self.can_be_written()
        }

        fn store_key(&self, path: &Path) -> PathBuf {
            path.to_path_buf()
        }
    }

    #[test]
    fn what_stands_before_the_stores_is_the_machine_s_and_a_fault_there_is_told() {
        let of = |text| said_of_the_machine(&Holds(Ok(text)));
        let all = of("store = \"~/notes\"\nfetch_timeout = 9\n[stores.\"/o\"]\n");
        assert_eq!(
            all,
            Said { store: Ok(Some(PathBuf::from("~/notes"))), fetch_timeout: Some(9), look_for_updates: true }
        );
        let nothing = Said { store: Ok(None), fetch_timeout: None, look_for_updates: true };
        assert_eq!(said_of_the_machine(&Holds(Err(ReadError::Missing))), nothing);
        for (wrong, why) in [
            ("store = \"notes\"", "store: not a path in quotes that starts with / or ~/"),
            ("store = 1", "store: not a path in quotes that starts with / or ~/"),
            ("fetch_timeout = -1", "fetch_timeout: not a whole number of seconds"),
            ("look_for_updates = 0", "look_for_updates: not true or false"),
        ] {
            assert_eq!(errors(&read_here(wrong)), [format!("local.toml: {why}")]);
        }
        for (text, is_on) in
            [("", true), ("look_for_updates = false", false), ("look_for_updates = 0", false), ("store = ", false)]
        {
            assert_eq!(of(text).look_for_updates, is_on, "{text}");
        }
        assert!(of("store = 1").store.is_err());
        let why = of("store = ").store.expect_err("a fault");
        assert!(why.starts_with("local.toml:1:"), "{why}");
        assert!(said_of_the_machine(&Holds(Err(ReadError::Unreadable("no".to_owned())))).store.is_err());
        let layer = read_here("store = \"/stores/s\"\n");
        assert!(layer.errors.is_empty() && layer.notes.is_empty(), "{layer:?}");
    }

    fn read_here(text: &str) -> LocalLayer {
        read(text, Path::new(HERE), &Machine)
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

    struct Written(std::cell::RefCell<Option<String>>);

    impl MachineConfig for Written {
        fn read_local(&self) -> Result<Vec<u8>, ReadError> {
            self.0.borrow().clone().map(String::into_bytes).ok_or(ReadError::Missing)
        }

        fn can_be_written(&self) -> Result<(), String> {
            Ok(())
        }

        fn write_local(&self, bytes: &[u8]) -> Result<(), String> {
            *self.0.borrow_mut() = Some(String::from_utf8(bytes.to_vec()).expect("text"));
            Ok(())
        }

        fn store_key(&self, path: &Path) -> PathBuf {
            path.to_path_buf()
        }
    }

    #[test]
    fn the_store_is_named_and_all_else_that_is_written_there_stays() {
        let named = |was: Option<&str>| {
            let machine = Written(std::cell::RefCell::new(was.map(str::to_owned)));
            name_the_store(&machine, "~/a \"b\"").expect("written");
            assert_eq!(said_of_the_machine(&machine).store, Ok(Some(PathBuf::from("~/a \"b\""))));
            machine.0.take().expect("a file")
        };
        let place = "store = '~/a \"b\"'";
        assert_eq!(named(None), format!("{place}\n"));
        assert_eq!(
            named(Some("# mine\nstore   =   '/x' # here\n\n[stores.\"/x\"] # one\n")),
            "# mine\nstore   =   '~/a \"b\"' # here\n\n[stores.\"/x\"] # one\n"
        );
        let with_none = named(Some("fetch_timeout = 9 # slow\n\n# of one store\n[stores.\"/x\"]\n"));
        assert_eq!(with_none, format!("fetch_timeout = 9 # slow\n{place}\n\n# of one store\n[stores.\"/x\"]\n"));
        let broken = Written(std::cell::RefCell::new(Some("store = ".to_owned())));
        assert!(can_be_edited(&broken).is_err() && name_the_store(&broken, "/x").is_err());
        assert_eq!(broken.0.take().as_deref(), Some("store = "));
    }
}
