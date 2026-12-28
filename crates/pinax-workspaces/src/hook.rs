use std::cmp::Reverse;
use std::path::Path;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, Value, reference};
use pinax_pages::schema::{Kind, is_live_work};

use crate::claims::{State, Where};
use crate::file::SNOOZE_DAYS;

pub fn other_store(other: Option<&Path>, here: &Path) -> Option<String> {
    let other = other.filter(|other| *other != here)?;
    let shown = other.to_string_lossy();
    let quoted = shlex::try_quote(&shown).map_or_else(|_| shown.to_string(), |q| q.into_owned());
    Some(format!(
        "this folder is the pinax store {}, but pinax works in {}: start with PINAX_DIR={quoted}",
        other.display(),
        here.display()
    ))
}

const LISTED: usize = 30;

const LINE: usize = 240;

fn cut(line: String) -> String {
    if line.chars().count() <= LINE {
        return line;
    }
    let kept: String = line.chars().take(LINE - 1).collect();
    format!("{}…", kept.trim_end())
}

fn project((path, page): &(RelPath, Page)) -> String {
    let said = |key: &str| page.get(key).filter(|value| !value.is_falsy()).map(Value::to_python_str);
    let title = said("title").map_or_else(String::new, |title| format!(" {title}"));
    let stands = said("next").map(|next| format!("next: {next}")).or_else(|| said("summary"));
    let stands = stands.map_or_else(String::new, |stands| format!(" — {stands}"));
    cut(format!("- [[{}]]{title}{stands}", reference(path.as_str())))
}

pub fn live_projects(under: &str, below: &[&(RelPath, Page)]) -> Vec<String> {
    let kinds = [Kind::Initiative, Kind::Project].map(Kind::name);
    let is_listed = |page: &Page| is_live_work(page) && page.text("kind").is_some_and(|kind| kinds.contains(&kind));
    let mut live: Vec<&(RelPath, Page)> = below.iter().copied().filter(|(_, page)| is_listed(page)).collect();
    if live.is_empty() {
        return Vec::new();
    }
    let updated = |page: &Page| page.text("updated").and_then(|day| day.parse::<Date>().ok());
    live.sort_by_key(|(path, page)| (Reverse(updated(page)), path));
    let more = live.len().saturating_sub(LISTED);
    let lines = live.into_iter().take(LISTED).map(project);
    let mut lines: Vec<String> = std::iter::once("Live projects here:".to_owned()).chain(lines).collect();
    lines.extend((more > 0).then(|| format!("… and {more} more: `pinax q --under {under}`")));
    lines
}

pub fn advice(found: &Where, store: &Path, session: Option<&str>, projects: &[String]) -> Option<String> {
    let Where::Workspace(at) = found else { return None };
    let session =
        session.map_or_else(String::new, |s| format!("\nSession reference, for filing this session later: {s}"));
    let filing = format!(
        "If the user asks to put this session in the pinax, follow {}/.agents/rules/file-a-session.md: find where it \
         belongs, propose a filing plan, discuss it, and write only what they agree to.",
        store.display()
    );
    let links = |refs: &[String], none: &str| {
        if refs.is_empty() {
            none.to_owned()
        } else {
            refs.iter().map(|r| format!("[[{r}]]")).collect::<Vec<_>>().join(", ")
        }
    };
    match &at.state {
        State::Ignored { .. } | State::Snoozed { .. } => None,
        State::Tracked { claim, page, status, next, .. } => {
            let page = reference(page.as_str());
            let status = status.as_ref().map_or_else(|| "None".to_owned(), |s| s.to_python_str());
            let next = next
                .as_ref()
                .filter(|n| !n.is_falsy())
                .map_or_else(String::new, |n| format!("; next: {}", n.to_python_str()));
            let projects: String = projects.iter().map(|line| format!("\n{line}")).collect();
            Some(format!(
                "pinax: this workspace ({claim}) is tracked by [[{page}]] ({status}{next}). At natural checkpoints — a \
                 commit, a PR, a decision, the end of a task — offer the user a one-line pinax update (a `pinax log` \
                 entry, a new `next`, `verified today`, a decision for the page) and write it only if they say yes. \
                 Never mid-task, never unasked, at most once per checkpoint. {filing}{projects}{session}"
            ))
        }
        State::Undecided { candidates, areas } => Some(format!(
            "pinax: this workspace ({}) is not tracked yet. Once, at the first natural pause after the user's request \
             is handled (never before), ask whether the pinax should track it: under which page (likely pages: {}; \
             areas: {}; or a new project), ignore it for good, or decide later. Record the answer with `pinax track \
             <page>`, `pinax ignore` or `pinax snooze` (asks again in {SNOOZE_DAYS} days) and commit with `pinax \
             commit`. If they don't answer, drop it for this session. {filing}{session}",
            at.workspace,
            links(candidates, "none found"),
            links(areas, "none"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_store_is_named_with_its_variable_quoted() {
        let here = Path::new("/s/pinax");
        assert_eq!(other_store(Some(here), here), None);
        assert_eq!(other_store(None, here), None);
        assert_eq!(
            other_store(Some(Path::new("/s/my store")), here).as_deref(),
            Some(
                "this folder is the pinax store /s/my store, but pinax works in /s/pinax: start with PINAX_DIR='/s/my store'"
            )
        );
    }

    #[test]
    fn the_store_itself_is_told_nothing() {
        assert_eq!(advice(&Where::store(Path::new("/s")), Path::new("/s"), Some("x:1"), &[]), None);
    }
}
