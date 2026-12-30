use std::collections::{BTreeMap, BTreeSet};

use pinax_attention::health::{now_on, now_on_task, prepares};
use pinax_config::registry::label;
use pinax_config::resolved::Resolved;
use pinax_fs::store::has_store;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::sensitive::{Outward, outward};
use pinax_meetings::state::{is_series, meeting_of};
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::stem;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_tasks::task::reference;
use pinax_views::page::named;
use pinax_web::sessions::{Agent, Asks, On, StoreSessions, Titles};

use super::shared::{Served, read_unless_unlocking, shut_store, store_text};
use super::tasks::known;
use crate::cmd::Context;
use crate::root::{PAGE_VAR, STORE_VAR, TASK_VAR};

pub fn asks(served: Served<'_>, sessions: StoreSessions) -> Asks<'_> {
    let cx = served.cx;
    Asks {
        sessions,
        titles: Box::new(|pages| titles(cx, pages)),
        agent: Box::new(|on| agent(cx, on)),
        now_on: Box::new(|on| match on {
            On::Day => None,
            On::Page(page) => there(cx, page).then(|| now_on(page)).flatten(),
            On::Task(id) => known(cx, id).map(|_| now_on_task(id)),
        }),
        prepares: Box::new(|page| prepares(&regular_meeting(cx, page)?)),
    }
}

fn regular_meeting(cx: &Context<'_>, page: &str) -> Option<String> {
    let read = |cx: &Context<'_>| {
        if shut_store(cx).is_some() {
            return None;
        }
        let pages = store_pages(&cx.universe.files(), cx.files);
        let node = pages.iter().find(|(path, _)| path.as_str() == page)?;
        let index = RefIndex::of(&pages);
        let series = if is_series(&node.1) { node } else { meeting_of(node, &index)?.1 };
        Some(stem(series.0.as_str()).to_owned())
    };
    read_unless_unlocking(cx, |_| None, read)
}

fn there(cx: &Context<'_>, page: &str) -> bool {
    discover::markdown(&cx.universe.files()).any(|path| path.as_str() == page)
}

fn agent(cx: &Context<'_>, on: &On) -> Option<Result<Agent, String>> {
    let is_there = match on {
        On::Day => has_store(cx.store),
        On::Page(page) => there(cx, page),
        On::Task(id) => known(cx, id).is_some(),
    };
    is_there.then_some(())?;
    Some(cx.config().map_err(|why| why.to_string()).and_then(|config| configured(cx, on, &config)))
}

fn configured(cx: &Context<'_>, on: &On, config: &Resolved) -> Result<Agent, String> {
    if let Some(problem) = config.local_problem_that_may_concern_this_store() {
        return Err(problem.to_string());
    }
    let labels = config.value("web.labels").as_list().unwrap_or_default();
    Ok(Agent {
        program: config.value("web.agent").as_str().unwrap_or_default().to_owned(),
        labels: labels
            .iter()
            .filter_map(|text| label(text))
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect(),
        environment: [(STORE_VAR, store_text(cx).as_str()), (PAGE_VAR, on.page()), (TASK_VAR, on.task())]
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .into(),
    })
}

fn neutral_id(page: &str) -> Option<String> {
    match outward(&RelPath::new(page).ok()?, &BTreeMap::new()) {
        Outward::Neutral(id) => Some(id.to_owned()),
        Outward::Title | Outward::Nameless => None,
    }
}

fn titles(cx: &Context<'_>, asked: &BTreeSet<String>) -> Titles {
    let (mut tasks, mut pages) = (Vec::new(), BTreeSet::new());
    for path in asked.iter().cloned() {
        match On::named(&path) {
            On::Task(id) => {
                tasks.push((path, known(cx, &id).map_or_else(|| reference(id.as_str()), |task| task.summary)));
            }
            On::Page(_) | On::Day => drop(pages.insert(path)),
        }
    }
    let mut titles = page_titles(cx, &pages);
    titles.titles.extend(tasks);
    titles
}

fn page_titles(cx: &Context<'_>, asked: &BTreeSet<String>) -> Titles {
    let read = |cx: &Context<'_>| {
        if shut_store(cx).is_some() {
            return BTreeMap::new();
        }
        let listed = cx.universe.files();
        let there = discover::markdown(&listed).filter(|path| asked.contains(path.as_str()));
        let titled = there.filter_map(|path| {
            let held = parse(&cx.files.read_text(path).ok()?);
            let title = held.as_ref().map_or_else(|| stem(path.as_str()), |page| named(path, page));
            let is_private = held.as_ref().is_some_and(is_review_or_evidence);
            Some((path.as_str().to_owned(), (title.to_owned(), is_private)))
        });
        titled.collect()
    };
    let read: BTreeMap<String, (String, bool)> = read_unless_unlocking(cx, |_| BTreeMap::new(), read);
    let mut told = Titles { titles: BTreeMap::new(), unread: BTreeSet::new(), private: BTreeSet::new() };
    for page in asked {
        let (read, id) = (read.get(page), neutral_id(page));
        if id.is_some() || read.is_some_and(|(_, is_private)| *is_private) {
            told.private.insert(page.clone());
        }
        if read.is_none() {
            told.unread.insert(page.clone());
        }
        told.titles.extend(read.map(|(title, _)| title.clone()).or(id).map(|title| (page.clone(), title)));
    }
    told
}
