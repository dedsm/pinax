//! What `pinax health` prints and its exit status (brain.py 9573–9711): read-only, silent when the store is clean (so
//! the session hook and the notifier have nothing to relay), and exit 1 on any token, so a timer can turn it into a
//! notification. The session hook's text is each store token as a line with its remedy, then at most one Workload
//! line (information an agent mentions only when asked), then the pointer to the owner's PERSONAL.md; the hook names
//! the store first when it is not the default one. A notification is every token's detail, workload first.
//!
//! Every repeat but `always` is the notify ledger's, and arrives with `pinax notify` (ST29): until then a
//! notification carries every token each time, as `notify.repeat = always` (the default) sends it.

use std::path::Path;

use crate::token::{Class, Token};

/// The status of a health run that found `tokens`: 1 when something needs attention, else 0.
pub fn status(tokens: &[Token]) -> u8 {
    u8::from(!tokens.is_empty())
}

/// `tokens` of `class` alone, or every one.
pub fn of_class(tokens: &[Token], class: Option<Class>) -> Vec<Token> {
    tokens.iter().filter(|t| class.is_none_or(|c| t.class() == c)).cloned().collect()
}

/// A store token as a line: its detail, with its remedy unless the detail carries one already.
pub fn store_line(token: &Token) -> String {
    if token.detail.contains(" — ") { token.detail.clone() } else { format!("{} — {}", token.detail, token.remedy) }
}

/// The one Workload line: each workload token's line, joined; none without a workload token.
pub fn workload_line(tokens: &[Token]) -> Option<String> {
    let segments: Vec<&str> = tokens.iter().filter(|t| t.class() == Class::Workload).map(|t| t.line.as_str()).collect();
    (!segments.is_empty()).then(|| format!("Workload: {} — run pinax day", segments.join(" · ")))
}

/// The line that tells a session where the owner's standing instructions are (`store` as the run names it), when
/// PERSONAL.md, its `text`, says something. The template's stub says nothing too; the templates arrive with ST24.
pub fn pointer(store: &Path, text: Option<&str>) -> Option<String> {
    let said = text.is_some_and(|t| !t.trim().is_empty());
    said.then(|| {
        format!("Pinax owner's instructions: {}/PERSONAL.md — read before writing to the store", store.display())
    })
}

/// The hook's text of `tokens`: the store lines, then the Workload line, then `pointer`.
pub fn hook_text(tokens: &[Token], pointer: Option<&str>) -> String {
    let mut lines: Vec<String> = tokens.iter().filter(|t| t.class() == Class::Store).map(store_line).collect();
    lines.extend(workload_line(tokens));
    lines.extend(pointer.map(str::to_owned));
    lines.join("\n")
}

/// What the session hook says of the store itself: `store: <path>` (its links resolved) when it is not the default
/// store.
pub fn store_lines(is_default: bool, resolved: &Path) -> Vec<String> {
    if is_default { Vec::new() } else { vec![format!("store: {}", resolved.display())] }
}

/// A notification's lines: each token's detail, the workload's first.
pub fn notify_lines(tokens: &[Token]) -> Vec<String> {
    let mut ordered: Vec<&Token> = tokens.iter().collect();
    ordered.sort_by_key(|t| t.class() != Class::Workload);
    ordered.iter().map(|t| t.detail.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::Key;

    fn tokens() -> Vec<Token> {
        vec![
            Token::new(Key::VersionDrift, 1, "store v22 < cli v23 — run pinax sync".into()),
            Token::new(Key::Overdue, 1, "1 overdue".into()),
            Token::new(Key::Quiet, 2, "2 gone quiet".into()).with_line("2 quiet".into()),
            Token::new(Key::Dstask, 1, "dstask absent: no dstask".into()),
        ]
    }

    #[test]
    fn the_hook_text_store_lines_then_one_workload_line_then_the_pointer() {
        let text =
            hook_text(&tokens(), Some("Pinax owner's instructions: /s/PERSONAL.md — read before writing to the store"));
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            [
                "store v22 < cli v23 — run pinax sync",
                "dstask absent: no dstask — check dstask and DSTASK_GIT_REPO",
                "Workload: 1 overdue · 2 quiet — run pinax day",
                "Pinax owner's instructions: /s/PERSONAL.md — read before writing to the store",
            ]
        );
        assert_eq!(hook_text(&[], None), "");
    }

    #[test]
    fn a_notification_puts_the_workload_first() {
        assert_eq!(
            notify_lines(&tokens()),
            ["1 overdue", "2 gone quiet", "store v22 < cli v23 — run pinax sync", "dstask absent: no dstask"]
        );
    }

    #[test]
    fn the_pointer_needs_something_said_and_the_status_any_token() {
        assert_eq!(pointer(Path::new("/s"), Some(" \n")), None);
        assert_eq!(pointer(Path::new("/s"), None), None);
        assert!(pointer(Path::new("/s"), Some("# Mine\n")).is_some());
        assert_eq!((status(&[]), status(&tokens())), (0, 1));
        assert_eq!(of_class(&tokens(), Some(Class::Workload)).len(), 2);
        assert_eq!(store_lines(true, Path::new("/s")), Vec::<String>::new());
        assert_eq!(store_lines(false, Path::new("/s")), ["store: /s"]);
    }
}
