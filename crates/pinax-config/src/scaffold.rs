//! The scaffold (brain.py's `_scaffold_text` and `_describe_valid`): every key a store's pinax.toml may set, its
//! default and one line on it, all commented out, so a store with the scaffold behaves exactly as one with no file.
//! `config --defaults` prints it and a new store's pinax.toml is it: both come from the registry, so they cannot
//! drift from it or from each other.

use crate::registry::{self, ConfigKey, Items, Rule, Scope};
use crate::validate::STORE_NAME;

/// The file the scaffold is the text of: a new store's pinax.toml.
pub use crate::validate::STORE_FILE;

/// The scaffold's text.
pub fn text() -> String {
    let mut out = vec![
        format!("# {STORE_NAME} — this store's settings, read by every pinax command."),
        "# Every line below is commented out: a key left alone keeps the default shown, so".to_owned(),
        format!("# a store with no {STORE_NAME} behaves exactly like this one. Uncomment and edit a"),
        "# line to change it. `pinax config` shows each value in force and where it came".to_owned(),
        "# from; `pinax check` validates this file (the pre-commit gate included).".to_owned(),
    ];
    let mut table = None;
    for key in registry::keys().iter().filter(|k| k.scope != Scope::LocalOnly) {
        let (tbl, name) = key.key.rsplit_once('.').unwrap_or(("", key.key));
        if table != Some(tbl) {
            out.push(String::new());
            out.push(format!("# [{tbl}]"));
            table = Some(tbl);
        }
        match valid(key) {
            Some(valid) => out.push(format!("# {} ({valid})", key.doc)),
            None => out.push(format!("# {}", key.doc)),
        }
        out.push(format!("# {name} = {}", key.default.toml()));
    }
    out.join("\n") + "\n"
}

/// What a value of `key` may be, in words (brain's `_describe_valid`).
fn valid(key: &ConfigKey) -> Option<String> {
    if let Some(note) = key.note {
        return Some(note.to_owned());
    }
    match &key.rule {
        Rule::Int { lo, hi } => Some(format!("{lo}–{hi}")),
        Rule::Choice { choices } => Some(format!("one of {}", choices.join(", "))),
        Rule::List(list) => match &list.items {
            Items::Subset(of) => Some(format!("any of {}", of.join(", "))),
            Items::Matching(pattern) | Items::FieldName(pattern) => Some(format!("each matching {pattern}")),
            Items::Any => None,
        },
        Rule::Date => Some("a TOML date".to_owned()),
        Rule::Bool => Some("true or false".to_owned()),
        Rule::Text { pattern, .. } => Some(format!("matching {pattern}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolved::Resolved;

    #[test]
    fn every_line_is_a_comment_and_every_store_key_is_there() {
        let text = text();
        assert!(text.lines().all(|l| l.is_empty() || l.starts_with('#')));
        for key in registry::keys() {
            let (_, name) = key.key.rsplit_once('.').expect("a dotted key");
            let line = format!("# {name} = {}\n", key.default.toml());
            assert_eq!(text.contains(&line) && text.contains(key.doc), key.scope != Scope::LocalOnly, "{}", key.key);
        }
    }

    #[test]
    fn uncommented_it_is_every_default() {
        let text = text();
        let lines: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("# "))
            .filter(|l| {
                (l.starts_with('[') || l.split_once(" = ").is_some_and(|(k, _)| !k.contains(' ')))
                    && !l.ends_with("(unset)")
            })
            .collect();
        let uncommented = lines.join("\n");
        let found = crate::validate::validate(&uncommented, crate::validate::BuiltinFields::default());
        assert!(found.is_valid(), "{found:?}\n{uncommented}");
        let defaults = Resolved::defaults();
        for (key, value) in &found.values {
            assert_eq!(defaults.value(key), value, "{key}");
        }
        assert_eq!(found.values.len(), registry::keys().iter().filter(|k| k.scope != Scope::LocalOnly).count() - 1);
    }
}
