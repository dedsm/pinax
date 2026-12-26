use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use pinax_activity::clock::Evidence;
use pinax_activity::effective::effective;
use pinax_capture::log::{entries_for, read_line};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::manual::templates;
use pinax_links::blanking::texts;
use pinax_links::graph::ancestors;
use pinax_links::lint::backlinks;
use pinax_links::resolved::{Files, Link, To};
use pinax_meetings::cycles::{cycles, due_of};
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::World;
use pinax_meetings::perf::finished;
use pinax_meetings::sensitive::meeting_date;
use pinax_meetings::state::{Node, SeriesState, meeting_of};
use pinax_pages::milestones::scan;
use pinax_pages::new::skeletons;
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_tasks::people::{People, Tags};
use pinax_tasks::task::TaskRead;
use pinax_views::change::{Changeable, Is};
use pinax_views::find::Among;
use pinax_views::page::{
    ALL_MEETINGS, Dated, Dates, Held, MeetingPage, Mention, Met, Owing, Performance, Reached, Review, Saved, asked_for,
    beside, between, between_those_of, fields, is_owed, mentions, named, next_step, person_of, summary, titles, unsaid,
};
use pinax_views::privacy::Veil;
use pinax_views::task_text::{TasksAround, TasksOfPage};
use pinax_views::work::{PageKind, Work};
use pinax_web::page::{Templates, Titled};
use pinax_web::sheet::{Lines, Neighbour, Reading, Sheet, SheetOf};

use super::Context;
use super::changed::OnPage;
use super::perf::collected;
use super::state::{Ask, Briefed, briefed};
use super::web::titled;

static TEMPLATES: LazyLock<Templates> = LazyLock::new(|| Templates::of(skeletons().chain(templates())));

pub struct Named<'a> {
    pub path: &'a RelPath,
    pub page: Option<&'a Page>,
    pub is_page: bool,
    pub title: &'a str,
    pub body: &'a str,
}

pub struct Drawn {
    pub now: Sheet,
    pub seen: Option<Sheet>,
}

impl From<Sheet> for Drawn {
    fn from(now: Sheet) -> Drawn {
        Drawn { now, seen: None }
    }
}

pub fn sheet(cx: &Context<'_>, of: &Named<'_>, listed: &[RelPath], seen: Option<&OnPage>) -> Option<Drawn> {
    if let Some(page) = of.page.filter(|page| of.is_page && is_review_or_evidence(page)) {
        return Some(judged(cx, of, page, listed, seen));
    }
    let is_owed = of.page.is_some_and(is_owed);
    let has_tasks = of.page.is_some_and(|page| of.is_page && Among::Work.holds(page));
    let may_owe = has_tasks || is_owed || of.is_page && meeting_date(of.path).is_some();
    let store = briefed(cx, Ask { no_tasks: !may_owe, no_remote: true, ..Ask::default() });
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
        return Some(Sheet::new(sheet, read).into());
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
    let entries = entries_for(path, listed, cx.files);
    let log: Vec<_> = entries.iter().map(|line| read_line(line)).collect();
    let told = read.told(log.clone());
    let quiet: BTreeMap<RelPath, i64> = store.briefing.rollup.quiet.iter().cloned().collect();
    let held_to_a_step = cx.veil.map(Veil::steps_that_stay).unwrap_or_default();
    let work = Work::new(&store.listed, today, &quiet).holding_to_a_step(&held_to_a_step).under(path);
    let sheet = SheetOf {
        kind,
        people: people.into_iter().map(|person| neighbour(person, read)).collect(),
        mentions: mentions(backlinks(path, listed, cx.files), &shown, work.as_ref(), |page| {
            read.mention(page.body(), path)
        })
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
        return Some(Sheet::new(SheetOf { log: told, ..sheet }, read).into());
    };
    let worked = store.activity.as_ref().and_then(|dates| effective(node, dates, pages));
    let on_told: Vec<_> = told.iter().map(|(on, _)| *on).collect();
    let worked = worked.and_then(|worked| {
        let is_logged = matches!(worked.evidence, Evidence::LogEntry(_));
        dates.changed(page, Dated { on: worked.date, is_logged }, log.len(), &on_told)
    });
    let tags = Tags::of(&store.resolved);
    let next_on = met.next.as_ref().map(|next| next.on);
    let as_it_is = page;
    let written = |of: &Named<'_>, page: &Page, above: &[&Node], log, around: SheetOf<'_>| {
        let meeting = MeetingPage::of(&(path.clone(), page.clone()), pages, &index, today);
        let meeting = meeting.map(|meeting| match cx.veil {
            Some(veil) => veil.meeting(meeting),
            None => meeting,
        });
        let of_a_meeting = meeting.is_some();
        let sheet = SheetOf {
            path: path.as_str(),
            kind: Some(kind),
            title: of.title,
            body: of.body,
            reached: Reached::of(&scan(&texts(of.body))),
            facts: match &meeting {
                Some(meeting) => meeting.facts.clone(),
                None => dates.facts(page, kind, next_on, worked),
            },
            next: next_step(page),
            summary: summary(page),
            checked: dates.verified(page),
            details: if meeting.is_some() {
                Vec::new()
            } else {
                dates.details(page, as_it_is, &extra, !above.is_empty())
            },
            meeting,
            above: if of_a_meeting { crumbs_of_a_meeting(above) } else { crumbs(above) },
            log,
            ..around
        };
        Sheet::new(sheet, read)
    };
    let then = seen.and_then(|seen| Some((seen, seen.as_named(path)?)));
    let then = then.map(|(seen, of)| {
        let known = entries.iter().filter(|line| !seen.fresh.contains(*line)).map(|line| read_line(line));
        let node = (path.clone(), of.page?.clone());
        let above = ancestors(&node, &index);
        Some(written(&of, &node.1, &above, read.told(known.collect()), SheetOf::default()))
    });
    let around = SheetOf {
        people: sheet.people,
        mentions: sheet.mentions,
        between: match meeting_of(node, &index) {
            Some((_, series)) => {
                let owing = between_them(cx, &store, &index, series, &tags);
                cx.veil.map_or(owing.clone(), |veil| owing.into_iter().map(|side| veil.between(side)).collect())
            }
            None => between(node, &store.briefing, tags.owed_tag().is_some(), tags.waiting_tag().is_some()),
        },
        met,
        change: Changeable::of(
            path,
            page,
            &index,
            today,
            Is { quiet: quiet.contains_key(path), held_to_its_step: held_to_a_step.contains(path) },
        ),
        work,
        tasks: (has_tasks && cx.veil.is_none()).then(|| tasks_of(&store, node, &files, &tags)).flatten(),
        performance: is_owed
            .then(|| Performance::of(path, pages, &index, &cycles(pages, &index, &store.resolved, today), dates))
            .flatten(),
        ..SheetOf::default()
    };
    let now = written(of, page, &above, told, around);
    let seen = then.flatten().map(|then| then.among_what_is_around(&now));
    Some(Drawn { now, seen })
}

