use pinax_links::headings::SECTION;
use pinax_views::page::{
    AddsTopic, Again, MeetingPage, MeetingPart, MeetsNext, NOTHING_DECIDED, NOTHING_OWED, Past, Stage, TopicWritten,
    carried_over, held_there,
};
use pinax_views::work::AtRight;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::talks::Talking;
use crate::shared::body::{Piece, text};
use crate::shared::known::{decided_there, inline, through, words};
use crate::shared::marks::{Block, Mark, compared, one};
use crate::shared::reading::Reading;
use crate::shared::sheet::{Titled, paragraphs, rearranged};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shows {
    pub notes: bool,
    pub between: bool,
    pub since: bool,
}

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

/// A regular meeting with no next date: when it was last held, and that it has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MeetingUndated {
    pub label: String,
    pub said: String,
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

/// A meeting's notes as they are written here: `text` is their markdown, `at` the place of their heading in the body.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NotesShown {
    pub at: Option<usize>,
    pub text: String,
    pub mark: Option<Mark>,
}

/// What closing a meeting does: how many of its topics were talked about, which come `along` to the next, and when
/// that is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClosingShown {
    pub talked: String,
    pub along: Vec<Vec<Piece>>,
    pub next: MeetsNext,
}

/// What a meeting's page shows beside its text. Its topics and its decisions stand under the headings `topics` and
/// `decided`, places of the body; `counted` is how many topics, `stage` how it stands, `ticks` whether they are
/// ticked here, and `adds` where another goes. `notes` and `closes` are there while it is held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MeetingShown {
    pub path: String,
    pub lead: Option<MeetingLead>,
    pub topics: Option<usize>,
    pub counted: Option<usize>,
    pub stage: Stage,
    pub ticks: bool,
    pub adds: Option<TopicBox>,
    pub notes: Option<NotesShown>,
    pub decided: Option<usize>,
    pub closes: Option<ClosingShown>,
    pub earlier: Vec<EarlierMeeting>,
}

impl From<AddsTopic> for TopicBox {
    fn from(adds: AddsTopic) -> TopicBox {
        TopicBox { path: adds.path.to_string(), on: adds.on.to_string() }
    }
}

pub(crate) fn alone(
    of: MeetingShown,
    body: &[Piece],
    talking: Talking,
    asked: Shows,
) -> (Vec<Piece>, Talking, MeetingShown) {
    let mut told = Vec::new();
    let mut shown = Talking::nothing();
    for part in of.stage.parts().iter().copied() {
        let heading = head(of.stage.named(part), part);
        let is_told = place(body, part).is_some();
        match part {
            MeetingPart::Between if !matches!(of.stage, Stage::Ahead | Stage::Open) => {}
            MeetingPart::Between if !asked.between => told.extend([heading, Piece::Kept { part }]),
            MeetingPart::Between if talking.between.is_empty() => {
                told.extend([heading, Piece::Yet { text: NOTHING_OWED.to_owned() }]);
            }
            MeetingPart::Between => {
                let Talking { between, caption, others, .. } = talking.clone();
                shown = Talking { at: told.len(), between, caption, others, ..shown };
            }
            MeetingPart::Since if talking.since.is_none() => {}
            MeetingPart::Since if !asked.since => told.extend([heading, Piece::Kept { part }]),
            MeetingPart::Since => shown = Talking { at: told.len(), since: talking.since.clone(), ..shown },
            MeetingPart::Notes if is_told && !asked.notes => told.extend([heading, Piece::Kept { part }]),
            MeetingPart::Notes | MeetingPart::Topics | MeetingPart::Decided if is_told => {
                told.push(heading);
                told.extend(under(body, part));
            }
            MeetingPart::Notes | MeetingPart::Topics | MeetingPart::Decided => {}
        }
    }
    let notes = of.notes.clone().filter(|_| asked.notes);
    let meeting = MeetingShown { lead: None, closes: None, earlier: Vec::new(), notes, ..of }.standing_in(&told);
    (told, shown, meeting)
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
                stays: of.stays,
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
        for part in of.stage.parts().iter().copied() {
            let mut holds = match part {
                MeetingPart::Topics => self.topics_written(of),
                MeetingPart::Notes => self.laid_out(&of.notes),
                MeetingPart::Decided => decided_there(&of.decisions, self),
                MeetingPart::Between | MeetingPart::Since => continue,
            };
            if part == MeetingPart::Decided && holds.is_empty() {
                holds.push(Piece::Yet { text: NOTHING_DECIDED.to_owned() });
            }
            let is_written_here = match part {
                MeetingPart::Topics => of.adds.is_some(),
                MeetingPart::Notes => of.writes.is_some(),
                MeetingPart::Decided | MeetingPart::Between | MeetingPart::Since => false,
            };
            if is_written_here || !holds.is_empty() {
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
            ticks: of.stage.is_open(),
            adds: of.adds.clone().map(TopicBox::from),
            notes: of.writes.clone().map(|text| NotesShown { at: None, text, mark: None }),
            decided: None,
            closes: of.closing.as_ref().map(|closing| ClosingShown {
                talked: closing.talked.clone(),
                along: closing.along.iter().map(|topic| inline(topic, self)).collect(),
                next: closing.next.clone(),
            }),
            earlier: of.earlier.iter().map(|past| self.earlier(past)).collect(),
        };
        shown.standing_in(body)
    }
}

