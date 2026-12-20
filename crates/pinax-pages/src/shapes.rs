//! The shapes `new` can give a page (brain.py 4315–4339, `cmd_new`'s shape branches): the ShapeCreator hook, and the
//! shapes of Pages' own, person, org, event and digest. A shape is a resource with a tag of its own; its flag asks
//! for it, and it may change the default status, date the file name and pin fields. The shapes the Meetings context
//! owns (a series, a perf review, evidence: E31, E33, E34) are its own ShapeCreators, which may also name the page
//! (a neutral id), title it and keep it from being `started`; their skeletons are kept with the others (`new`).

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::new::{NewError, Store};
use crate::page::{PageRef, Value};
use crate::plan::Unreadable;
use crate::schema::{ShapeTag, Status};
use crate::validate::{raw_file, sha256_hex};

/// The captures waiting to be filed: a queue, never a source.
pub(crate) const INBOX_DIR: &str = "raw/inbox/";

/// What a shape adds to the page `new` creates.
pub trait ShapeCreator {
    /// The tag the page carries.
    fn tag(&self) -> ShapeTag;

    /// The flag that asks for the shape, as a refusal names it.
    fn flag(&self) -> String {
        format!("--{}", self.tag().name())
    }

    /// The status the page gets when none is given.
    fn default_status(&self) -> Option<Status> {
        None
    }

    /// Whether the page's file name carries today's date.
    fn dated(&self) -> bool {
        false
    }

    /// The fields the shape pins on the page, read from the store, or why it cannot.
    fn fields(&self, _store: &Store<'_>) -> Result<Vec<(&'static str, Value)>, NewError> {
        Ok(Vec::new())
    }

    /// The slug the shape names the page by in place of one given (`given`, empty when none was), or why it refuses
    /// the one given; none takes the given slug. A page whose name would say who it is about takes a neutral id.
    fn slug(&self, _given: &str, _store: &Store<'_>) -> Result<Option<String>, NewError> {
        Ok(None)
    }

    /// The title the page gets when none is given, in place of the slug's; none takes the slug's.
    fn title(&self) -> Option<&'static str> {
        None
    }

    /// Whether an active page gets `started` today: a shape that is no work in flight (a series) does not.
    fn starts(&self) -> bool {
        true
    }
}

/// Someone: a resource tagged `person`, catalogued by the people MOC.
pub struct Person;

impl ShapeCreator for Person {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Person
    }
}

/// An organisation: a resource tagged `org`, catalogued by mocs/orgs.md.
pub struct Org;

impl ShapeCreator for Org {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Org
    }
}

/// A dated note written for oneself about one occasion: usually about one that already happened, so `done` unless
/// a status is given (`planned` for one ahead).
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

/// The compiled reading of the raw/ markdown file it names (a path under raw/, or a stem one raw/ file has), pinned to
/// it by `source` and `sha256`.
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
