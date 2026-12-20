//! pinax.day/1 (brain.py 9583–9584 `_public_token`, 9965–9975 `_day_doc`; brain's `schemas/brain.day.v1.json`): the
//! document `pinax day --json` prints, the Attention context's briefing in brain's shape. Every key of every object is
//! always present. A name a contract publishes from one of Attention's enums (a flag, a reason, a source's state) is
//! written as that enum names it, and its schema lists every name the enum has (`Named`), never a copy of the list.

use std::borrow::Cow;

use pinax_attention::briefing::{
    Balance, Briefing, ClockKind, Group, GroupKey, Picked, Reason, Section, Source, SourceName, SourceState, Sources,
    Summary,
};
use pinax_attention::item::{Flag, Item, ItemType, ThresholdSource};
use pinax_attention::token::{Class, Token};
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::stem;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use strum::VariantArray;

use crate::contract::{Contract, SchemaName};
use crate::head::Made;
use crate::links::PageRef;

/// A value of one of Attention's enums, written as the enum names it; its schema lists every name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named<T>(pub T);

impl<T: Copy + Into<&'static str>> Serialize for Named<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0.into())
    }
}

impl<T: Copy + Into<&'static str> + VariantArray + 'static> JsonSchema for Named<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed(std::any::type_name::<T>())
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        let names: Vec<&'static str> = T::VARIANTS.iter().map(|v| (*v).into()).collect();
        json_schema!({"type": "string", "enum": names})
    }
}

/// What can never be built: an action, which Pinax never lists (`actions` is always []). Its schema is an object's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Never {}

impl Serialize for Never {
    fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        match *self {}
    }
}

impl JsonSchema for Never {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Never")
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({"type": "object"})
    }
}

/// The store the document read: its path as given, its stamp's number and the format this CLI writes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DayStore {
    pub path: String,
    pub version: Option<i64>,
    pub cli_version: i64,
}

/// Whether the configuration was valid, and what was wrong with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DayConfig {
    pub ok: Option<bool>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SourceJson {
    pub state: Named<SourceState>,
    pub detail: Option<String>,
}

