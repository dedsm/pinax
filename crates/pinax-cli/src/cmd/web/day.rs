use std::collections::BTreeMap;

use pinax_meetings::meet::title;
use pinax_tasks::people::persons;
use pinax_views::day_text::{Around, PageWords};
use pinax_views::head::{BRINGS_A_STORE, MAKES_A_STORE};
use pinax_views::privacy::Veil;
use pinax_web::app::Screen;
use pinax_web::day::Asks;
use pinax_web::shared::closed::Shut;

use super::shared::{Served, cycles_told, locked, read_unless_unlocking, store_text};
use crate::cmd::Context;
use crate::cmd::day::{Read, read};

pub fn asks(served: Served<'_>) -> Asks<'_, Screen> {
    Asks { day: Box::new(move |sight| served.seen(sight, day)) }
}

fn words(cx: &Context<'_>, read: &Read) -> PageWords {
    let Read { doc, tokens, pages, listed, tasks, today, meetings_on, resolved, unpicked, .. } = read;
    let cycles = cycles_told(cx, pages, resolved, *today);
    let held_to_a_step = &cx.veil.map(Veil::steps_that_stay).unwrap_or_default();
    let people: BTreeMap<String, String> = persons(pages)
        .into_iter()
        .map(|(slug, (path, page))| (slug.to_owned(), title(path, page).to_owned()))
        .collect();
    let around = Around {
        today: *today,
        listed,
        tasks,
        cycles: &cycles,
        meetings: *meetings_on,
        people: &people,
        unpicked,
        held_to_a_step,
    };
    PageWords::of(doc, tokens, around)
}

fn day(cx: &Context<'_>) -> Screen {
    read_unless_unlocking(cx, Screen::from, |cx| {
        let read = read(cx, false);
        if read.doc.store.is_none() {
            return Shut::absent(&store_text(cx), MAKES_A_STORE, BRINGS_A_STORE).into();
        }
        match locked(cx) {
            Some(shut) => shut.into(),
            None if read.locked => day(cx),
            None => Screen::day(words(cx, &read)),
        }
    })
}
