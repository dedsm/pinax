use data_encoding::BASE64URL_NOPAD;
use pinax_kernel::relpath::RelPath;
use pinax_views::work::{ListName, ListWords, SideWords};
use sha2::{Digest, Sha256};

use crate::shared::answer::Request;
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, Sight};
use crate::shared::following::{Drawn, Follows};

type Draws<'a, S> = dyn Fn(Sight<'_>, ListName) -> Option<S> + 'a;

pub struct Asks<'a, S> {
    pub list: Box<Draws<'a, S>>,
    pub side: Box<dyn Fn(Sight<'_>) -> SideWords + 'a>,
}

// D-048
pub fn kept_id(path: &RelPath) -> String {
    BASE64URL_NOPAD.encode(&Sha256::digest(path.as_str())[..12])
}

pub(crate) fn is_a_place(path: &str) -> bool {
    path.starts_with("/lists/")
}

impl Shareable for ListWords {
    fn may_be_shown(&self) -> bool {
        self.list.may_be_shown()
    }
}

impl Shareable for SideWords {
    fn may_be_shown(&self) -> bool {
        self.inbox.is_none() && self.lists.iter().all(|entry| entry.list.may_be_shown())
    }
}

impl<'a, S> Asks<'a, S> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        match request.path.as_str() {
            "/api/list" => {
                let list = request.given("of").and_then(|of| ListName::named(&of));
                if list == Some(ListName::Tasks) {
                    return None;
                }
                let answers = Offer::reads(move |run, asked| {
                    run.shows(asked, || list.and_then(|list| (self.list)(asked.sight, list)).map(Drawn::from))
                });
                Some(if list.is_some_and(|list| !list.may_be_shown()) { answers.private() } else { answers })
            }
            "/api/side" => Some(Offer::reads(|run, asked| Ok(run.says(&(self.side)(asked.sight))))),
            _ => None,
        }
    }
}