impl SourceJson {
    fn of(source: &Source) -> SourceJson {
        SourceJson { state: Named(source.state), detail: source.detail.clone() }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ClockJson {
    pub state: Named<SourceState>,
    pub kind: Option<Named<ClockKind>>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct RemoteJson {
    pub state: Named<SourceState>,
    pub detail: Option<String>,
    pub fetched_at: Option<String>,
    pub behind: Option<u64>,
    pub ahead: Option<u64>,
}

/// The sources, keyed by the Attention context's `SourceName`, in its order.
#[derive(Clone, Debug)]
pub struct SourcesJson {
    pub dstask: SourceJson,
    pub git: SourceJson,
    pub clock: ClockJson,
    pub encryption: SourceJson,
    pub remote: RemoteJson,
}

impl SourcesJson {
    /// The sources the briefing read.
    pub fn of(src: &Sources) -> SourcesJson {
        SourcesJson {
            dstask: SourceJson::of(&src.dstask),
            git: SourceJson::of(&src.git),
            clock: ClockJson {
                state: Named(src.clock.state),
                kind: src.clock_kind.map(Named),
                detail: src.clock.detail.clone(),
            },
            encryption: SourceJson::of(&src.encryption),
            remote: RemoteJson {
                state: Named(src.remote.source.state),
                detail: src.remote.source.detail.clone(),
                fetched_at: src.remote.fetched_at.clone(),
                behind: src.remote.behind,
                ahead: src.remote.ahead,
            },
        }
    }

    /// The state and the detail of the source `name`.
    pub fn get(&self, name: SourceName) -> (SourceState, Option<&str>) {
        let SourceJson { state, detail } = match name {
            SourceName::Dstask => &self.dstask,
            SourceName::Git => &self.git,
            SourceName::Clock => return (self.clock.state.0, self.clock.detail.as_deref()),
            SourceName::Encryption => &self.encryption,
            SourceName::Remote => return (self.remote.state.0, self.remote.detail.as_deref()),
        };
        (state.0, detail.as_deref())
    }
}

impl Serialize for SourcesJson {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(SourceName::VARIANTS.len()))?;
        for &name in SourceName::VARIANTS {
            match name {
                SourceName::Dstask => map.serialize_entry(name.name(), &self.dstask)?,
                SourceName::Git => map.serialize_entry(name.name(), &self.git)?,
                SourceName::Clock => map.serialize_entry(name.name(), &self.clock)?,
                SourceName::Encryption => map.serialize_entry(name.name(), &self.encryption)?,
                SourceName::Remote => map.serialize_entry(name.name(), &self.remote)?,
            }
        }
        map.end()
    }
}

impl JsonSchema for SourcesJson {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Sources")
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let properties: serde_json::Map<String, serde_json::Value> = SourceName::VARIANTS
            .iter()
            .map(|&name| {
                let schema = match name {
                    SourceName::Dstask | SourceName::Git | SourceName::Encryption => {
                        generator.subschema_for::<SourceJson>()
                    }
                    SourceName::Clock => generator.subschema_for::<ClockJson>(),
                    SourceName::Remote => generator.subschema_for::<RemoteJson>(),
                };
                (name.name().to_owned(), schema.to_value())
            })
            .collect();
        let names: Vec<&'static str> = SourceName::VARIANTS.iter().map(|n| n.name()).collect();
        json_schema!({"type": "object", "properties": properties, "required": names})
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct LimitJson {
    pub key: Named<GroupKey>,
    pub count: usize,
    pub max: usize,
    pub over: bool,
    pub items: Vec<String>,
}

impl LimitJson {
    fn of(group: &Group) -> LimitJson {
        LimitJson {
            key: Named(group.key),
            count: group.items.len(),
            max: group.max,
            over: group.over(),
            items: group.items.iter().map(ToString::to_string).collect(),
        }
    }
}

/// What did not fit in the pick, by reason, every reason a key in rank order.
#[derive(Clone, Debug)]
pub struct MoreJson(pub Vec<(Reason, usize)>);

impl Serialize for MoreJson {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (reason, n) in &self.0 {
            map.serialize_entry(reason.name(), n)?;
        }
        map.end()
    }
}

impl JsonSchema for MoreJson {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("More")
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        let names: Vec<&'static str> = Reason::VARIANTS.iter().map(|r| r.name()).collect();
        let properties: serde_json::Map<String, serde_json::Value> =
            names.iter().map(|n| ((*n).to_owned(), serde_json::json!({"type": "integer", "minimum": 0}))).collect();
        json_schema!({"type": "object", "properties": properties, "required": names})
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct BalanceJson {
    pub deep_on: Vec<String>,
    pub others_quiet: usize,
    pub owed_alert: usize,
    pub line: Option<String>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SummaryJson {
    pub overdue: usize,
    pub owed: usize,
    pub owed_alert: usize,
    pub due_lead: usize,
    pub due_soon: usize,
    pub meetings_today: usize,
    pub quiet: usize,
    pub waiting: usize,
    pub blocked: usize,
    pub unscheduled: usize,
    pub sensitive: usize,
    pub over_limits: Vec<Named<GroupKey>>,
    pub first_pick: Option<String>,
    pub more: MoreJson,
    pub balance: BalanceJson,
    pub badge: Option<String>,
    pub line: String,
}

impl SummaryJson {
    fn of(s: &Summary) -> SummaryJson {
        let Balance { deep_on, others_quiet, owed_alert, line } = &s.balance;
        SummaryJson {
            overdue: s.overdue,
            owed: s.owed,
            owed_alert: s.owed_alert,
            due_lead: s.due_lead,
            due_soon: s.due_soon,
            meetings_today: s.meetings_today,
            quiet: s.quiet,
            waiting: s.waiting,
            blocked: s.blocked,
            unscheduled: s.unscheduled,
            sensitive: s.sensitive,
            over_limits: s.over_limits.iter().copied().map(Named).collect(),
            first_pick: s.first_pick.clone(),
            more: MoreJson(s.more.clone()),
            balance: BalanceJson {
                deep_on: deep_on.iter().map(ToString::to_string).collect(),
                others_quiet: *others_quiet,
                owed_alert: *owed_alert,
                line: line.clone(),
            },
            badge: s.badge.clone(),
            line: s.line.clone(),
        }
    }
}

/// A goal's next unticked dated milestone.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct NextMilestoneJson {
    pub date: String,
    pub text: String,
}

/// A day item: a page, a milestone, a task, a meeting or a review.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ItemJson {
    #[serde(rename = "type")]
    pub kind_of: Named<ItemType>,
    pub id: String,
    pub path: Option<String>,
    pub title: String,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub attention: Option<String>,
    pub next: Option<String>,
    pub people: Vec<String>,
    pub date: Option<String>,
    pub days_until: Option<i64>,
    pub age_days: Option<i64>,
    pub quiet_days: Option<i64>,
    pub quiet_threshold: Option<i64>,
    pub threshold_source: Option<Named<ThresholdSource>>,
    pub next_milestone: Option<NextMilestoneJson>,
    pub task: Option<TaskJson>,
    pub sensitive: bool,
    pub flags: Vec<Named<Flag>>,
    pub stem: Option<String>,
    pub series: Option<PageRef>,
    pub actions: Vec<Never>,
    pub context: Option<ContextJson>,
}

/// A task item's own parts, as dstask has them: its uuid, its id as dstask printed it (a number, else its text, else
/// null), its tags, its project and its priority.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct TaskJson {
    pub uuid: String,
    pub id: serde_json::Value,
    pub tags: Vec<String>,
    pub project: String,
    pub priority: String,
}

