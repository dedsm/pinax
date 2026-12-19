//! The files `capture` writes (brain.py 6660–6676, 9315–9358, 14752–14765, 14844–14898: `INBOX_*`, `_inbox_id`,
//! `cmd_capture`, `_capture_body`, `_about_link`, `_capture_file`, `_inbox_render`, `_title_file`, `_TITLE_RE`).
//!
//! An inbox capture is `raw/inbox/<YYYY-MM-DD>-<HHMM>-<id>.md`: frontmatter (`captured: YYYY-MM-DD HH:MM` from the
//! clock, then `about` as a link to the page it is about, then `item`, then `from`), then the text as typed with only the
//! whitespace around it dropped. The id is `e-` and the first eight hex digits of the SHA-1 of the file's whole
//! content, so the same capture in the same minute has the same name. A named raw file is `raw/<date>-<title>.md`:
//! the text as given, behind an `about` link when there is one. Neither is ever edited or overwritten: `raw/` is
//! immutable.

use std::fmt;

use pinax_kernel::date::{Date, LocalDateTime};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_pages::frontmatter::scalar;
use pinax_pages::page::{PageRef, stem, strip};
use pinax_pages::resolve::shared_stems;

/// The inbox: the folder of the one-file captures.
pub const INBOX_DIR: &str = "raw/inbox";

/// The frontmatter keys a capture may hold, in the order it writes them (brain's `INBOX_KEYS` less `module`, which
/// Pinax does not have).
pub const KEYS: [&str; 4] = ["captured", "about", "item", "from"];

/// The longest `--from` value.
const FROM_MAX: usize = 64;

/// An inbox capture's id: `e-` and the first eight hex digits of the SHA-1 of the file's whole content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryId(String);

impl EntryId {
    /// The id of a capture whose file holds `content`.
    pub fn of(content: &str) -> EntryId {
        let hex = sha1_smol::Sha1::from(content).digest().to_string();
        EntryId(format!("e-{}", &hex[..8]))
    }

    /// The id as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The text to capture, as given: not blank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text(String);

impl Text {
    /// `given`, refused when it is empty or whitespace alone.
    pub fn new(given: String) -> Result<Text, Refusal> {
        if strip(&given).is_empty() {
            return Err(Refusal::new(RefusalCode::MissingArgument, "nothing to capture (empty input)"));
        }
        Ok(Text(given))
    }

    /// As an inbox capture holds it: its line breaks made `\n`, the whitespace around it dropped, its inner whitespace
    /// kept.
    fn body(&self) -> String {
        strip(&self.0.replace("\r\n", "\n")).to_owned()
    }

    /// As a named raw file holds it: as given, ending with a line break.
    fn as_given(&self) -> String {
        if self.0.ends_with('\n') { self.0.clone() } else { format!("{}\n", self.0) }
    }
}

/// A named raw file's title: letters, digits, dots, dashes and underscores, starting with a letter or a digit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    /// `given`, refused when it is empty or holds anything else.
    pub fn new(given: &str) -> Result<Title, Refusal> {
        let mut chars = given.chars();
        let Some(first) = chars.next() else {
            return Err(Refusal::new(RefusalCode::MissingArgument, "--title needs a file name"));
        };
        if !first.is_ascii_alphanumeric() || !chars.all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) {
            return Err(Refusal::new(
                RefusalCode::BadValue,
                format!("'{given}' is not a file name: letters, digits, dots, dashes and underscores"),
            ));
        }
        Ok(Title(given.to_owned()))
    }
}

/// The view a capture was made from: a view id or `module:<name>`, one to 64 of letters, digits and `_.:-`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FromView(String);

impl FromView {
    /// `given`, refused when it is not one.
    pub fn new(given: &str) -> Result<FromView, Refusal> {
        let ok = (1..=FROM_MAX).contains(&given.len())
            && given.chars().all(|c| c.is_ascii_alphanumeric() || "_.:-".contains(c));
        if !ok {
            return Err(Refusal::new(RefusalCode::BadValue, format!("--from '{given}' is not a valid value")));
        }
        Ok(FromView(given.to_owned()))
    }
}

/// The longest `--item` value, in characters.
const ITEM_MAX: usize = 300;

