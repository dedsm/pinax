mod review;

pub use review::{DueShown, EvidenceGroup, EvidenceRow, Lines, ReviewShown};

use crate::shared::answer::{Request, Status};
use crate::shared::asks::Offer;

type Gathers<'a> = dyn Fn(&str) -> Option<Lines> + 'a;

pub struct Asks<'a> {
    pub evidence: Box<Gathers<'a>>,
}

impl<'a> Asks<'a> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        (request.path == "/api/evidence").then(|| {
            let of = request.given("of");
            let answers =
                Offer::reads(|run, _| Ok(run.says(&of.and_then(|of| (self.evidence)(&of)).ok_or(Status::NotFound)?)));
            answers.private()
        })
    }
}
