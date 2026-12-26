use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use pinax_views::find::FoundWords;
use pinax_views::work::SideWords;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::change::Answered;
use crate::changes::Changes;
use crate::page::{Laid, PageScreen};
use crate::ports::Line;
use crate::screen::{Followed, Screen, SeenKept, Token};
use crate::session::{Opening, Settled, Started, Titles};
use crate::sheet::Lines;

/// Whether what is private is hidden, and whether the page asked of is a `meeting`, which can be shown alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Privacy {
    pub hidden: bool,
    pub meeting: bool,
}

/// What is private is to be hidden, or to be shown again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrivacyAsked {
    pub hidden: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight<'p> {
    Whole,
    Shared,
    Alone(&'p str),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shows {
    pub notes: bool,
    pub between: bool,
}

/// A meeting's page shown alone, in the one window that asked for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct AloneShown(pub(crate) Screen);

// D-076
pub(crate) trait Shareable {
    fn may_be_shown(&self) -> bool;
}

impl Shareable for Screen {
    fn may_be_shown(&self) -> bool {
        match self {
            Screen::Day(_)
            | Screen::Changed(_)
            | Screen::Locked(_)
            | Screen::Unlocking(_)
            | Screen::Absent(_)
            | Screen::Unreadable(_) => true,
            Screen::Page(page) => page.may_be_shown(),
            Screen::List(words) => words.list.may_be_shown(),
            Screen::Inbox(_) | Screen::Tasks(_) | Screen::Task(_) => false,
        }
    }
}

impl Shareable for PageScreen {
    fn may_be_shown(&self) -> bool {
        self.is_page
            && match &self.laid {
                Laid::Plain(_) => false,
                Laid::Sheet(sheet) => sheet.kind.may_be_shown(),
            }
    }
}

impl Shareable for Followed {
    fn may_be_shown(&self) -> bool {
        self.now.may_be_shown() && self.was.as_ref().is_none_or(Screen::may_be_shown)
    }
}

impl Shareable for SideWords {
    fn may_be_shown(&self) -> bool {
        self.inbox.is_none() && self.lists.iter().all(|entry| entry.list.may_be_shown())
    }
}

macro_rules! may_be_shown {
    ($($answer:ty => $may:literal),+ $(,)?) => {
        $(impl Shareable for $answer {
            fn may_be_shown(&self) -> bool {
                $may
            }
        })+
    };
}

may_be_shown! {
    AloneShown => true,
    Answered => true,
    Changes => true,
    FoundWords => true,
    Privacy => true,
    SeenKept => true,
    Token<'_> => true,
    Lines => false,
    Settled => false,
    Started => false,
    Titles => false,
}

#[derive(Clone, Default)]
pub struct Curtain(Arc<AtomicU64>);

#[derive(Clone)]
pub(crate) struct Before {
    curtain: Curtain,
    turned: u64,
}

impl Curtain {
    fn turned(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }

    pub(crate) fn is_drawn(&self) -> bool {
        self.turned() % 2 == 1
    }

    pub(crate) fn turns(&self, is_drawn: bool) -> bool {
        let is_other = self.is_drawn() != is_drawn;
        if is_other {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
        is_other
    }

    pub(crate) fn now(&self) -> Before {
        Before { curtain: self.clone(), turned: self.turned() }
    }
}

impl Before {
    pub(crate) fn still_holds(&self) -> bool {
        self.curtain.turned() == self.turned
    }

    pub(crate) fn carries(self, open: Opening) -> Opening {
        Box::new(move || {
            let Line { gives, mut takes } = open();
            let taken = self.clone();
            Line {
                gives: Box::new(gives.take_while(move |_| self.still_holds())),
                takes: Box::new(move |message| {
                    if taken.still_holds() {
                        takes(message);
                    }
                }),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::session::Message;

    #[test]
    fn a_stream_opened_before_gives_and_takes_nothing_once_the_curtain_turned_nor_when_it_is_back() {
        let (curtain, taken) = (Curtain::default(), Arc::new(Mutex::new(0)));
        let open = || -> Opening {
            let taken = taken.clone();
            Box::new(move || Line {
                gives: Box::new(std::iter::repeat_with(|| Message::Text("word".to_owned()))),
                takes: Box::new(move |_| *taken.lock().expect("a count") += 1),
            })
        };
        let mut line = curtain.now().carries(open())();
        (line.takes)(Message::Text(String::new()));
        assert!(line.gives.next().is_some());
        assert!(curtain.turns(true) && curtain.is_drawn());
        assert!(line.gives.next().is_none());
        assert!(!curtain.turns(true) && curtain.turns(false));
        (line.takes)(Message::Text(String::new()));
        assert!(line.gives.next().is_none());
        assert_eq!(*taken.lock().expect("a count"), 1);
    }
}
