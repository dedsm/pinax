//! A day item (brain.py 8157–8218 `_ITEM_BLANK`, `_item`, `_page_item`, 8789 `_milestone_id`; 7998–8000
//! `FLAG_ORDER`; 8671–8680, a task's): one entry of a section or of the pick (a page, a milestone, a task, later a
//! meeting or a review), with the figures that rank it and its flags, kept in the flags' order.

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

/// What an item is.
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

/// A flag an item carries, in the order an item lists them (brain's `FLAG_ORDER`).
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

/// Where an item's quiet threshold comes from, its layer without its detail (brain's `_source_class`).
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

    /// The class of the layer a setting's value comes from.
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

/// A goal's next unticked dated milestone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextMilestone {
    pub date: Date,
    pub text: String,
}

/// The series a meeting item stands for: its page, its title, and whether it is sensitive (a series always is).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeriesRef {
    pub path: RelPath,
    pub title: String,
    pub sensitive: bool,
}

/// One entry of a section or of the pick. Every part is always there, none when it has no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind_of: ItemType,
    /// What tells it apart from every other item: a page's path, a milestone's `<path>#m-<date>-<sha1 of its text>`.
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
    /// A task's own parts, as dstask has them; none on every other item.
    pub task: Option<Task>,
    pub sensitive: bool,
    flags: BTreeSet<Flag>,
    /// A page's stem, the page of a milestone included.
    pub stem: Option<String>,
    /// A task's context from the store; none on every other item.
    pub context: Option<Context>,
    /// A meeting item's series; none on every other item.
    pub series: Option<SeriesRef>,
}

/// The text of `key` when the page has a value Python reads as true (`f.get(key) or None`).
pub(crate) fn truthy(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|v| !v.is_falsy()).map(Value::to_python_str)
}

impl Item {
    /// The item for the page at `path`: its identity, and the flags its attention and status give.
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

    /// The item for the dstask task `task`, with `people` and its `context`, its age counted to `today`: keyed by its
    /// uuid, named by its summary, with no page.
    pub fn task(task: &Task, people: Vec<String>, context: Context, today: Date) -> Item {
        Item {
            kind_of: ItemType::Task,
            id: format!("dstask:{}", task.uuid),
            path: None,
            title: task.summary.clone(),
            kind: None,
            status: Some(task.status.clone()),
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

    /// The item for the dated milestone `text` on `date` of the page at `path`: the page's identity, its own id and
    /// title, no `next` and no quiet figures.
    pub fn milestone(path: &RelPath, page: &Page, date: Date, text: &str) -> Item {
        let digest = sha1_smol::Sha1::from(text.as_bytes()).digest().to_string();
        Item {
            kind_of: ItemType::Milestone,
            id: format!("{path}#m-{date}-{}", &digest[..8]),
            title: text.to_owned(),
            next: None,
            ..Item::page(path, page)
        }
    }

    /// An item of no page: `id` and `title`, of `kind_of`, with every other part none, and no flag (a review a cycle
    /// asks for that has no page yet).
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

    /// Its flags, in their order.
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
    /// An item `id` of no page, with no flag: what a test of the ranking needs.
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

/// The dated items a context contributes to the day beside the pages', the milestones' and the tasks' (the Meetings
/// context's meetings, brain's `_meeting_items`): those overdue, which join the Overdue section, and those upcoming,
/// the Meetings section's. The day reads them through this port, so Attention never depends on the context.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dated {
    pub overdue: Vec<Item>,
    pub meetings: Vec<Item>,
    /// What there is to prepare: the reviews due soon, and those a cycle asks for.
    pub prepare: Vec<Item>,
}

/// A context's dated items, as the day of the reading the context was given computes them.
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
