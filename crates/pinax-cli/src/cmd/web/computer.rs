use std::cell::Cell;
use std::io::sink;
use std::sync::Arc;

use pinax_attention::hygiene::tokens;
use pinax_attention::token::{WhySync, sorted};
use pinax_config::resolved::look_for_updates;
use pinax_encryption::refusal::{CommandClass, refusal};
use pinax_git::tasks_branch::OldTasks;
use pinax_lifecycle::sync_apply::Stopped;
use pinax_lifecycle::sync_plan::OLDEST;
use pinax_lifecycle::version::{Build, CLI_VERSION, Stamp, StoreVersion, is_synced_by_newer, store_version};
use pinax_web::app::Screen;
use pinax_web::computer::{Asks, Behind, ComputerWords, Noted, Stand, Stops, Synced};
use pinax_web::shared::ports::Tell;

use super::newest;
use super::shared::writing::{in_the_order_of_the_pushes, no_change_half_written, sends_a_sync};
use super::shared::{Served, is_shut, read_unless_unlocking, shut_store};
use super::start::stands_now;
use super::updating::{self, updating};
use crate::cmd::Context;
use crate::cmd::hook::sends;
use crate::cmd::state::of_a_sync;
use crate::cmd::sync::{Prepared, by_hand, nobody_answered};

pub fn asks<'a>(served: Served<'a>, tells: &Arc<Tell>) -> Asks<'a, Screen> {
    let cx = served.cx;
    let (after_a_look, once_turned, once_closed) = (tells.clone(), tells.clone(), tells.clone());
    let (once_put, once_retried) = (tells.clone(), tells.clone());
    Asks {
        computer: Box::new(|| {
            read_unless_unlocking(cx, Screen::from, |cx| {
                shut_store(cx).map_or_else(|| Screen::computer(computer(cx)), Screen::from)
            })
        }),
        plans: Box::new(|| {
            unless_shut(cx, |cx| {
                let prepared = may_write(cx).and_then(|()| Prepared::of(cx, false));
                prepared.map(|prepared| prepared.plan.changes()).map_err(stops)
            })
        }),
        syncs: Box::new(|| unless_shut(cx, |cx| synced(cx).map_err(stops))),
        looks: Box::new(move || newest::asked_for(cx, tells_by(&after_a_look))),
        looks_daily: Box::new(move |is_on| {
            look_for_updates(cx.machine, is_on)?;
            once_turned();
            Ok(())
        }),
        closes: Box::new(move |version| {
            newest::closed(cx, version);
            once_closed();
        }),
        updates: Box::new(move || updating::puts(cx, tells_by(&once_put))),
        is_put: Box::new(|| updating::is_put(cx)),
        is_in_place: Box::new(|| updating().is_in_place()),
        gives_way: Box::new(|key| updating().gives_way(key)),
        retries: Box::new(move || updating::retries(cx, tells_by(&once_retried))),
    }
}

pub fn tells_by(tells: &Arc<Tell>) -> Tell {
    let tells = tells.clone();
    Box::new(move || tells())
}

fn unless_shut<T>(cx: &Context<'_>, ask: impl FnOnce(&Context<'_>) -> T) -> Option<T> {
    read_unless_unlocking(
        cx,
        |_| None,
        |cx| {
            let old_tasks = OldTasks::new(cx.git);
            (!is_shut(cx)).then(|| ask(&Context { old_tasks: &old_tasks, ..*cx }))
        },
    )
}

fn may_write(cx: &Context<'_>) -> Result<(), Stopped> {
    refusal(CommandClass::Writer, &cx.crypt_state()).map_or(Ok(()), |refusal| Err(refusal.into()))
}

fn stops(stopped: Stopped) -> Stops {
    match stopped {
        Stopped::Refused(refusal) => Stops::Says(refusal.message().to_owned()),
        Stopped::HalfWay(refusal) => Stops::HalfWay(refusal.message().to_owned()),
        Stopped::Uncommitted(dirty) => Stops::Uncommitted(dirty.0.into_iter().map(|change| change.path).collect()),
        Stopped::Output(error) => Stops::Says(error.to_string()),
    }
}

// D-105
fn synced(cx: &Context<'_>) -> Result<Synced, Stopped> {
    let moves_a_branch = cx.old_tasks.is_here();
    let _in_its_turn = moves_a_branch.then(in_the_order_of_the_pushes);
    let whole = no_change_half_written();
    may_write(cx)?;
    let prepared = Prepared::of(cx, true)?;
    let has_committed = Cell::new(false);
    let mut said = Vec::new();
    prepared.carried_out(
        cx,
        &|said| if moves_a_branch { sends(cx.git, cx.hook_push, said) } else { has_committed.set(true) },
        &mut sink(),
        &mut said,
    )?;
    drop(whole);
    if has_committed.get() {
        sends_a_sync(cx);
    }
    let said = String::from_utf8_lossy(&said).trim().to_owned();
    Ok(Synced {
        news: prepared
            .untold
            .iter()
            .map(|note| Noted { line: note.line().to_owned(), way: note.way(&(cx.installed)()) })
            .collect(),
        to_check: prepared.to_check,
        besides: Some(said).filter(|said| !said.is_empty()).into_iter().chain(by_hand(cx)).collect(),
        asks: nobody_answered(cx),
    })
}

fn computer(cx: &Context<'_>) -> ComputerWords {
    let updated = updating::updated();
    let connections = stands_now(cx);
    ComputerWords {
        version: Build::running().version.to_string(),
        connections: match &updated {
            Some(updated) => updated.still_connects(connections),
            None => connections,
        },
        updated: updated.map(Into::into),
        newest: newest::newest(cx).into(),
        manual: stand(cx).into(),
    }
}

fn stand(cx: &Context<'_>) -> Stand {
    let version = store_version(cx.files);
    let is_above = matches!(&version, StoreVersion::Stamped(stamp) if *stamp > Stamp::of(CLI_VERSION));
    if is_above || is_synced_by_newer(cx.files, &Build::running()) {
        return Stand::Newer;
    }
    let crypt = cx.crypt_state();
    let upkeep = of_a_sync(cx, &crypt);
    let tokens = sorted(tokens(&upkeep, &crypt, cx.clock.today()));
    let Some(why) = tokens.into_iter().find_map(|token| token.sync) else {
        return Stand::Current(Build::that_synced(cx.files).map(|build| build.version.to_string()));
    };
    Stand::Behind(match why {
        WhySync::Form => match version {
            StoreVersion::Stamped(stamp) if stamp < Stamp::of(OLDEST) => Behind::TooOld,
            StoreVersion::Stamped(_) => Behind::Older,
            StoreVersion::Unstamped | StoreVersion::Locked => Behind::Unstamped,
        },
        WhySync::Manual => Behind::Manual { has_news: upkeep.untold > 0 },
        WhySync::News => Behind::News(upkeep.untold),
        WhySync::GitFiles => Behind::GitFiles,
    })
}
