use std::collections::BTreeMap;
use std::fmt;

use pinax_kernel::date::Date;
use pinax_kernel::difflib;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;

use crate::registry::{self, ConfigKey, Items, Rule, Scope};
use crate::toml_error::{self, SyntaxError};
use crate::value::{Value, toml_type};

pub(crate) const STORE_NAME: &str = "pinax.toml";

pub(crate) const LOCAL_NAME: &str = "local.toml";

pub const STORE_FILE: RelPath = RelPath::from_static(STORE_NAME);

const NEAR_MISS: f32 = 0.6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unavailable {
    Locked { file: &'static str },
    Unreadable { file: &'static str, error: ReadError },
}

impl Unavailable {
    pub(crate) fn text_of(file: &'static str, read: Result<String, ReadError>) -> Result<Option<String>, Unavailable> {
        match read {
            Ok(text) => Ok(Some(text)),
            Err(ReadError::Missing) => Ok(None),
            Err(ReadError::Locked) => Err(Unavailable::Locked { file }),
            Err(error) => Err(Unavailable::Unreadable { file, error }),
        }
    }
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unavailable::Locked { file } => write!(f, "{file}: still ciphertext — run `pinax encrypt --unlock`"),
            Unavailable::Unreadable { file, error: ReadError::Unreadable(why) } => {
                write!(f, "{file}: cannot be read: {why}")
            }
            Unavailable::Unreadable { file, error } => write!(f, "{file}: cannot be read: {error}"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltinFields<'a>(pub &'a [&'a str]);

impl BuiltinFields<'_> {
    fn contains(&self, name: &str) -> bool {
        self.0.contains(&name)
    }
}

pub type StoreValues = BTreeMap<&'static str, Value>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Validated {
    pub values: StoreValues,
    pub errors: Vec<ConfigError>,
    pub warnings: Vec<ConfigWarning>,
}

impl Validated {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

pub fn validate(text: &str, builtin: BuiltinFields<'_>) -> Validated {
    let place = Place::store();
    let mut found = Validated { values: StoreValues::new(), errors: Vec::new(), warnings: Vec::new() };
    let table = match parse(STORE_NAME, text) {
        Ok(table) => table,
        Err(e) => {
            found.errors.push(e);
            return found;
        }
    };
    let mut flat = Vec::new();
    flatten(&table, "", &place, registry::CLEARED_OF_STORE, &mut flat, &mut found.errors, &mut found.warnings);
    for local in registry::keys().iter().filter(|k| k.scope == Scope::LocalOnly) {
        if flat.iter().any(|(k, _)| k.key == local.key) {
            flat.retain(|(k, _)| k.key != local.key);
            found.errors.push(place.error(Problem::NotAStoreKey { key: local.key }));
        }
    }
    let mut values = StoreValues::new();
    for (key, raw) in flat {
        match check_value(key, raw, builtin) {
            Ok(value) => {
                values.insert(key.key, value);
            }
            Err(why) => found.errors.push(place.error(Problem::BadValue { key: key.key, why })),
        }
    }
    if found.errors.is_empty() {
        found.errors.extend(cross_key(&values).into_iter().map(|broken| place.error(Problem::Rule(broken))));
    }
    if found.errors.is_empty() {
        found.values = values;
    }
    found
}

pub(crate) fn parse(file: &'static str, text: &str) -> Result<toml::Table, ConfigError> {
    let syntax = |error| ConfigError { place: Place { file, table: None }, problem: Problem::Syntax(error) };
    let table: toml::Table = text.parse().map_err(|e| syntax(toml_error::locate(text, &e)))?;
    match toml_error::no_such_date(text) {
        Some(error) => Err(syntax(error)),
        None => Ok(table),
    }
}

pub(crate) fn flatten<'t>(
    table: &'t toml::Table,
    prefix: &str,
    place: &Place,
    cleared: &[&'static str],
    out: &mut Vec<(&'static ConfigKey, &'t toml::Value)>,
    errors: &mut Vec<ConfigError>,
    warnings: &mut Vec<ConfigWarning>,
) {
    let children = registry::children(prefix);
    for (name, value) in table {
        let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}.{name}") };
        if let Some(&name) = cleared.iter().find(|c| **c == path) {
            warnings.push(ConfigWarning { place: place.clone(), name });
        } else if !children.contains(&name.as_str()) {
            let suggestion = difflib::close_matches(name, &children, 1, NEAR_MISS)
                .first()
                .map(|near| if prefix.is_empty() { (*near).to_owned() } else { format!("{prefix}.{near}") });
            errors.push(place.error(Problem::Unknown { path, table: value.is_table(), suggestion }));
        } else if let Some(key) = registry::key(&path) {
            out.push((key, value));
        } else if let toml::Value::Table(inner) = value {
            flatten(inner, &path, place, cleared, out, errors, warnings);
        } else {
            errors.push(place.error(Problem::NotATable { path, got: toml_type(value) }));
        }
    }
}

pub(crate) fn check_value(key: &ConfigKey, raw: &toml::Value, builtin: BuiltinFields<'_>) -> Result<Value, ValueError> {
    let wrong = |expected| ValueError::Type { expected, got: toml_type(raw) };
    match &key.rule {
        Rule::Int { lo, hi } => {
            let n = raw.as_integer().ok_or_else(|| wrong("integer"))?;
            if !(*lo..=*hi).contains(&n) {
                return Err(ValueError::Range { lo: *lo, hi: *hi, got: n });
            }
            Ok(Value::Int(n))
        }
        Rule::Bool => raw.as_bool().map(Value::Bool).ok_or_else(|| wrong("boolean")),
        Rule::Choice { choices } => {
            let s = raw.as_str().ok_or_else(|| wrong("string"))?;
            if !choices.contains(&s) {
                return Err(ValueError::Choice { choices, got: s.to_owned() });
            }
            Ok(Value::Str(s.to_owned()))
        }
        Rule::Text { pattern, allow_empty } => {
            let s = raw.as_str().ok_or_else(|| wrong("string"))?;
            if !(*allow_empty && s.is_empty()) && !pattern.matches(s) {
                return Err(ValueError::Pattern { value: s.to_owned(), pattern: pattern.to_string() });
            }
            Ok(Value::Str(s.to_owned()))
        }
        Rule::Date => match raw {
            toml::Value::Datetime(toml::value::Datetime { date: Some(d), time: None, offset: None }) => {
                let date = Date::new(i32::from(d.year), d.month, d.day).map_err(|_| ValueError::NoSuchDate)?;
                Ok(Value::Date(Some(date)))
            }
            _ => Err(ValueError::NotADate { got: toml_type(raw) }),
        },
        Rule::List(rule) => {
            let array = raw.as_array().ok_or_else(|| wrong("array"))?;
            if rule.nonempty && array.is_empty() {
                return Err(ValueError::Empty);
            }
            let mut items = Vec::with_capacity(array.len());
            for (i, item) in array.iter().enumerate() {
                let index = i + 1;
                let s = item.as_str().ok_or(ValueError::ItemType { index, got: toml_type(item) })?;
                match &rule.items {
                    Items::Subset(of) if !of.contains(&s) => {
                        return Err(ValueError::ItemChoice { item: s.to_owned(), choices: of });
                    }
                    Items::Matching(pattern) | Items::FieldName(pattern) if !pattern.matches(s) => {
                        return Err(ValueError::ItemPattern { item: s.to_owned(), pattern: pattern.to_string() });
                    }
                    Items::Label if registry::label(s).is_none() => {
                        let pattern = registry::LABEL_FORM.to_owned();
                        return Err(ValueError::ItemPattern { item: s.to_owned(), pattern });
                    }
                    Items::FieldName(_) if builtin.contains(s) => {
                        return Err(ValueError::BuiltinField { item: s.to_owned() });
                    }
                    Items::Subset(_) | Items::Matching(_) | Items::FieldName(_) | Items::Label => {}
                }
                items.push(s.to_owned());
            }
            Ok(Value::List(items))
        }
    }
}

fn cross_key(values: &StoreValues) -> Vec<RuleBroken> {
    let get = |name: &str| values.get(name).or_else(|| registry::key(name).map(|k| &k.default));
    let text = |name| get(name).and_then(Value::as_str).unwrap_or_default();
    let int = |name| get(name).and_then(Value::as_int).unwrap_or_default();
    let mut broken = Vec::new();
    let (owed, waiting) = (text("tasks.owed_tag"), text("tasks.waiting_tag"));
    if !owed.is_empty() && owed == waiting {
        broken.push(RuleBroken::SameTag { tag: owed.to_owned() });
    }
    let anchored = get("reviews.anchor").and_then(Value::as_date).is_some();
    if anchored == text("reviews.cycle").is_empty() {
        broken.push(RuleBroken::AnchorWithoutCycle);
    }
    let (reserve, pick) = (int("day.focus_reserve"), int("day.pick_max"));
    if reserve > pick {
        broken.push(RuleBroken::ReserveOverPick { reserve, pick });
    }
    broken
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    file: &'static str,
    table: Option<String>,
}

impl Place {
    pub(crate) fn store() -> Place {
        Place { file: STORE_NAME, table: None }
    }

    pub(crate) fn local() -> Place {
        Place { file: LOCAL_NAME, table: None }
    }

    pub(crate) fn local_table(path: &str) -> Place {
        Place { file: LOCAL_NAME, table: Some(path.to_owned()) }
    }

    pub(crate) fn error(&self, problem: Problem) -> ConfigError {
        ConfigError { place: self.clone(), problem }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.file)?;
        match &self.table {
            Some(path) => write!(f, "stores.\"{path}\": "),
            None => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    place: Place,
    problem: Problem,
}

impl ConfigError {
    pub fn problem(&self) -> &Problem {
        &self.problem
    }

    pub fn file(&self) -> &'static str {
        self.place.file
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.problem {
            Problem::Syntax(SyntaxError { line, column, message }) => {
                write!(f, "{}:{line}:{column}: {message}", self.place.file)
            }
            problem => write!(f, "{}{problem}", self.place),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigWarning {
    place: Place,
    name: &'static str,
}

impl fmt::Display for ConfigWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let remedy = if self.place.file == STORE_NAME { "`pinax sync` removes it" } else { "delete it" };
        write!(f, "{}{}: no setting, ignored — {remedy}", self.place, self.name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    Syntax(SyntaxError),
    Unknown { path: String, table: bool, suggestion: Option<String> },
    NotATable { path: String, got: &'static str },
    NotAStoreKey { key: &'static str },
    NotAMachineKey { key: &'static str },
    LocalTable { name: String },
    NotAPath { name: &'static str },
    NotSeconds { name: &'static str },
    NotASwitch { name: &'static str },
    TableExpected { got: &'static str },
    NotAbsolute,
    SameStore { other: String },
    BadValue { key: &'static str, why: ValueError },
    Rule(RuleBroken),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Syntax(SyntaxError { line, column, message }) => write!(f, "{line}:{column}: {message}"),
            Problem::Unknown { path, table, suggestion } => {
                write!(f, "{path}: unknown {}", if *table { "table" } else { "key" })?;
                match suggestion {
                    Some(near) => write!(f, " — did you mean '{near}'?"),
                    None => Ok(()),
                }
            }
            Problem::NotATable { path, got } => write!(f, "{path}: expected a table, got {got}"),
            Problem::NotAStoreKey { key } => {
                let table = key.rsplit_once('.').map_or(*key, |(t, _)| t);
                write!(
                    f,
                    "{key}: not a store key — it is per machine: set it under [stores.\"<path>\".{table}] in local.toml"
                )
            }
            Problem::NotAMachineKey { key } => write!(
                f,
                "{key}: not a machine key — a store's table in {LOCAL_NAME} holds only {}",
                machine_keys_named()
            ),
            Problem::LocalTable { name } => {
                write!(
                    f,
                    "{name}: unknown table — {LOCAL_NAME} holds [stores.\"<absolute store path>\"] tables, and `store`, `fetch_timeout` and `look_for_updates` before them"
                )
            }
            Problem::NotAPath { name } => write!(f, "{name}: not a path in quotes that starts with / or ~/"),
            Problem::NotSeconds { name } => write!(f, "{name}: not a whole number of seconds"),
            Problem::NotASwitch { name } => write!(f, "{name}: not true or false"),
            Problem::TableExpected { got } => write!(f, "expected a table, got {got}"),
            Problem::NotAbsolute => {
                f.write_str("not an absolute path — name the store by its absolute path (no ~, no relative path)")
            }
            Problem::SameStore { other } => write!(f, "names the same store as stores.\"{other}\""),
            Problem::BadValue { key, why } => write!(f, "{key}: {why}"),
            Problem::Rule(broken) => broken.fmt(f),
        }
    }
}

fn machine_keys_named() -> String {
    let keys = registry::keys();
    let table = |key: &str| key.rsplit_once('.').map_or("", |(t, _)| t).to_owned();
    let mut names: Vec<String> =
        keys.iter().filter(|k| k.scope == Scope::LocalOnly).map(|k| k.key.to_owned()).collect();
    for k in keys.iter().filter(|k| k.scope == Scope::Machine) {
        let t = table(k.key);
        let mut siblings = keys.iter().filter(|o| table(o.key) == t);
        let whole = siblings.clone().count() > 1 && siblings.all(|o| o.scope == Scope::Machine);
        let name = if whole { format!("{t}.*") } else { k.key.to_owned() };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueError {
    Type { expected: &'static str, got: &'static str },
    Range { lo: i64, hi: i64, got: i64 },
    Choice { choices: &'static [&'static str], got: String },
    Pattern { value: String, pattern: String },
    NotADate { got: &'static str },
    NoSuchDate,
    Empty,
    ItemType { index: usize, got: &'static str },
    ItemChoice { item: String, choices: &'static [&'static str] },
    ItemPattern { item: String, pattern: String },
    BuiltinField { item: String },
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueError::Type { expected, got } => write!(f, "expected {expected}, got {got}"),
            ValueError::Range { lo, hi, got } => write!(f, "must be between {lo} and {hi}, got {got}"),
            ValueError::Choice { choices, got } => {
                let quoted: Vec<String> = choices.iter().map(|c| format!("\"{c}\"")).collect();
                write!(f, "must be one of {}, got \"{got}\"", quoted.join(", "))
            }
            ValueError::Pattern { value, pattern } => write!(f, "\"{value}\" does not match {pattern}"),
            ValueError::NotADate { got } => write!(f, "expected a TOML date (YYYY-MM-DD, not quoted), got {got}"),
            ValueError::NoSuchDate => f.write_str(toml_error::NO_SUCH_DATE),
            ValueError::Empty => f.write_str("must not be empty"),
            ValueError::ItemType { index, got } => write!(f, "item {index}: expected string, got {got}"),
            ValueError::ItemChoice { item, choices } => {
                write!(f, "item \"{item}\" is not one of {}", choices.join(", "))
            }
            ValueError::ItemPattern { item, pattern } => write!(f, "item \"{item}\" does not match {pattern}"),
            ValueError::BuiltinField { item } => write!(f, "\"{item}\" is already a built-in field"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleBroken {
    SameTag { tag: String },
    AnchorWithoutCycle,
    ReserveOverPick { reserve: i64, pick: i64 },
}

impl fmt::Display for RuleBroken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuleBroken::SameTag { tag } => {
                write!(f, "tasks.owed_tag: must differ from tasks.waiting_tag (both are \"{tag}\")")
            }
            RuleBroken::AnchorWithoutCycle => f.write_str("reviews.anchor: set it if and only if reviews.cycle is set"),
            RuleBroken::ReserveOverPick { reserve, pick } => {
                write!(f, "day.focus_reserve: must not exceed day.pick_max ({reserve} > {pick})")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate(text: &str) -> Validated {
        super::validate(text, BuiltinFields::default())
    }

    fn check_value(key: &ConfigKey, raw: &toml::Value) -> Result<Value, ValueError> {
        super::check_value(key, raw, BuiltinFields::default())
    }

    #[test]
    fn an_extra_field_may_not_name_a_built_in_one() {
        let builtin = BuiltinFields(&["title", "quiet_days"]);
        let errors = |text| super::validate(text, builtin).errors.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(errors("[schema]\nextra_fields = [\"alias_of\"]\n"), Vec::<String>::new());
        assert_eq!(
            errors("[schema]\nextra_fields = [\"alias_of\", \"quiet_days\", \"title\"]\n"),
            ["pinax.toml: schema.extra_fields: \"quiet_days\" is already a built-in field"]
        );
        assert_eq!(
            errors("[schema]\nextra_fields = [\"Title\", \"title\"]\n"),
            ["pinax.toml: schema.extra_fields: item \"Title\" does not match [a-z][a-z0-9_]*"]
        );
        assert!(validate("[schema]\nextra_fields = [\"title\"]\n").is_valid(), "none built in, none refused");
    }

    fn errors(text: &str) -> Vec<String> {
        validate(text).errors.iter().map(ToString::to_string).collect()
    }

    fn toml_value(text: &str) -> toml::Value {
        let table: toml::Table = format!("v = {text}").parse().expect("TOML");
        table.get("v").cloned().expect("v")
    }

    fn wrong_type(rule: &Rule) -> &'static str {
        match rule {
            Rule::Int { .. } => "\"x\"",
            Rule::Bool => "1",
            Rule::Choice { .. } | Rule::Text { .. } => "5",
            Rule::Date => "\"2026-12-01\"",
            Rule::List(_) => "\"x\"",
        }
    }

    #[test]
    fn every_default_passes_its_own_rule_and_every_wrong_type_is_refused() {
        for key in registry::keys() {
            match (&key.default, &key.rule) {
                (Value::Date(None), Rule::Date) => {}
                (default, _) => {
                    let text = match default {
                        Value::Int(n) => n.to_string(),
                        Value::Bool(b) => b.to_string(),
                        Value::Str(s) => format!("{s:?}"),
                        Value::List(items) => format!("{items:?}"),
                        Value::Date(_) => unreachable!("a date default is unset"),
                    };
                    assert_eq!(check_value(key, &toml_value(&text)).as_ref(), Ok(default), "{}", key.key);
                }
            }
            let refused = check_value(key, &toml_value(wrong_type(&key.rule))).map_err(|e| e.to_string());
            assert!(refused.as_ref().is_err_and(|e| e.contains("expected")), "{}: {refused:?}", key.key);
        }
    }

    #[test]
    fn every_range_holds_its_bounds_and_nothing_past_them() {
        for key in registry::keys() {
            let Rule::Int { lo, hi } = key.rule else { continue };
            for n in [lo, hi] {
                assert_eq!(check_value(key, &toml::Value::Integer(n)), Ok(Value::Int(n)), "{}", key.key);
            }
            for n in [lo - 1, hi + 1] {
                assert_eq!(check_value(key, &toml::Value::Integer(n)), Err(ValueError::Range { lo, hi, got: n }));
            }
        }
    }

    #[test]
    fn every_choice_and_nothing_else_is_taken() {
        for key in registry::keys() {
            match &key.rule {
                Rule::Choice { choices } => {
                    for c in *choices {
                        assert!(check_value(key, &toml_value(&format!("{c:?}"))).is_ok(), "{}: {c}", key.key);
                    }
                    assert!(check_value(key, &toml_value("\"nope\"")).is_err(), "{}", key.key);
                }
                Rule::List(rule) if matches!(rule.items, Items::Subset(_)) => {
                    assert!(check_value(key, &toml_value("[\"nope\"]")).is_err(), "{}", key.key);
                    assert!(check_value(key, &toml_value("[3]")).is_err(), "{}", key.key);
                    assert_eq!(check_value(key, &toml_value("[]")), Err(ValueError::Empty), "{}", key.key);
                }
                _ => {}
            }
        }
    }

    #[test]
    fn a_valid_file_gives_its_values_typed() {
        let found = validate("[quiet]\nordinary = 10\n[reviews]\ncycle = \"6m\"\nanchor = 2026-01-05\n");
        assert!(found.is_valid(), "{found:?}");
        let values = found.values;
        assert_eq!(values.get("quiet.ordinary"), Some(&Value::Int(10)));
        assert_eq!(values.get("reviews.cycle"), Some(&Value::Str("6m".into())));
        let anchor = values.get("reviews.anchor").and_then(Value::as_date).map(|d| d.to_string());
        assert_eq!(anchor.as_deref(), Some("2026-01-05"));
        assert_eq!(values.len(), 3);
    }

    #[test]
    fn errors_come_in_order_with_the_per_machine_keys_after_the_unknown_names() {
        assert_eq!(
            errors("[tasks]\nenabled = true\nbogus = 1\n[quiet]\nfocus = -1\n"),
            [
                "pinax.toml: tasks.bogus: unknown key",
                "pinax.toml: tasks.enabled: not a store key — it is per machine: set it under [stores.\"<path>\".tasks] in local.toml",
                "pinax.toml: quiet.focus: must be between 0 and 365, got -1",
            ]
        );
    }

    #[test]
    fn a_file_with_a_problem_sets_nothing() {
        let found = validate("[quiet]\nfocus = 5\nordinary = true\n");
        assert!(!found.is_valid());
        assert!(found.values.is_empty());
        let found = validate("[tasks]\nowed_tag = \"x\"\nwaiting_tag = \"x\"\n");
        assert_eq!(found.errors.len(), 1);
        assert!(found.values.is_empty());
    }

    #[test]
    fn a_cleared_name_is_one_warning_whatever_is_under_it_and_sets_nothing() {
        let found = validate("[ui]\norder = [\"today\"]\nbogus = 1\n[quiet]\nfocus = 5\n");
        assert!(found.is_valid(), "{found:?}");
        let warned: Vec<String> = found.warnings.iter().map(ToString::to_string).collect();
        assert_eq!(warned, ["pinax.toml: ui: no setting, ignored — `pinax sync` removes it"]);
        assert_eq!(found.values.keys().copied().collect::<Vec<_>>(), ["quiet.focus"]);
        assert_eq!(errors("[uii]\nx = 1\n"), ["pinax.toml: uii: unknown table"]);
        assert_eq!(errors("[session]\n"), ["pinax.toml: session: unknown table"]);
    }

    #[test]
    fn the_machine_keys_are_named_by_table_where_a_whole_table_is() {
        assert_eq!(
            machine_keys_named(),
            "tasks.enabled, web.agent, web.labels, notify.*, activity.budget_seconds and hooks.warm"
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_says_why() {
        let text = |r| Unavailable::text_of(LOCAL_NAME, r);
        assert_eq!(text(Ok("x".into())), Ok(Some("x".into())));
        assert_eq!(text(Err(ReadError::Missing)), Ok(None));
        let why = |r| text(r).err().map(|e| e.to_string());
        assert_eq!(
            why(Err(ReadError::Locked)).as_deref(),
            Some("local.toml: still ciphertext — run `pinax encrypt --unlock`")
        );
        assert_eq!(why(Err(ReadError::NotText)).as_deref(), Some("local.toml: cannot be read: not UTF-8 text"));
        assert_eq!(
            why(Err(ReadError::Unreadable("Is a directory".into()))).as_deref(),
            Some("local.toml: cannot be read: Is a directory")
        );
    }
}
