use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use pinax_kernel::date::{Date, LocalDateTime, UtcOffset};
use serde::{Deserialize, Serialize};
use toml::value::Datetime;

use crate::ports::{Folder, Place};
use crate::task::{Progress, Status, Task};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Stamp(Datetime);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotADate(String);

impl fmt::Display for NotADate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "'{}' is no date", self.0)
    }
}

impl FromStr for Stamp {
    type Err = NotADate;

    fn from_str(text: &str) -> Result<Stamp, NotADate> {
        text.parse().map(Stamp).ok().filter(|stamp| stamp.date().is_some()).ok_or_else(|| NotADate(text.to_owned()))
    }
}

impl Stamp {
    pub fn at(now: LocalDateTime, offset: UtcOffset) -> Stamp {
        format!("{now}{offset}").parse().expect("a clock's time is a date")
    }

    pub fn on(date: Date) -> Option<Stamp> {
        date.to_string().parse().ok()
    }

    pub fn date(&self) -> Option<Date> {
        self.0.date?.to_string().parse().ok()
    }
}

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskFile {
    pub text: String,
    pub state: Progress,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<Stamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<Stamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<Stamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
}

impl TaskFile {
    pub fn parse(text: &str) -> Result<TaskFile, String> {
        toml::from_str(text).map_err(|why| {
            let at = why.span().map(|span| text[..span.start].matches('\n').count() + 1);
            let line = at.map(|line| format!("line {line}: ")).unwrap_or_default();
            format!("{line}{}", why.message().replace('\n', ", "))
        })
    }

    pub fn written(&self) -> Result<String, String> {
        toml::to_string_pretty(self).map_err(|why| why.to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub place: Place,
    pub file: TaskFile,
}

impl Kept {
    pub fn is_done(&self) -> bool {
        self.place.folder == Folder::Done
    }

    pub fn task(&self) -> Task {
        let file = &self.file;
        let date = |stamp: &Option<Stamp>| stamp.as_ref().and_then(Stamp::date);
        Task {
            uuid: self.place.id.clone(),
            status: match (self.place.folder, file.state) {
                (Folder::Done, _) => Status::Resolved,
                (Folder::Open, state) => state.into(),
            },
            tags: file.tags.clone(),
            project: file.project.clone().unwrap_or_default(),
            summary: file.text.clone(),
            created: date(&file.created),
            due: date(&file.due),
            resolved: date(&file.done),
            notes: file.notes.clone(),
            fields: file.fields.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn text() -> impl Strategy<Value = String> {
        "[ -~\\n\\t\"'\\\\éß→]{0,24}"
    }

    fn stamp() -> impl Strategy<Value = Stamp> {
        (1900..2200i64, 1..13u8, 1..29u8, any::<bool>()).prop_map(|(year, month, day, whole)| {
            let time = if whole { "" } else { "T07:08:09.5+01:00" };
            format!("{year}-{month:02}-{day:02}{time}").parse().expect("a stamp")
        })
    }

    fn state() -> impl Strategy<Value = Progress> {
        prop_oneof![Just(Progress::Open), Just(Progress::Started), Just(Progress::Stopped)]
    }

    proptest! {
        #[test]
        fn a_task_s_file_is_read_as_it_was_written(
            (text, state) in (text(), state()),
            tags in prop::collection::vec("[a-z-]{1,8}", 0..3),
            (project, notes) in (prop::option::of("[a-z-]{1,8}"), prop::option::of(text())),
            (due, created, done) in (prop::option::of(stamp()), prop::option::of(stamp()), prop::option::of(stamp())),
            fields in prop::collection::btree_map(text(), text(), 0..3),
        ) {
            let file = TaskFile { text, state, tags, project, due, created, done, notes, fields };
            prop_assert_eq!(TaskFile::parse(&file.written().expect("it is written")), Ok(file));
        }
    }
}
