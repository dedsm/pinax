//! `pinax tag PAGE (+tag|-tag)…` (brain.py 4536–4594: `_inbound_ref_breaks`, `cmd_tag`): the one field `set`'s
//! single value cannot edit, planned as a write set.
//!
//! Each change is `+tag` (a tag: a lowercase letter, then lowercase letters, digits and hyphens) or `-tag`; the tags
//! come out sorted, once each, and the last one removed drops the field. Tags already as asked are no write. The page
//! is refused when the write would break it, except that a shape may be tagged before it has the fields it needs (a
//! series before its `with`); and when removing a tag a `with` or `subject` must name (`person`) would leave another
//! page naming this one as what it no longer is. Only new findings count, so a store already broken blocks nothing.

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;

use crate::fields::FIELDS;
use crate::frontmatter::serialize;
use crate::new::{Store, on_disk};
use crate::page::{Page, Value, strip};
use crate::plan::{Plan, Unreadable};
use crate::rules;
use crate::set::{EditError, INVALID, bad, errors, invalid, read, with_page};
use crate::validate::refers_to;

/// Whether `tag` is one (brain's `TAG_RE`, `[a-z][a-z0-9-]*` in full): two character classes, no pattern worth a
/// regex.
fn is_tag(tag: &str) -> bool {
    let mut chars = tag.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The page's tags: its list, or a single text as one tag.
fn tags_of(page: &Page) -> Vec<String> {
    match page.get("tags") {
        Some(Value::List(tags)) => tags.clone(),
        Some(Value::Text(t)) if !strip(t).is_empty() => vec![strip(t).to_owned()],
        _ => Vec::new(),
    }
}

/// The plan that applies `changes` to the tags of the page at `path` in `store`, today being `today`.
pub fn tag(path: &RelPath, changes: &[String], store: &Store<'_>, today: Date) -> Result<Plan, EditError> {
    let mut page = read(store.files, path)?;
    if changes.is_empty() {
        return Err(bad("name the changes: +tag to add, -tag to remove"));
    }
    let old = tags_of(&page);
    let mut tags = old.clone();
    for change in changes {
        let (sign, name) = match change.chars().next() {
            Some(sign @ ('+' | '-')) => (sign, &change[1..]),
            _ => ('?', ""),
        };
        if name.is_empty() {
            return Err(bad(format!("'{change}': write +tag to add a tag or -tag to remove one")));
        }
        if sign == '+' {
            if !is_tag(name) {
                return Err(bad(format!(
                    "'{name}' is not a tag: lowercase letters, digits and hyphens, starting with a letter"
                )));
            }
            if !tags.iter().any(|t| t == name) {
                tags.push(name.to_owned());
            }
        } else {
            tags.retain(|t| t != name);
        }
    }
    tags.sort();
    tags.dedup();
    let mut plan = Plan::default();
    if page.get("tags") == Some(&Value::List(tags.clone())) || (tags.is_empty() && page.get("tags").is_none()) {
        plan.say(format!("{path}: tags unchanged"));
        return Ok(plan);
    }
    if tags.is_empty() {
        page.remove("tags");
    } else {
        page.set("tags", Value::List(tags.clone()));
    }
    page.set("updated", Value::Text(today.to_string()));
    // A shape may be tagged before it has the fields it needs: `check` says what is missing.
    let errors: Vec<_> = errors(path, &page, store).into_iter().filter(|f| f.rule != rules::SHAPE_INCOMPLETE).collect();
    if !errors.is_empty() {
        return Err(invalid(INVALID, &errors));
    }
    let removed: Vec<&String> = old.iter().filter(|t| !tags.contains(t)).collect();
    let broken = inbound_breaks(path, &page, &removed, store)?;
    if !broken.is_empty() {
        return Err(invalid(
            "refusing: other pages name this one as a person — repoint or clear their field first:",
            &broken,
        ));
    }
    plan.put(store.files, path.clone(), serialize(&page));
    plan.say(format!("{path}: tags = [{}]", tags.join(", ")));
    Ok(plan)
}

/// The `with` and `subject` findings that removing `removed` from the tags of `page` (at `path`) would add
/// elsewhere: a page naming it as a person once it is no longer one (brain's `_inbound_ref_breaks`).
fn inbound_breaks(
    path: &RelPath,
    page: &Page,
    removed: &[&String],
    store: &Store<'_>,
) -> Result<Vec<pinax_kernel::finding::Finding>, Unreadable> {
    let referred = FIELDS.iter().filter_map(|f| f.refers_to).any(|tag| removed.iter().any(|r| *r == tag.name()));
    if !referred {
        return Ok(Vec::new());
    }
    let pages = on_disk(store)?;
    let before = refers_to(&pages);
    Ok(refers_to(&with_page(pages, path, page)).into_iter().filter(|f| !before.contains(f)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_is_a_lowercase_letter_then_letters_digits_and_hyphens() {
        for tag in ["a", "a-1", "perf-review", "x9"] {
            assert!(is_tag(tag), "{tag}");
        }
        for tag in ["", "A", "1a", "-a", "a b", "a_b", "é"] {
            assert!(!is_tag(tag), "{tag}");
        }
    }
}
