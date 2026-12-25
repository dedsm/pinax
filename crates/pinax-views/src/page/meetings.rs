use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::title;
use pinax_meetings::state::{Meeting, SeriesState, is_active, meeting_of};
use pinax_meetings::topics::Listed;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::talks::{AddsTopic, Past, past};
use super::{Fact, FactOf};
use crate::words::{dated, days_to, on_a_line};
use crate::work::others::{how_often, pressing};
use crate::work::{AtRight, Node};

pub const TO_TALK_ABOUT: &str = "To talk about";

pub const TALKED_ABOUT: &str = "What you talked about";

pub const NOTES: &str = "Notes";

pub const BETWEEN: &str = "Between you";

pub const DECIDED: &str = "What you decided";

pub const NOTHING_DECIDED: &str = "Nothing decided yet.";

pub const ALL_MEETINGS: &str = "All meetings";

pub const BECAUSE: &str = pinax_meetings::meet::change::BECAUSE;

/// How a meeting stands: before its day, from its day until it is held, held, or set aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Ahead,
    Open,
    Held,
    Aside,
}

/// The part of a meeting's page a heading opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MeetingPart {
    Topics,
    Notes,
    Decided,
    Between,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TopicWritten {
    pub words: String,
    pub ticked: bool,
    pub struck: bool,
    pub since: Option<Date>,
    pub under: String,
}

