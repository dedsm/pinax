use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use pinax_exec::tool::on_path;
use pinax_fs::home::DiskHome;
use pinax_fs::machine::config_folder;
use pinax_lifecycle::agents::Agent;
use pinax_lifecycle::newest::Release;
use pinax_lifecycle::notes::Installed;
use pinax_lifecycle::updates::{self, NotPut, OfSetup, Stands, TAKES_A_SUM, Updating, Wants, Work, taken};
use pinax_lifecycle::version::Build;
use pinax_web::computer::{Brought, Fails, Put, PutTold, Retry, RetryTold, Update, Updated, Which};
use pinax_web::shared::ports::Tell;

use crate::cmd::Context;
use crate::cmd::setup::Renews;

static UPDATING: Mutex<Updating> = Mutex::new(Updating::none());

static ENDED: Condvar = Condvar::new();

// D-042
const AN_ANSWER_COMES_IN: Duration = Duration::from_secs(50);

const PUTS_BACK_IN: Duration = Duration::from_secs(5);

// D-108
pub fn updating() -> MutexGuard<'static, Updating> {
    UPDATING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn begins(cx: &Context<'_>) {
    updating().begins(taken(cx.looks.as_ref(), &Build::running().version));
}

fn is_put_within(limit: Duration) -> Option<bool> {
    let waited = ENDED.wait_timeout_while(updating(), limit, |updating| updating.is_put().is_none());
    waited.unwrap_or_else(PoisonError::into_inner).0.is_put()
}

pub fn stops() {
    let by = match updating().stands() {
        Stands::Busy(by) => Arc::clone(by),
        _ => return,
    };
    by.stops();
    is_put_within(PUTS_BACK_IN);
}

fn folder(cx: &Context<'_>) -> Option<PathBuf> {
    match (cx.installed)() {
        Installed::ByTheScript { folder } => on_path(Path::new(TAKES_A_SUM), cx.path).map(|_| folder),
        Installed::WithNix | Installed::ByNeither => None,
    }
}

pub fn is_offered(cx: &Context<'_>) -> bool {
    folder(cx).is_some()
}

pub fn update(cx: &Context<'_>, newer: &Release) -> Option<Update> {
    if !is_offered(cx) {
        return None;
    }
    Some(match updating().stands() {
        Stands::Busy(_) => Update::Busy,
        Stands::Placed { .. } => Update::Placed,
        Stands::Failed(version, why) if *version == newer.version => Update::Failed(match why.clone() {
            NotPut::NoAnswer => Fails::NoAnswer,
            NotPut::NotWhole => Fails::NotWhole,
            NotPut::DoesNotStart(why) => Fails::DoesNotStart(why),
            NotPut::Stopped(why) => Fails::Stopped(why),
        }),
        Stands::AsItWas | Stands::Failed(..) => Update::Ready,
    })
}

fn once_put() -> Put {
    Box::new(|| is_put_within(AN_ANSWER_COMES_IN).map(|in_place| PutTold { in_place }))
}

pub fn puts(cx: &Context<'_>, tells: Tell) -> Option<Put> {
    let from = Build::running().version;
    let to = cx.looks.read().newer_than(&from)?.version.clone();
    let folder = folder(cx)?;
    let config = DiskHome::new(&config_folder(cx.config_home, cx.home)?);
    let parts = Renews::of(cx).map(|renews| renews.there()).unwrap_or_default();
    if !updating().starts(Arc::clone(cx.updater)) {
        let in_place = updating().is_in_place();
        return Some(Box::new(move || Some(PutTold { in_place })));
    }
    tells();
    let (by, looks) = (Arc::clone(cx.updater), Arc::clone(cx.looks));
    std::thread::spawn(move || {
        let work = Work { folder, from, to, parts };
        let done = work.is_done(by.as_ref(), &config, looks.as_ref());
        updating().ends(work.to, done);
        ENDED.notify_all();
        tells();
    });
    Some(once_put())
}

pub fn is_put(cx: &Context<'_>) -> Option<Put> {
    is_offered(cx).then(once_put)
}

pub fn updated() -> Option<Updated> {
    let updates::Updated { from, to, parts } = updating().updated()?.clone();
    let parts = parts.into_iter().map(|one| Brought { part: which(one.part), why_not: one.why_not }).collect();
    Some(Updated { from: from.to_string(), to: to.to_string(), parts })
}

pub fn retries(cx: &Context<'_>, tells: Tell) -> Option<Retry> {
    updating().updated().filter(|updated| !updated.is_whole())?;
    let renews = Renews::of(cx).ok()?;
    let Some(left) = updating().tries_again() else {
        return Some(Box::new(|| RetryTold { again: true }));
    };
    Some(Box::new(move || {
        let again: Vec<_> =
            renews.renews(&Wants::WhatIsLeftOf(&left)).into_iter().map(|(renewed, _)| renewed).collect();
        let mut updating = updating();
        updating.tried(&again);
        let again = updating.updated().is_some_and(|updated| !updated.is_whole());
        drop(updating);
        tells();
        RetryTold { again }
    }))
}

fn which(part: OfSetup) -> Which {
    match part {
        OfSetup::App => Which::App,
        OfSetup::ClaudeCode => Which::Agent(Agent::ClaudeCode.name()),
        OfSetup::Antigravity => Which::Agent(Agent::Antigravity.name()),
        OfSetup::Reminders => Which::Reminders,
    }
}

pub fn as_it_was_started(cx: &Context<'_>, port: u16, is_hidden: bool) -> Vec<OsString> {
    let store = cx.is_store_named.then(|| ["--store".into(), cx.store.as_os_str().to_owned()]);
    let goes_on = ["web".into(), "--port".into(), port.to_string().into(), "--goes-on".into()];
    let hidden = is_hidden.then(|| "--hidden".into());
    store.into_iter().flatten().chain(goes_on).chain(hidden).collect()
}

#[cfg(test)]
mod tests {
    use pinax_lifecycle::ports::Updater;
    use semver::Version;

    use super::*;

    struct Nothing;

    impl Updater for Nothing {
        fn puts(&self, _: &Version, _: &Path, _: &dyn Fn() -> bool) -> Result<(), NotPut> {
            unreachable!("nothing is put")
        }

        fn brings_along(&self, _: &Path, _: &Version) -> Result<(), String> {
            unreachable!("nothing is brought along")
        }

        fn stops(&self) {}

        fn gives_way(&self, _: &Path, _: &[OsString], _: &str) -> String {
            unreachable!("nothing is started")
        }
    }

    #[test]
    fn a_request_is_answered_in_time_though_the_update_goes_on_and_the_next_one_hears_how_it_ended() {
        let ends = |done| {
            updating().ends(Version::new(0, 8, 0), done);
            ENDED.notify_all();
        };
        assert_eq!(is_put_within(Duration::ZERO), Some(false), "none was begun");
        assert!(updating().starts(Arc::new(Nothing)));
        assert_eq!(is_put_within(Duration::ZERO), None);
        ends(Err(NotPut::NoAnswer));
        assert_eq!(is_put_within(Duration::ZERO), Some(false));
        assert!(updating().starts(Arc::new(Nothing)));
        ends(Ok(PathBuf::from("/pinax")));
        assert_eq!(is_put_within(Duration::ZERO), Some(true));
    }
}
