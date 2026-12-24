use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;

use crate::capture::INBOX_DIR;
use crate::findings::Name;

pub fn captured_on(path: &RelPath) -> Option<Date> {
    let name = path.as_str().rsplit('/').next().unwrap_or_default();
    Name::of(name).and_then(|n| n.date.parse().ok())
}

pub fn captures(files: &[RelPath]) -> Vec<&RelPath> {
    crate::markdown_in(files, INBOX_DIR)
}

pub fn pending(files: &[RelPath]) -> usize {
    captures(files).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    #[test]
    fn a_capture_s_name_dates_it() {
        let on = |p: &str| captured_on(&path(p)).map(|d| d.to_string());
        assert_eq!(on("raw/inbox/2026-12-01-1000-e-0000abcd.md").as_deref(), Some("2026-12-01"));
        assert_eq!(on("raw/inbox/2026-12-01-1000-e-0000ABCD.md"), None);
        assert_eq!(on("raw/inbox/by-hand.md"), None);
    }

    #[test]
    fn only_the_markdown_files_directly_in_the_inbox() {
        let files = [
            path("raw/inbox/b.md"),
            path("raw/inbox/a.md"),
            path("raw/inbox/a.md"),
            path("raw/inbox/n.txt"),
            path("raw/inbox/deeper/c.md"),
            path("raw/inboxes/d.md"),
            path("raw/e.md"),
        ];
        let found: Vec<&str> = captures(&files).into_iter().map(RelPath::as_str).collect();
        assert_eq!(found, ["raw/inbox/a.md", "raw/inbox/b.md"]);
        assert_eq!(pending(&files), 2);
    }
}
