mod asked;

pub use asked::{CaptureAsked, Filed, NoteAsked, ProjectAsked};
use pinax_views::inbox::InboxWords;

use crate::shared::answer::{Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, Sight, shareable};
use crate::shared::following::Follows;
use crate::shared::saving::{Of, Outcome};

type Captures<'a> = dyn Fn(Sight<'_>, &CaptureAsked) -> Outcome<'a> + 'a;

pub struct Asks<'a, S> {
    pub inbox: Box<dyn Fn() -> S + 'a>,
    pub capture: Box<Captures<'a>>,
    pub file: Box<dyn Fn(&NoteAsked) -> Outcome<'a> + 'a>,
}

shareable! {
    InboxWords => false,
}

impl<'a, S> Asks<'a, S> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        match request.path.as_str() {
            "/api/list" if request.given("of").as_deref() == Some("inbox") => {
                let answers = Offer::reads(|run, asked| run.shows(asked, || Some((self.inbox)().into())));
                Some(answers.private())
            }
            "/api/capture" => Some(Offer::takes(|run, asked| {
                let capture = CaptureAsked::read(&asked.request.body).ok_or(Status::Unreadable)?;
                Ok(run.makes(Of::Private, asked.sight, || (self.capture)(asked.sight, &capture)))
            })),
            "/api/inbox" => {
                let answers = Offer::takes(|run, asked| {
                    let note = NoteAsked::read(&asked.request.body).ok_or(Status::Unreadable)?;
                    Ok(run.makes(Of::Private, asked.sight, || (self.file)(&note)))
                });
                Some(answers.private())
            }
            _ => None,
        }
    }
}
