//! The validation of a configuration file against the registry (brain.py's `_parse_toml`, `_flatten_config`,
//! `_validate_config_values`, `_check_value`, `_cross_key_errors`, and `_config_from_texts` for the store's file;
//! local.toml's own frame is `local`).
//!
//! Every problem is found and reported, in brain's order: first the names the registry lacks (with the closest known
//! one at the 0.6 cutoff) and the values where a table goes, then the per-machine keys, then the values off their
//! rule, each group in the order the file holds them; then, only when all of those are fine, the rules between keys.
//! A retired key is no problem: it is set aside with a warning. A file that cannot be read at all is never the
//! defaults: `Unavailable`.

use std::collections::BTreeMap;
use std::fmt;

use pinax_kernel::date::Date;
use pinax_kernel::difflib;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;

use crate::registry::{self, ConfigKey, Items, RetiredKey, Rule, Scope};
use crate::toml_error::{self, SyntaxError};
use crate::value::{Value, toml_type};

/// The store's configuration file's name.
pub(crate) const STORE_NAME: &str = "pinax.toml";

/// The machine's configuration file's name.
pub(crate) const LOCAL_NAME: &str = "local.toml";

/// The store's configuration file.
pub const STORE_FILE: RelPath = RelPath::from_static(STORE_NAME);

/// The cutoff of the near-miss suggestion for an unknown name.
const NEAR_MISS: f32 = 0.6;

/// Why a configuration file could not be read at all (brain's `ConfigUnavailable`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// It is still git-crypt's ciphertext.
    Locked { file: &'static str },
    /// It is not text, or not a file that can be read.
    Unreadable { file: &'static str, error: ReadError },
}

impl Unavailable {
    /// The text of the file `file`, read as `read` says, `None` when there is no such file (brain's
    /// `_read_text_or_none`).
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

/// The frontmatter fields built into the CLI, which `schema.extra_fields` may not name again (brain's
/// `"<item>" is already a built-in field`). They are the Pages context's field registry, which Configuration does
/// not read: the caller passes them in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltinFields<'a>(pub &'a [&'a str]);

impl BuiltinFields<'_> {
    /// Whether `name` is one of them.
    fn contains(&self, name: &str) -> bool {
        self.0.contains(&name)
    }
}

/// The values a valid file sets, by key, each of the type its rule gives.
pub type StoreValues = BTreeMap<&'static str, Value>;

/// What the validation of pinax.toml found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Validated {
    /// The values it sets: none unless it has no problem, since a file with a problem contributes nothing.
    pub values: StoreValues,
    /// Its problems, in the order found.
    pub errors: Vec<ConfigError>,
    /// The retired keys it holds.
    pub warnings: Vec<ConfigWarning>,
}

impl Validated {
    /// Whether the file has no problem.
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

/// What the store's pinax.toml, holding `text`, sets, its problems and its warnings; `builtin` are the frontmatter
/// fields built into the CLI.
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
    flatten(&table, "", &place, &mut flat, &mut found.errors, &mut found.warnings);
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

/// The table `text`, the file `file`, holds, or its one syntax error: toml's, or brain's at a date the calendar has no
/// day for (year 0), which toml reads and brain's reader refuses.
pub(crate) fn parse(file: &'static str, text: &str) -> Result<toml::Table, ConfigError> {
    let syntax = |error| ConfigError { place: Place { file, table: None }, problem: Problem::Syntax(error) };
    let table: toml::Table = text.parse().map_err(|e| syntax(toml_error::locate(text, &e)))?;
    match toml_error::no_such_date(text) {
        Some(error) => Err(syntax(error)),
        None => Ok(table),
    }
}

/// The leaf values of `table`, found under `prefix` of the file at `place`, in the document's order, with an error
/// for every name the registry lacks and every value where a table goes, and a warning for every retired key.
pub(crate) fn flatten<'t>(
    table: &'t toml::Table,
    prefix: &str,
    place: &Place,
    out: &mut Vec<(&'static ConfigKey, &'t toml::Value)>,
    errors: &mut Vec<ConfigError>,
    warnings: &mut Vec<ConfigWarning>,
) {
    let children = registry::children(prefix);
    for (name, value) in table {
        let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}.{name}") };
        if !children.contains(&name.as_str()) {
            let suggestion = difflib::close_matches(name, &registry::live_children(prefix), 1, NEAR_MISS)
                .first()
                .map(|near| if prefix.is_empty() { (*near).to_owned() } else { format!("{prefix}.{near}") });
            errors.push(place.error(Problem::Unknown { path, table: value.is_table(), suggestion }));
        } else if let Some(key) = registry::key(&path) {
            out.push((key, value));
        } else if let Some(key) = registry::retired(&path) {
            warnings.push(ConfigWarning { place: place.clone(), key });
        } else if let toml::Value::Table(inner) = value {
            flatten(inner, &path, place, out, errors, warnings);
        } else {
            errors.push(place.error(Problem::NotATable { path, got: toml_type(value) }));
        }
    }
}