fn tasks_of(store: &Briefed, node: &Node, files: &Files, tags: &Tags) -> Option<TasksOfPage> {
    let (pages, today) = (&store.pages, store.today);
    let people = &People::of(pages, &store.resolved);
    TasksOfPage::of(node, &store.tasks, &TasksAround { pages, people, tags, mentions: &[], files, today })
}

fn between_them(cx: &Context<'_>, store: &Briefed, index: &RefIndex<'_>, series: &Node, tags: &Tags) -> Vec<Owing> {
    let tasks = TaskRead::Ok(store.tasks.clone());
    let (pages, config, today) = (&store.pages, &store.resolved, store.today);
    let world = World { pages, index, files: cx.files, config, tasks: &tasks, today };
    let state = SeriesState::of(series, pages, index);
    let theirs = world.series_tasks(&state).into_iter().map(|task| task.uuid.as_str()).collect();
    between_those_of(&state, &theirs, &store.briefing, tags.owed_tag().is_some(), tags.waiting_tag().is_some())
}

fn crumbs(above: &[&Node]) -> Vec<Titled> {
    above.iter().rev().map(|(at, page)| Titled::new(at, named(at, page))).collect()
}

fn crumbs_of_a_meeting(above: &[&Node]) -> Vec<Titled> {
    let mut crumbs = crumbs(above);
    if let (Some(last), Some((series, _))) = (crumbs.last_mut(), above.first()) {
        *last = Titled::new(series, ALL_MEETINGS);
    }
    crumbs
}

fn judged(cx: &Context<'_>, of: &Named<'_>, page: &Page, listed: &[RelPath], seen: Option<&OnPage>) -> Drawn {
    let pages = store_pages(listed, cx.files);
    let index = RefIndex::of(&pages);
    let files = Files::of(listed).titled(titles(&pages));
    let dates = Dates::new(cx.clock.today());
    let read = Reading { files: &files, templates: &TEMPLATES, dates, unsaid: &BTreeSet::new() };
    let node = (of.path.clone(), page.clone());
    let gathered = due_of(page).filter(|_| Saved::of(page, &index, dates).is_none() && !finished(page));
    let gathered = gathered.map(|due| collected(cx, listed, &node, due, (&pages, &index)));
    let written = |title: &str, node: &Node| {
        let above: Vec<&Node> = match person_of(&node.1, &index) {
            Some(person) => std::iter::once(person).chain(ancestors(person, &index)).collect(),
            None => ancestors(node, &index),
        };
        let sheet = SheetOf {
            path: of.path.as_str(),
            title,
            kind: Some(PageKind::of(node, &index)),
            above: crumbs(&above),
            ..SheetOf::default()
        };
        if let Some(saved) = Saved::of(&node.1, &index, dates) {
            let sheet = SheetOf { body: &saved.body, facts: saved.facts, saved: Some(saved.entries), ..sheet };
            return Sheet::new(sheet, read);
        }
        let mut review = Review::of(node, &pages, &index, dates, gathered.as_ref());
        let (body, facts) = (std::mem::take(&mut review.body), std::mem::take(&mut review.facts));
        Sheet::new(SheetOf { body: &body, facts, review: Some(review), ..sheet }, read)
    };
    let now = written(of.title, &node);
    let then = seen.and_then(|seen| seen.as_named(of.path));
    let then = then.and_then(|then| Some(written(then.title, &(of.path.clone(), then.page?.clone()))));
    Drawn { seen: then.map(|then| then.among_what_is_around(&now)), now }
}

pub fn evidence(cx: &Context<'_>, of: &str, listed: &[RelPath]) -> Option<Lines> {
    let pages = store_pages(listed, cx.files);
    let index = RefIndex::of(&pages);
    let (person, _) = pages.iter().find(|(path, _)| path.as_str() == of)?;
    let files = Files::of(listed).titled(titles(&pages));
    let dates = Dates::new(cx.clock.today());
    let (entries, all) = asked_for(person, &pages, &index, dates)?;
    let read = Reading { files: &files, templates: &TEMPLATES, dates, unsaid: &BTreeSet::new() };
    Some(Lines::new(entries, all.to_string(), read))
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
