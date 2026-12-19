//! The field registry's findings on one page (brain.py 2445–2559: `_label`, `_field_allowed`, `_bad_value`,
//! `_near_miss`, `_field_findings`): a field of the registry on a page whose shape or kind it does not belong to, or
//! with a value its type refuses; a series without `with`, a perf-review without `due`; a key that looks like a field
//! of the registry (an error), a key neither the registry nor the store declares (a warning); and a frontmatter line
//! nothing could read (a warning). On the working tree an unknown key and an unreadable line are warnings; the
//! staged check makes them errors on the lines a commit adds (`Added`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use pinax_kernel::difflib::close_matches;
use pinax_kernel::finding::{Finding, Severity};
use pinax_kernel::relpath::RelPath;
use regex::Regex;

use crate::fields::{FIELDS, Field, FieldType, field};
use crate::page::{Page, Value, stem, strip};
use crate::py;
use crate::rules;
use crate::schema::ShapeTag;
use crate::validate::Added;

/// How close a key must be to a field's name to be taken for a typo of it (brain's `cutoff=0.8`).
const NEAR_MISS_CUTOFF: f32 = 0.8;

/// The pattern of a reference as a frontmatter field writes it.
const REFERENCE: &str = r"\[\[[^\]]+\]\]";

/// Whether `pattern` matches the whole of `text` (Python's `re.fullmatch`).
fn full_match(pattern: &'static str, text: &str) -> bool {
    // Each pattern is a constant of the code (the registry's and REFERENCE), compiled once: a bad one fails loudly.
    static COMPILED: LazyLock<BTreeMap<&'static str, Regex>> = LazyLock::new(|| {
        FIELDS
            .iter()
            .filter_map(|f| f.pattern)
            .chain([REFERENCE])
            .map(|p| (p, Regex::new(&format!("^(?:{p})$")).expect("a field's pattern is a valid regex")))
            .collect()
    });
    COMPILED.get(pattern).is_some_and(|re| re.is_match(text))
}

/// `names` as a sentence lists them: `a`, `a or b`, `a, b or c` (brain's `_label`).
fn label(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

/// The page's tags, when they are a list.
pub(crate) fn tags(page: &Page) -> &[String] {
    match page.get("tags") {
        Some(Value::List(tags)) => tags,
        _ => &[],
    }
}

/// Whether the page's tags hold `tag`.
pub(crate) fn tagged(page: &Page, tag: ShapeTag) -> bool {
    tag.on(page)
}

/// Whether `f` may appear on `page`: on one of its shapes, or one of its kinds (brain's `_field_allowed`).
pub(crate) fn allowed(f: &Field, page: &Page) -> bool {
    if f.shapes.is_empty() && f.kinds.is_empty() {
        return true;
    }
    f.shapes.iter().any(|shape| tagged(page, *shape))
        || page.text("kind").is_some_and(|k| f.kinds.iter().any(|kind| kind.name() == k))
}

/// Where `f` may appear, as its finding says it.
fn where_allowed(f: &Field) -> String {
    let names: Vec<&str> = f.shapes.iter().map(|s| s.name()).chain(f.kinds.iter().map(|k| k.name())).collect();
    label(&names)
}

/// Why `value` is no good for `f`, or `None` (brain's `_bad_value`). `me` is the one value a `Ref` takes that is not
/// a reference, on `subject`.
pub(crate) fn bad_value(f: &Field, value: &Value) -> Option<String> {
    if f.ty == FieldType::Refs {
        let Value::List(items) = value else { return Some("must be a list of [[page]] links".to_owned()) };
        return items
            .iter()
            .find(|item| !full_match(REFERENCE, strip(item)))
            .map(|bad| format!("item '{bad}' is not a [[wikilink]]"));
    }
    let Value::Text(v) = value else { return Some("must be a single value, not a list".to_owned()) };
    match f.ty {
        FieldType::Int => {
            let (lo, hi) = f.bounds.unwrap_or((i64::MIN, i64::MAX));
            let fits = v.chars().all(|c| c.is_ascii_digit()) && v.parse::<i64>().is_ok_and(|n| lo <= n && n <= hi);
            (!fits).then(|| format!("'{v}' is not an integer {lo}–{hi}"))
        }
        FieldType::Enum => {
            let choices: Vec<String> = f.choices.iter().map(|c| (*c).to_owned()).collect();
            (!f.choices.contains(&v.as_str())).then(|| format!("'{v}' is not one of {}", py::repr_list(&choices)))
        }
        FieldType::Pattern => {
            let pattern = f.pattern.unwrap_or_default();
            (!full_match(pattern, v)).then(|| format!("'{v}' does not match {pattern}"))
        }
        FieldType::Date => {
            (v.parse::<pinax_kernel::date::Date>().is_err()).then(|| format!("'{v}' is not an ISO YYYY-MM-DD date"))
        }
        FieldType::Ref => {
            (v != "me" && !full_match(REFERENCE, strip(v))).then(|| format!("'{v}' is neither `me` nor a [[wikilink]]"))
        }
        FieldType::Text | FieldType::List | FieldType::Refs => None,
    }
}

/// The field of the registry `key` is probably a typo of: its hyphen form, or a close spelling (brain's `_near_miss`).
pub(crate) fn near_miss(key: &str) -> Option<&'static str> {
    if key.contains('-')
        && let Some(f) = field(&key.replace('-', "_"))
    {
        return Some(f.name);
    }
    let names: Vec<&'static str> = FIELDS.iter().map(|f| f.name).collect();
    close_matches(key, &names, 1, NEAR_MISS_CUTOFF).first().copied()
}