/// The item a capture is about (a path, `dstask:<uuid>`, …): one line of 1 to 300 characters, not starting or
/// ending with whitespace (brain's `_INBOX_ITEM`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item(String);

impl Item {
    /// `given`, refused when it is not one.
    pub fn new(given: &str) -> Result<Item, Refusal> {
        // Python's whitespace (`\S` in brain's pattern), the information separators included: none at either end.
        let ok = !given.is_empty()
            && strip(given) == given
            && given.chars().count() <= ITEM_MAX
            && !given.contains(['\n', '\r']);
        if !ok {
            return Err(Refusal::new(RefusalCode::BadValue, format!("--item '{given}' is not a valid value")));
        }
        Ok(Item(given.to_owned()))
    }

    /// The item as given.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The link a capture's `about` writes to the page at `page`, the store's files being `files`: `[[stem]]`, or
/// `[[path]]` (without `.md`) when another markdown file shares its stem.
pub fn about(page: &RelPath, files: &[RelPath]) -> PageRef {
    let p = page.as_str();
    let s = stem(p);
    let target = if shared_stems(files).contains(s) { p.strip_suffix(".md").unwrap_or(p) } else { s };
    PageRef::to(target)
}

/// A file `capture` writes: its path in the store and its content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Capture {
    /// A capture in the inbox, and its id.
    Inbox { path: RelPath, content: String, id: EntryId },
    /// A named raw file.
    Named { path: RelPath, content: String },
}

/// The inbox capture of `text`, made at `when`, about the page `about` links to and the item `item`, from the view
/// `from`.
pub fn inbox(
    when: LocalDateTime,
    text: &Text,
    about: Option<&PageRef>,
    item: Option<&Item>,
    from: Option<&FromView>,
) -> Capture {
    let mut head = vec![format!("captured: {}", stamp(when))];
    if let Some(about) = about {
        head.push(format!("about: {}", scalar(about.as_str())));
    }
    if let Some(item) = item {
        head.push(format!("item: {}", scalar(&item.0)));
    }
    if let Some(from) = from {
        head.push(format!("from: {}", scalar(&from.0)));
    }
    let content = format!("---\n{}\n---\n{}\n", head.join("\n"), text.body());
    let id = EntryId::of(&content);
    let name = format!("{INBOX_DIR}/{}-{:02}{:02}-{id}.md", when.date(), when.hour(), when.minute());
    let path = RelPath::new(&name).expect("a date, a time and an id make a store path");
    Capture::Inbox { path, content, id }
}

/// The named raw file `title` holding `text`, written on `today`, behind a link to the page `about` names.
pub fn named(today: Date, text: &Text, about: Option<&PageRef>, title: &Title) -> Capture {
    let body = text.as_given();
    let content = match about {
        Some(about) => format!("---\nabout: {}\n---\n{body}", scalar(about.as_str())),
        None => body,
    };
    let path = RelPath::new(&format!("raw/{today}-{}.md", title.0)).expect("a date and a title make a store path");
    Capture::Named { path, content }
}

/// `YYYY-MM-DD HH:MM`: the minute a capture was made.
fn stamp(when: LocalDateTime) -> String {
    format!("{} {:02}:{:02}", when.date(), when.hour(), when.minute())
}

impl Capture {
    /// Where it is written.
    pub fn path(&self) -> &RelPath {
        match self {
            Capture::Inbox { path, .. } | Capture::Named { path, .. } => path,
        }
    }

    /// What it holds.
    pub fn content(&self) -> &str {
        match self {
            Capture::Inbox { content, .. } | Capture::Named { content, .. } => content,
        }
    }

