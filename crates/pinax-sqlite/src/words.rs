use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use pinax_encryption::ports::WordsBeside;
use pinax_kernel::relpath::RelPath;
use pinax_search::passages::Passage;
use pinax_search::ports::{Database, Digest, Kept, Near, Speaks, Weight};
use pinax_search::words::Words;
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, params};

const DIR: &str = "pinax";

const FILE: &str = "find-v1.db";

const OF_ANY_VERSION: &str = "find-v";

const VERSION: i64 = 2;

const TOKENS: &str = "tokenize = 'porter unicode61 remove_diacritics 2'";

#[derive(Clone, Copy)]
struct Shelf {
    page: &'static str,
    speech: &'static str,
    passage: &'static str,
}

const PAGES: Shelf = Shelf { page: "page", speech: "speech", passage: "passage" };

const SOURCES: Shelf = Shelf { page: "source", speech: "source_speech", passage: "source_passage" };

fn tables(Shelf { page, speech, passage }: Shelf) -> String {
    format!(
        "CREATE TABLE {page} (id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE, digest BLOB NOT NULL);
        CREATE VIRTUAL TABLE {speech} USING fts5(title, body, content = '', contentless_delete = 1, {TOKENS});
        CREATE VIRTUAL TABLE {passage} USING fts5(page UNINDEXED, line UNINDEXED, text, {TOKENS});"
    )
}

const FORMS: &str = "
    CREATE VIRTUAL TABLE asked USING fts5(word, tokenize = 'porter unicode61 remove_diacritics 2');
    CREATE VIRTUAL TABLE form USING fts5vocab(asked, instance);
";

const EACH_ONCE: &str = "
    SELECT min(doc) FROM (SELECT doc, group_concat(term, ' ' ORDER BY offset) AS said FROM form GROUP BY doc)
    GROUP BY said";

fn asks_who_speaks(Shelf { page, speech, .. }: Shelf) -> String {
    format!(
        "WITH spoke AS MATERIALIZED (
            SELECT {speech}.rowid AS id, bm25({speech}) AS far
            FROM json_each(?1) AS word JOIN {speech} ON {speech} MATCH word.value)
        SELECT {page}.path, count(*), -sum(far) FROM spoke JOIN {page} USING (id) GROUP BY id"
    )
}

fn asks_what_is_near(Shelf { page, passage, .. }: Shelf) -> String {
    format!(
        "WITH near AS MATERIALIZED (
            SELECT {passage}.rowid AS at, {passage}.line AS line, {passage}.text AS text, bm25({passage}) AS far
            FROM json_each(?1) AS word JOIN {passage} ON {passage} MATCH word.value
            WHERE {passage}.page = (SELECT id FROM {page} WHERE path = ?2))
        SELECT line, text, count(*), -sum(far) FROM near GROUP BY at ORDER BY at"
    )
}

pub struct WordsFile(Option<PathBuf>);

pub struct FoundWords(Connection);

pub struct WordsOf<'a> {
    database: &'a Connection,
    shelf: Shelf,
}

impl FoundWords {
    pub fn of_pages(&self) -> WordsOf<'_> {
        WordsOf { database: &self.0, shelf: PAGES }
    }

    pub fn of_sources(&self) -> WordsOf<'_> {
        WordsOf { database: &self.0, shelf: SOURCES }
    }
}

fn said(why: impl std::fmt::Display) -> String {
    format!("the search's database, .git/{DIR}/{FILE}: {why}")
}

fn told(why: rusqlite::Error) -> String {
    let what_to_do = if is_damaged(&why) { "; delete it, and the next search makes it again" } else { "" };
    said(why) + what_to_do
}

impl WordsFile {
    pub fn of(git_dir: Option<&Path>) -> WordsFile {
        WordsFile(git_dir.map(|dir| dir.join(DIR)))
    }

    pub fn open(&self) -> Result<FoundWords, String> {
        let dir = self.0.as_deref().ok_or("there is no repository to keep the search's database in")?;
        kept_in(dir).map(FoundWords)
    }
}