pub(crate) fn between_stands(stage: Stage, body: &[Piece]) -> usize {
    let before: Vec<_> = stage.parts().iter().copied().take_while(|part| *part != MeetingPart::Between).collect();
    let is_after = |part: Option<MeetingPart>| part.is_none_or(|part| !before.contains(&part));
    body.iter().position(|piece| opened(piece).is_some_and(is_after)).unwrap_or(body.len())
}

const HEADED_ALWAYS: [MeetingPart; 2] = [MeetingPart::Topics, MeetingPart::Notes];

pub(crate) fn moved(was: &[Piece], now: &[Piece]) -> Vec<Piece> {
    let is_empty = |body: &[Piece], at: usize| body.get(at + 1).is_none_or(|next| opened(next).is_some());
    let mut found = was.to_vec();
    for part in HEADED_ALWAYS {
        let of_now = place(now, part).map(|at| (now[at].clone(), is_empty(now, at)));
        match (place(&found, part), of_now) {
            (Some(at), Some((head, _))) => found[at] = head,
            (Some(at), None) if is_empty(&found, at) => drop(found.remove(at)),
            (None, Some((head, true))) => found.push(head),
            _ => {}
        }
    }
    rearranged(&found, now)
}

fn under(body: &[Piece], part: MeetingPart) -> Vec<Piece> {
    let from = place(body, part).map_or(body.len(), |at| at + 1);
    body[from..].iter().take_while(|piece| opened(piece).is_none()).cloned().collect()
}

impl NotesShown {
    fn since(self, was: Option<&NotesShown>, body: &[Piece]) -> NotesShown {
        let mark = was.filter(|was| was.text != self.text).map(|was| match was.text.is_empty() {
            true => Mark::New,
            false => Mark::Changed { was: under(body, MeetingPart::Notes) },
        });
        NotesShown { mark, ..self }
    }
}

impl MeetingShown {
    fn standing_in(self, body: &[Piece]) -> MeetingShown {
        let (topics, decided) = (place(body, MeetingPart::Topics), place(body, MeetingPart::Decided));
        let at = place(body, MeetingPart::Notes);
        let notes = self.notes.map(|notes| NotesShown { at, ..notes });
        MeetingShown { topics, notes, decided, ..self }
    }

    pub(crate) fn since(&self, was: Option<&MeetingShown>, was_body: &[Piece], body: &[Piece]) -> MeetingShown {
        let earlier = was.map_or(self.earlier.clone(), |was| compared(&was.earlier, &self.earlier));
        let lead = lead_since(was.and_then(|was| was.lead.as_ref()), self.lead.as_ref());
        let notes_were = was.and_then(|was| was.notes.as_ref());
        let notes = self.notes.clone().map(|notes| notes.since(notes_were, was_body));
        MeetingShown { lead, earlier, notes, ..self.clone() }.standing_in(body)
    }

    pub(crate) fn among_what_is_around(self, now: Option<&MeetingShown>) -> MeetingShown {
        match now {
            Some(now) => MeetingShown {
                stage: self.stage,
                ticks: self.ticks,
                topics: self.topics,
                notes: self.notes,
                decided: self.decided,
                ..now.clone()
            },
            None => self,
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
