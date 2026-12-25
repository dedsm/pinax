use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use pinax_activity::clock::Evidence;
use pinax_activity::effective::effective;
use pinax_capture::log::lines_for;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::manual::templates;
use pinax_links::blanking::texts;
use pinax_links::graph::ancestors;
use pinax_links::lint::backlinks;
use pinax_links::resolved::{Files, Link, To};
use pinax_pages::milestones::scan;
use pinax_pages::new::skeletons;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_promises::people::Tags;
use pinax_views::change::Changeable;
use pinax_views::page::{
    Dated, Dates, Held, Mention, Met, Reached, beside, between, fields, is_owed, mentions, named, next_step, summary,
    titles, unsaid,
};
use pinax_views::work::{PageKind, Work};
use pinax_web::page::{Templates, Titled};
use pinax_web::sheet::{Neighbour, Reading, Sheet, SheetOf};

use super::Context;
use super::state::{Ask, briefed};
use super::web::titled;

static TEMPLATES: LazyLock<Templates> = LazyLock::new(|| Templates::of(skeletons().chain(templates())));

pub struct Named<'a> {
    pub path: &'a RelPath,
    pub page: Option<&'a Page>,
    pub is_page: bool,
    pub title: &'a str,
    pub body: &'a str,
}

pub fn sheet(cx: &Context<'_>, of: &Named<'_>, listed: &[RelPath]) -> Option<Sheet> {
    let is_owed = of.page.is_some_and(is_owed);
    let store = briefed(cx, Ask { no_dstask: !is_owed, ..Ask::default() });
    if store.locked {
        return None;
    }
    let today = cx.clock.today();
    let (path, pages) = (of.path, &store.pages);
    let files = Files::of(listed).titled(titles(pages));
    let dates = Dates::new(today);
    let index = RefIndex::of(pages);
    let unsaid = of.page.map(|page| unsaid(page, pages, &index)).unwrap_or_default();
    let read = Reading { files: &files, templates: &TEMPLATES, dates, unsaid: &unsaid };
    let sheet = SheetOf {
        path: path.as_str(),
        title: of.title,
        body: of.body,
        reached: Reached::of(&scan(&texts(of.body))),
        ..SheetOf::default()
    };
    if !of.is_page {
        return Some(Sheet::new(sheet, read));
    }
    let kind_of = |path: &RelPath, page: Option<&Page>| Some(PageKind::of(&(path.clone(), page?.clone()), &index));
    let extra = cx.extra_fields();
    let held = of.page.map(|page| fields(page, &extra)).unwrap_or_default();
    let node = of.page.map(|page| (path.clone(), page.clone()));
    let kind = node.as_ref().map(|node| PageKind::of(node, &index));
    let above = node.as_ref().map(|node| ancestors(node, &index)).unwrap_or_default();
    let above_it: Vec<&RelPath> = above.iter().map(|(path, _)| path).collect();
    let linked = linked(path, of.body, &held, read);
    let people = beside(kind.unwrap_or(PageKind::Page), &linked, &above_it, pages);
    let met = node.as_ref().map(|node| Met::of(node, pages, &index, today)).unwrap_or_default();
    let shown = met.shown();
    let log = lines_for(path, listed, cx.files);
    let told = read.told(log.clone());
    let sheet = SheetOf {
        kind,
        people: people.into_iter().map(|person| neighbour(person, read)).collect(),
        mentions: mentions(backlinks(path, listed, cx.files), &shown, |page| read.mention(page.body(), path))
            .into_iter()
            .map(|Mention { from, said }| Neighbour {
                page: titled(&from.path, from.page.as_ref()),
                kind: kind_of(&from.path, from.page.as_ref()).unwrap_or(PageKind::Page),
                said,
                mark: None,
            })
            .collect(),
        ..sheet
    };
    let (Some(page), Some(node), Some(kind)) = (of.page, node.as_ref(), kind) else {
        return Some(Sheet::new(SheetOf { log: told, ..sheet }, read));
    };
    let quiet: BTreeMap<RelPath, i64> = store.briefing.rollup.quiet.iter().cloned().collect();
    let worked = store.activity.as_ref().and_then(|dates| effective(node, dates, pages));
    let on_told: Vec<_> = told.iter().map(|(on, _)| *on).collect();
    let worked = worked.and_then(|worked| {
        let is_logged = matches!(worked.evidence, Evidence::LogEntry(_));
        dates.changed(page, Dated { on: worked.date, is_logged }, log.len(), &on_told)
    });
    let tags = Tags::of(&store.resolved);
    let sheet = SheetOf {
        facts: dates.facts(page, kind, met.next.as_ref().map(|next| next.on), worked),
        between: between(node, &store.briefing, tags.owed_tag().is_some(), tags.waiting_tag().is_some()),
        met,
        log: told,
        change: Changeable::of(path, page, &index, today),
        next: next_step(page),
        summary: summary(page),
        checked: dates.verified(page),
        work: Work::new(&store.listed, today, &quiet).under(path),
        details: dates.details(page, &extra, !above.is_empty()),
        above: above.iter().rev().map(|(at, page)| Titled::new(at, named(at, page))).collect(),
        ..sheet
    };
    Some(Sheet::new(sheet, read))
}

fn linked(path: &RelPath, body: &str, held: &[Held], read: Reading<'_>) -> BTreeSet<RelPath> {
    let in_field = |field: &Held| {
        field.values.iter().flat_map(|value| read.files.in_field(&field.name, value)).collect::<Vec<_>>()
    };
    let links = held.iter().flat_map(in_field).chain(read.files.in_body(body));
    let to = |link: Link| match link.to {
        To::File(to) if to != *path => Some(to),
        _ => None,
    };
    links.filter_map(to).collect()
}

fn neighbour((at, page): &(RelPath, Page), read: Reading<'_>) -> Neighbour {
    Neighbour {
        page: titled(at, Some(page)),
        kind: PageKind::Person,
        said: summary(page).and_then(|summary| read.summed_up(&summary)),
        mark: None,
    }
}
