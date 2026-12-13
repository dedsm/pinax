//! The validation of pinax.toml against the registry (brain.py's `_parse_toml`, `_flatten_config`,
//! `_validate_config_values`, `_check_value`, `_cross_key_errors`, and `_config_from_texts` for the store's file).
//!
//! Every problem is found and reported, in brain's order: first the names the registry lacks (with the closest known
//! one at the 0.6 cutoff) and the values where a table goes, then the per-machine keys, then the values off their
//! rule, each group in the order the file holds them; then, only when all of those are fine, the rules between keys.
//! A file that cannot be read at all is never the defaults: `Check::Unavailable`.

use std::collections::BTreeMap;
use std::fmt;

use pinax_kernel::difflib;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

use crate::registry::{self, ConfigKey, Items, Rule, Scope};
use crate::toml_error::{self, SyntaxError};
use crate::value::{Value, toml_type};

/// The store's configuration file's name.
const STORE_NAME: &str = "pinax.toml";

/// The store's configuration file.
pub const STORE_FILE: RelPath = RelPath::from_static(STORE_NAME);

/// The cutoff of the near-miss suggestion for an unknown name.
const NEAR_MISS: f32 = 0.6;

/// What `config --check` found in the store's pinax.toml.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Check {
    /// No file, or a valid one.
    Valid,
    /// A file with these problems, in the order found.
    Invalid(Vec<ConfigError>),
    /// A file that could not be read at all.
    Unavailable(Unavailable),
}

impl Check {
    /// The exit status of a check that found this: 0 when valid, 1 otherwise.
    pub fn exit_status(&self) -> u8 {
        match self {
            Check::Valid => 0,
            Check::Invalid(_) | Check::Unavailable(_) => 1,
        }
    }
}

/// Checks the store's pinax.toml, read from `files`.
pub fn check(files: &dyn StoreFiles) -> Check {
    match files.read_text(&STORE_FILE) {
        Err(ReadError::Missing) => Check::Valid,
        Err(ReadError::Locked) => Check::Unavailable(Unavailable::Locked),
        Err(e @ (ReadError::NotText | ReadError::Unreadable(_))) => Check::Unavailable(Unavailable::Unreadable(e)),
        Ok(text) => match validate(&text) {
            Ok(_) => Check::Valid,
            Err(errors) => Check::Invalid(errors),
        },
    }
}

/// Why pinax.toml could not be read (brain's `ConfigUnavailable`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// It is still git-crypt's ciphertext.
    Locked,
    /// It is not text, or not a file that can be read.
    Unreadable(ReadError),
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unavailable::Locked => write!(f, "{STORE_NAME}: still ciphertext — run `pinax encrypt --unlock`"),
            Unavailable::Unreadable(ReadError::Unreadable(why)) => write!(f, "{STORE_NAME}: cannot be read: {why}"),
            Unavailable::Unreadable(other) => write!(f, "{STORE_NAME}: cannot be read: {other}"),
        }
    }
}

/// The values a valid pinax.toml sets, by key, each of the type its rule gives.
pub type StoreValues = BTreeMap<&'static str, Value>;

/// The values `text` sets, or every problem it has.
pub fn validate(text: &str) -> Result<StoreValues, Vec<ConfigError>> {
    let table: toml::Table = text.parse().map_err(|e| vec![ConfigError::syntax(toml_error::locate(text, &e))])?;
    let mut problems = Vec::new();
    let mut flat = Vec::new();
    flatten(&table, "", &mut flat, &mut problems);
    for local in registry::keys().iter().filter(|k| k.scope == Scope::LocalOnly) {
        if flat.iter().any(|(k, _)| k.key == local.key) {
            flat.retain(|(k, _)| k.key != local.key);
            problems.push(Problem::NotAStoreKey { key: local.key });
        }
    }
    let mut values = StoreValues::new();
    for (key, raw) in flat {
        match check_value(key, raw) {
            Ok(value) => {
                values.insert(key.key, value);
            }
            Err(why) => problems.push(Problem::BadValue { key: key.key, why }),
        }
    }
    if problems.is_empty() {
        problems.extend(cross_key(&values).into_iter().map(Problem::Rule));
    }
    if problems.is_empty() { Ok(values) } else { Err(problems.into_iter().map(ConfigError::store).collect()) }
}