/// `raw` as a value of `key`, or why it is not one (brain's `_check_value`), `builtin` being the frontmatter fields
/// built into the CLI.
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
            // A date the calendar has no day for (year 0) is refused with the file (`parse`); a value checked on
            // its own is refused here, in the same words.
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
                if rule.nonblank && s.trim().is_empty() {
                    return Err(ValueError::ItemBlank { index });
                }
                match &rule.items {
                    Items::Any => {}
                    Items::Subset(of) if !of.contains(&s) => {
                        return Err(ValueError::ItemChoice { item: s.to_owned(), choices: of });
                    }
                    Items::Matching(pattern) | Items::FieldName(pattern) if !pattern.matches(s) => {
                        return Err(ValueError::ItemPattern { item: s.to_owned(), pattern: pattern.to_string() });
                    }
                    Items::FieldName(_) if builtin.contains(s) => {
                        return Err(ValueError::BuiltinField { item: s.to_owned() });
                    }
                    Items::Subset(_) | Items::Matching(_) | Items::FieldName(_) => {}
                }
                items.push(s.to_owned());
            }
            Ok(Value::List(items))
        }
    }
}

/// The rules between keys that `values` (over the defaults) break (brain's `_cross_key_errors`; its rules on the
/// retired `ui.*` keys are gone with them).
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

/// Where in a configuration file a problem is: the file, and in local.toml the table of a store other than this one
/// (this store's own table is named by the file alone, brain's short form).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    file: &'static str,
    table: Option<String>,
}

impl Place {
    /// The store's pinax.toml.
    pub(crate) fn store() -> Place {
        Place { file: STORE_NAME, table: None }
    }

    /// local.toml, outside any store's table, or in this store's own.
    pub(crate) fn local() -> Place {
        Place { file: LOCAL_NAME, table: None }
    }

    /// local.toml's table for the store named `path`.
    pub(crate) fn local_table(path: &str) -> Place {
        Place { file: LOCAL_NAME, table: Some(path.to_owned()) }
    }

    /// `problem`, here.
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

/// A problem with a configuration file, and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    place: Place,
    problem: Problem,
}

impl ConfigError {
    /// What is wrong.
    pub fn problem(&self) -> &Problem {
        &self.problem
    }

    /// The name of the file it is in.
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

/// A retired key a file holds, and where (brain's `Config.warnings`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigWarning {
    place: Place,
    key: &'static RetiredKey,
}

impl ConfigWarning {
    /// The retired key.
    pub fn key(&self) -> &'static RetiredKey {
        self.key
    }
}

impl fmt::Display for ConfigWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}: retired, ignored — {}", self.place, self.key.key, self.key.why)
    }
}

