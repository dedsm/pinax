//! What a session that starts in a folder is told (brain.py 13595–13622 `_where_hook`, 9613–9639 `_store_hook_lines`):
//! plain text, which each harness's session-start wrapper puts in its own channel. For a tracked workspace, to offer
//! a one-line update at natural checkpoints; for an undecided one, to ask once whether to track it; nothing for the
//! store itself or an ignored or snoozed workspace. Either way, how to file the session, and its reference when the
//! harness gave one. Before it, the store lines: the composition root's (the store when it is not the default one, a
//! plain store's encryption line), and this context's warning when the folder is inside another store.

use std::path::Path;

use crate::claims::{State, Where};
use crate::file::SNOOZE_DAYS;

/// The warning for a folder inside the store `other` (the nearest folder at or above it holding a stamp, its links
/// resolved) while the run works in `here`: none when it is the same store, or no store.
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

/// The advice for a session where `found` stands, `store` the store's path (its links resolved), `session` the
/// harness's reference for it: none for the store itself or an ignored or snoozed workspace.
pub fn advice(found: &Where, store: &Path, session: Option<&str>) -> Option<String> {
    let Where::Workspace(at) = found else { return None };
    let reference =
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
            let status = status.as_ref().map_or_else(|| "None".to_owned(), |s| s.to_python_str());
            let next = next
                .as_ref()
                .filter(|n| !n.is_falsy())
                .map_or_else(String::new, |n| format!("; next: {}", n.to_python_str()));
            Some(format!(
                "pinax: this workspace ({claim}) is tracked by [[{page}]] ({status}{next}). At natural checkpoints — a \
                 commit, a PR, a decision, the end of a task — offer the user a one-line pinax update (a `pinax log` \
                 entry, a new `next`, `verified today`, a decision for the page) and write it only if they say yes. \
                 Never mid-task, never unasked, at most once per checkpoint. {filing}{reference}"
            ))
        }
        State::Undecided { candidates, areas } => Some(format!(
            "pinax: this workspace ({}) is not tracked yet. Once, at the first natural pause after the user's request \
             is handled (never before), ask whether the pinax should track it: under which page (likely pages: {}; \
             areas: {}; or a new project), ignore it for good, or decide later. Record the answer with `pinax track \
             <page>`, `pinax ignore` or `pinax snooze` (asks again in {SNOOZE_DAYS} days) and commit with `pinax \
             commit`. If they don't answer, drop it for this session. {filing}{reference}",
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
        assert_eq!(advice(&Where::store(Path::new("/s")), Path::new("/s"), Some("x:1")), None);
    }
}
