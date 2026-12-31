use std::cell::RefCell;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::Duration;

use pinax_config::resolved::{can_be_edited, said_of_the_machine};
use pinax_fs::machine::local_toml;
use pinax_lifecycle::newest::{
    Answer, Looked, Release, Turn, WhileOpen, asks_at_once, claim, closes, install_line, keeps,
};
use pinax_lifecycle::notes::Installed;
use pinax_lifecycle::version::Build;
use pinax_views::work::NewerTold;
use pinax_web::computer::{Had, Look, Newer, Newest, message, rest};
use pinax_web::shared::ports::Tell;

use super::updating::{is_offered, update, updating};
use crate::cmd::{Context, in_the_home};

// D-106
const EVERY: Duration = Duration::from_secs(600);

#[derive(PartialEq)]
struct Shown {
    looked: Looked,
    is_daily: bool,
}

pub struct Daily {
    began: WhileOpen,
    shown: RefCell<Shown>,
    next: Sender<Duration>,
}

impl Daily {
    pub fn begins(cx: &Context<'_>, rings: Tell) -> Daily {
        let (next, waits) = channel::<Duration>();
        std::thread::spawn(move || {
            while let Ok(mut left) = waits.recv() {
                loop {
                    match waits.recv_timeout(left.min(EVERY)) {
                        Ok(another) => left = another,
                        Err(RecvTimeoutError::Timeout) => break rings(),
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            }
        });
        let began = WhileOpen { began: cx.clock.now(), elapsed: cx.clock.elapsed() };
        Daily { began, shown: RefCell::new(stands(cx)), next }
    }

    pub fn looks_when_due(&self, cx: &Context<'_>, tells: Tell) {
        if !is_daily(cx) {
            return;
        }
        let open = WhileOpen { elapsed: cx.clock.elapsed().saturating_sub(self.began.elapsed), ..self.began };
        let left = match claim(cx.looks.as_ref(), cx.clock.now(), &open) {
            Turn::WaitFor(left) => left,
            Turn::Look => {
                let look = look(cx, tells);
                std::thread::spawn(look);
                EVERY
            }
        };
        let _ = self.next.send(left);
    }

    pub fn is_shown_anew(&self, cx: &Context<'_>) -> bool {
        let now = stands(cx);
        self.shown.replace_with(|_| now) != *self.shown.borrow()
    }
}

fn is_daily(cx: &Context<'_>) -> bool {
    said_of_the_machine(cx.machine).look_for_updates
}

fn stands(cx: &Context<'_>) -> Shown {
    Shown { looked: Looked { asked: None, ..cx.looks.read() }, is_daily: is_daily(cx) }
}

fn look(cx: &Context<'_>, tells: Tell) -> Look {
    let (newest, looks, at) = (cx.newest.clone(), cx.looks.clone(), cx.clock.now());
    Box::new(move || {
        let Some(newest) = newest.asked() else { return false };
        let kept = keeps(looks.as_ref(), &Answer { at, newest });
        tells();
        kept.is_ok()
    })
}

pub fn asked_for(cx: &Context<'_>, tells: Tell) -> Look {
    let _ = asks_at_once(cx.looks.as_ref(), cx.clock.now());
    look(cx, tells)
}

pub fn closed(cx: &Context<'_>, version: &str) {
    let _ = closes(cx.looks.as_ref(), version);
}

fn besides(release: &Release) -> Option<String> {
    rest(release.changed, release.removed, release.fixed)
}

pub fn told(cx: &Context<'_>) -> Option<NewerTold> {
    if updating().is_under_way() {
        return None;
    }
    let looked = cx.looks.read();
    let release = looked.newer_than(&Build::running().version)?;
    Some(NewerTold {
        version: release.version.to_string(),
        new: message(&release.new, besides(release)),
        told: looked.is_told_of(release),
        updates: is_offered(cx),
    })
}

pub fn newest(cx: &Context<'_>) -> Newest {
    let looked = cx.looks.read();
    let running = Build::running().version;
    let newer = |release: &Release| Newer {
        version: release.version.to_string(),
        new: release.new.clone(),
        rest: besides(release),
        page: release.page(),
        had: match (cx.installed)() {
            Installed::WithNix => Had::WithNix,
            Installed::ByTheScript { .. } => Had::ByTheLine(install_line()),
            Installed::ByNeither => Had::ByNeither,
        },
        update: update(cx, release),
    };
    let settings = || local_toml(cx.config_home, cx.home).map(|local| in_the_home(cx, &local)).unwrap_or_default();
    Newest {
        looked: looked.answer.as_ref().map(|answer| answer.at),
        now: cx.clock.now(),
        newer: looked.newer_than(&running).map(newer),
        running: running.to_string(),
        daily: is_daily(cx),
        kept: can_be_edited(cx.machine).err().map(|_| settings()),
    }
}
