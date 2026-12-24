use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use pinax_activity::effective::effective;
use pinax_capture::log::lines_for;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::manual::templates;
use pinax_links::blanking::texts;
use pinax_links::graph::ancestors;
use pinax_links::lint::backlinks;
use pinax_links::resolved::{Files, To};
use pinax_pages::milestones::scan;
use pinax_pages::new::skeletons;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_views::page::{Dates, Held, Mention, Reached, fields, mentions, named, next_step, persons, summary, titles};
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
    let store = briefed(cx, Ask { no_dstask: true, ..Ask::default() });
    if store.locked {
        return None;
    }
    let today = cx.clock.today();
    let (path, pages) = (of.path, &store.pages);
    let files = Files::of(listed).titled(titles(pages));
    let dates = Dates::new(today);
    let read = Reading { files: &files, templates: &TEMPLATES, dates };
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
    let index = RefIndex::of(pages);
    let kind_of = |path: &RelPath, page: Option<&Page>| Some(PageKind::of(&(path.clone(), page?.clone()), &index));
    let extra = cx.extra_fields();
    let held = of.page.map(|page| fields(page, &extra)).unwrap_or_default();
    let sheet = SheetOf {
        kind: kind_of(path, of.page),
        log: lines_for(path, listed, cx.files),
        people: people(path, of.body, &held, pages, read),
        mentions: mentions(backlinks(path, listed, cx.files), |page| read.mention(page.body(), path))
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
    let Some(page) = of.page else { return Some(Sheet::new(sheet, read)) };
    let above = above(path, page, &index);
    let kind = PageKind::of(&(path.clone(), page.clone()), &index);
    let quiet: BTreeMap<RelPath, i64> = store.briefing.rollup.quiet.iter().cloned().collect();
    let worked = store.activity.and_then(|dates| effective(&(path.clone(), page.clone()), &dates, pages));
    let sheet = SheetOf {
        facts: dates.facts(page, kind, worked.map(|worked| worked.date)),
        next: next_step(page),
        summary: summary(page),
        checked: dates.verified(page),
        work: Work::new(&store.listed, today, &quiet).under(path),
        details: dates.details(page, &extra, !above.is_empty()),
        above,
        ..sheet
    };
    Some(Sheet::new(sheet, read))
}

fn above(path: &RelPath, page: &Page, index: &RefIndex<'_>) -> Vec<Titled> {
    let page = (path.clone(), page.clone());
    ancestors(&page, index).into_iter().rev().map(|(at, page)| Titled::new(at, named(at, page))).collect()
}

fn people(path: &RelPath, body: &str, held: &[Held], pages: &[(RelPath, Page)], read: Reading<'_>) -> Vec<Neighbour> {
    let in_field = |field: &Held| {
        field.values.iter().flat_map(|value| read.files.in_field(&field.name, value)).collect::<Vec<_>>()
    };
    let links = held.iter().flat_map(in_field).chain(read.files.in_body(body));
    let linked: BTreeSet<RelPath> = links
        .filter_map(|link| match link.to {
            To::File(to) if to != *path => Some(to),
            _ => None,
        })
        .collect();
    let person = |(at, page): &(RelPath, Page)| Neighbour {
        page: titled(at, Some(page)),
        kind: PageKind::Person,
        said: summary(page).map(|summary| read.plain(&summary)),
        mark: None,
    };
    persons(&linked, pages).into_iter().map(person).collect()
}
