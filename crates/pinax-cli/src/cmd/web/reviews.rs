use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_links::graph::ancestors;
use pinax_links::resolved::Files;
use pinax_meetings::cycles::due_of;
use pinax_meetings::perf::finished;
use pinax_meetings::state::Node;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_views::page::{Dates, Review, Saved, asked_for, person_of, titles};
use pinax_views::work::PageKind;
use pinax_web::reviews::{Asks, Lines};
use pinax_web::shared::reading::Reading;
use pinax_web::shared::sheet::Titled;

use super::shared::sheet::{TEMPLATES, crumbs};
use super::shared::{Served, read_unless_unlocking, shut_store};
use crate::cmd::Context;
use crate::cmd::perf::collected;

pub fn asks(served: Served<'_>) -> Asks<'_> {
    Asks { evidence: Box::new(move |of| evidence_of(served.cx, of)) }
}

pub enum Told {
    Saved(Saved),
    Gathered(Box<Review>),
}

pub struct Judged {
    pub kind: PageKind,
    pub above: Vec<Titled>,
    pub told: Told,
}

pub fn judged<'a>(
    cx: &'a Context<'_>,
    node: &'a Node,
    listed: &'a [RelPath],
    (pages, index): (&'a [Node], &'a RefIndex<'a>),
    dates: Dates,
) -> impl Fn(&Node) -> Judged + 'a {
    let page = &node.1;
    let gathered = due_of(page).filter(|_| Saved::of(page, index, dates).is_none() && !finished(page));
    let gathered = gathered.map(|due| collected(cx, listed, node, due, (pages, index)));
    move |node| {
        let above: Vec<&Node> = match person_of(&node.1, index) {
            Some(person) => std::iter::once(person).chain(ancestors(person, index)).collect(),
            None => ancestors(node, index),
        };
        let told = match Saved::of(&node.1, index, dates) {
            Some(saved) => Told::Saved(saved),
            None => Told::Gathered(Box::new(Review::of(node, pages, index, dates, gathered.as_ref()))),
        };
        Judged { kind: PageKind::of(node, index), above: crumbs(&above), told }
    }
}

fn evidence(cx: &Context<'_>, of: &str, listed: &[RelPath]) -> Option<Lines> {
    let pages = store_pages(listed, cx.files);
    let index = RefIndex::of(&pages);
    let (person, _) = pages.iter().find(|(path, _)| path.as_str() == of)?;
    let files = Files::of(listed).titled(titles(&pages));
    let dates = Dates::new(cx.clock.today());
    let (entries, all) = asked_for(person, &pages, &index, dates)?;
    let read = Reading { files: &files, templates: &TEMPLATES, dates, unsaid: &BTreeSet::new() };
    Some(Lines::new(entries, all.to_string(), read))
}

fn evidence_of(cx: &Context<'_>, of: &str) -> Option<Lines> {
    read_unless_unlocking(
        cx,
        |_| None,
        |cx| shut_store(cx).is_none().then(|| evidence(cx, of, &cx.universe.files())).flatten(),
    )
}
