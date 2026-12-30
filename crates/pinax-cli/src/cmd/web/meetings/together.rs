use std::collections::BTreeSet;

use pinax_attention::briefing::SourceState;
use pinax_links::resolved::Files;
use pinax_meetings::meet::World;
use pinax_meetings::meet::work::{Between, Since};
use pinax_meetings::state::{Node, with_how_many};
use pinax_pages::ports::PageUniverse;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_tasks::people::Tags;
use pinax_tasks::read::read_resolved;
use pinax_tasks::task::TaskRead;
use pinax_views::changed::moved::{SinceMet, left_out_of};
use pinax_views::page::{Dates, OF_THIS_MEETING, Others, SinceTold, Together, between_those_of, titles};

use crate::cmd::Context;
use crate::cmd::state::Briefed;
use crate::cmd::that_day::{of_that_day, stood_on};
use crate::cmd::web::shared::eyes::reads;

fn ids<'t>(of: &[Between<'t>]) -> BTreeSet<&'t str> {
    of.iter().map(|between| between.task.uuid.as_str()).collect()
}

fn told<'p>(
    cx: &Context<'_>,
    store: &Briefed,
    files: &Files,
    (series, pages, index): (&Node, &'p [Node], &RefIndex<'p>),
    mut since: Since<'p>,
) -> SinceTold {
    since.pages.retain(|(path, _)| store.pages.iter().any(|(shown, _)| shown == path));
    let stood = stood_on(cx, since.on, &since.pages);
    let apart = left_out_of(&series.1, pages, index);
    let met = SinceMet::of(since, &|path| of_that_day(cx, &stood, path), &apart, &reads(files, store.today));
    SinceTold::of(&met, pages, index, Dates::new(store.today))
}

pub fn together(cx: &Context<'_>, store: &Briefed, files: &Files, (series, _): &Node, is_prepared: bool) -> Together {
    if cx.is_shared() {
        return Together::default();
    }
    // D-076
    let whole = cx.veil.map(|veil| {
        let listed = PageUniverse::files(veil.universe);
        let pages = store_pages(&listed, veil.files);
        let files = Files::of(&listed).titled(titles(&pages));
        (pages, files)
    });
    let (pages, files): (&[Node], &Files) =
        whole.as_ref().map_or((&store.pages, files), |(pages, files)| (pages, files));
    let index = RefIndex::of(pages);
    let Some(node) = pages.iter().find(|(path, _)| path == series) else { return Together::default() };
    let is_read = store.briefing.sources.tasks.state == SourceState::Ok;
    let tasks = if is_read { TaskRead::Ok(store.tasks.clone()) } else { TaskRead::Skipped };
    let (config, today) = (&store.resolved, store.today);
    let world = World { pages, index: &index, files: cx.whole().files, config, tasks: &tasks, today };
    let state = world.state(node);
    let work = world.work(&state);
    let (own, others): (Vec<_>, Vec<_>) =
        world.between(&state, &work, tasks.tasks()).into_iter().partition(|between| between.is_of_it);
    let tags = Tags::of(config);
    let owing = |of: &[Between<'_>]| {
        between_those_of(&state, &ids(of), &store.briefing, tags.owed_tag().is_some(), tags.waiting_tag().is_some())
    };
    let since =
        is_prepared.then(|| world.since(&state, work, &read_resolved(cx.task_settings(config), false, cx.tasks)));
    let together = Together {
        since: since.flatten().map(|since| told(cx, store, files, (node, pages, &index), since)),
        between: owing(&own),
        caption: (with_how_many(&node.1) > 1).then_some(OF_THIS_MEETING),
        others: Others::of(&state, owing(&others)),
    };
    match cx.veil {
        Some(veil) => veil.together(together),
        None => together,
    }
}
