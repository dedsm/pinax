use pinax_pages::resolve::store_pages;
use pinax_views::privacy::Veil;
use pinax_views::work::{self, ListName, SideWords, Work};
use pinax_web::app::Screen;
use pinax_web::lists::{Asks, kept_id};

use super::changed::{counted, uncounted};
use super::inbox::waiting;
use super::newest::told as told_of_a_newer;
use super::shared::eyes::Shown;
use super::shared::{Served, cycles_told, is_shut, read_unless_unlocking, shut_store};
use super::tasks::count;
use crate::cmd::Context;
use crate::cmd::perf::config;
use crate::cmd::state::{Ask, briefed};

pub fn asks(served: Served<'_>) -> Asks<'_, Screen> {
    Asks {
        list: Box::new(move |sight, name| served.seen(sight, |cx| list(cx, name))),
        side: Box::new(move |sight| served.seen(sight, |cx| side(cx, served.eyes))),
    }
}

fn side(cx: &Context<'_>, eyes: &Shown) -> SideWords {
    let told = |side: SideWords| if cx.veil.is_some() { side.while_shared() } else { side };
    let shut = || told(SideWords { changed: uncounted(cx, eyes), ..SideWords::shut() });
    read_unless_unlocking(
        cx,
        |_| shut(),
        |cx| {
            if is_shut(cx) {
                return shut();
            }
            let pages = store_pages(&cx.universe.files(), cx.files);
            let today = cx.clock.today();
            let config = config(cx);
            let cycles = cycles_told(cx, &pages, &config, today);
            let changed = counted(cx, eyes);
            if cx.veil.is_some() {
                return told(SideWords {
                    changed,
                    newer: told_of_a_newer(cx),
                    ..work::side(&pages, &cycles, None, today, &kept_id)
                });
            }
            let inbox = Some(waiting(cx));
            let tasks = count(cx, &config);
            SideWords {
                changed,
                inbox,
                newer: told_of_a_newer(cx),
                ..work::side(&pages, &cycles, tasks, today, &kept_id)
            }
        },
    )
}

fn list(cx: &Context<'_>, name: ListName) -> Option<Screen> {
    read_unless_unlocking(
        cx,
        |shut| Some(shut.into()),
        |cx| {
            if let Some(shut) = shut_store(cx) {
                return Some(shut.into());
            }
            let read = briefed(cx, Ask { no_tasks: true, no_remote: true, ..Ask::default() });
            if read.locked {
                return list(cx, name);
            }
            let quiet = read.briefing.rollup.quiet.iter().cloned().collect();
            let (today, pages) = (cx.clock.today(), &read.pages);
            let cycles = cycles_told(cx, pages, &read.resolved, today);
            let held_to_a_step = cx.veil.map(Veil::steps_that_stay).unwrap_or_default();
            Work::new(&read.listed, today, &quiet)
                .holding_to_a_step(&held_to_a_step)
                .list(name, &cycles)
                .map(Screen::list)
        },
    )
}
