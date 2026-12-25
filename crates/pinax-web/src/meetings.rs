use pinax_views::page::{
    AddsTopic, Again, MeetingPage, MeetingPart, NOTHING_DECIDED, Past, Stage, TopicWritten, carried_over, held_there,
};
use pinax_views::work::AtRight;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::body::{Piece, SECTION, text};
use crate::known::{decided_there, inline, through, words};
use crate::marks::{Block, Mark, compared, merged, one};
use crate::page::{Titled, told};
use crate::reviews::rearranged;
use crate::sheet::{Reading, paragraphs};

/// Where a topic typed goes: the meeting's page, or the regular meeting's when the one on that day has none yet.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct TopicBox {
    pub path: String,
    pub on: String,
}

/// The next meeting when it has a day and no page: when, and whose when that is not plain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MeetingUnplanned {
    pub label: String,
    pub of: Option<Titled>,
    pub adds: TopicBox,
}

/// What a meeting's band leads to: what was decided last time, or when they meet again, by its page if it has one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct MeetingLead {
    pub decided: bool,
    pub label: String,
    pub at: Option<AtRight>,
    pub said: String,
    pub path: Option<String>,
    pub mark: Option<Mark>,
}

/// A meeting held before this one, and how many decisions and topics it had.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct EarlierMeeting {
    pub day: String,
    pub path: String,
    pub said: String,
    pub mark: Option<Mark>,
}

/// What a meeting's page shows beside its text. Its topics and its decisions stand under the headings `topics` and
/// `decided`, places of the body; `counted` is how many topics, `stage` how it stands, `ticks` whether they are
/// ticked here, and `adds` where another goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MeetingShown {
    pub path: String,
    pub lead: Option<MeetingLead>,
    pub topics: Option<usize>,
    pub counted: Option<usize>,
    pub stage: Stage,
    pub ticks: bool,
    pub adds: Option<TopicBox>,
    pub decided: Option<usize>,
    pub earlier: Vec<EarlierMeeting>,
}

impl From<AddsTopic> for TopicBox {
    fn from(adds: AddsTopic) -> TopicBox {
        TopicBox { path: adds.path.to_string(), on: adds.on.to_string() }
    }
}

fn head(name: &str, part: MeetingPart) -> Piece {
    Piece::Heading { level: SECTION, part: Some(part), caption: None, holds: vec![text(name)] }
}

fn opened(piece: &Piece) -> Option<Option<MeetingPart>> {
    match through(piece)? {
        Piece::Heading { level, part, .. } if level <= SECTION => Some(part),
        _ => None,
    }
}

fn place(body: &[Piece], part: MeetingPart) -> Option<usize> {
    body.iter().position(|piece| opened(piece) == Some(Some(part)))
}

impl Reading<'_> {
    fn topics_written(&self, of: &MeetingPage) -> Vec<Piece> {
        let (last, first): (Vec<_>, Vec<_>) = of.topics.iter().partition(|topic| topic.struck);
        let topic = |of: &TopicWritten| {
            let line = Piece::Line { holds: inline(&of.words, self) };
            Piece::Topic {
                topic: of.words.clone(),
                ticked: of.ticked,
                struck: of.struck,
                carried: of.since.map(|since| carried_over(&self.dates.day(since).said)),
                holds: std::iter::once(line).chain(self.uncommented(&of.under)).collect(),
            }
        };
        let holds: Vec<Piece> = first.into_iter().chain(last).map(topic).collect();
        let topics = (!holds.is_empty()).then_some(Piece::Topics { holds });
        topics.into_iter().chain(self.uncommented(&of.beside_the_topics)).collect()
    }

    pub(crate) fn arranged(&self, of: &MeetingPage, rest: Vec<Piece>) -> Vec<Piece> {
        let from = rest.iter().position(|piece| matches!(piece, Piece::Heading { level, .. } if *level <= SECTION));
        let mut body = rest;
        let others = body.split_off(from.unwrap_or(body.len()));
        for part in of.stage.parts() {
            let mut holds = match part {
                MeetingPart::Topics => self.topics_written(of),
                MeetingPart::Notes => self.laid_out(&of.notes),
                MeetingPart::Decided => decided_there(&of.decisions, self),
                MeetingPart::Between => continue,
            };
            if part == MeetingPart::Decided && holds.is_empty() {
                holds.push(Piece::Yet { text: NOTHING_DECIDED.to_owned() });
            }
            if !holds.is_empty() || part == MeetingPart::Topics && of.adds.is_some() {
                body.push(head(of.stage.named(part), part));
                body.extend(holds);
            }
        }
        body.extend(others);
        body
    }

    fn standing(&self, decisions: &str) -> Vec<Piece> {
        let is_struck = |piece: &Piece| matches!(piece, Piece::Decision { struck: true, .. });
        let says = |piece: &Piece| *piece != Piece::Rule && !words(std::slice::from_ref(piece)).trim().is_empty();
        let is_told =
            |piece: &Piece| says(piece) && !is_struck(piece) && !self.names_unsaid(std::slice::from_ref(piece));
        decided_there(decisions, self).into_iter().filter(is_told).collect()
    }

    fn lead(&self, of: &MeetingPage) -> Option<MeetingLead> {
        if let Some((label, last)) = &of.last {
            let first = self.standing(&last.decided).into_iter().next()?;
            let said = match first {
                Piece::Decision { holds, .. } => words(holds.first()?.inner()),
                other => words(other.inner()),
            };
            return Some(MeetingLead {
                decided: true,
                label: label.clone(),
                at: None,
                said,
                path: Some(last.path.to_string()),
                mark: None,
            });
        }
        let Again { label, at, said, path } = of.again.clone()?;
        let path = path.map(|path| path.to_string());
        Some(MeetingLead { decided: false, label: label.to_owned(), at, said, path, mark: None })
    }

    fn earlier(&self, past: &Past) -> EarlierMeeting {
        let topics = self.topics(&past.topics).len();
        EarlierMeeting {
            day: self.dates.day(past.on).said,
            path: past.path.to_string(),
            said: held_there(self.standing(&past.decided).len(), topics),
            mark: None,
        }
    }

    pub(crate) fn meeting(&self, of: &MeetingPage, body: &[Piece]) -> MeetingShown {
        let shown = MeetingShown {
            path: of.path.to_string(),
            lead: self.lead(of),
            topics: None,
            counted: of.counts(),
            stage: of.stage,
            ticks: of.stage.takes_ticks(),
            adds: of.adds.clone().map(TopicBox::from),
            decided: None,
            earlier: of.earlier.iter().map(|past| self.earlier(past)).collect(),
        };
        shown.standing_in(body)
    }
}