/// A page that mentions a task: the page, its own date, and the words of the first line that mentions it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct MentionJson {
    pub page: PageRef,
    pub date: Option<String>,
    pub line: Option<String>,
}

/// A task item's context from the store: its project's page, the pages that mention it, its creation date.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ContextJson {
    pub project: Option<PageRef>,
    pub sources: Vec<MentionJson>,
    pub created: Option<String>,
}

/// A page as the contracts name it, from its path and title; no page is sensitive until Meetings marks them (E31).
fn page_ref(path: &RelPath, title: &str) -> PageRef {
    PageRef { path: path.to_string(), stem: stem(path.as_str()).to_owned(), title: title.to_owned(), sensitive: false }
}

impl ItemJson {
    pub fn of(item: &Item) -> ItemJson {
        ItemJson {
            kind_of: Named(item.kind_of),
            id: item.id.clone(),
            path: item.path.as_ref().map(ToString::to_string),
            title: item.title.clone(),
            kind: item.kind.clone(),
            status: item.status.clone(),
            attention: item.attention.clone(),
            next: item.next.clone(),
            people: item.people.clone(),
            date: item.date.map(|d| d.to_string()),
            days_until: item.days_until,
            age_days: item.age_days,
            quiet_days: item.quiet_days,
            quiet_threshold: item.quiet_threshold,
            threshold_source: item.threshold_source.map(Named),
            next_milestone: item
                .next_milestone
                .as_ref()
                .map(|m| NextMilestoneJson { date: m.date.to_string(), text: m.text.clone() }),
            task: item.task.as_ref().map(|t| TaskJson {
                uuid: t.uuid.clone(),
                id: match (t.id.number(), t.id.text()) {
                    (Some(n), _) => n.into(),
                    (None, Some(text)) => text.into(),
                    (None, None) => serde_json::Value::Null,
                },
                tags: t.tags.clone(),
                project: t.project.clone(),
                priority: t.priority.clone(),
            }),
            sensitive: item.sensitive,
            flags: item.flags().map(Named).collect(),
            stem: item.stem.clone(),
            series: item.series.as_ref().map(|s| PageRef {
                path: s.path.to_string(),
                stem: stem(s.path.as_str()).to_owned(),
                title: s.title.clone(),
                sensitive: s.sensitive,
            }),
            actions: Vec::new(),
            context: item.context.as_ref().map(|c| ContextJson {
                project: c.project.as_ref().map(|p| page_ref(&p.path, &p.title)),
                sources: c
                    .sources
                    .iter()
                    .map(|m| MentionJson {
                        page: page_ref(&m.page.path, &m.page.title),
                        date: m.date.map(|d| d.to_string()),
                        line: m.line.clone(),
                    })
                    .collect(),
                created: c.created.map(|d| d.to_string()),
            }),
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PickJson {
    pub rank: usize,
    pub reason: Named<Reason>,
    pub item: ItemJson,
}

/// The sections' items, every section a key in order, as the Attention context's `Section` names them.
#[derive(Clone, Debug)]
pub struct SectionsJson(Vec<(Section, Vec<ItemJson>)>);

impl SectionsJson {
    /// The items of `section`.
    pub fn get(&self, section: Section) -> &[ItemJson] {
        self.0.iter().find(|(s, _)| *s == section).map(|(_, items)| items.as_slice()).unwrap_or_default()
    }
}

impl Serialize for SectionsJson {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (section, items) in &self.0 {
            map.serialize_entry(section.name(), items)?;
        }
        map.end()
    }
}

impl JsonSchema for SectionsJson {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Sections")
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let items = generator.subschema_for::<Vec<ItemJson>>();
        let names: Vec<&'static str> = Section::VARIANTS.iter().map(|s| s.name()).collect();
        let properties: serde_json::Map<String, serde_json::Value> =
            names.iter().map(|n| ((*n).to_owned(), items.clone().to_value())).collect();
        json_schema!({"type": "object", "properties": properties, "required": names})
    }
}

/// A token as the contracts publish it: no Workload line.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct TokenJson {
    pub key: String,
    pub class: Named<Class>,
    pub count: usize,
    pub detail: String,
    pub remedy: String,
}

