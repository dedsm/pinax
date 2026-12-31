use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;

use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, strip};
use unicode_general_category::{GeneralCategory, get_general_category};

use crate::capture::INBOX_DIR;
use crate::findings::{Name, is_wrong_within};

const LEADS_ON: [char; 3] = [':', ',', ';'];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub path: RelPath,
    pub content: String,
    pub text: String,
    pub captured: Option<(Date, String)>,
    pub about: Option<String>,
    item: Option<String>,
}

impl Note {
    pub fn of(path: RelPath, content: String) -> Note {
        let page = parse(&content);
        let page = page.filter(|page| !is_wrong_within(Some(page)));
        let field = |key| page.as_ref().and_then(|page| page.text(key)).map(str::to_owned);
        let name = Name::of(path.as_str().rsplit('/').next().unwrap_or_default());
        let stamp = field("captured").or_else(|| name.map(|name| name.stamp()));
        Note {
            text: strip(page.as_ref().map_or(&content, |page| page.body())).to_owned(),
            captured: stamp.and_then(|stamp| {
                let (on, at) = stamp.split_once(' ')?;
                Some((on.parse().ok()?, at.to_owned()))
            }),
            about: page.as_ref().and_then(about).map(str::to_owned),
            item: field("item"),
            path,
            content,
        }
    }

    pub fn mark(&self) -> String {
        sha1_smol::Sha1::from(&self.content).digest().to_string()
    }

    fn on_a_line(&self) -> String {
        self.text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn names(&self) -> String {
        let leads_on = |letter: char| {
            letter.is_whitespace()
                || LEADS_ON.contains(&letter)
                || get_general_category(letter) == GeneralCategory::DashPunctuation
        };
        let says = |line: &&str| line.contains(char::is_alphanumeric);
        let line = self.text.lines().find(says).or_else(|| self.text.lines().next()).unwrap_or_default();
        line.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(leads_on).to_owned()
    }

    pub fn in_the_history_of(&self, page: &str) -> String {
        let item = self.item.as_ref().map(|item| format!(" ({item})")).unwrap_or_default();
        format!("[[{page}]]: {}{item}", self.on_a_line())
    }

    pub fn starts(&self, page: &str) -> String {
        format!("[[{page}]]: started from: {}", self.on_a_line())
    }
}

pub fn about(kept: &Page) -> Option<&str> {
    kept.text("about").filter(|about| !about.is_empty())
}

pub fn notes(files: &[RelPath], store: &dyn StoreFiles) -> Vec<Result<Note, (RelPath, ReadError)>> {
    let read = |path: &RelPath| match store.read_text(path) {
        Ok(content) => Some(Ok(Note::of(path.clone(), content))),
        Err(ReadError::Missing) => None,
        Err(error) => Some(Err((path.clone(), error))),
    };
    let mut notes: Vec<_> = captures(files).into_iter().rev().filter_map(read).collect();
    let captured = |note: &Result<Note, _>| note.as_ref().ok().and_then(|note| note.captured.clone());
    notes.sort_by_key(|note| std::cmp::Reverse(captured(note)));
    notes
}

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
    use pinax_kernel::store::MemoryStore;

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
    fn a_capture_is_read_into_its_words_and_what_is_none_is_kept_whole() {
        let content =
            "---\ncaptured: 2026-12-01 10:00\nabout: \"[[p]]\"\nitem: task:1\n---\n***\nBuy  rope\n\n\tnine m\n";
        let id = crate::capture::EntryId::of(content);
        let note = Note::of(path(&format!("raw/inbox/2026-12-01-1000-{id}.md")), content.to_owned());
        assert_eq!(note.text, "***\nBuy  rope\n\n\tnine m");
        assert_eq!((note.about.as_deref(), note.names().as_str()), (Some("[[p]]"), "Buy rope"));
        assert_eq!(note.captured, Some(("2026-12-01".parse().expect("a date"), "10:00".to_owned())));
        assert_eq!(note.in_the_history_of("a/p"), "[[a/p]]: *** Buy rope nine m (task:1)");
        assert_eq!(note.starts("p"), "[[p]]: started from: *** Buy rope nine m");
        assert_eq!(Note::of(path("raw/inbox/by-hand.md"), content.to_owned()).captured, note.captured);
        let odd = content.replace("item", "colour");
        let unread = Note::of(path("raw/inbox/by-hand.md"), odd.clone());
        assert_eq!((unread.text.as_str(), unread.about, unread.captured), (odd.trim_end(), None, None));
        assert!(Note::of(note.path.clone(), odd).captured.is_some());
        assert_ne!(Note::of(path("raw/inbox/a.md"), "a".to_owned()).mark(), note.mark());
    }

    #[test]
    fn the_latest_is_first_and_what_has_no_time_last() {
        let paths = ["b.md", "2026-12-01-1000-e-0000abcd.md", "2026-12-02-0900-e-0000abcd.md", "gone.md", "c.md"]
            .map(|name| path(&format!("raw/inbox/{name}")));
        let store = paths[..3].iter().fold(MemoryStore::new(), |store, path| store.with(path.clone(), "x"));
        let store = store.with(paths[4].clone(), b"\xff".to_vec());
        let read: Vec<String> = notes(&paths, &store)
            .into_iter()
            .map(|note| note.map_or_else(|(path, _)| format!("{path} unread"), |note| note.path.to_string()))
            .collect();
        let named = ["2026-12-02-0900-e-0000abcd.md", "2026-12-01-1000-e-0000abcd.md", "c.md unread", "b.md"];
        assert_eq!(read, named.map(|name| format!("raw/inbox/{name}")));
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
