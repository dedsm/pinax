//! A configuration value, typed: what a key holds once its TOML has passed the key's rule (brain's `_check_value`),
//! and the names of TOML's types as the messages say them (brain's `_toml_type`).

/// A date as TOML writes it unquoted (`2026-01-05`): the only form a date key takes.
pub type Date = toml::value::Date;

/// The value of a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Str(String),
    List(Vec<String>),
    /// A date, or none (a date key's default: unset).
    Date(Option<Date>),
}

impl Value {
    /// The text of a string value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The number of an integer value.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// The items of a list value.
    pub fn as_list(&self) -> Option<&[String]> {
        match self {
            Value::List(items) => Some(items),
            _ => None,
        }
    }

    /// The truth of a boolean value.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The date of a date value, `None` when it is unset or not a date.
    pub fn as_date(&self) -> Option<Date> {
        match self {
            Value::Date(d) => *d,
            _ => None,
        }
    }

    /// The value as TOML writes it (brain's `_fmt_default`): a string quoted with `\` and `"` escaped, a list of
    /// them in brackets, a date bare; `(unset)` for a date that is unset.
    pub fn toml(&self) -> String {
        match self {
            Value::Int(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Str(s) => quoted(s),
            Value::List(items) => format!("[{}]", items.iter().map(|i| quoted(i)).collect::<Vec<_>>().join(", ")),
            Value::Date(Some(d)) => d.to_string(),
            Value::Date(None) => UNSET.to_owned(),
        }
    }

    /// The value as `config` shows it (brain's `_fmt_value`): a string bare unless it is empty, anything else as TOML
    /// writes it.
    pub fn shown(&self) -> String {
        match self {
            Value::Str(s) if !s.is_empty() => s.clone(),
            other => other.toml(),
        }
    }
}

/// How a value that is not set is shown.
const UNSET: &str = "(unset)";

/// `s` as a TOML basic string, as brain writes one: only `\` and `"` escaped.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The name of a TOML value's type, as brain's messages name Python's (`got boolean`, `got table`): a date alone is a
/// `date`, a time alone a `time`, and a date with a time, offset or not, a `datetime`.
pub fn toml_type(v: &toml::Value) -> &'static str {
    match v {
        toml::Value::Boolean(_) => "boolean",
        toml::Value::Integer(_) => "integer",
        toml::Value::Float(_) => "float",
        toml::Value::String(_) => "string",
        toml::Value::Array(_) => "array",
        toml::Value::Table(_) => "table",
        toml::Value::Datetime(d) => match (d.date, d.time) {
            (Some(_), None) => "date",
            (None, Some(_)) => "time",
            _ => "datetime",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> toml::Value {
        let table: toml::Table = text.parse().expect("TOML");
        table.get("v").cloned().expect("a value named v")
    }

    #[test]
    fn a_value_is_written_as_toml_and_shown_as_config_shows_it() {
        let date = Date { year: 2026, month: 1, day: 5 };
        let cases = [
            (Value::Int(3), "3", "3"),
            (Value::Bool(false), "false", "false"),
            (Value::Str(String::new()), "\"\"", "\"\""),
            (Value::Str("a\"b\\c".into()), "\"a\\\"b\\\\c\"", "a\"b\\c"),
            (Value::List(vec![]), "[]", "[]"),
            (Value::List(vec!["a".into(), "b".into()]), "[\"a\", \"b\"]", "[\"a\", \"b\"]"),
            (Value::Date(Some(date)), "2026-01-05", "2026-01-05"),
            (Value::Date(None), "(unset)", "(unset)"),
        ];
        for (value, toml, shown) in cases {
            assert_eq!((value.toml().as_str(), value.shown().as_str()), (toml, shown), "{value:?}");
        }
    }

    #[test]
    fn each_toml_type_has_its_name() {
        let names = [
            ("true", "boolean"),
            ("1", "integer"),
            ("1.5", "float"),
            ("\"x\"", "string"),
            ("[1]", "array"),
            ("{ a = 1 }", "table"),
            ("2026-01-05", "date"),
            ("10:00:00", "time"),
            ("2026-01-05T10:00:00", "datetime"),
            ("2026-01-05T10:00:00Z", "datetime"),
        ];
        for (text, name) in names {
            assert_eq!(toml_type(&parsed(&format!("v = {text}"))), name, "{text}");
        }
    }
}
