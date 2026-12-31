use std::ops::Range;

use toml_edit::{Document, Item, Table, Value as TomlValue};

use crate::registry::{self, ConfigKey, Items, Rule, Scope};
use crate::validate::{self, STORE_NAME};

pub use crate::validate::STORE_FILE;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleared {
    pub text: String,
    pub names: Vec<&'static str>,
}

pub fn cleared(text: &str) -> Option<Cleared> {
    validate::parse(STORE_NAME, text).ok()?;
    let mut kept = text.to_owned();
    let without = |name: &&&str| without(&kept, name).map(|text| kept = text).is_some();
    let names: Vec<&str> = registry::CLEARED_OF_STORE.iter().filter(without).copied().collect();
    (!names.is_empty()).then_some(Cleared { text: kept, names })
}

fn without(text: &str, name: &str) -> Option<String> {
    let document = Document::parse(text).ok()?;
    let (table, key) = name.rsplit_once('.').map_or((None, name), |(table, key)| (Some(table), key));
    let holder = table.map_or(Some(document.as_item()), |table| document.get(table))?;
    let item = holder.get(key)?;
    if holder.is_inline_table() {
        let mut document = document.clone().into_mut();
        document.get_mut(table?)?.as_inline_table_mut()?.remove(key)?;
        return Some(document.to_string());
    }
    let mut gone = Vec::new();
    lines_of(text, item, &mut gone);
    gone.sort_by_key(|range| range.start);
    let (mut kept, mut from) = (String::new(), 0);
    for range in gone {
        kept.push_str(text.get(from..range.start).unwrap_or_default());
        from = from.max(range.end);
    }
    kept.push_str(text.get(from..).unwrap_or_default());
    Some(kept)
}

fn whole_lines(text: &str, range: Range<usize>) -> Range<usize> {
    let start = text[..range.start].rfind('\n').map_or(0, |at| at + 1);
    let end = text[range.end..].find('\n').map_or(text.len(), |at| range.end + at + 1);
    start..end
}

pub(crate) fn lines_of(text: &str, item: &Item, gone: &mut Vec<Range<usize>>) {
    match item {
        Item::Value(value) => value_lines(text, value, gone),
        Item::Table(table) => table_lines(text, table, gone),
        Item::ArrayOfTables(tables) => tables.iter().for_each(|table| table_lines(text, table, gone)),
        Item::None => {}
    }
}

fn value_lines(text: &str, value: &TomlValue, gone: &mut Vec<Range<usize>>) {
    match (value.span(), value) {
        (Some(span), _) => gone.push(whole_lines(text, span)),
        (None, TomlValue::InlineTable(table)) => table.iter().for_each(|(_, v)| value_lines(text, v, gone)),
        (None, _) => {}
    }
}

fn table_lines(text: &str, table: &Table, gone: &mut Vec<Range<usize>>) {
    let mut held = Vec::new();
    table.iter().for_each(|(_, item)| lines_of(text, item, &mut held));
    let header = table.span().filter(|_| !table.is_dotted() && !table.is_implicit());
    let Some(header) = header else {
        gone.append(&mut held);
        return;
    };
    let header = whole_lines(text, header);
    let mut own = Vec::new();
    table.iter().for_each(|(_, item)| own_values(text, item, &mut own));
    let mut end = own.iter().map(|range| range.end).max().unwrap_or(header.end).max(header.end);
    while let Some(line) = text[end..].split_inclusive('\n').next().filter(|line| line.trim().is_empty()) {
        end += line.len();
    }
    gone.push(header.start..end);
    gone.append(&mut held);
}

fn own_values(text: &str, item: &Item, own: &mut Vec<Range<usize>>) {
    match item {
        Item::Value(value) => value_lines(text, value, own),
        Item::Table(table) if table.is_dotted() => table.iter().for_each(|(_, item)| own_values(text, item, own)),
        _ => {}
    }
}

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
            Items::Label => Some(format!("each {}", registry::LABEL_FORM)),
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
    fn the_cleared_names_go_with_their_own_lines_and_no_other_byte() {
        for (held, left) in [
            ("# mine\n[ui]\n# tabs\norder = [\"today\"]\n\n# rest\n[quiet]\n", "# mine\n# rest\n[quiet]\n"),
            ("[ui]\r\norder = []\r\n\r\n[quiet]\r\n", "[quiet]\r\n"),
            ("ui = { a.b = 1 } # x\nk = 1", "k = 1"),
            ("[[ui]]\nx = 1\n[[ui]]\n[q]\n", "[q]\n"),
            ("[ui]\na.b = \"\"\"\n\n\"\"\"\n# kept\n", "# kept\n"),
            ("[ui]", ""),
            ("ui.order = []\nui.hide = []\n[quiet]\n", "[quiet]\n"),
            ("ui.order = []\n\n[quiet]\n", "\n[quiet]\n"),
            ("[quiet]\n\n[ui]\norder = []\n", "[quiet]\n\n"),
            ("[quiet]\n[ui]\nhide = []\n# kept\n", "[quiet]\n# kept\n"),
            ("[ui]\n\n\n[quiet]\n", "[quiet]\n"),
            ("[ui.a]\nx = 1\n\n[quiet]\n[ui]\ny = 2\n", "[quiet]\n"),
        ] {
            assert_eq!(cleared(held).map(|c| (c.text, c.names)), Some((left.to_owned(), vec!["ui"])), "{held:?}");
        }
        for (held, left) in [
            ("[tasks]\n# a\ntimeout_seconds = 3 # b\nowed_tag = \"o\"\n", "[tasks]\n# a\nowed_tag = \"o\"\n"),
            ("tasks.timeout_seconds = 3\n[quiet]\n", "[quiet]\n"),
            ("tasks = { timeout_seconds = 3, owed_tag = \"o\" } # c\n", "tasks = { owed_tag = \"o\" } # c\n"),
        ] {
            let names = vec!["tasks.timeout_seconds"];
            assert_eq!(cleared(held).map(|c| (c.text, c.names)), Some((left.to_owned(), names)), "{held:?}");
        }
        let both = cleared("[ui]\n[tasks]\ntimeout_seconds = 3\n").expect("both held");
        assert_eq!((both.text.as_str(), both.names), ("[tasks]\n", vec!["ui", "tasks.timeout_seconds"]));
        for untouched in ["", "[quiet]\nui = 1\n", "[ui]\nbroken = [\n", "timeout_seconds = 3\n", "tasks = 1\n"] {
            assert_eq!(cleared(untouched), None, "{untouched:?}");
        }
    }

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
