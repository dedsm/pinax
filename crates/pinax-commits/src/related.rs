use std::collections::BTreeMap;
use std::fmt;

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_links::headings::sections;
use pinax_links::region::blank;
use pinax_links::wikilink::without_targets;
use pinax_pages::discover::pages;
use pinax_pages::frontmatter::parse;
use pinax_pages::new::STATE;
use pinax_pages::page::{Page, Value};
use pinax_pages::schema::is_live_work;
use pinax_pages::statelint::section_name;

use crate::ports::Index;
use crate::writeset::git_refusal;

const FIELDS: [&str; 3] = ["status", "summary", "next"];

#[derive(Clone, Debug, PartialEq, Eq)]
enum Changed {
    Field { name: &'static str, was: String },
    CurrentState,
}

impl fmt::Display for Changed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Changed::Field { name, was } if was.is_empty() => write!(f, "{name}, was empty"),
            Changed::Field { name, was } => write!(f, "{name}, was: {was}"),
            Changed::CurrentState => f.write_str(STATE),
        }
    }
}

pub(crate) struct Moved {
    path: RelPath,
    changed: Vec<Changed>,
}

fn said(text: &str) -> String {
    without_targets(text).split_whitespace().collect()
}

fn field(page: &Page, name: &str) -> String {
    page.get(name).map(Value::to_python_str).unwrap_or_default()
}

fn state(page: &Page) -> String {
    let body = blank(page.body());
    let is_it = |(name, _): &(String, &str)| section_name(name) == section_name(STATE);
    sections(&body).into_iter().filter(is_it).map(|(_, text)| said(text)).collect()
}

fn changes(old: &Page, now: &str) -> Vec<Changed> {
    let Some(new) = parse(now) else { return Vec::new() };
    let fields = FIELDS.into_iter().filter_map(|name| {
        let was = field(old, name);
        (said(&was) != said(&field(&new, name))).then_some(Changed::Field { name, was })
    });
    fields.chain((state(old) != state(&new)).then_some(Changed::CurrentState)).collect()
}

pub(crate) fn moved_on(staged: &[String], index: &dyn Index) -> Result<Vec<Moved>, Refusal> {
    let staged: Vec<RelPath> = staged.iter().filter_map(|path| RelPath::new(path).ok()).collect();
    let paths = pages(&staged);
    let was = index.head_texts(&paths).map_err(git_refusal)?;
    let live: BTreeMap<RelPath, Page> =
        was.into_iter().filter_map(|(path, text)| Some((path, parse(&text).filter(is_live_work)?))).collect();
    let paths: Vec<RelPath> = live.keys().cloned().collect();
    let Ok(now) = index.staged_texts(&paths) else { return Ok(Vec::new()) };
    let moved = live.into_iter().filter_map(|(path, old)| {
        let changed = changes(&old, now.get(&path)?);
        (!changed.is_empty()).then_some(Moved { path, changed })
    });
    Ok(moved.collect())
}

pub(crate) fn unchecked(moved: &[Moved]) -> Refusal {
    let pages: String = moved
        .iter()
        .map(|Moved { path, changed }| {
            let changed: String = changed.iter().map(|changed| format!("    {changed}\n")).collect();
            format!("  {path}\n{changed}")
        })
        .collect();
    Refusal::new(
        RefusalCode::RelatedUnchecked,
        format!(
            "another page may still say what this commit changes of where a live page stands:\n{pages}Look for the old \
             words in the other pages, in those `pinax links --to <page>` lists and in the page's parent, and mend \
             what still says them. Then run the commit again with `--checked`, or with `--same-facts` when no fact \
             changed that another page could repeat."
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(status: &str, next: &str, state: &str) -> String {
        format!("---\ntitle: T\nkind: project\nstatus: {status}\n{next}---\n\n# T\n\n## Current state\n\n{state}\n")
    }

    fn told(was: &str, now: &str) -> Vec<String> {
        changes(&parse(was).expect("a page"), now).iter().map(ToString::to_string).collect()
    }

    #[test]
    fn what_changed_is_told_with_what_each_field_said() {
        let was = page("active", "next: Ask [[a]]\n", "Two boats.");
        assert_eq!(
            told(&was, &page("done", "", "Three boats.")),
            ["status, was: active", "next, was: Ask [[a]]", "Current state"]
        );
        assert_eq!(told(&page("blocked", "", ""), &page("blocked", "next: Rest\n", "")), ["next, was empty"]);
    }

    #[test]
    fn the_question_is_a_refusal_of_its_own() {
        let moved =
            Moved { path: RelPath::new("projects/a.md").expect("a path"), changed: vec![Changed::CurrentState] };
        assert_eq!(unchecked(&[moved]).code(), RefusalCode::RelatedUnchecked);
    }

    #[test]
    fn a_link_s_target_whitespace_and_what_is_generated_say_nothing_new() {
        let generated = |says: &str| format!("<!-- BEGIN generated: g -->\n{says}\n<!-- END generated -->");
        let was = page("active", "next: Ask [[a]]\n", &format!("In [[a|the bay]].\n{}", generated("one")));
        let now = page("active", "next: Ask  [[b]]\n", &format!("In\n[[c#d|the bay]].\n\n{}", generated("two")));
        assert_eq!(told(&was, &now), Vec::<String>::new());
    }

    #[test]
    fn a_heading_in_code_ends_no_section() {
        let state = |says: &str| page("active", "", &format!("```\n## Not one\n```\n{says}\n\n## Open\n\nWhy?"));
        assert_eq!(told(&state("Two."), &state("Three.")), ["Current state"]);
        assert_eq!(told(&state("Two."), &state("Two.").replace("Why?", "Who?")), Vec::<String>::new());
    }
}
