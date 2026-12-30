mod asked;
mod meeting;
mod prepared;
mod talks;

pub use asked::{
    ClosingAsked, DecisionAsked, MeetingAsked, MeetingChange, NotesAsked, OfAMeeting, TopicAsked, TopicTicked,
};
pub use meeting::{
    ClosingShown, EarlierMeeting, MeetingLead, MeetingShown, MeetingUndated, MeetingUnplanned, NotesShown, Shows,
    TopicBox,
};
pub(crate) use meeting::{alone, between_stands, moved};
pub use prepared::{DoneShown, MovedShown, OthersShown, SinceShown};
pub use talks::{HeldRow, MeetingToCome, PromiseShown, RegularShown, Side, Talking, TalksShown};
pub(crate) use talks::{talking, to_come};

use crate::shared::answer::{Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::Sight;
use crate::shared::saving::{Of, Outcome};

type Changes<'a> = dyn Fn(Sight<'_>, &str, &OfAMeeting) -> Outcome<'a> + 'a;

pub struct Asks<'a> {
    pub meeting: Box<Changes<'a>>,
}

impl<'a> Asks<'a> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        (request.path == "/api/meeting").then(|| {
            Offer::takes(|run, asked| {
                let (path, change) = MeetingAsked::read(&asked.request.body).ok_or(Status::Unreadable)?;
                let sight = if asked.is_alone { Sight::Alone(&path) } else { asked.sight };
                Ok(run.makes(Of::Meeting, sight, || (self.meeting)(sight, &path, &change)))
            })
        })
    }
}