/// What is wrong in a configuration file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The text is not TOML.
    Syntax(SyntaxError),
    /// A name the registry lacks, a table or a key, with the closest one it has.
    Unknown { path: String, table: bool, suggestion: Option<String> },
    /// A value where the registry has a table.
    NotATable { path: String, got: &'static str },
    /// A per-machine key in the store's file.
    NotAStoreKey { key: &'static str },
    /// A store's key in local.toml.
    NotAMachineKey { key: &'static str },
    /// A table at the top of local.toml other than `stores`.
    LocalTable { name: String },
    /// A value where local.toml has a store's table.
    TableExpected { got: &'static str },
    /// A store named in local.toml by a path that is not absolute.
    NotAbsolute,
    /// A second table in local.toml for a store another one names.
    SameStore { other: String },
    /// A value off its key's rule.
    BadValue { key: &'static str, why: ValueError },
    /// A rule between keys broken.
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
                write!(f, "{name}: unknown table — {LOCAL_NAME} holds [stores.\"<absolute store path>\"] tables")
            }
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

/// The keys a store's table in local.toml may hold, as its refusal names them: the local-only keys, then the machine
/// keys, a table of several keys that are all machine keys as `table.*` (brain's `tasks.enabled, session.agent and
/// notify.*`).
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

/// Why a value is off its key's rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueError {
    Type {
        expected: &'static str,
        got: &'static str,
    },
    Range {
        lo: i64,
        hi: i64,
        got: i64,
    },
    Choice {
        choices: &'static [&'static str],
        got: String,
    },
    Pattern {
        value: String,
        pattern: String,
    },
    NotADate {
        got: &'static str,
    },
    /// A date the calendar has no day for.
    NoSuchDate,
    Empty,
    ItemType {
        index: usize,
        got: &'static str,
    },
    ItemBlank {
        index: usize,
    },
    ItemChoice {
        item: String,
        choices: &'static [&'static str],
    },
    ItemPattern {
        item: String,
        pattern: String,
    },
    /// An item that names a frontmatter field built into the CLI.
    BuiltinField {
        item: String,
    },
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
            ValueError::ItemBlank { index } => write!(f, "item {index}: must not be blank"),
            ValueError::ItemChoice { item, choices } => {
                write!(f, "item \"{item}\" is not one of {}", choices.join(", "))
            }
            ValueError::ItemPattern { item, pattern } => write!(f, "item \"{item}\" does not match {pattern}"),
            ValueError::BuiltinField { item } => write!(f, "\"{item}\" is already a built-in field"),
        }
    }
}

/// A rule between keys, broken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleBroken {
    /// The owed and waiting tags are the same tag.
    SameTag { tag: String },
    /// A review anchor without a cycle, or a cycle without an anchor.
    AnchorWithoutCycle,
    /// More pick-list places kept for focus work than the list holds.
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

    /// The validation with no frontmatter field built in.
    fn validate(text: &str) -> Validated {
        super::validate(text, BuiltinFields::default())
    }

    /// The check of one value, with no frontmatter field built in.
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

    /// A TOML value of `text`, written as the value of `v`.
    fn toml_value(text: &str) -> toml::Value {
        let table: toml::Table = format!("v = {text}").parse().expect("TOML");
        table.get("v").cloned().expect("v")
    }

    /// A value of the wrong type for each rule (brain's `test_every_key`).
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
    fn an_agent_command_has_no_blank_word() {
        let agent = registry::key("session.agent").expect("session.agent");
        assert_eq!(check_value(agent, &toml_value("[\"claude\", \" \"]")), Err(ValueError::ItemBlank { index: 2 }));
        assert_eq!(
            check_value(agent, &toml_value("[\"claude\", \"--x\"]")),
            Ok(Value::List(vec!["claude".into(), "--x".into()]))
        );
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
    fn a_retired_key_is_a_warning_and_sets_nothing() {
        let found = validate("[ui]\norder = [\"today\"]\nhide = 3\n[quiet]\nfocus = 5\n");
        assert!(found.is_valid(), "{found:?}");
        let warned: Vec<String> = found.warnings.iter().map(ToString::to_string).collect();
        assert_eq!(
            warned,
            [
                "pinax.toml: ui.order: retired, ignored — brain's views are not part of Pinax; delete it",
                "pinax.toml: ui.hide: retired, ignored — brain's views are not part of Pinax; delete it",
            ]
        );
        assert_eq!(found.values.keys().copied().collect::<Vec<_>>(), ["quiet.focus"]);
        assert_eq!(errors("[ui]\nbogus = 1\n"), ["pinax.toml: ui.bogus: unknown key"]);
        assert_eq!(errors("[ui]\nordr = []\n"), ["pinax.toml: ui.ordr: unknown key"]);
        assert_eq!(errors("[uii]\nx = 1\n"), ["pinax.toml: uii: unknown table"]);
    }

    #[test]
    fn the_machine_keys_are_named_as_brain_names_them_with_pinaxs_added() {
        assert_eq!(
            machine_keys_named(),
            "tasks.enabled, session.agent, notify.*, activity.budget_seconds and hooks.warm"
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
