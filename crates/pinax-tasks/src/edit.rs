use std::collections::BTreeMap;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_pages::page::stem;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::change::TaskError;
use crate::file::{Stamp, TaskFile};
use crate::people::{OWED_TAG, People, Tags, WAITING_TAG, carries, tag_of};
use crate::task::{Progress, Task};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Owed,
    Waiting,
}

impl Mark {
    pub fn flag(self) -> &'static str {
        match self {
            Mark::Owed => "--owed",
            Mark::Waiting => "--waiting",
        }
    }

    pub fn tag(self, tags: &Tags) -> Result<&str, TaskError> {
        let (tag, key) = match self {
            Mark::Owed => (tags.owed_tag(), OWED_TAG),
            Mark::Waiting => (tags.waiting_tag(), WAITING_TAG),
        };
        tag.ok_or(TaskError::NotSet(key))
    }

    fn other(self) -> Mark {
        match self {
            Mark::Owed => Mark::Waiting,
            Mark::Waiting => Mark::Owed,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Edit<T> {
    #[default]
    Keep,
    Clear,
    To(T),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wanted {
    pub mark: Option<Mark>,
    pub person: Edit<String>,
    pub project: Edit<String>,
    pub due: Edit<Date>,
    pub tags: Vec<String>,
    pub untags: Vec<String>,
    pub text: Option<String>,
    pub notes: Edit<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewTask {
    pub text: String,
    pub tags: Vec<String>,
    pub project: Option<String>,
    pub due: Option<Date>,
    pub notes: Option<String>,
}

impl NewTask {
    pub(crate) fn file(&self, now: Stamp) -> TaskFile {
        let mut tags = self.tags.clone();
        tags.sort();
        tags.dedup();
        TaskFile {
            text: self.text.clone(),
            state: Progress::Open,
            tags,
            project: self.project.clone(),
            due: self.due.and_then(Stamp::on),
            created: Some(now),
            done: None,
            notes: self.notes.clone(),
            fields: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Modification {
    pub text: Option<String>,
    pub tags: Vec<String>,
    pub untags: Vec<String>,
    pub project: Edit<String>,
    pub due: Edit<Date>,
    pub notes: Edit<String>,
}

impl<T: Clone> Edit<T> {
    fn to(&self) -> Option<&T> {
        match self {
            Edit::To(value) => Some(value),
            Edit::Keep | Edit::Clear => None,
        }
    }

    fn apply<U>(&self, held: &mut Option<U>, put: impl Fn(T) -> Option<U>) {
        match self {
            Edit::Keep => {}
            Edit::Clear => *held = None,
            Edit::To(value) => *held = put(value.clone()),
        }
    }
}

impl Modification {
    pub(crate) fn apply(&self, file: &mut TaskFile) {
        if let Some(text) = &self.text {
            file.text.clone_from(text);
        }
        file.tags.retain(|tag| !carries(&self.untags, tag));
        for tag in &self.tags {
            if !carries(&file.tags, tag) {
                file.tags.push(tag.clone());
            }
        }
        file.tags.sort();
        self.project.apply(&mut file.project, Some);
        self.due.apply(&mut file.due, Stamp::on);
        self.notes.apply(&mut file.notes, Some);
    }
}

pub fn tag(text: &str) -> Result<String, TaskError> {
    let lower = text.to_lowercase();
    if lower.is_empty() || lower.contains(char::is_whitespace) || lower.starts_with("project:") {
        return Err(TaskError::NotATag(text.to_owned()));
    }
    Ok(lower)
}

pub fn person_tag(path: &RelPath, pages: &[Node]) -> Result<String, TaskError> {
    pages
        .iter()
        .find(|(p, page)| p == path && ShapeTag::Person.on(page))
        .map(|(p, page)| tag_of(p.as_str(), page))
        .ok_or_else(|| TaskError::NotAPerson(path.to_string()))
}

pub fn project_name(path: &RelPath, pages: &[Node]) -> Result<String, TaskError> {
    let short = stem(path.as_str());
    let name = match RefIndex::of(pages).resolve(short) {
        Some((found, _)) if found == path => short,
        _ => path.as_str().strip_suffix(".md").unwrap_or(path.as_str()),
    };
    if name.chars().any(char::is_uppercase) {
        return Err(TaskError::Capitals(path.to_string()));
    }
    Ok(name.to_owned())
}

pub(crate) fn one_line(text: &str) -> Result<String, TaskError> {
    if text.trim().is_empty() || text.contains(['\r', '\n']) {
        return Err(TaskError::NotOneLine);
    }
    Ok(text.to_owned())
}

pub fn new_task(text: &str, wanted: &Wanted, tags: &Tags) -> Result<NewTask, TaskError> {
    let text = one_line(text)?;
    let person = wanted.person.to().cloned();
    if let Some(mark) = wanted.mark
        && person.is_none()
    {
        return Err(TaskError::NeedsWith(mark.flag()));
    }
    let mut put = Vec::new();
    if let Some(mark) = wanted.mark {
        put.push(mark.tag(tags)?.to_owned());
    }
    put.extend(person);
    for given in &wanted.tags {
        put.push(tag(given)?);
    }
    Ok(NewTask {
        text,
        tags: put,
        project: wanted.project.to().cloned(),
        due: wanted.due.to().copied(),
        notes: wanted.notes.to().cloned(),
    })
}

pub fn modification(task: &Task, wanted: &Wanted, tags: &Tags, people: &People<'_>) -> Result<Modification, TaskError> {
    let mut modification = Modification {
        text: wanted.text.as_deref().map(one_line).transpose()?,
        project: wanted.project.clone(),
        due: wanted.due.clone(),
        notes: wanted.notes.clone(),
        ..Modification::default()
    };
    if let Some(mark) = wanted.mark {
        modification.tags.push(mark.tag(tags)?.to_owned());
        modification.untags.extend(mark.other().tag(tags).ok().map(str::to_owned));
    }
    if wanted.person != Edit::Keep {
        modification.untags.extend(people.tags_with_someone(task).map(|t| t.to_lowercase()));
    }
    if let Edit::To(person) = &wanted.person {
        modification.tags.push(person.clone());
    }
    for given in &wanted.tags {
        modification.tags.push(tag(given)?);
    }
    modification.untags.retain(|t| !modification.tags.contains(t));
    for given in &wanted.untags {
        let given = tag(given)?;
        modification.tags.retain(|t| *t != given);
        modification.untags.push(given);
    }
    Ok(modification)
}

#[cfg(test)]
mod tests {
    use pinax_config::resolved::Resolved;

    use super::*;

    fn tags() -> Tags {
        Tags::named("owed", "waiting")
    }

    #[test]
    fn a_mark_replaces_the_other_and_an_untag_wins() {
        let wanted = Wanted { mark: Some(Mark::Owed), untags: vec!["Extra".into()], ..Wanted::default() };
        let wanted = Wanted { tags: vec!["extra".into(), "kept".into()], ..wanted };
        let config = Resolved::defaults();
        let people = People::of(&[], &config);
        let made = modification(&Task::bare("aaaaaaaa"), &wanted, &tags(), &people).expect("a change");
        assert_eq!(made.tags, ["owed", "kept"]);
        assert_eq!(made.untags, ["waiting", "extra"]);
    }

    #[test]
    fn a_marked_task_needs_a_person() {
        let wanted = Wanted { mark: Some(Mark::Waiting), ..Wanted::default() };
        assert_eq!(new_task("a", &wanted, &tags()), Err(TaskError::NeedsWith("--waiting")));
    }
}