pub(crate) fn between_stands(stage: Stage, body: &[Piece]) -> usize {
    let before: Vec<_> = stage.parts().into_iter().take_while(|part| *part != MeetingPart::Between).collect();
    let is_after = |part: Option<MeetingPart>| part.is_none_or(|part| !before.contains(&part));
    body.iter().position(|piece| opened(piece).is_some_and(is_after)).unwrap_or(body.len())
}

pub(crate) fn moved(was: &[Piece], now: &[Piece]) -> Vec<Piece> {
    let is_it = |piece: &Piece| opened(piece) == Some(Some(MeetingPart::Topics));
    let topics_now = now.iter().find(|piece| is_it(piece));
    let mut found = Vec::with_capacity(was.len());
    for (at, piece) in was.iter().enumerate() {
        let is_empty = !matches!(was.get(at + 1), Some(Piece::Topics { .. }));
        match topics_now {
            Some(head) if is_it(piece) => found.push(head.clone()),
            None if is_it(piece) && is_empty => {}
            _ => found.push(piece.clone()),
        }
    }
    rearranged(&found, now)
}

impl MeetingShown {
    fn standing_in(self, body: &[Piece]) -> MeetingShown {
        let (topics, decided) = (place(body, MeetingPart::Topics), place(body, MeetingPart::Decided));
        MeetingShown { topics, decided, ..self }
    }

    pub(crate) fn since(&self, was: Option<&MeetingShown>, body: &[Piece]) -> MeetingShown {
        let earlier = was.map_or(self.earlier.clone(), |was| compared(&was.earlier, &self.earlier));
        let lead = lead_since(was.and_then(|was| was.lead.as_ref()), self.lead.as_ref());
        MeetingShown { lead, earlier, ..self.clone() }.standing_in(body)
    }

    pub(crate) fn among_what_is_around(self, now: Option<&MeetingShown>) -> MeetingShown {
        match now {
            Some(now) => MeetingShown {
                stage: self.stage,
                ticks: self.ticks,
                topics: self.topics,
                decided: self.decided,
                ..now.clone()
            },
            None => self,
        }
    }

    pub(crate) fn told(&self, was: Option<MeetingShown>, stood: Option<&MeetingShown>) -> MeetingShown {
        let (Some(was), Some(stood)) = (was, stood) else { return self.clone() };
        MeetingShown {
            lead: told(was.lead, &stood.lead, &self.lead),
            earlier: merged(&was.earlier, &stood.earlier, &self.earlier),
            stage: told(was.stage, &stood.stage, &self.stage),
            ticks: told(was.ticks, &stood.ticks, &self.ticks),
            ..self.clone()
        }
    }
}

fn lead_since(was: Option<&MeetingLead>, now: Option<&MeetingLead>) -> Option<MeetingLead> {
    let (Some(was), Some(now)) = (was, now) else { return now.cloned() };
    if was.decided != now.decided || was.path.is_none() || now.path.is_none() {
        return Some(now.clone());
    }
    let mut was = was.clone();
    if was.path == now.path {
        (was.label, was.at) = (now.label.clone(), now.at.clone());
        if !now.decided {
            was.said.clone_from(&now.said);
        }
    }
    one(Some(&was), Some(now))
}

impl MeetingLead {
    fn whole(&self) -> Vec<Piece> {
        let said = match &self.path {
            Some(path) => Piece::Page { path: path.clone(), text: self.said.clone() },
            None => text(self.said.as_str()),
        };
        paragraphs(said, [&self.label])
    }
}

impl Block for MeetingLead {
    fn kin(&self, other: &MeetingLead) -> bool {
        self.decided == other.decided
    }

    fn words(&self) -> String {
        self.said.clone()
    }

    fn changed(self, was: &MeetingLead) -> MeetingLead {
        MeetingLead { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> MeetingLead {
        MeetingLead { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> MeetingLead {
        MeetingLead { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

impl EarlierMeeting {
    fn whole(&self) -> Vec<Piece> {
        paragraphs(Piece::Page { path: self.path.clone(), text: self.day.clone() }, [&self.said])
    }
}

impl Block for EarlierMeeting {
    fn kin(&self, other: &EarlierMeeting) -> bool {
        self.path == other.path
    }

    fn words(&self) -> String {
        self.path.clone()
    }

    fn changed(self, was: &EarlierMeeting) -> EarlierMeeting {
        EarlierMeeting { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> EarlierMeeting {
        EarlierMeeting { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> EarlierMeeting {
        EarlierMeeting { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}
