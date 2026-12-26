use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use pinax_activity::clock::Dating;
use pinax_activity::landed::{Asked, landed};
use pinax_activity::ports::{BlobId, Change, History, Landings};
use pinax_activity::renames::{Gone, Moves, Present, moved_since};
use pinax_capture::log::{ByPage, entries_by_page, read_line};
use pinax_commits::apart::LogEdit;
use pinax_commits::ports::SeenNote;
use pinax_commits::seen::{self, Noted, Seen, digest, digest_of};
use pinax_encryption::ports::Checkout;
use pinax_gate::ports::StagedTree;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{LOG_ARCHIVE_DIR, LOG_FILE, ObjectId, StoreFiles, is_ciphertext, is_log};
use pinax_links::resolved::Files;
use pinax_meetings::meet::title;
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::ports::PageUniverse;
use pinax_pages::resolve::RefIndex;
use pinax_views::changed::{
    Apart, AsSeen, Before, ChangedEntry, ChangedWords, Committed, Compared, Current, Named, Reads, Row, Told, When,
    has_history_told, is_told_apart, is_uncommitted,
};
use pinax_views::page::{Dates, titles};
use pinax_views::privacy::Veil;
use pinax_web::page::{Templates, parts};
use pinax_web::screen::{Screen, SeenAsked, VersionShown};
use pinax_web::sheet::Reading;

use super::perf::config;
use super::state::{activity, budget};
use super::web::{read_unless_unlocking, shut_store};
use super::{Context, sheet};

const SHOWN: usize = 8;

#[derive(Default)]
pub struct Shown {
    versions: RefCell<BTreeMap<RelPath, VecDeque<(String, Noted)>>>,
    gone: RefCell<BTreeSet<RelPath>>,
    waiting: RefCell<BTreeMap<RelPath, Noted>>,
    is_said: Cell<bool>,
}

fn id(noted: &Noted, lines_told: Option<usize>) -> String {
    let told = lines_told.map_or_else(|| "none".to_owned(), |told| told.to_string());
    digest(format!("{} {told}", noted.digest).as_bytes())
}

impl Shown {
    pub fn forgets(&self) {
        self.versions.borrow_mut().clear();
        self.waiting.borrow_mut().clear();
    }

    fn shows(&self, path: &RelPath, noted: &Noted, lines_told: Option<usize>) -> String {
        let id = id(noted, lines_told);
        let mut versions = self.versions.borrow_mut();
        let of_it = versions.entry(path.clone()).or_default();
        of_it.retain(|(other, _)| *other != id);
        of_it.push_front((id.clone(), noted.clone()));
        of_it.truncate(SHOWN);
        id
    }

    fn version(&self, path: &RelPath, id: &str) -> Option<Noted> {
        self.versions.borrow().get(path)?.iter().find(|(other, _)| other == id).map(|(_, noted)| noted.clone())
    }

    fn gives(&self, own: &seen::Own<'_>) {
        for (path, versions) in self.versions.borrow_mut().iter_mut() {
            for (_, noted) in versions {
                *noted = own.on(path, noted);
            }
        }
        for (path, noted) in self.waiting.borrow_mut().iter_mut() {
            *noted = own.on(path, noted);
        }
    }

    fn cannot(&self, why: &str) {
        if !self.is_said.replace(true) {
            eprintln!("pinax: what changed since you last looked is not told: what you saw cannot be kept ({why})");
        }
    }
}

struct Held {
    bytes: Vec<u8>,
    page: Option<Page>,
    lines: Vec<String>,
    noted: Noted,
}

impl Held {
    fn current<'a>(&'a self, path: &'a RelPath) -> Current<'a> {
        Current { path, bytes: &self.bytes, page: self.page.as_ref(), lines: &self.lines }
    }
}

struct Now {
    listed: Vec<RelPath>,
    pages_listed: Vec<RelPath>,
    held: BTreeMap<RelPath, Held>,
    pages: Vec<(RelPath, Page)>,
    files: Files,
    heads: BTreeMap<RelPath, ObjectId>,
    tells_lines: bool,
}

fn heads(cx: &Context<'_>) -> BTreeMap<RelPath, ObjectId> {
    StagedTree::head_ids(cx.git).unwrap_or_default()
}

