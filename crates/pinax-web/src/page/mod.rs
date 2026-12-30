mod alone;
mod screen;
mod sheet;

pub use alone::AloneShown;
pub use screen::{Above, Beside, FieldShown, Laid, Linked, Logged, PageScreen, Plain};
pub use sheet::{Sheet, SheetOf};

use crate::meetings::Shows;
use crate::shared::answer::{Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::Sight;
use crate::shared::following::{Drawn, Follows};

type Draws<'a, S> = dyn Fn(Sight<'_>, &str) -> Option<Drawn<S>> + 'a;

type DrawsAlone<'a, S> = dyn Fn(&str, Shows) -> Option<AloneShown<S>> + 'a;

pub struct Asks<'a, S> {
    pub page: Box<Draws<'a, S>>,
    pub alone: Box<DrawsAlone<'a, S>>,
}

pub(crate) fn is_a_place(path: &str) -> bool {
    path.ends_with(".md")
}

impl<'a, S> Asks<'a, S> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        let path = request.given("path");
        match request.path.as_str() {
            "/api/page" => Some(Offer::follows(|run, asked| {
                run.opens(asked, || path.and_then(|path| (self.page)(asked.sight, &path)))
            })),
            "/api/alone" => {
                let is_asked = |part| request.is_given(part);
                let shows = Shows { notes: is_asked("notes"), between: is_asked("between"), since: is_asked("since") };
                Some(Offer::reads(move |run, _| {
                    let path = path.filter(|_| run.curtain.is_drawn());
                    Ok(run.says(&path.and_then(|path| (self.alone)(&path, shows)).ok_or(Status::NotFound)?))
                }))
            }
            _ => None,
        }
    }
}
