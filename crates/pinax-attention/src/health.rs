use std::path::Path;

use pinax_kernel::py;
use pinax_kernel::relpath::RelPath;
use pinax_tasks::task::{PermanentId, reference};
use unicode_general_category::{GeneralCategory, get_general_category};

use crate::token::{Class, Token};

pub fn status(tokens: &[Token]) -> u8 {
    u8::from(!tokens.is_empty())
}

pub fn of_class(tokens: &[Token], class: Option<Class>) -> Vec<Token> {
    tokens.iter().filter(|t| class.is_none_or(|c| t.class() == c)).cloned().collect()
}

pub fn store_line(token: &Token) -> String {
    if token.detail.contains(" — ") { token.detail.clone() } else { format!("{} — {}", token.detail, token.remedy) }
}

pub fn workload_line(tokens: &[Token]) -> Option<String> {
    let segments: Vec<&str> = tokens.iter().filter(|t| t.class() == Class::Workload).map(|t| t.line.as_str()).collect();
    (!segments.is_empty()).then(|| format!("Workload: {} — run pinax day", segments.join(" · ")))
}

pub fn pointer(store: &Path, text: Option<&str>) -> Option<String> {
    let said = text.is_some_and(|t| !t.trim().is_empty());
    said.then(|| {
        format!("Pinax owner's instructions: {}/PERSONAL.md — read before writing to the store", store.display())
    })
}

pub fn hook_text(tokens: &[Token], pointer: Option<&str>) -> String {
    let mut lines: Vec<String> = tokens.iter().filter(|t| t.class() == Class::Store).map(store_line).collect();
    lines.extend(workload_line(tokens));
    lines.extend(pointer.map(str::to_owned));
    lines.join("\n")
}

pub fn store_lines(is_default: bool, resolved: &Path) -> Vec<String> {
    if is_default { Vec::new() } else { vec![format!("store: {}", resolved.display())] }
}

const JOINER: char = '\u{200d}';

fn misleads(c: char) -> bool {
    use GeneralCategory::{Control, Format, LineSeparator, ParagraphSeparator};
    c != JOINER && matches!(get_general_category(c), Control | Format | LineSeparator | ParagraphSeparator)
}

fn is_told_as_it_is(page: &str) -> bool {
    RelPath::new(page).is_ok_and(|path| path.as_str() == page) && !page.contains(misleads)
}

pub fn now_on(page: &str) -> Option<String> {
    is_told_as_it_is(page).then(|| format!("I am now on {page}: \"this page\" means that one from here on."))
}

pub fn started_from(page: &str) -> Option<String> {
    is_told_as_it_is(page).then(|| {
        format!("this session was started in the web app from {} — \"this page\" means that one", py::repr(page))
    })
}

pub fn prepares(series: &str) -> Option<String> {
    is_told_as_it_is(series).then(|| {
        format!(
            "Prepare me for this meeting: run pinax meet {series} --prep and follow \"Prepare a meeting\" in \
             .agents/rules/meetings-and-reviews.md."
        )
    })
}

pub fn now_on_task(id: &PermanentId) -> String {
    let task = reference(id.as_str());
    format!("I am now on {task}: \"this task\" means that one from here on. pinax task show {task} reads it.")
}

pub fn started_from_task(id: &PermanentId, text: Option<&str>) -> String {
    let task = reference(id.as_str());
    let named = text.map(|text| format!(" {}", py::repr(text))).unwrap_or_default();
    format!(
        "this session was started in the web app from the task {task}{named} — \"this task\" means that one: \
         `pinax task show {task}` reads it whole"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::Key;

    fn tokens() -> Vec<Token> {
        vec![
            Token::new(Key::VersionDrift, 1, "store v22 < cli v24 — run pinax sync".into()),
            Token::new(Key::Overdue, 1, "1 overdue".into()),
            Token::new(Key::Quiet, 2, "2 gone quiet".into()).with_line("2 quiet".into()),
            Token::new(Key::Tasks, 1, "tasks unavailable: no".into()),
        ]
    }

    #[test]
    fn the_hook_text_store_lines_then_one_workload_line_then_the_pointer() {
        let text =
            hook_text(&tokens(), Some("Pinax owner's instructions: /s/PERSONAL.md — read before writing to the store"));
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            [
                "store v22 < cli v24 — run pinax sync",
                "tasks unavailable: no — pinax task list",
                "Workload: 1 overdue · 2 quiet — run pinax day",
                "Pinax owner's instructions: /s/PERSONAL.md — read before writing to the store",
            ]
        );
        assert_eq!(hook_text(&[], None), "");
    }

    #[test]
    fn the_page_a_session_was_started_from_is_named_when_it_is_a_path_of_the_store() {
        let said = "this session was started in the web app from 'raw/a & b.md' — \"this page\" means that one";
        assert_eq!(started_from("raw/a & b.md").as_deref(), Some(said));
        let told = "I am now on raw/a & b.md: \"this page\" means that one from here on.";
        assert_eq!(now_on("raw/a & b.md").as_deref(), Some(told));
        for none in
            ["", "/x.md", "../x.md", "./x.md", "a//b.md", "x.md\ny", "x\u{1b}[2J.md", "x\u{202e}.md", "x\u{2028}.md"]
        {
            assert_eq!((started_from(none), now_on(none)), (None, None), "{none:?}");
        }
    }

    #[test]
    fn the_task_a_session_is_on_is_named_by_its_short_id() {
        let id: PermanentId = "0a1b2c3d-1111-4111-8111-111111111111".parse().expect("an id");
        let said = |named: &str| {
            format!(
                "this session was started in the web app from the task task:0a1b2c3d{named} — \"this task\" means that \
                 one: `pinax task show task:0a1b2c3d` reads it whole"
            )
        };
        assert_eq!(started_from_task(&id, Some("Buy\nthe rope")), said(" 'Buy\\nthe rope'"));
        assert_eq!(started_from_task(&id, None), said(""));
        let told = "I am now on task:0a1b2c3d: \"this task\" means that one from here on. pinax task show task:0a1b2c3d \
                    reads it.";
        assert_eq!(now_on_task(&id), told);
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
