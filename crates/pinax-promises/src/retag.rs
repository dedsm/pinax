//! The retag lines a renamed person or series needs (brain.py 5193–5208 `_retag_hints`). A person or series page
//! without a `dstask_tag` is known to dstask by its file's stem, so renaming it orphans the tag on its open tasks:
//! `mv` prints the command that retags each, for the person to run (Pinax never edits dstask), and says so when
//! dstask cannot be read.

use pinax_pages::page::Page;
use pinax_pages::schema::ShapeTag;

use crate::task::TaskRead;

/// The lines a move prints last: the commands on stdout, the note on stderr.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hints {
    pub out: Vec<String>,
    pub err: Vec<String>,
}

/// The retag lines for `page` (its frontmatter) renamed from the stem `old` to `new`, the open tasks being what
/// `read` gives; `read` is asked only for a person or series with no `dstask_tag` whose stem changes.
pub fn hints(page: &Page, old: &str, new: &str, read: impl FnOnce() -> TaskRead) -> Hints {
    let shaped = ShapeTag::Person.on(page) || ShapeTag::Series.on(page);
    let tagged = page.get("dstask_tag").is_some_and(|tag| !tag.is_falsy());
    if old == new || !shaped || tagged {
        return Hints::default();
    }
    match read() {
        TaskRead::Unavailable(why) => Hints {
            out: vec![],
            err: vec![format!(
                "note: dstask could not be read ({why}) — tasks tagged +{old} need `dstask <id> modify -{old} +{new}`"
            )],
        },
        read => Hints {
            out: read
                .tasks()
                .iter()
                .filter(|t| t.tags.iter().any(|tag| tag == old))
                .map(|t| format!("dstask {} modify -{old} +{new}", t.id))
                .collect(),
            err: vec![],
        },
    }
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;
    use crate::task::Task;

    fn task(id: &str, tags: &[&str]) -> Task {
        Task {
            uuid: format!("u{id}"),
            id: id.into(),
            status: "pending".into(),
            tags: tags.iter().map(|t| (*t).to_owned()).collect(),
            project: String::new(),
        }
    }

    fn page(frontmatter: &str) -> Page {
        parse(&format!("---\ntitle: x\n{frontmatter}---\n")).unwrap()
    }

    #[test]
    fn each_open_task_tagged_with_the_old_stem_gets_its_line() {
        let read = || TaskRead::Ok(vec![task("4", &["owed", "pat"]), task("5", &["errand"]), task("9", &["pat"])]);
        let hints = hints(&page("tags: [person]\n"), "pat", "kim", read);
        assert_eq!(hints.out, ["dstask 4 modify -pat +kim", "dstask 9 modify -pat +kim"]);
        assert!(hints.err.is_empty());
    }

    #[test]
    fn an_unreadable_dstask_is_a_note() {
        let hints = hints(&page("tags: [series]\n"), "a", "b", || TaskRead::Unavailable("why".into()));
        assert_eq!(
            hints.err,
            ["note: dstask could not be read (why) — tasks tagged +a need `dstask <id> modify -a +b`"]
        );
        assert!(hints.out.is_empty());
    }

    #[test]
    fn other_pages_a_dstask_tag_or_a_kept_stem_never_read_dstask() {
        for (fm, old, new) in [
            ("tags: [person]\ndstask_tag: lead\n", "a", "b"),
            ("tags: [project]\n", "a", "b"),
            ("tags: [person]\n", "a", "a"),
        ] {
            let hints = hints(&page(fm), old, new, || panic!("dstask read for {fm:?}"));
            assert_eq!(hints, Hints::default());
        }
    }

    #[test]
    fn absent_off_and_skipped_print_nothing() {
        for read in [TaskRead::Absent("x".into()), TaskRead::Off, TaskRead::Skipped] {
            assert_eq!(hints(&page("tags: [person]\n"), "a", "b", || read.clone()), Hints::default());
        }
    }
}