impl TokenJson {
    pub fn of(t: &Token) -> TokenJson {
        TokenJson {
            key: t.key.name().to_owned(),
            class: Named(t.class()),
            count: t.count,
            detail: t.detail.clone(),
            remedy: t.remedy.clone(),
        }
    }
}

/// pinax.day/1: the day's briefing. Every key is always present; consumers ignore unknown keys and tolerate unknown
/// enum values.
#[derive(Serialize, JsonSchema)]
pub struct DayDoc {
    pub schema: SchemaName<DayDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: Option<DayStore>,
    pub config: DayConfig,
    pub sources: SourcesJson,
    pub limits: Vec<LimitJson>,
    pub summary: SummaryJson,
    pub pick: Vec<PickJson>,
    pub sections: SectionsJson,
    pub tokens: Vec<TokenJson>,
}

impl Contract for DayDoc {
    const NAME: &'static str = "pinax.day";
    const MAJOR: u32 = 1;
}

impl DayDoc {
    /// The document of `briefing`, made at `made`, of the store `store` whose configuration is `config`.
    pub fn new(made: Made, store: Option<DayStore>, config: DayConfig, briefing: &Briefing) -> DayDoc {
        let items = |items: &[Item]| items.iter().map(ItemJson::of).collect::<Vec<_>>();
        DayDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            config,
            sources: SourcesJson::of(&briefing.sources),
            limits: briefing.limits.iter().map(LimitJson::of).collect(),
            summary: SummaryJson::of(&briefing.summary),
            pick: briefing
                .pick
                .iter()
                .map(|Picked { rank, reason, item }| PickJson {
                    rank: *rank,
                    reason: Named(*reason),
                    item: ItemJson::of(item),
                })
                .collect(),
            sections: SectionsJson(
                Section::VARIANTS.iter().map(|&section| (section, items(briefing.sections.get(section)))).collect(),
            ),
            tokens: briefing.tokens.iter().map(TokenJson::of).collect(),
        }
    }

    /// The sources in order: name, state and detail.
    pub fn sources(&self) -> impl Iterator<Item = (SourceName, SourceState, Option<&str>)> {
        SourceName::VARIANTS.iter().map(|&name| {
            let (state, detail) = self.sources.get(name);
            (name, state, detail)
        })
    }
}
