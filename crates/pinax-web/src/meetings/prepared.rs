use pinax_views::page::{Day, DoneTold, MovedTold, NewsTold, Others, SinceTold};
use pinax_views::work::{AtRight, PageKind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::talks::{Side, sides};
use crate::shared::body::{Piece, text};
use crate::shared::known::inline;
use crate::shared::marks::{Block, Mark, compared};
use crate::shared::reading::Reading;
use crate::shared::sheet::Titled;

/// What moved since the last meeting held: its day, the pages with news, those blocked first, and the tasks done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SinceShown {
    pub day: Day,
    pub pages: Vec<MovedShown>,
    pub done: Vec<DoneShown>,
}

/// A page the meeting is about: how it stands, and its news, a line each.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct MovedShown {
    pub page: Titled,
    pub kind: PageKind,
    pub stands: Option<AtRight>,
    pub news: Vec<Vec<Piece>>,
    pub mark: Option<Mark>,
}

/// A task between them that was finished: whose it was and its words, and the day.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct DoneShown {
    pub id: String,
    pub said: String,
    pub day: Day,
    pub mark: Option<Mark>,
}

/// What is open with the same people and is not of this meeting, and what the button that shows it says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OthersShown {
    pub label: String,
    pub between: Vec<Side>,
}

impl Reading<'_> {
    fn news(&self, NewsTold { label, said }: NewsTold) -> Vec<Piece> {
        let said = said.map(|said| inline(&said, self)).unwrap_or_default();
        std::iter::once(text(label)).chain(said).collect()
    }

    pub(super) fn since(&self, of: SinceTold) -> SinceShown {
        let moved = |of: MovedTold| {
            let news = of.news.into_iter().map(|news| self.news(news)).filter(|said| !self.names_unsaid(said));
            let news: Vec<Vec<Piece>> = news.collect();
            let page = Titled::new(&of.path, &of.title);
            (!news.is_empty()).then_some(MovedShown { page, kind: of.kind, stands: of.stands, news, mark: None })
        };
        let is_told = |done: &DoneTold| !self.names_unsaid(&self.linked(&done.said));
        let done = |DoneTold { id, said, day }: DoneTold| DoneShown { id, said, day, mark: None };
        SinceShown {
            day: of.day,
            pages: of.pages.into_iter().filter_map(moved).collect(),
            done: of.done.into_iter().filter(is_told).map(done).collect(),
        }
    }

    pub(super) fn others(&self, of: Others) -> OthersShown {
        OthersShown { label: of.label, between: self.sides(of.between) }
    }
}

pub(super) fn since(was: Option<&SinceShown>, now: Option<&SinceShown>) -> Option<SinceShown> {
    let now = now?;
    let Some(was) = was.filter(|was| was.day.on == now.day.on) else { return Some(now.clone()) };
    Some(SinceShown {
        day: now.day.clone(),
        pages: compared(&was.pages, &now.pages),
        done: compared(&was.done, &now.done),
    })
}

pub(super) fn others(was: Option<&OthersShown>, now: Option<&OthersShown>) -> Option<OthersShown> {
    let now = now?;
    let was = was.map(|was| was.between.as_slice()).unwrap_or_default();
    Some(OthersShown { label: now.label.clone(), between: sides(was, &now.between) })
}

impl MovedShown {
    fn whole(&self) -> Vec<Piece> {
        let stands = self.stands.iter().map(|stands| vec![text(stands.said.as_str())]);
        let said = std::iter::once(vec![self.page.link()]).chain(stands).chain(self.news.iter().cloned());
        said.map(|holds| Piece::Paragraph { holds }).collect()
    }
}

impl Block for MovedShown {
    fn kin(&self, other: &MovedShown) -> bool {
        self.page.path == other.page.path
    }

    fn words(&self) -> String {
        self.page.path.clone()
    }

    fn changed(self, was: &MovedShown) -> MovedShown {
        MovedShown { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> MovedShown {
        MovedShown { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> MovedShown {
        MovedShown { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

impl Block for DoneShown {
    fn kin(&self, other: &DoneShown) -> bool {
        self.id == other.id
    }

    fn words(&self) -> String {
        self.id.clone()
    }

    fn changed(self, was: &DoneShown) -> DoneShown {
        DoneShown { mark: Some(Mark::Changed { was: vec![text(&was.said)] }), ..self }
    }

    fn added(self) -> DoneShown {
        DoneShown { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> DoneShown {
        DoneShown { mark: Some(Mark::Gone { was: vec![text(&self.said)] }), ..self }
    }
}