impl From<Listed> for TopicWritten {
    fn from(Listed { topic, since, under }: Listed) -> TopicWritten {
        TopicWritten { words: topic.text, ticked: topic.ticked, struck: topic.struck, since, under }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Again {
    pub label: &'static str,
    pub at: Option<AtRight>,
    pub said: String,
    pub path: Option<RelPath>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeetingPage {
    pub path: RelPath,
    pub stage: Stage,
    pub facts: Vec<Fact>,
    pub topics: Vec<TopicWritten>,
    pub beside_the_topics: String,
    pub notes: String,
    pub decisions: String,
    pub rest: String,
    pub last: Option<(String, Past)>,
    pub again: Option<Again>,
    pub earlier: Vec<Past>,
    pub adds: Option<AddsTopic>,
}

impl Stage {
    fn of(meeting: &Meeting<'_>, today: Date) -> Stage {
        match () {
            () if meeting.held() => Stage::Held,
            () if !meeting.planned() => Stage::Aside,
            () if meeting.date > today => Stage::Ahead,
            () => Stage::Open,
        }
    }

    pub fn takes_ticks(self) -> bool {
        self == Stage::Open
    }

    pub fn parts(self) -> [MeetingPart; 4] {
        use MeetingPart::{Between, Decided, Notes, Topics};
        match self {
            Stage::Ahead | Stage::Aside => [Topics, Between, Decided, Notes],
            Stage::Open => [Topics, Between, Notes, Decided],
            Stage::Held => [Decided, Topics, Notes, Between],
        }
    }

    pub fn named(self, part: MeetingPart) -> &'static str {
        match part {
            MeetingPart::Topics if self == Stage::Held => TALKED_ABOUT,
            MeetingPart::Topics => TO_TALK_ABOUT,
            MeetingPart::Notes => NOTES,
            MeetingPart::Decided => DECIDED,
            MeetingPart::Between => BETWEEN,
        }
    }

    fn said(self, on: Date, today: Date) -> Fact {
        let (of, said) = match self {
            Stage::Ahead => (FactOf::Ahead, "To come".to_owned()),
            Stage::Open if on == today => (FactOf::Today, "Today".to_owned()),
            Stage::Open => (FactOf::Past, days_to(on.days_since(today))),
            Stage::Held => (FactOf::Held, "Held".to_owned()),
            Stage::Aside => (FactOf::Aside, "Set aside".to_owned()),
        };
        Fact { of, said }
    }
}

pub fn takes_a_topic(meeting: &Meeting<'_>, series: &Page) -> bool {
    meeting.planned() && is_active(series)
}

pub fn takes_a_tick(meeting: &Meeting<'_>, today: Date) -> bool {
    Stage::of(meeting, today).takes_ticks()
}

fn again(series: &SeriesState<'_>, today: Date) -> Option<Again> {
    if !is_active(series.page) {
        return None;
    }
    let label = "You meet again";
    let said = |on: Date| if on == today { "Today".to_owned() } else { dated(on, Some(today.year())) };
    let planned = series.next_planned().map(|next| Again {
        label,
        at: pressing(next.date, today).filter(|_| next.date != today),
        said: said(next.date),
        path: Some(next.path.clone()),
    });
    planned.or_else(|| Some(Again { label, at: None, said: said(series.next_without_a_page(today)?), path: None }))
}

pub(super) fn dateless(title: &str, on: Date) -> &str {
    title.strip_suffix(&format!(" — {on}")).filter(|title| !title.trim().is_empty()).unwrap_or(title)
}

pub(super) fn heading_of<'n>(node: &'n Node, index: &RefIndex<'n>) -> &'n str {
    let titled = title(&node.0, &node.1);
    meeting_of(node, index).map_or(titled, |(meeting, _)| dateless(titled, meeting.date))
}

impl MeetingPage {
    pub fn of(node: &Node, pages: &[Node], index: &RefIndex<'_>, today: Date) -> Option<MeetingPage> {
        let (meeting, series_node) = meeting_of(node, index).filter(|_| !is_review_or_evidence(&node.1))?;
        let series = SeriesState::of(series_node, pages, index);
        let stage = Stage::of(&meeting, today);
        let earlier = past(series.held().filter(|held| held.date < meeting.date));
        let on = dated(meeting.date, Some(today.year()));
        let facts = [stage.said(meeting.date, today), Fact { of: FactOf::On, said: on }];
        let often = how_often(series.page).map(|said| Fact { of: FactOf::Often, said });
        let written = meeting.written();
        let last = earlier.first().filter(|_| stage == Stage::Open).cloned();
        Some(MeetingPage {
            path: meeting.path.clone(),
            stage,
            facts: facts.into_iter().chain(often).collect(),
            topics: written.topics.into_iter().map(TopicWritten::from).collect(),
            beside_the_topics: written.beside_the_topics,
            notes: written.notes,
            decisions: written.decisions,
            rest: written.rest,
            last: last.map(|last| (format!("Decided last time, {}", dated(last.on, Some(today.year()))), last)),
            again: if stage == Stage::Held { again(&series, today) } else { None },
            earlier,
            adds: takes_a_topic(&meeting, series.page)
                .then(|| AddsTopic { path: meeting.path.clone(), on: meeting.date }),
        })
    }

    pub fn counts(&self) -> Option<usize> {
        let is_held = self.stage == Stage::Held;
        let counted = self.topics.iter().filter(|topic| !topic.struck && (is_held || !topic.ticked)).count();
        (!self.topics.is_empty()).then_some(counted)
    }
}

pub fn held_there(decisions: usize, topics: usize) -> String {
    let counted = |count: usize, what: &str| match count {
        0 => None,
        1 => Some(format!("1 {what}")),
        count => Some(format!("{count} {what}s")),
    };
    let said: Vec<String> = [counted(decisions, "decision"), counted(topics, "topic")].into_iter().flatten().collect();
    if said.is_empty() { "No topics or decisions here".to_owned() } else { said.join(", ") }
}

pub fn carried_over(since: &str) -> String {
    format!("Carried over from {since}")
}

pub fn topic_added(on: Date, today: Date) -> String {
    format!("Topic added for {}", dated(on, Some(today.year())))
}

pub fn ticked(topic: &str, to: bool) -> String {
    format!("{}: {}", if to { "Talked about" } else { "Still to talk about" }, on_a_line(topic))
}

pub const DECISION_ADDED: &str = "Decision added";

pub const UNDONE: &str = "Undone";

pub fn no_topic(topic: &str) -> String {
    let topic = on_a_line(topic);
    format!("“{topic}” is no longer a topic of this meeting.")
}

pub fn unsaved_topic(topic: &str, path: &str) -> String {
    let topic = on_a_line(topic);
    format!("“{topic}” was never saved. Run `pinax commit {path}` first, then try again.")
}

pub fn no_meeting(path: &str) -> String {
    format!("`{path}` is gone, or is no meeting that takes this any more. Open it from where it is now.")
}