    /// The refusal when something is already at its path in `files` (a raw file is never overwritten); none when
    /// nothing is.
    pub fn taken(&self, files: &dyn StoreFiles) -> Option<Refusal> {
        if let Err(ReadError::Missing) = files.read_prefix(self.path(), 0) {
            return None;
        }
        let path = self.path();
        let message = match self {
            Capture::Inbox { .. } => {
                format!("{path} already exists: the same capture in the same minute (raw captures are immutable)")
            }
            Capture::Named { .. } => format!("{path} already exists (raw captures are immutable)"),
        };
        Some(Refusal::new(RefusalCode::PageExists, message))
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn at(hour: u8, minute: u8) -> LocalDateTime {
        LocalDateTime::new(Date::new(2026, 12, 9).expect("a date"), hour, minute, 30).expect("a time")
    }

    fn text(given: &str) -> Text {
        Text::new(given.to_owned()).expect("a text")
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    #[test]
    fn the_id_is_the_hash_of_the_whole_content() {
        let Capture::Inbox { path, content, id } = inbox(at(9, 5), &text("x"), None, None, None) else {
            panic!("inbox")
        };
        assert_eq!(content, "---\ncaptured: 2026-12-09 09:05\n---\nx\n");
        assert_eq!(id.as_str(), "e-bf8f90cc", "sha1sum of the content");
        assert_eq!(path.as_str(), format!("raw/inbox/2026-12-09-0905-{id}.md"));
    }

    #[test]
    fn about_and_from_are_written_in_that_order_quoted_when_they_must_be() {
        let about = PageRef::to("p");
        let from = FromView::new("module:m").expect("a view");
        let c = inbox(at(12, 0), &text(" a\r\nb "), Some(&about), None, Some(&from));
        assert_eq!(c.content(), "---\ncaptured: 2026-12-09 12:00\nabout: \"[[p]]\"\nfrom: \"module:m\"\n---\na\nb\n");
    }

    #[test]
    fn a_named_file_keeps_the_text_as_given() {
        let today = Date::new(2026, 12, 9).expect("a date");
        let title = Title::new("n").expect("a title");
        assert_eq!(named(today, &text(" t "), None, &title).content(), " t \n");
        assert_eq!(
            named(today, &text("t\n"), Some(&PageRef::to("p")), &title).content(),
            "---\nabout: \"[[p]]\"\n---\nt\n"
        );
        assert_eq!(named(today, &text("t"), None, &title).path().as_str(), "raw/2026-12-09-n.md");
    }

    #[test]
    fn titles_and_views_are_refused_outside_their_grammar() {
        for good in ["a", "9", "a.b_c-d", "A1."] {
            assert!(Title::new(good).is_ok(), "{good}");
        }
        for bad in [".a", "-a", "_a", "a/b", "a b", "é"] {
            assert_eq!(Title::new(bad).map_err(|r| r.code()), Err(RefusalCode::BadValue), "{bad}");
        }
        assert_eq!(Title::new("").map_err(|r| r.code()), Err(RefusalCode::MissingArgument));
        for good in ["today", "module:reading-list", "a_b.c", &"x".repeat(64)] {
            assert!(FromView::new(good).is_ok(), "{good}");
        }
        for bad in ["", "a b", "a/b", &"x".repeat(65)] {
            assert!(FromView::new(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn blank_text_is_nothing_to_capture() {
        for blank in ["", " ", "\n\t\r\n"] {
            assert_eq!(Text::new(blank.to_owned()).map_err(|r| r.code()), Err(RefusalCode::MissingArgument));
        }
    }

    #[test]
    fn about_is_the_stem_unless_another_file_shares_it() {
        let files = [path("projects/x.md"), path("areas/y.md"), path("raw/y.md"), path("tmp/x.md")];
        assert_eq!(about(&files[0], &files).as_str(), "[[x]]");
        assert_eq!(about(&files[1], &files).as_str(), "[[areas/y]]");
    }

    #[test]
    fn a_path_already_taken_is_refused() {
        let c = inbox(at(12, 0), &text("x"), None, None, None);
        assert_eq!(c.taken(&MemoryStore::new()), None);
        let files = MemoryStore::new().with(c.path().clone(), "x");
        assert_eq!(c.taken(&files).map(|r| r.code()), Some(RefusalCode::PageExists));
    }

    #[test]
    fn an_item_is_one_line_trimmed_at_both_ends_of_at_most_300_characters() {
        for ok in ["x", "dstask:u-1", "projects/a b.md", &"é".repeat(300)] {
            assert_eq!(Item::new(ok).map(|i| i.as_str().to_owned()), Ok(ok.to_owned()), "{ok:?}");
        }
        for bad in ["", " x", "x ", "\u{1c}x", "x\u{1f}", "a\nb", "a\rb", &"x".repeat(301)] {
            assert_eq!(Item::new(bad).map_err(|r| r.code()), Err(RefusalCode::BadValue), "{bad:?}");
        }
    }
}
