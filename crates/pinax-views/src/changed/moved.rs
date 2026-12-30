use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::blanking::texts;
use pinax_links::headings::{is_struck, parts, sections};
use pinax_links::region;
use pinax_meetings::meet::title;
use pinax_meetings::meet::work::{Done, Since, of_one_to_ones};
use pinax_meetings::state::with_how_many;
use pinax_pages::frontmatter::{parse, serialize};
use pinax_pages::milestones::{Milestone, scan};
use pinax_pages::page::Page;
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;

use super::{Apart, AsSeen, Part, Reads};
use crate::page::{DECISIONS, closed_by};
use crate::words::on_a_line;
use crate::work::Node;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThatDay {
    NotReached,
    MadeSince,
    Stood(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Moved {
    New,
    Now { status: String, was: Option<String> },
    Reached(String),
    Decided(Date, String),
    Next(String),
}

pub struct PageMoved<'a> {
    pub node: &'a Node,
    pub news: Vec<Moved>,
}

pub struct SinceMet<'a> {
    pub on: Date,
    pub pages: Vec<PageMoved<'a>>,
    pub done: Vec<Done>,
}

impl Moved {
    fn words(&self) -> &str {
        match self {
            Moved::New => "",
            Moved::Now { status: said, .. } | Moved::Reached(said) | Moved::Decided(_, said) | Moved::Next(said) => {
                said
            }
        }
    }
}

fn decided(body: &str, since: Date) -> Vec<Moved> {
    let body = region::blank(body);
    let under = sections(&body).into_iter().filter(|(name, _)| name == DECISIONS);
    let headings = under.flat_map(|(_, section)| parts(section));
    let decision = |name: &str| {
        let (title, on) = closed_by(name)?;
        (on > since && !is_struck(title)).then(|| Moved::Decided(on, title.trim().to_owned()))
    };
    headings.filter_map(|heading| decision(&heading.name)).collect()
}

fn milestones(body: &str) -> Vec<Milestone> {
    scan(&texts(body)).into_iter().map(|of| Milestone { text: on_a_line(&of.text), ..of }).collect()
}

// D-101
fn reached(was: &str, now: &str) -> Vec<Moved> {
    let (mut was, now) = (milestones(was), milestones(now));
    let coded = |new: &Milestone| was.iter().find(|of| of.code.is_some() && of.code == new.code).cloned();
    let known: Vec<(Milestone, Option<Milestone>)> = now.into_iter().map(|new| (new.clone(), coded(&new))).collect();
    was.retain(|of| !known.iter().any(|(_, known)| known.as_ref() == Some(of)));
    let is_new =
        |(new, known): &(Milestone, Option<Milestone>)| new.ticked && known.as_ref().is_none_or(|known| !known.ticked);
    let (told, unknown): (Vec<_>, Vec<_>) = known.into_iter().filter(is_new).partition(|(_, known)| known.is_some());
    let unknown = by_words(was, unknown.into_iter().map(|(new, _)| new).collect());
    let mut told: Vec<Milestone> = told.into_iter().map(|(new, _)| new).chain(unknown).collect();
    told.sort_by_key(|new| new.line);
    told.into_iter().map(|new| Moved::Reached(new.text)).collect()
}

fn by_words(was: Vec<Milestone>, ticked: Vec<Milestone>) -> Vec<Milestone> {
    let (mut gone, open): (Vec<_>, Vec<_>) = was.into_iter().partition(|of| of.ticked);
    let may_be = |of: &Milestone, new: &Milestone| of.code.is_none() || new.code.is_none();
    let mut take = |is_it: &dyn Fn(&Milestone) -> bool| gone.iter().position(is_it).map(|at| gone.remove(at));
    let is_same = |of: &Milestone, new: &Milestone| may_be(of, new) && of.text == new.text && of.dated == new.dated;
    let mut was_ticked = |new: &Milestone| {
        let was_open = open.iter().any(|of| is_same(of, new));
        take(&|of| is_same(of, new) || (!was_open && may_be(of, new) && of.text == new.text)).is_some()
    };
    let new: Vec<Milestone> = ticked.into_iter().filter(|new| !was_ticked(new)).collect();
    let mut is_reworded =
        |new: &Milestone| new.dated.is_some() && take(&|of| may_be(of, new) && of.dated == new.dated).is_some();
    new.into_iter().filter(|new| !is_reworded(new)).collect()
}

fn said(page: &Page, field: &str) -> Option<String> {
    page.text(field).map(on_a_line).filter(|said| !said.is_empty())
}

// D-088
fn news((path, page): &Node, then: ThatDay, since: Date, reads: &Reads<'_>) -> Vec<Moved> {
    let decided = decided(page.body(), since);
    let next = || said(page, "next").map(Moved::Next);
    let was = match then {
        ThatDay::NotReached => return decided,
        ThatDay::MadeSince => return std::iter::once(Moved::New).chain(decided).chain(next()).collect(),
        ThatDay::Stood(was) => parse(&was),
    };
    let stood = was.as_ref().and_then(|was| said(was, "status"));
    let was = was.and_then(|was| AsSeen::of(path, &serialize(&was), &serialize(page), reads));
    let Some(was) = was else { return decided };
    let fields = was.news(page, reads);
    let is_other = |field: &str| fields.iter().any(|news| news.part == Part::Field(field.to_owned()));
    let status = said(page, "status").filter(|_| is_other("status"));
    let status = status.map(|status| Moved::Now { status, was: stood });
    let next = next().filter(|_| is_other("next"));
    status.into_iter().chain(reached(&was.body, page.body())).chain(decided).chain(next).collect()
}

pub fn left_out_of(series: &Page, pages: &[Node], index: &RefIndex<'_>) -> Apart {
    let apart = Apart::of(pages.iter().map(|(path, page)| (path, None, Some(page))));
    if with_how_many(series) == 1 { apart } else { apart.and(of_one_to_ones(pages, index)) }
}

impl<'a> SinceMet<'a> {
    pub fn of(
        since: Since<'a>,
        that_day: &dyn Fn(&RelPath) -> ThatDay,
        apart: &Apart,
        reads: &Reads<'_>,
    ) -> SinceMet<'a> {
        let on = since.on;
        let is_told = |news: &Moved| !apart.is_named(news.words(), reads.files);
        let moved = |node: &'a Node| {
            let news = news(node, that_day(&node.0), on, reads).into_iter().filter(is_told).collect();
            PageMoved { node, news }
        };
        let mut pages: Vec<PageMoved<'a>> =
            since.pages.into_iter().map(moved).filter(|page| !page.news.is_empty()).collect();
        let is_blocked = |page: &Page| page.text("status") == Some("blocked");
        pages.sort_by_cached_key(|PageMoved { node: (path, page), .. }| {
            (!is_blocked(page), is_finished(page), title(path, page).to_lowercase(), path.clone())
        });
        SinceMet { on, pages, done: since.done }
    }
}