impl Now {
    fn of(cx: &Context<'_>) -> Now {
        let listed = cx.universe.files();
        let read = |path: RelPath| {
            let bytes = cx.files.read_raw(&path).ok().filter(|bytes| !is_ciphertext(bytes))?;
            let page = std::str::from_utf8(&bytes).ok().and_then(parse);
            Some((path, bytes, page))
        };
        let pages_listed = discover::pages(&listed);
        let read: Vec<_> = pages_listed.iter().cloned().filter_map(read).collect();
        let pages: Vec<(RelPath, Page)> =
            read.iter().filter_map(|(path, _, page)| Some((path.clone(), page.clone()?))).collect();
        let files = Files::of(&listed).titled(titles(&pages));
        let naming = entries_by_page(&listed, cx.files);
        let heads = heads(cx);
        let hold = |(path, bytes, page): (RelPath, Vec<u8>, Option<Page>)| {
            let lines = naming.first_read_first(&path);
            let noted = Noted::of(&bytes, lines.len(), heads.get(&path).cloned());
            (path, Held { bytes, page, lines, noted })
        };
        let held = read.into_iter().map(hold).collect();
        Now { listed, pages_listed, held, pages, files, heads, tells_lines: true }
    }

    fn behind(self, veil: &Veil<'_>, seen: &Seen) -> Now {
        let listed = PageUniverse::files(veil);
        let hold = |(path, held): (RelPath, Held)| {
            let bytes = veil.read_raw(&path).ok()?;
            let page = std::str::from_utf8(&bytes).ok().and_then(parse);
            let lines = seen.of(&path).map_or(0, |seen| seen.lines);
            Some((path, Held { bytes, page, lines: Vec::new(), noted: Noted { lines, ..held.noted } }))
        };
        let held: BTreeMap<RelPath, Held> =
            self.held.into_iter().filter(|(path, _)| veil.shows(path)).filter_map(hold).collect();
        let pages: Vec<(RelPath, Page)> =
            held.iter().filter_map(|(path, held)| Some((path.clone(), held.page.clone()?))).collect();
        let files = Files::of(&listed).titled(titles(&pages));
        let pages_listed = held.keys().cloned().collect();
        Now { listed, pages_listed, held, pages, files, heads: self.heads, tells_lines: false }
    }
}

struct Looked {
    now: Now,
    seen: Seen,
    texts: BTreeMap<RelPath, Vec<u8>>,
}

fn is_a_repository(cx: &Context<'_>) -> bool {
    cx.repo.checkout() != Checkout::NotARepository
}

fn follows(seen: &mut Seen, now: &Now, history: &dyn Landings) -> bool {
    let listed: BTreeSet<&RelPath> = now.listed.iter().collect();
    let gone = |path: RelPath| {
        let Noted { digest, version, .. } = seen.of(&path).filter(|_| !listed.contains(&path))?.clone();
        Some(Gone { path, digest, is_committed: version.is_some() })
    };
    let gone: Vec<Gone> = seen.paths().into_iter().filter_map(gone).collect();
    let is_new = |path: &RelPath| seen.of(path).is_none();
    let new = now.held.iter().filter(|(path, _)| is_new(path));
    let present = Present {
        new: new.map(|(path, held)| (path.clone(), held.noted.digest.clone())).collect(),
        is_there: &|path| now.held.contains_key(path),
        is_at_head: &|path| now.heads.contains_key(path),
    };
    let Ok(Moves { pairs, left }) = moved_since(history, &gone, present) else { return false };
    pairs.iter().for_each(|(from, to)| seen.moves(from, to));
    left.iter().for_each(|path| seen.forgets(path));
    !(pairs.is_empty() && left.is_empty())
}

impl Looked {
    fn of(cx: &Context<'_>, shown: &Shown) -> Option<Looked> {
        let looked = Looked::at(&cx.whole(), shown)?;
        Some(match cx.veil {
            Some(veil) => looked.behind(veil),
            None => looked,
        })
    }

    // D-076
    fn behind(self, veil: &Veil<'_>) -> Looked {
        let Looked { now, mut seen, texts } = self;
        let now = now.behind(veil, &seen);
        let as_it_was = |(path, text): (RelPath, Vec<u8>)| {
            let was = now.held.contains_key(&path).then(|| veil.as_it_was(&path, &text)).flatten()?;
            Some((path, was.into_bytes()))
        };
        let was_private: Vec<RelPath> = texts.keys().cloned().collect();
        let texts: BTreeMap<RelPath, Vec<u8>> = texts.into_iter().filter_map(as_it_was).collect();
        let was_private = was_private.into_iter().filter(|path| !texts.contains_key(path));
        was_private.for_each(|path| seen.forgets(&path));
        for path in seen.paths() {
            match seen.of(&path).filter(|_| now.held.contains_key(&path)).cloned() {
                Some(noted) => seen.sees(&path, Noted { lines: 0, ..noted }),
                None => seen.forgets(&path),
            }
        }
        Looked { now, seen, texts }
    }