fn kept_in(dir: &Path) -> Result<Connection, String> {
    fs::create_dir_all(dir).map_err(said)?;
    if let Ok(Some(kept)) = of_this_version(dir) {
        return Ok(kept);
    }
    let one_at_a_time = File::open(dir).map_err(said)?;
    one_at_a_time.lock().map_err(said)?;
    if let Some(kept) = of_this_version(dir)? {
        return Ok(kept);
    }
    take_away(dir).map_err(said)?;
    made(dir)
}

fn of_this_version(dir: &Path) -> Result<Option<Connection>, String> {
    if !dir.join(FILE).exists() {
        return Ok(None);
    }
    let kept = at(dir)?;
    match kept.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0)) {
        Ok(VERSION) => Ok(Some(kept)),
        Err(why) if !is_damaged(&why) => Err(said(why)),
        Ok(_) | Err(_) => Ok(None),
    }
}

fn at(dir: &Path) -> Result<Connection, String> {
    let only_what_is_there = OpenFlags::default().difference(OpenFlags::SQLITE_OPEN_CREATE);
    Connection::open_with_flags(dir.join(FILE), only_what_is_there).map_err(said)
}

fn is_damaged(why: &rusqlite::Error) -> bool {
    matches!(why.sqlite_error_code(), Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt))
}

fn made(dir: &Path) -> Result<Connection, String> {
    OpenOptions::new().create_new(true).append(true).mode(0o600).open(dir.join(FILE)).map_err(said)?;
    let database = at(dir)?;
    let tables = [PAGES, SOURCES].map(tables).concat();
    database.execute_batch(&format!("BEGIN; {tables} PRAGMA user_version = {VERSION}; COMMIT;")).map_err(said)?;
    Ok(database)
}

