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

    /// The date of a date value, `None` when it is unset or not a date.
    pub fn as_date(&self) -> Option<Date> {
        match self {
            Value::Date(d) => *d,
            _ => None,
        }
    }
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