    fn at(cx: &Context<'_>, shown: &Shown) -> Option<Looked> {
        if !is_a_repository(cx) {
            return None;
        }
        let held = cx.git.held();
        Looked::with(cx, shown, held, Now::of(cx)).map_err(|why| shown.cannot(&why)).ok()
    }

    fn with(cx: &Context<'_>, shown: &Shown, held: Option<Box<dyn Any>>, now: Now) -> Result<Looked, String> {
        let read = Seen::read(cx.git)?;
        let mut is_anew = read.is_none() || !shown.waiting.borrow().is_empty();
        let mut seen = read.unwrap_or_else(|| {
            let mut first = Seen::default();
            now.held.iter().for_each(|(path, held)| first.sees(path, held.noted.clone()));
            first
        });
        shown.waiting.borrow().iter().for_each(|(path, noted)| seen.sees(path, noted.clone()));
        if is_anew {
            seen.keep(cx.git)?;
            shown.waiting.borrow_mut().clear();
        }
        is_anew = follows(&mut seen, &now, cx.git);
        if is_anew {
            let _ = seen.keep(cx.git);
        }
        drop(held);
        let mut versions = cx.git.one_by_one();
        let texts = seen.paths().into_iter().filter_map(|path| {
            let noted = seen.of(&path)?;
            let is_same = now.held.get(&path).is_some_and(|held| held.noted.digest == noted.digest);
            let version = noted.version.as_ref().filter(|_| !is_same)?;
            let text = versions.read(&BlobId(version.to_string()), &path)?;
            Some((path, text))
        });
        let texts = texts.collect();
        Ok(Looked { now, seen, texts })
    }

    fn was_apart(&self, path: &RelPath) -> Option<bool> {
        let noted = self.seen.of(path)?;
        let page = |text: &Vec<u8>| std::str::from_utf8(text).ok().and_then(parse);
        match self.now.held.get(path) {
            Some(held) if held.noted.digest == noted.digest => Some(is_told_apart(held.page.as_ref())),
            _ => self.texts.get(path).map(|text| is_told_apart(page(text).as_ref())),
        }
    }

    fn apart(&self) -> Apart {
        let paths: BTreeSet<RelPath> = self.seen.paths().into_iter().chain(self.now.pages_listed.clone()).collect();
        Apart::of(
            paths
                .iter()
                .map(|path| (path, self.was_apart(path), self.now.held.get(path).and_then(|held| held.page.as_ref()))),
        )
    }

    fn compared(&self, path: &RelPath, held: &Held, apart: &Apart, today: Date) -> Compared {
        let before = self.seen.of(path).and_then(|noted| {
            let is_same = noted.digest == held.noted.digest;
            let is_known = is_same || noted.version.is_some();
            let text = if is_same { Some(&held.bytes) } else { self.texts.get(path) };
            let is_apart = self.was_apart(path).unwrap_or_default();
            is_known.then(|| Before { is_same, text: text.map(Vec::as_slice), lines: noted.lines, is_apart })
        });
        Compared::of(&held.current(path), before, apart, &reads(&self.now.files, today))
    }

    fn all(&self, apart: &Apart, today: Date) -> Vec<(&RelPath, &Held, Told)> {
        let told = |(path, held)| (path, held, self.compared(path, held, apart, today).told);
        self.now.held.iter().map(told).filter(|(_, _, told)| told.is_news()).collect()
    }

    fn shows(&self, shown: &Shown, path: &RelPath, held: &Held, apart: &Apart) -> String {
        let is_told = |line: &&String| !apart.is_named(line, &self.now.files);
        let told = self.now.tells_lines.then(|| held.lines.iter().filter(is_told).count());
        shown.shows(path, &held.noted, told)
    }
}

fn reads(files: &Files, today: Date) -> Reads<'_> {
    Reads { files, parts: &parts, today }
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

pub struct OnPage {
    pub version: String,
    pub was: Option<AsSeen>,
    pub fresh: BTreeSet<String>,
    pub is_compared: bool,
}

impl OnPage {
    pub fn as_named<'a>(&'a self, path: &'a RelPath) -> Option<sheet::Named<'a>> {
        let AsSeen { page, body, .. } = self.was.as_ref()?;
        Some(sheet::Named { path, page: Some(page), is_page: true, title: title(path, page), body })
    }
}