/// The registry's findings on the page at `path`, `extra` being the fields the store declares and `added` the lines
/// a staged commit adds to it (none outside the gate): an unknown key or an unreadable line is an error on one of
/// those, a warning anywhere else (brain's `_field_findings`).
pub(crate) fn field_findings(
    path: &RelPath,
    page: &Page,
    extra: &BTreeSet<String>,
    added: Option<&Added>,
) -> Vec<Finding> {
    let weigh = |finding: Finding, line: Option<usize>| match (added, line) {
        (Some(added), Some(line)) if added.contains(&line) => finding.as_severity(Severity::Error),
        _ => finding,
    };
    let mut found = Vec::new();
    for f in FIELDS.iter().filter(|f| !f.core) {
        let Some(value) = page.get(f.name) else { continue };
        if !allowed(f, page) {
            found.push(Finding::error(
                rules::FIELD_SHAPE,
                path,
                format!("'{}' is allowed only on {} pages", f.name, where_allowed(f)),
            ));
        } else if let Some(why) = bad_value(f, value) {
            found.push(Finding::error(rules::FIELD_VALUE, path, format!("{} {why}", f.name)));
        }
    }
    let slug = stem(path.as_str());
    let missing = |key: &str| page.get(key).is_none_or(Value::is_falsy);
    if tagged(page, ShapeTag::Series) && missing("with") {
        let why =
            format!("series without 'with' — a series names the people it is with (pinax set {slug} with <person>)");
        found.push(Finding::error(rules::SHAPE_INCOMPLETE, path, why));
    }
    if tagged(page, ShapeTag::PerfReview) && missing("due") {
        let why = format!(
            "perf-review without 'due' — a review page is one per review date (pinax set {slug} due YYYY-MM-DD)"
        );
        found.push(Finding::error(rules::SHAPE_INCOMPLETE, path, why));
    }
    for key in page.order().iter().filter(|k| field(k).is_none() && !extra.contains(*k)) {
        match near_miss(key) {
            Some(near) => found.push(Finding::error(
                rules::NEAR_MISS,
                path,
                format!(
                    "key '{key}' looks like the field '{near}' — did you mean '{near}'? (rename it; a genuinely \
                     different field is declared under schema.extra_fields in pinax.toml)"
                ),
            )),
            None => found.push(weigh(
                Finding::warning(
                    rules::UNKNOWN_KEY,
                    path,
                    format!("unknown key '{key}' — declare it under [schema] extra_fields in pinax.toml, or remove it"),
                ),
                page.key_line(key),
            )),
        }
    }
    for reject in page.rejects() {
        let why = format!(
            "frontmatter line not understood: {} (a `key: value` pair, a `- item` under a list key, or a comment)",
            py::repr(strip(&reject.text))
        );
        found.push(weigh(Finding::warning(rules::UNREADABLE_LINE, path, why).at_line(reject.line), Some(reject.line)));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(v: &str) -> Value {
        Value::Text(v.to_owned())
    }

    fn list(items: &[&str]) -> Value {
        Value::List(items.iter().map(|s| (*s).to_owned()).collect())
    }

    fn why(name: &str, value: &Value) -> Option<String> {
        bad_value(field(name).expect("a field"), value)
    }

    #[test]
    fn every_registry_pattern_compiles() {
        for p in FIELDS.iter().filter_map(|f| f.pattern).chain([REFERENCE]) {
            assert!(Regex::new(p).is_ok(), "{p}");
            assert!(!full_match(p, "\u{1}"), "{p} is compiled");
        }
        assert!(full_match(REFERENCE, "[[x]]"));
    }

    #[test]
    fn values_are_judged_by_their_field() {
        assert_eq!(why("quiet_days", &text("365")), None);
        assert_eq!(why("quiet_days", &text("366")).as_deref(), Some("'366' is not an integer 0–365"));
        assert_eq!(why("quiet_days", &text("+5")).as_deref(), Some("'+5' is not an integer 0–365"));
        assert_eq!(
            why("quiet_days", &text("99999999999999999999")).as_deref(),
            Some("'99999999999999999999' is not an integer 0–365")
        );
        assert_eq!(why("quiet_days", &list(&["1"])).as_deref(), Some("must be a single value, not a list"));
        assert_eq!(why("cadence", &text("12m")), None);
        assert_eq!(why("cadence", &text("0w")).as_deref(), Some(r"'0w' does not match [1-9]\d*[dwm]"));
        assert_eq!(why("subject", &text(" [[x]] ")), None);
        assert_eq!(why("with", &list(&[" [[x]] "])), None);
        assert_eq!(why("with", &list(&["[[x]]", "[[]]"])).as_deref(), Some("item '[[]]' is not a [[wikilink]]"));
    }

    #[test]
    fn near_misses_are_hyphen_forms_and_close_spellings() {
        assert_eq!(near_miss("quiet-days"), Some("quiet_days"));
        assert_eq!(near_miss("titel"), Some("title"));
        for key in ["mood", "aliases", "cssclasses", "publish", "team"] {
            assert_eq!(near_miss(key), None, "{key}");
        }
    }

    #[test]
    fn labels_read_as_a_sentence() {
        assert_eq!(label(&["a"]), "a");
        assert_eq!(label(&["a", "b"]), "a or b");
        assert_eq!(label(&["a", "b", "c"]), "a, b or c");
    }
}
