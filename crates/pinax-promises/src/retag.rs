//! The retag lines a renamed person or series needs (brain.py 5193–5208 `_retag_hints`). A person or series page
//! without a `dstask_tag` is known to dstask by its file's stem, so renaming it orphans the tag on its open tasks:
//! `mv` prints the command that retags each, for the person to run (Pinax never edits dstask), and says so when
//! dstask cannot be read. Its cases are the binary's to show (tests/tests/dstask.rs): building a page here would take
//! the frontmatter codec, which Promises does not read.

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
