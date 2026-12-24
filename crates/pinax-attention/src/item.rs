use std::collections::BTreeSet;

use pinax_config::resolved::Layer;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::inherit::{Setting, Source};
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::schema::ShapeTag;
use pinax_promises::context::Context;
use pinax_promises::task::Task;
use strum::{IntoStaticStr, VariantArray};

#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum ItemType {
    Page,
    Milestone,
    Task,
    Meeting,
    Review,
}

impl ItemType {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Flag {
    Overdue,
    DueToday,
    InLead,
    InWindow,
    OwedAlert,
    OverThreshold,
    Stalled,
    Orphaned,
    Blocked,
    Focus,
    Tracking,
    OverLimit,
    Carried,
    PlannedPast,
    Sensitive,
    Unscheduled,
}

impl Flag {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
pub enum ThresholdSource {
    #[strum(serialize = "default")]
    Default,
    #[strum(serialize = "built-in")]
    BuiltIn,
    #[strum(serialize = "pinax.toml")]
    PinaxToml,
    #[strum(serialize = "local.toml")]
    LocalToml,
    #[strum(serialize = "ancestor")]
    Ancestor,
    #[strum(serialize = "page")]
    Page,
    #[strum(serialize = "flag")]
    Flag,
}

impl ThresholdSource {
    pub fn name(self) -> &'static str {
        self.into()
    }

    pub fn of(setting: &Setting) -> ThresholdSource {
        match setting.source() {
            Source::Config { layer: Layer::Default, .. } => ThresholdSource::Default,
            Source::Config { layer: Layer::Store, .. } => ThresholdSource::PinaxToml,
            Source::Config { layer: Layer::Local, .. } => ThresholdSource::LocalToml,
            Source::Ancestor(_) => ThresholdSource::Ancestor,
            Source::Page => ThresholdSource::Page,
            Source::Flag => ThresholdSource::Flag,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextMilestone {
    pub date: Date,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeriesRef {
    pub path: RelPath,
    pub title: String,
    pub sensitive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind_of: ItemType,
    pub id: String,
    pub path: Option<RelPath>,
    pub title: String,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub attention: Option<String>,
    pub next: Option<String>,
    pub people: Vec<String>,
    pub date: Option<Date>,
    pub days_until: Option<i64>,
    pub age_days: Option<i64>,
    pub quiet_days: Option<i64>,
    pub quiet_threshold: Option<i64>,
    pub threshold_source: Option<ThresholdSource>,
    pub next_milestone: Option<NextMilestone>,
    pub task: Option<Task>,
    pub sensitive: bool,
    flags: BTreeSet<Flag>,
    pub stem: Option<String>,
    pub context: Option<Context>,
    pub series: Option<SeriesRef>,
}

pub(crate) fn truthy(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|v| !v.is_falsy()).map(Value::to_python_str)
}

pub fn milestone_id(path: &RelPath, date: Date, text: &str) -> String {
    let digest = sha1_smol::Sha1::from(text.as_bytes()).digest().to_string();
    format!("{path}#m-{date}-{}", &digest[..8])
}

pub fn task_id(uuid: &str) -> String {
    format!("dstask:{uuid}")
}

impl Item {
    pub fn page(path: &RelPath, page: &Page) -> Item {
        let slug = stem(path.as_str()).to_owned();
        let attention = page.text("attention").map(str::to_owned);
        let mut flags = BTreeSet::new();
        match attention.as_deref() {
            Some("focus") => flags.insert(Flag::Focus),
            Some("tracking") => flags.insert(Flag::Tracking),
            _ => false,
        };
        if page.text("status") == Some("blocked") {
            flags.insert(Flag::Blocked);
        }
        Item {
            kind_of: if ShapeTag::PerfReview.on(page) { ItemType::Review } else { ItemType::Page },
            id: path.to_string(),
            path: Some(path.clone()),
            title: truthy(page, "title").unwrap_or_else(|| slug.clone()),
            kind: page.text("kind").map(str::to_owned),
            status: page.text("status").map(str::to_owned),
            attention,
            next: truthy(page, "next"),
            people: Vec::new(),
            date: None,
            days_until: None,
            age_days: None,
            quiet_days: None,
            quiet_threshold: None,
            threshold_source: None,
            next_milestone: None,
            task: None,
            sensitive: false,
            flags,
            stem: Some(slug),
            context: None,
            series: None,
        }
    }

    pub fn task(task: &Task, people: Vec<String>, context: Context, today: Date) -> Item {
        Item {
            kind_of: ItemType::Task,
            id: task_id(&task.uuid),
            path: None,
            title: task.summary.clone(),
            kind: None,
            status: Some(task.status.to_string()),
            attention: None,
            next: None,
            people,
            date: None,
            days_until: None,
            age_days: task.age(today),
            quiet_days: None,
            quiet_threshold: None,
            threshold_source: None,
            next_milestone: None,
            task: Some(task.clone()),
            sensitive: false,
            flags: BTreeSet::new(),
            stem: None,
            context: Some(context),
            series: None,
        }
    }

    pub fn milestone(path: &RelPath, page: &Page, date: Date, text: &str) -> Item {
        Item {
            kind_of: ItemType::Milestone,
            id: milestone_id(path, date, text),
            title: text.to_owned(),
            next: None,
            ..Item::page(path, page)
        }
    }

    pub fn pageless(kind_of: ItemType, id: String, title: String) -> Item {
        Item {
            kind_of,
            id,
            path: None,
            title,
            kind: None,
            status: None,
            attention: None,
            next: None,
            people: Vec::new(),
            date: None,
            days_until: None,
            age_days: None,
            quiet_days: None,
            quiet_threshold: None,
            threshold_source: None,
            next_milestone: None,
            task: None,
            sensitive: false,
            flags: BTreeSet::new(),
            stem: None,
            context: None,
            series: None,
        }
    }

    pub fn flags(&self) -> impl Iterator<Item = Flag> + '_ {
        self.flags.iter().copied()
    }

    pub fn has(&self, flag: Flag) -> bool {
        self.flags.contains(&flag)
    }

    pub fn flag(&mut self, flag: Flag) {
        self.flags.insert(flag);
    }
}

#[cfg(test)]
impl Item {
    pub(crate) fn bare(id: &str) -> Item {
        Item {
            kind_of: ItemType::Page,
            id: id.to_owned(),
            path: None,
            title: id.to_owned(),
            kind: None,
            status: None,
            attention: None,
            next: None,
            people: Vec::new(),
            date: None,
            days_until: None,
            age_days: None,
            quiet_days: None,
            quiet_threshold: None,
            threshold_source: None,
            next_milestone: None,
            task: None,
            sensitive: false,
            flags: BTreeSet::new(),
            stem: None,
            context: None,
            series: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dated {
    pub overdue: Vec<Item>,
    pub meetings: Vec<Item>,
    pub prepare: Vec<Item>,
}

pub trait DatedSource {
    fn dated(&self) -> Dated;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_keep_their_order_whatever_order_they_come_in() {
        let mut item = Item::bare("projects/p.md");
        for flag in [Flag::OverLimit, Flag::Focus, Flag::Overdue, Flag::Blocked, Flag::Focus] {
            item.flag(flag);
        }
        let flags: Vec<&str> = item.flags().map(Flag::name).collect();
        assert_eq!(flags, ["overdue", "blocked", "focus", "over_limit"]);
    }
}
