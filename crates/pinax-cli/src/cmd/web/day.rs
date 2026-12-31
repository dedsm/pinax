use std::collections::BTreeMap;

use pinax_meetings::meet::title;
use pinax_tasks::people::persons;
use pinax_views::day_text::{Around, PageWords};
use pinax_views::privacy::Veil;
use pinax_web::app::Screen;
use pinax_web::day::Asks;

use super::reports::told;
use super::shared::{Served, cycles_told, read_unless_unlocking, shut_store};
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
    let reports = told(cx);
    let around = Around {
        today: *today,
        listed,
        tasks,
        cycles: &cycles,
        meetings: *meetings_on,
        people: &people,
        unpicked,
        held_to_a_step,
        reports: reports.as_ref(),
    };
    PageWords::of(doc, tokens, around)
}

fn day(cx: &Context<'_>) -> Screen {
    read_unless_unlocking(cx, Screen::from, |cx| {
        let read = read(cx, false);
        match shut_store(cx) {
            Some(shut) => shut.into(),
            None if read.locked => day(cx),
            None => Screen::day(words(cx, &read)),
        }
    })
}
