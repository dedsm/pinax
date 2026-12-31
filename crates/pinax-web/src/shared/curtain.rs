use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::shared::stream::{Line, Opening};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight<'p> {
    Whole,
    Shared,
    Alone(&'p str),
}

// D-076
pub(crate) trait Shareable {
    fn may_be_shown(&self) -> bool;
}

macro_rules! shareable {
    ($($answer:ty => $may:literal),+ $(,)?) => {
        $(impl Shareable for $answer {
            fn may_be_shown(&self) -> bool {
                $may
            }
        })+
    };
}

pub(crate) use shareable;

#[derive(Clone, Default)]
pub struct Curtain(Arc<AtomicU64>);

#[derive(Clone)]
pub(crate) struct Before {
    curtain: Curtain,
    turned: u64,
}

impl Curtain {
    pub fn that_is(is_drawn: bool) -> Curtain {
        Curtain(Arc::new(AtomicU64::new(u64::from(is_drawn))))
    }

    fn turned(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }

    pub fn is_drawn(&self) -> bool {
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
    use crate::shared::stream::Message;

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
