use std::collections::{BTreeMap, BTreeSet};

use pinax_activity::clock::Dating;
use pinax_activity::landed::{Asked, landed};
use pinax_activity::ports::{Change, History, Landings};
use pinax_capture::log::read_line;
use pinax_commits::seen::Noted;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{LOG_ARCHIVE_DIR, LOG_FILE, is_log};
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_views::changed::{
    ChangedEntry, ChangedWords, Committed, Named, Reads, Row, Told, When, has_history_told, is_uncommitted,
};
use pinax_views::page::Dates;
use pinax_web::app::Screen;
use pinax_web::changed::{Asks, SeenAsked, VersionShown};
use pinax_web::shared::body::Templates;
use pinax_web::shared::reading::Reading;

use super::shared::eyes::{Held, Looked, Now, Shown, is_a_repository, keeps, reads};
use super::shared::{Served, read_unless_unlocking, shut_store};
use crate::cmd::Context;
use crate::cmd::perf::config;
use crate::cmd::state::{activity, budget};

pub fn asks(served: Served<'_>) -> Asks<'_, Screen> {
    Asks {
        changed: Box::new(move |sight| served.seen(sight, |cx| changed(cx, served.eyes))),
        sees: Box::new(move |sight, asked| served.seen(sight, |cx| sees_these(cx, served.eyes, asked))),
    }
}

pub fn first_seen(cx: &Context<'_>, shown: &Shown) {
    read_unless_unlocking(
        cx,
        |_| (),
        |cx| {
            if shut_store(cx).is_none() {
                Looked::at(cx, shown);
                activity(cx, budget(&config(cx)), &[]);
            }
        },
    );
}

pub fn counted(cx: &Context<'_>, shown: &Shown) -> Option<ChangedEntry> {
    let looked = Looked::of(cx, shown)?;
    Some(ChangedEntry::of(Some(looked.all(&looked.apart(), cx.clock.today()).len())))
}

pub fn uncounted(cx: &Context<'_>, shown: &Shown) -> Option<ChangedEntry> {
    shown.forgets();
    is_a_repository(cx).then(|| ChangedEntry::of(None))
}

struct LastCommit {
    dirty: BTreeMap<RelPath, Option<Vec<u8>>>,
    log: BTreeSet<String>,
}

impl LastCommit {
    fn of(cx: &Context<'_>, news: &[(&RelPath, &Held, Told)], listed: &[RelPath]) -> LastCommit {
        let paths: Vec<&str> =
            news.iter().map(|(path, _, _)| path.as_str()).chain([LOG_FILE, LOG_ARCHIVE_DIR]).collect();
        let changes = cx.git.uncommitted(&paths, None).unwrap_or_default();
        let mut texts = cx.git.one_by_one();
        let mut read = |change: Change| {
            let text = change.old.as_ref().and_then(|id| texts.read(id, &change.path));
            let text = text.and_then(|text| cx.as_it_was(&change.path, text));
            (change.path, text)
        };
        let dirty: BTreeMap<RelPath, Option<Vec<u8>>> = changes.into_iter().map(&mut read).collect();
        let clean = listed.iter().filter(|path| is_log(path)).filter(|path| !dirty.contains_key(*path));
        let clean = clean.filter_map(|path| cx.files.read_raw(path).ok());
        let before = dirty.iter().filter(|(path, _)| is_log(path)).filter_map(|(_, text)| text.clone());
        let log = clean
            .chain(before)
            .flat_map(|text| String::from_utf8_lossy(&text).lines().map(str::to_owned).collect::<Vec<_>>());
        LastCommit { log: log.collect(), dirty }
    }

    fn lacks(&self, path: &RelPath, held: &Held, told: &Told, reads: &Reads<'_>) -> bool {
        let page = match self.dirty.get(path) {
            None => Committed::AsItIs,
            Some(None) => Committed::Never,
            Some(Some(old)) => Committed::Other(old),
        };
        is_uncommitted(told, &held.current(path), &page, &self.log, reads)
    }
}

fn changed(cx: &Context<'_>, shown: &Shown) -> Option<Screen> {
    read_unless_unlocking(
        cx,
        |shut| Some(shut.into()),
        |cx| {
            if let Some(shut) = shut_store(cx) {
                shown.forgets();
                return Some(shut.into());
            }
            let looked = Looked::of(cx, shown)?;
            let today = cx.clock.today();
            let Now { listed, held, pages, files, .. } = &looked.now;
            let apart = looked.apart();
            let news = looked.all(&apart, today);
            let committed = LastCommit::of(cx, &news, listed);
            let is_committed: Vec<bool> = news
                .iter()
                .map(|(path, held, told)| !committed.lacks(path, held, told, &reads(files, today)))
                .collect();
            let lines = |told: &Told| match told {
                Told::News { lines, .. } => lines.clone(),
                _ => Vec::new(),
            };
            let asked: Vec<Asked> = news
                .iter()
                .zip(&is_committed)
                .filter(|(_, is_committed)| **is_committed)
                .map(|((path, _, told), _)| Asked { path: (*path).clone(), lines: lines(told) })
                .collect();
            let landed = landed(cx.git, cx.clock, &asked).unwrap_or_default();
            let index = RefIndex::of(pages);
            let nodes: BTreeMap<&RelPath, &(RelPath, Page)> = pages.iter().map(|node| (&node.0, node)).collect();
            let node = |path: &RelPath| nodes.get(path).copied();
            let read =
                Reading { files, templates: &Templates::default(), dates: Dates::new(today), unsaid: &BTreeSet::new() };
            let dating: Vec<Dating<'_>> = pages.iter().map(|(path, page)| (path, Some(page))).collect();
            let dates = activity(cx, budget(&config(cx)), &dating).dates;
            let is_told = |path: &RelPath| cx.veil.is_none_or(|veil| veil.shows(path));
            let lately = dates.into_iter().filter(|(path, _)| is_told(path)).map(|(path, dated)| {
                let named = Named::of(node(&path), None, false, &index);
                (path, named, dated.date)
            });
            let lately = lately.collect();
            let rows = news.iter().zip(is_committed).map(|((path, held, told), is_committed)| {
                let was = looked.texts.get(*path).and_then(|text| std::str::from_utf8(text).ok()).and_then(parse);
                let told = match told {
                    Told::News { of, lines } => Told::News {
                        of: of.clone(),
                        lines: lines.iter().map(|line| read.said_on(path, &read_line(line).1)).collect(),
                    },
                    told => told.clone(),
                };
                Row {
                    path: (*path).clone(),
                    named: Named::of(node(path), was.as_ref(), looked.was_apart(path).unwrap_or_default(), &index),
                    told,
                    tells_lines: held.page.as_ref().is_some_and(has_history_told),
                    when: landed.get(*path).filter(|_| is_committed).map_or(When::NotCommitted, |at| When::At(*at)),
                    version: looked.shows(shown, path, held, &apart),
                }
            });
            let rows = rows.collect();
            if cx.veil.is_some() {
                return Some(Screen::changed(ChangedWords::of(rows, lately, today)));
            }
            *shown.gone.borrow_mut() =
                looked.seen.paths().into_iter().filter(|path| !held.contains_key(path)).collect();
            Some(Screen::changed(ChangedWords::of(rows, lately, today)))
        },
    )
}

fn sees_these(cx: &Context<'_>, shown: &Shown, asked: &SeenAsked) {
    let is_told = |path: &RelPath| cx.veil.is_none_or(|veil| veil.shows(path));
    let all = asked.all && cx.veil.is_none();
    let nothing = |_| ();
    read_unless_unlocking(cx, nothing, |cx| {
        if shut_store(cx).is_some() || !is_a_repository(cx) {
            return shown.forgets();
        }
        let version = |of: &VersionShown| {
            let path = RelPath::new(&of.path).ok().filter(is_told)?;
            let version = shown.version(&path, &of.version)?;
            Some((path, version))
        };
        let versions: BTreeMap<RelPath, Noted> = asked.pages.iter().filter_map(version).collect();
        let listed: BTreeSet<RelPath> = cx.whole().universe.files().into_iter().collect();
        let gone = if all { shown.gone.take() } else { BTreeSet::new() };
        let kept = keeps(cx, |seen| {
            versions.iter().for_each(|(path, noted)| seen.sees(path, noted.clone()));
            gone.difference(&listed).for_each(|path| seen.forgets(path));
        });
        if let Err(why) = kept {
            shown.cannot(&why);
            shown.waiting.borrow_mut().extend(versions);
        }
    });
}
