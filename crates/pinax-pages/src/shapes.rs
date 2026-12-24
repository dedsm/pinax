use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::new::{NewError, Store};
use crate::page::{PageRef, Value};
use crate::plan::Unreadable;
use crate::schema::{ShapeTag, Status};
use crate::validate::{raw_file, sha256_hex};

pub(crate) const INBOX_DIR: &str = "raw/inbox/";

pub trait ShapeCreator {
    fn tag(&self) -> ShapeTag;

    fn flag(&self) -> String {
        format!("--{}", self.tag().name())
    }

    fn default_status(&self) -> Option<Status> {
        None
    }

    fn dated(&self) -> bool {
        false
    }

    fn fields(&self, _store: &Store<'_>) -> Result<Vec<(&'static str, Value)>, NewError> {
        Ok(Vec::new())
    }

    fn slug(&self, _given: &str, _store: &Store<'_>) -> Result<Option<String>, NewError> {
        Ok(None)
    }

    fn title(&self) -> Option<&'static str> {
        None
    }

    fn starts(&self) -> bool {
        true
    }
}

pub struct Person;

impl ShapeCreator for Person {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Person
    }
}

pub struct Org;

impl ShapeCreator for Org {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Org
    }
}

pub struct Event;

impl ShapeCreator for Event {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Event
    }

    fn default_status(&self) -> Option<Status> {
        Some(Status::Done)
    }

    fn dated(&self) -> bool {
        true
    }
}

pub struct DigestOf(pub String);

impl ShapeCreator for DigestOf {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Digest
    }

    fn flag(&self) -> String {
        "--digest-of".to_owned()
    }

    fn fields(&self, store: &Store<'_>) -> Result<Vec<(&'static str, Value)>, NewError> {
        let refuse = |why: String| NewError::Refused(Refusal::new(RefusalCode::BadValue, why));
        let src = raw_file(&self.0, store.listed);
        if src.as_ref().is_some_and(|s| s.as_str().starts_with(INBOX_DIR)) {
            let why = "a file in raw/inbox/ is a queue entry, not a source — file it into a page instead";
            return Err(refuse(why.to_owned()));
        }
        let Some(src) = src else {
            let why = format!(
                "--digest-of '{}': not a raw/ markdown file (a PDF is digested through its -fulltext.md sibling)",
                self.0
            );
            return Err(refuse(why));
        };
        let bytes = store.files.read_bytes(&src).map_err(|error| Unreadable { path: src.clone(), error })?;
        let target = src.as_str().strip_suffix(".md").unwrap_or(src.as_str());
        Ok(vec![("source", Value::Text(PageRef::to(target).into())), ("sha256", Value::Text(sha256_hex(&bytes)))])
    }
}