pub fn on_page(cx: &Context<'_>, shown: &Shown, path: &RelPath) -> Option<OnPage> {
    let looked = Looked::of(cx, shown)?;
    let held = looked.now.held.get(path)?;
    let apart = looked.apart();
    let compared = looked.compared(path, held, &apart, cx.clock.today());
    let is_compared = compared.is_compared();
    let Compared { told, was } = compared;
    let fresh = match &told {
        Told::News { lines, .. } => lines.iter().cloned().collect(),
        _ => BTreeSet::new(),
    };
    Some(OnPage { version: looked.shows(shown, path, held, &apart), was, fresh, is_compared })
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

pub fn changed(cx: &Context<'_>, shown: &Shown) -> Option<Screen> {
    read_unless_unlocking(cx, Some, |cx| {
        if let Some(shut) = shut_store(cx) {
            shown.forgets();
            return Some(shut);
        }
        let looked = Looked::of(cx, shown)?;
        let today = cx.clock.today();
        let Now { listed, held, pages, files, .. } = &looked.now;
        let apart = looked.apart();
        let news = looked.all(&apart, today);
        let committed = LastCommit::of(cx, &news, listed);
        let is_committed: Vec<bool> =
            news.iter().map(|(path, held, told)| !committed.lacks(path, held, told, &reads(files, today))).collect();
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
        *shown.gone.borrow_mut() = looked.seen.paths().into_iter().filter(|path| !held.contains_key(path)).collect();
        Some(Screen::changed(ChangedWords::of(rows, lately, today)))
    })
}

pub fn sees_these(cx: &Context<'_>, shown: &Shown, asked: &SeenAsked) {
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

fn keeps(cx: &Context<'_>, edit: impl FnOnce(&mut Seen)) -> Result<(), String> {
    let _held = cx.git.held();
    let Some(was) = Seen::read(cx.git)? else { return Ok(()) };
    let mut seen = was.clone();
    edit(&mut seen);
    if seen == was { Ok(()) } else { seen.keep(cx.git) }
}

pub struct Own<'a> {
    pub path: &'a RelPath,
    pub was: &'a str,
    pub now: &'a str,
    pub entry: Option<LogEdit<'a>>,
}

fn noted(cx: &Context<'_>, path: &RelPath, text: &str, naming: &ByPage) -> Noted {
    Noted::of(text.as_bytes(), naming.of(path).len(), heads(cx).get(path).cloned())
}

pub fn gives(cx: &Context<'_>, shown: &Shown, own: &Own<'_>) {
    if !is_a_repository(cx) {
        return;
    }
    let listed = cx.universe.files();
    let naming = entries_by_page(&listed, cx.files);
    let line = own.entry.map(|entry| match entry {
        LogEdit::Adds(line) => (true, line),
        LogEdit::TakesBack(line) => (false, line),
    });
    let of_the_entry = line.map(|(_, line)| ByPage::of_the_entry(line)).unwrap_or_default();
    let named = listed.into_iter().filter(|path| !of_the_entry.of(path).is_empty());
    let named = named.map(|path| (path.clone(), naming.of(&path).len())).collect();
    let now = noted(cx, own.path, own.now, &naming);
    let own = seen::Own {
        path: own.path,
        was: digest_of(own.was.as_bytes()),
        now,
        is_added: line.map(|(is_added, _)| is_added),
        named: &named,
    };
    shown.gives(&own);
    if let Err(why) = keeps(cx, |seen| seen.gives(&own)) {
        shown.cannot(&why);
    }
}

pub fn gives_an_entry(cx: &Context<'_>, shown: &Shown, page: &RelPath, entry: LogEdit<'_>) {
    let text = cx.files.read_text(page).unwrap_or_default();
    gives(cx, shown, &Own { path: page, was: &text, now: &text, entry: Some(entry) });
}

pub fn gives_a_page(cx: &Context<'_>, shown: &Shown, page: &RelPath, text: &str, entry: Option<&str>) {
    if let Some(entry) = entry {
        gives_an_entry(cx, shown, page, LogEdit::Adds(entry));
    }
    if !is_a_repository(cx) {
        return;
    }
    let naming = entries_by_page(&cx.universe.files(), cx.files);
    let noted = noted(cx, page, text, &naming);
    if let Err(why) = keeps(cx, |seen| seen.sees(page, noted)) {
        shown.cannot(&why);
    }
}

pub fn takes_a_page_back(cx: &Context<'_>, shown: &Shown, page: &RelPath, entry: Option<&str>) {
    if let Some(entry) = entry {
        gives_an_entry(cx, shown, page, LogEdit::TakesBack(entry));
    }
    shown.versions.borrow_mut().remove(page);
    shown.waiting.borrow_mut().remove(page);
    if is_a_repository(cx)
        && let Err(why) = keeps(cx, |seen| seen.forgets(page))
    {
        shown.cannot(&why);
    }
}