/// The leaf values of `table`, found under `prefix`, in the document's order, with a problem for every name the
/// registry lacks and every value where a table goes.
fn flatten<'t>(
    table: &'t toml::Table,
    prefix: &str,
    out: &mut Vec<(&'static ConfigKey, &'t toml::Value)>,
    problems: &mut Vec<Problem>,
) {
    let children = registry::children(prefix);
    for (name, value) in table {
        let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}.{name}") };
        if !children.contains(&name.as_str()) {
            let suggestion = difflib::close_matches(name, &children, 1, NEAR_MISS)
                .first()
                .map(|near| if prefix.is_empty() { (*near).to_owned() } else { format!("{prefix}.{near}") });
            problems.push(Problem::Unknown { path, table: value.is_table(), suggestion });
        } else if let Some(key) = registry::key(&path) {
            out.push((key, value));
        } else if let toml::Value::Table(inner) = value {
            flatten(inner, &path, out, problems);
        } else {
            problems.push(Problem::NotATable { path, got: toml_type(value) });
        }
    }
}

/// `raw` as a value of `key`, or why it is not one (brain's `_check_value`).
fn check_value(key: &ConfigKey, raw: &toml::Value) -> Result<Value, ValueError> {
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
            toml::Value::Datetime(toml::value::Datetime { date: Some(date), time: None, offset: None }) => {
                Ok(Value::Date(Some(*date)))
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
                    Items::Matching(pattern) if !pattern.matches(s) => {
                        return Err(ValueError::ItemPattern { item: s.to_owned(), pattern: pattern.to_string() });
                    }
                    Items::Subset(_) | Items::Matching(_) => {}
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

/// A problem with a configuration file, and the file it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    /// The file's name, as the message starts with it.
    file: &'static str,
    problem: Problem,
}

impl ConfigError {
    fn store(problem: Problem) -> ConfigError {
        ConfigError { file: STORE_NAME, problem }
    }

    fn syntax(error: SyntaxError) -> ConfigError {
        ConfigError::store(Problem::Syntax(error))
    }

    /// What is wrong.
    pub fn problem(&self) -> &Problem {
        &self.problem
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.problem {
            Problem::Syntax(SyntaxError { line, column, message }) => {
                write!(f, "{}:{line}:{column}: {message}", self.file)
            }
            problem => write!(f, "{}: {problem}", self.file),
        }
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
            Problem::BadValue { key, why } => write!(f, "{key}: {why}"),
            Problem::Rule(broken) => broken.fmt(f),
        }
    }
}

/// Why a value is off its key's rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueError {
    Type { expected: &'static str, got: &'static str },
    Range { lo: i64, hi: i64, got: i64 },
    Choice { choices: &'static [&'static str], got: String },
    Pattern { value: String, pattern: String },
    NotADate { got: &'static str },
    Empty,
    ItemType { index: usize, got: &'static str },
    ItemBlank { index: usize },
    ItemChoice { item: String, choices: &'static [&'static str] },
    ItemPattern { item: String, pattern: String },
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
            ValueError::Empty => f.write_str("must not be empty"),
            ValueError::ItemType { index, got } => write!(f, "item {index}: expected string, got {got}"),
            ValueError::ItemBlank { index } => write!(f, "item {index}: must not be blank"),
            ValueError::ItemChoice { item, choices } => {
                write!(f, "item \"{item}\" is not one of {}", choices.join(", "))
            }
            ValueError::ItemPattern { item, pattern } => write!(f, "item \"{item}\" does not match {pattern}"),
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
    use pinax_kernel::store::{CRYPT_HEADER, MemoryStore};

    use super::*;

    fn errors(text: &str) -> Vec<String> {
        validate(text).err().unwrap_or_default().iter().map(ToString::to_string).collect()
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
        let values =
            validate("[quiet]\nordinary = 10\n[reviews]\ncycle = \"6m\"\nanchor = 2026-01-05\n").expect("valid");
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
    fn the_check_reads_the_store_file() {
        let at = |text: &[u8]| check(&MemoryStore::new().with(STORE_FILE, text));
        assert_eq!(check(&MemoryStore::new()), Check::Valid);
        assert_eq!(at(b"[quiet]\nfocus = 5\n"), Check::Valid);
        assert!(matches!(at(b"[quiet]\nfocus = -5\n"), Check::Invalid(e) if e.len() == 1));
        assert_eq!(at(CRYPT_HEADER), Check::Unavailable(Unavailable::Locked));
        assert_eq!(at(b"\xff"), Check::Unavailable(Unavailable::Unreadable(ReadError::NotText)));
        let unreadable = check(&MemoryStore::new().with_unreadable(STORE_FILE, "Is a directory"));
        assert_eq!(unreadable.exit_status(), 1);
        let Check::Unavailable(why) = unreadable else { panic!("{unreadable:?}") };
        assert_eq!(why.to_string(), "pinax.toml: cannot be read: Is a directory");
        let Check::Unavailable(why) = at(b"\xff") else { panic!("not unavailable") };
        assert_eq!(why.to_string(), "pinax.toml: cannot be read: not UTF-8 text");
        assert_eq!(Check::Valid.exit_status(), 0);
    }
}