fn take_away(dir: &Path) -> Result<(), String> {
    let listed = match fs::read_dir(dir) {
        Err(why) if why.kind() == ErrorKind::NotFound => return Ok(()),
        listed => listed.map_err(|why| why.to_string())?,
    };
    for file in listed {
        let file = file.map_err(|why| why.to_string())?;
        if file.file_name().to_string_lossy().starts_with(OF_ANY_VERSION) {
            match fs::remove_file(file.path()) {
                Err(why) if why.kind() != ErrorKind::NotFound => {
                    return Err(format!("{}: {why}", file.path().display()));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

impl WordsBeside for WordsFile {
    fn take_away(&self) -> Result<(), String> {
        self.0.as_deref().map_or(Ok(()), take_away)
    }
}

fn phrases(words: &Words) -> String {
    let each = words.as_slice().iter().map(|word| format!("\"{}\"", word.replace('"', "\"\"")));
    serde_json::Value::from(each.collect::<Vec<_>>()).to_string()
}

fn held(database: &Connection, Shelf { page, .. }: Shelf) -> rusqlite::Result<BTreeMap<String, Digest>> {
    let mut asked = database.prepare(&format!("SELECT path, digest FROM {page}"))?;
    asked.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect()
}

fn keep(database: &Connection, shelf: Shelf, read: &[Kept], gone: &[&str]) -> rusqlite::Result<()> {
    let Shelf { page, speech, passage } = shelf;
    let change = database.unchecked_transaction()?;
    for path in gone.iter().copied().chain(read.iter().map(|kept| kept.path.as_str())) {
        let was = format!("DELETE FROM {page} WHERE path = ?1 RETURNING id");
        if let Some(id) = change.query_row(&was, [path], |row| row.get::<_, i64>(0)).optional()? {
            change.execute(&format!("DELETE FROM {speech} WHERE rowid = ?1"), [id])?;
            change.execute(&format!("DELETE FROM {passage} WHERE page = ?1"), [id])?;
        }
    }
    let keeps_page = format!("INSERT INTO {page} (path, digest) VALUES (?1, ?2)");
    let keeps_speech = format!("INSERT INTO {speech} (rowid, title, body) VALUES (?1, ?2, ?3)");
    let keeps_passage = format!("INSERT INTO {passage} (page, line, text) VALUES (?1, ?2, ?3)");
    for Kept { path, digest, cut } in read {
        change.execute(&keeps_page, params![path.as_str(), digest])?;
        let id = change.last_insert_rowid();
        let body = cut.passages.iter().map(|passage| passage.text.as_str()).collect::<Vec<_>>().join("\n");
        change.execute(&keeps_speech, params![id, cut.title, body])?;
        for Passage { line, text } in &cut.passages {
            change.execute(&keeps_passage, params![id, line, text])?;
        }
    }
    change.commit()
}

fn each_once(words: &Words) -> rusqlite::Result<Words> {
    let forms = Connection::open_in_memory()?;
    forms.execute_batch(FORMS)?;
    for (place, word) in words.as_slice().iter().enumerate() {
        forms.execute("INSERT INTO asked (rowid, word) VALUES (?1, ?2)", params![place, word])?;
    }
    let mut asked = forms.prepare(EACH_ONCE)?;
    let places = asked.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<BTreeSet<usize>>>()?;
    Ok(words.only(&places))
}

fn weight(row: &rusqlite::Row<'_>, at: usize) -> rusqlite::Result<Weight> {
    Ok(Weight { words: row.get(at)?, much: row.get(at + 1)? })
}

fn speaking(database: &Connection, shelf: Shelf, words: &Words) -> rusqlite::Result<Vec<Speaks>> {
    let mut asked = database.prepare(&asks_who_speaks(shelf))?;
    asked.query_map([phrases(words)], |row| Ok(Speaks { path: row.get(0)?, weight: weight(row, 1)? }))?.collect()
}

fn nearest(database: &Connection, shelf: Shelf, words: &Words, path: &RelPath) -> rusqlite::Result<Vec<Near>> {
    let mut asked = database.prepare_cached(&asks_what_is_near(shelf))?;
    let near = |row: &rusqlite::Row<'_>| {
        Ok(Near { passage: Passage { line: row.get(0)?, text: row.get(1)? }, weight: weight(row, 2)? })
    };
    asked.query_map([phrases(words).as_str(), path.as_str()], near)?.collect()
}

impl Database for WordsOf<'_> {
    fn held(&self) -> Result<BTreeMap<String, Digest>, String> {
        held(self.database, self.shelf).map_err(told)
    }

    fn keep(&self, read: &[Kept], gone: &[&str]) -> Result<(), String> {
        keep(self.database, self.shelf, read, gone).map_err(told)
    }

    fn each_once(&self, words: &Words) -> Result<Words, String> {
        each_once(words).map_err(told)
    }

    fn speaking(&self, words: &Words) -> Result<Vec<Speaks>, String> {
        speaking(self.database, self.shelf, words).map_err(told)
    }

    fn nearest(&self, words: &Words, path: &RelPath) -> Result<Vec<Near>, String> {
        nearest(self.database, self.shelf, words, path).map_err(told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pinax_search::passages::Cut;

    fn kept(path: &str, title: &str, passages: &[&str]) -> Kept {
        let passages = passages.iter().zip(1..).map(|(text, line)| Passage { line, text: (*text).to_owned() });
        let cut = Cut { title: title.to_owned(), passages: passages.collect() };
        Kept { path: RelPath::new(path).expect("a path"), digest: [7; 32], cut }
    }

    fn folder() -> (tempfile::TempDir, WordsFile) {
        let git = tempfile::tempdir().expect("a folder");
        let file = WordsFile::of(Some(git.path()));
        (git, file)
    }

    fn spoken(database: &WordsOf<'_>, asked: &str) -> Vec<(String, usize)> {
        let words = Words::of(asked).expect("words");
        let speaks = database.speaking(&words).expect("asked");
        let mut found: Vec<_> = speaks.into_iter().map(|s| (s.path, s.weight.words)).collect();
        found.sort();
        found
    }

    fn holds(file: &WordsFile) -> usize {
        file.open().expect("opened").of_pages().held().expect("held").len()
    }

    fn keeps(file: &WordsFile, path: &str) {
        file.open().expect("opened").of_pages().keep(&[kept(path, "A", &["tide"])], &[]).expect("kept");
    }

    #[test]
    fn a_page_put_again_or_taken_away_leaves_nothing_of_what_it_said() {
        let (_git, file) = folder();
        let opened = file.open().expect("made");
        let database = opened.of_pages();
        database.keep(&[kept("a.md", "Boats", &["tide"]), kept("b.md", "B", &["tides"])], &[]).expect("kept");
        let each = |path: &str, words| (path.to_owned(), words);
        assert_eq!(spoken(&database, "tide boat"), [each("a.md", 2), each("b.md", 1)]);
        database.keep(&[kept("a.md", "Boats", &["wind"])], &["b.md", "never.md"]).expect("kept");
        assert_eq!((spoken(&database, "tide"), spoken(&database, "boat wind")), (vec![], vec![each("a.md", 2)]));
        assert_eq!(database.held(), Ok(BTreeMap::from([("a.md".to_owned(), [7; 32])])));
    }

    #[test]
    fn what_a_page_and_what_a_source_say_are_kept_and_weighed_apart() {
        let (_git, file) = folder();
        let opened = file.open().expect("made");
        let (pages, sources) = (opened.of_pages(), opened.of_sources());
        pages.keep(&[kept("a.md", "A", &["tide"])], &[]).expect("kept");
        let much = |database: &WordsOf<'_>| {
            database.speaking(&Words::of("tide").expect("a word")).expect("asked")[0].weight.much
        };
        let alone = much(&pages);
        sources.keep(&[kept("log.md", "", &["tide", "tide and tide"])], &[]).expect("kept");
        assert_eq!(much(&pages).total_cmp(&alone), std::cmp::Ordering::Equal);
        assert_eq!((spoken(&pages, "tide").len(), spoken(&sources, "tide").len()), (1, 1));
        sources.keep(&[], &["log.md", "a.md"]).expect("gone");
        assert_eq!((spoken(&pages, "tide").len(), sources.held().expect("held").len()), (1, 0));
    }

    #[test]
    fn of_the_forms_of_a_word_the_first_alone_is_asked() {
        let asked = Words::of("Pilots pilot café v1.2 piloting cafe 1.2 crane").expect("words");
        let (_git, file) = folder();
        let once = file.open().expect("made").of_pages().each_once(&asked).expect("asked");
        assert_eq!(once.as_slice(), ["pilots", "café", "v1.2", "1.2", "crane"]);
    }

    #[test]
    fn a_passage_is_told_with_how_many_of_the_words_it_has_and_weighs_more_when_it_says_little_else() {
        let (_git, file) = folder();
        let opened = file.open().expect("made");
        let database = opened.of_pages();
        let long = format!("tide and boat {}", "and so on ".repeat(20));
        let page = kept("a.md", "A", &["boat", &long, "the boat of someone", "wind"]);
        database.keep(&[page, kept("b.md", "B", &["boat tide"])], &[]).expect("kept");
        let words = Words::of("boats tides").expect("words");
        let near = database.nearest(&words, &RelPath::new("a.md").expect("a path")).expect("asked");
        let told: Vec<_> = near.iter().map(|near| (near.passage.line, near.weight.words)).collect();
        assert_eq!(told, [(1, 1), (2, 2), (3, 1)]);
        assert!(near[0].weight.much > near[2].weight.much, "{near:?}");
    }

    #[test]
    fn what_is_kept_is_there_the_next_time_until_it_is_taken_away() {
        let git = tempfile::tempdir().expect("a folder");
        let file = WordsFile::of(Some(git.path()));
        assert_eq!(file.take_away(), Ok(()), "nothing is there yet");
        keeps(&file, "a.md");
        assert_eq!(holds(&file), 1);
        fs::write(git.path().join("pinax/seen-v1.json"), "{}").expect("another's");
        file.take_away().expect("taken away");
        let left = fs::read_dir(git.path().join("pinax")).expect("the folder").count();
        assert_eq!((left, holds(&file)), (1, 0));
    }

    #[test]
    fn where_it_cannot_be_kept_a_search_says_so() {
        let (git, file) = folder();
        fs::write(git.path().join("pinax"), "a file where the folder goes").expect("written");
        let why = file.open().err().expect("not opened");
        assert!(why.starts_with("the search's database, .git/pinax/find-v1.db: "), "{why}");
        assert!(WordsFile::of(None).open().is_err());
    }
}
