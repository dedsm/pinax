use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use pinax_kernel::date::Date;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub uuid: String,
    pub status: Status,
    pub tags: Vec<String>,
    pub project: String,
    pub summary: String,
    pub created: Option<Date>,
    pub due: Option<Date>,
    pub resolved: Option<Date>,
    pub notes: Option<String>,
    pub fields: BTreeMap<String, String>,
}

const PRIORITY: &str = "priority";

pub(crate) const PREFIX: &str = "task:";
pub(crate) const OLD_PREFIX: &str = "dstask:";
pub(crate) const START: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Status {
    Pending,
    Active,
    Paused,
    Resolved,
}

impl From<Progress> for Status {
    fn from(progress: Progress) -> Status {
        match progress {
            Progress::Open => Status::Pending,
            Progress::Started => Status::Active,
            Progress::Stopped => Status::Paused,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::IntoStaticStr, strum::VariantArray, Serialize, Deserialize)]
#[strum(serialize_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum Progress {
    Open,
    Started,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::IntoStaticStr, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum State {
    Open,
    Started,
    Stopped,
    Done,
}

pub fn reference(uuid: &str) -> String {
    format!("{PREFIX}{}", uuid.get(..START).unwrap_or(uuid))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermanentId(String);

impl PermanentId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for PermanentId {
    type Err = ();

    fn from_str(id: &str) -> Result<PermanentId, ()> {
        let is_whole = Uuid::try_parse(id).is_ok_and(|uuid| uuid.hyphenated().to_string() == id);
        is_whole.then(|| PermanentId(id.to_owned())).ok_or(())
    }
}

pub fn whole_reference(uuid: &str) -> String {
    format!("{PREFIX}{uuid}")
}

pub(crate) fn referenced(given: &str) -> Option<&str> {
    [PREFIX, OLD_PREFIX].into_iter().find_map(|prefix| given.strip_prefix(prefix))
}

pub(crate) fn is_named(uuid: &str, given: &str) -> bool {
    let (uuid, given) = (uuid.to_ascii_lowercase(), given.to_ascii_lowercase());
    uuid == given || (given.len() >= START && uuid.starts_with(&given))
}

impl Task {
    pub fn age(&self, today: Date) -> Option<i64> {
        self.created.map(|c| today.days_since(c))
    }

    pub fn reference(&self) -> String {
        reference(&self.uuid)
    }

    pub fn progress(&self) -> Option<Progress> {
        match self.status {
            Status::Pending => Some(Progress::Open),
            Status::Active => Some(Progress::Started),
            Status::Paused => Some(Progress::Stopped),
            Status::Resolved => None,
        }
    }

    pub fn state(&self) -> State {
        match self.status {
            Status::Pending => State::Open,
            Status::Active => State::Started,
            Status::Paused => State::Stopped,
            Status::Resolved => State::Done,
        }
    }

    pub fn priority(&self) -> &str {
        self.fields.get(PRIORITY).map_or("", String::as_str)
    }

    pub fn is_done(&self) -> bool {
        self.status == Status::Resolved
    }

    pub fn is_open(&self) -> bool {
        self.progress().is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Remedy {
    Sync,
    Says(String),
}

impl Remedy {
    pub fn as_str(&self) -> &str {
        match self {
            Remedy::Sync => "`pinax sync`",
            Remedy::Says(says) => says,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub why: String,
    pub remedy: Option<Remedy>,
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)?;
        self.remedy.iter().try_for_each(|remedy| write!(f, " — {}", remedy.as_str()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskRead {
    Ok(Vec<Task>),
    Unavailable(Unread),
    Off,
    Skipped,
}

#[cfg(test)]
impl Task {
    pub(crate) fn bare(uuid: &str) -> Task {
        Task {
            uuid: uuid.into(),
            status: Status::Pending,
            tags: vec![],
            project: String::new(),
            summary: String::new(),
            created: None,
            due: None,
            resolved: None,
            notes: None,
            fields: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum ReadState {
    Ok,
    Unavailable,
    Off,
    Skipped,
}

impl ReadState {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

impl TaskRead {
    pub fn state(&self) -> ReadState {
        match self {
            TaskRead::Ok(_) => ReadState::Ok,
            TaskRead::Unavailable(_) => ReadState::Unavailable,
            TaskRead::Off => ReadState::Off,
            TaskRead::Skipped => ReadState::Skipped,
        }
    }

    pub fn detail(&self) -> Option<String> {
        match self {
            TaskRead::Ok(_) => None,
            TaskRead::Unavailable(unread) => Some(unread.to_string()),
            TaskRead::Off => Some("local.toml".to_owned()),
            TaskRead::Skipped => Some("--no-tasks".to_owned()),
        }
    }

    pub fn tasks(&self) -> &[Task] {
        match self {
            TaskRead::Ok(tasks) => tasks,
            _ => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_permanent_id_is_read_in_the_one_form_a_task_s_file_has() {
        let id = "0a1b2c3d-1111-4111-8111-11111111111a";
        assert_eq!(id.parse::<PermanentId>().map(|read| read.as_str().to_owned()), Ok(id.to_owned()));
        let others = [
            String::new(),
            id[..START].to_owned(),
            id.to_uppercase(),
            id.replace('-', ""),
            format!("{{{id}}}"),
            format!("urn:uuid:{id}"),
            whole_reference(id),
            format!("{id}\n"),
        ];
        for other in others {
            assert_eq!(other.parse::<PermanentId>(), Err(()), "{other:?}");
        }
    }
}
