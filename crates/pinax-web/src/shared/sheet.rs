use pinax_kernel::relpath::RelPath;
use pinax_views::page::FactOf;
use pinax_views::work::PageKind;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::body::{Piece, text};
use crate::shared::known::{sections, words};
use crate::shared::marks::{Block, Mark, compared, fresh};

/// A page by its title.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Titled {
    pub path: String,
    pub title: String,
}

impl Titled {
    pub fn new(path: &RelPath, title: &str) -> Titled {
        Titled { path: path.to_string(), title: title.to_owned() }
    }
}

impl Titled {
    pub(crate) fn link(&self) -> Piece {
        Piece::Page { path: self.path.clone(), text: self.title.clone() }
    }
}

/// What stands under a page's title.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct FactShown {
    pub of: FactOf,
    pub said: Vec<Piece>,
    pub mark: Option<Mark>,
}

/// A page beside this one: a person it links to, with their summary, or a page that links to it, with how it does.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Neighbour {
    pub page: Titled,
    pub kind: PageKind,
    pub said: Option<String>,
    pub mark: Option<Mark>,
}

impl Block for FactShown {
    fn kin(&self, other: &FactShown) -> bool {
        let is_due = |of| matches!(of, FactOf::Due | FactOf::Late);
        let is_status =
            |of| matches!(of, FactOf::Active | FactOf::Blocked | FactOf::Waiting | FactOf::Done | FactOf::Aside);
        let is_state = |of| matches!(of, FactOf::Open | FactOf::Finished);
        let is_stage = |of| matches!(of, FactOf::Ahead | FactOf::Today | FactOf::Past | FactOf::Held | FactOf::Aside);
        self.of == other.of
            || is_due(self.of) && is_due(other.of)
            || is_status(self.of) && is_status(other.of)
            || is_state(self.of) && is_state(other.of)
            || is_stage(self.of) && is_stage(other.of)
    }

    fn words(&self) -> String {
        words(&self.said)
    }

    fn changed(self, was: &FactShown) -> FactShown {
        let mark = Some(Mark::Changed { was: was.said.clone() });
        FactShown { said: fresh(&was.said, &self.said), mark, ..self }
    }

    fn added(self) -> FactShown {
        FactShown { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> FactShown {
        FactShown { of: self.of, said: Vec::new(), mark: Some(Mark::Gone { was: self.said }) }
    }
}

pub(crate) fn paragraphs<'t>(link: Piece, said: impl IntoIterator<Item = &'t String>) -> Vec<Piece> {
    let said = said.into_iter().map(|said| vec![text(said.as_str())]);
    std::iter::once(vec![link]).chain(said).map(|holds| Piece::Paragraph { holds }).collect()
}

impl Neighbour {
    fn whole(&self) -> Vec<Piece> {
        paragraphs(self.page.link(), &self.said)
    }
}

impl Block for Neighbour {
    fn kin(&self, other: &Neighbour) -> bool {
        self.page.path == other.page.path
    }

    fn words(&self) -> String {
        self.page.path.clone()
    }

    fn changed(self, was: &Neighbour) -> Neighbour {
        Neighbour { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> Neighbour {
        Neighbour { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> Neighbour {
        Neighbour { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

pub(crate) fn as_now<B: Block>(was: &mut [B], now: &[B], keep: impl Fn(&mut B, &B)) {
    for old in was {
        if let Some(new) = now.iter().find(|new| new.kin(old)) {
            keep(old, new);
        }
    }
}

fn is_yet(pieces: &[Piece]) -> bool {
    matches!(pieces, [Piece::Yet { .. }])
}

pub(crate) fn rearranged(was: &[Piece], now: &[Piece]) -> Vec<Piece> {
    let mut left = sections(was.to_vec());
    let mut found = left.remove(0);
    for section in sections(now.to_vec()).into_iter().skip(1) {
        if let Some(at) = left.iter().position(|held| held.first() == section.first()) {
            found.extend(left.remove(at));
        }
    }
    found.extend(left.concat());
    let marked = compared(&found, now).into_iter().flat_map(|piece| match piece {
        Piece::Marked { mark: Mark::Gone { was }, .. } if is_yet(&was) => Vec::new(),
        Piece::Marked { holds, .. } if is_yet(&holds) => holds,
        piece => vec![piece],
    });
    marked.collect()
}
