use std::fmt;

use uuid::Uuid;

use crate::edit::{one_line, tag};
use crate::file::TaskFile;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Folder {
    Open,
    Done,
}

impl fmt::Display for Folder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.into())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub folder: Folder,
    pub id: String,
}

pub const SUFFIX: &str = ".toml";

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}{SUFFIX}", self.folder, self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEdit {
    pub place: Place,
    pub text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub why: String,
    pub remedy: Option<String>,
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)?;
        self.remedy.iter().try_for_each(|remedy| write!(f, " — {remedy}"))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordError {
    Taken(String),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finishing(pub usize);

pub trait Tasks {
    fn ids(&self, folder: Folder) -> Result<Vec<String>, Unread>;

    fn text(&self, place: &Place) -> Result<String, Unread>;

    fn put_back(&self, place: &Place) -> String;

    fn record(&self, edits: &[FileEdit], message: &str) -> Result<(), RecordError>;

    fn last_change(&self, place: &Place) -> Result<Finishing, Unread>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    pub(crate) id: String,
    pub(crate) is_done: bool,
    pub(crate) file: TaskFile,
}

impl Imported {
    pub fn of(id: &str, is_done: bool, mut file: TaskFile) -> Result<Imported, String> {
        if !Uuid::parse_str(id).is_ok_and(|whole| whole.to_string() == id) {
            return Err("its name is no permanent id (a UUID, in lower case)".to_owned());
        }
        let checked = || {
            one_line(&file.text)?;
            file.tags.iter().map(|text| tag(text)).collect::<Result<Vec<_>, _>>()
        };
        file.tags = checked().map_err(|why| why.to_string())?;
        Ok(Imported { id: id.to_owned(), is_done, file })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

pub trait TasksElsewhere {
    fn tasks(&self) -> Result<Vec<Imported>, String>;
}

#[cfg(test)]
pub(crate) mod memory {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    use super::*;

    #[derive(Default)]
    pub(crate) struct MemoryTasks {
        pub(crate) files: RefCell<BTreeMap<Place, (String, Finishing)>>,
        pub(crate) messages: RefCell<Vec<String>>,
        pub(crate) reads: Cell<usize>,
        pub(crate) refuses: Option<RecordError>,
        pub(crate) forgets: Cell<bool>,
    }

    impl MemoryTasks {
        pub(crate) fn holds(&self, folder: Folder, id: &str, text: &str) {
            let place = Place { folder, id: id.to_owned() };
            self.files.borrow_mut().insert(place, (text.to_owned(), Finishing(0)));
        }
    }

    impl Tasks for MemoryTasks {
        fn ids(&self, folder: Folder) -> Result<Vec<String>, Unread> {
            self.reads.set(self.reads.get() + 1);
            Ok(self.files.borrow().keys().filter(|place| place.folder == folder).map(|p| p.id.clone()).collect())
        }

        fn text(&self, place: &Place) -> Result<String, Unread> {
            Ok(self.files.borrow()[place].0.clone())
        }

        fn put_back(&self, place: &Place) -> String {
            format!("put {place} back")
        }

        fn record(&self, edits: &[FileEdit], message: &str) -> Result<(), RecordError> {
            if let Some(refused) = &self.refuses {
                return Err(refused.clone());
            }
            self.messages.borrow_mut().push(message.to_owned());
            let commit = Finishing(self.messages.borrow().len());
            for FileEdit { place, text } in edits.iter().cloned() {
                match text {
                    Some(text) => self.files.borrow_mut().insert(place, (text, commit.clone())),
                    None => self.files.borrow_mut().remove(&place),
                };
            }
            Ok(())
        }

        fn last_change(&self, place: &Place) -> Result<Finishing, Unread> {
            let known = self.files.borrow().get(place).map(|(_, commit)| commit.clone());
            known.filter(|_| !self.forgets.get()).ok_or(Unread { why: "no answer".to_owned(), remedy: None })
        }
    }
}
