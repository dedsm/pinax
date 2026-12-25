use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use pinax_activity::clock::Dating;
use pinax_activity::landed::{Asked, landed};
use pinax_activity::ports::{Change, History, Landings};
use pinax_activity::renames::{Moves, moved_since};
use pinax_capture::log::{ByPage, entries_by_page, read_line};
use pinax_commits::apart::LogEdit;
use pinax_commits::ports::IndexError;
use pinax_commits::seen::{Edit, Given, Keeping, Kept, LineEdit, OwnEdit, Seen, Version, digest};
use pinax_encryption::ports::Checkout;
use pinax_encryption::state::CryptState;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{LOG_ARCHIVE_DIR, LOG_FILE, is_ciphertext, is_log};
use pinax_links::resolved::Files;
use pinax_meetings::meet::title;
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_views::changed::{
    Apart, AsSeen, Before, ChangedEntry, ChangedWords, Committed, Compared, Current, Named, Reads, Row, Told, When,
    has_history_told, is_told_apart, is_uncommitted, line_key,
};
use pinax_views::page::{Dates, titles};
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
    versions: RefCell<BTreeMap<RelPath, VecDeque<(String, Version)>>>,
    gone: RefCell<BTreeSet<RelPath>>,
    waiting: RefCell<BTreeMap<RelPath, Version>>,
    is_said: Cell<bool>,
}

impl Shown {
    pub fn forgets(&self) {
        self.versions.borrow_mut().clear();
        self.waiting.borrow_mut().clear();
    }

    fn shows(&self, path: &RelPath, version: &Version) -> String {
        let id = version.id();
        let mut versions = self.versions.borrow_mut();
        let of_it = versions.entry(path.clone()).or_default();
        of_it.retain(|(other, _)| *other != id);
        of_it.push_front((id.clone(), version.clone()));
        of_it.truncate(SHOWN);
        id
    }

    fn version(&self, path: &RelPath, id: &str) -> Option<Version> {
        self.versions.borrow().get(path)?.iter().find(|(other, _)| other == id).map(|(_, version)| version.clone())
    }

    fn gives(&self, own: &OwnEdit<'_>) {
        for (path, versions) in self.versions.borrow_mut().iter_mut() {
            for (_, version) in versions {
                *version = own.on(path, version);
            }
        }
        for (path, version) in self.waiting.borrow_mut().iter_mut() {
            *version = own.on(path, version);
        }
    }

    fn cannot(&self, why: &str) {
        if !self.is_said.replace(true) {
            eprintln!("pinax: what changed since you last looked is not told: what you saw cannot be kept ({why})");
        }
    }
}

struct Held {
    version: Version,
    page: Option<Page>,
    lines: Vec<String>,
    keys: Vec<String>,
}

impl Held {
    fn current<'a>(&'a self, path: &'a RelPath) -> Current<'a> {
        let Held { version, page, lines, keys } = self;
        Current { path, bytes: &version.bytes, page: page.as_ref(), lines, keys }
    }
}

struct Now {
    listed: Vec<RelPath>,
    pages_listed: Vec<RelPath>,
    held: BTreeMap<RelPath, Held>,
    pages: Vec<(RelPath, Page)>,
    files: Files,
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
        let mut known: BTreeMap<String, String> = BTreeMap::new();
        let mut key = |line: &String| known.entry(line.clone()).or_insert_with(|| line_key(line, &files)).clone();
        let hold = |(path, bytes, page): (RelPath, Vec<u8>, Option<Page>)| {
            let lines = naming.of(&path);
            let keys: Vec<String> = lines.iter().map(&mut key).collect();
            let version = Version::new(bytes, keys.clone(), is_told_apart(page.as_ref()));
            (path, Held { version, page, lines, keys })
        };
        let held = read.into_iter().map(hold).collect();
        Now { listed, pages_listed, held, pages, files }
    }
}

struct Looked {
    now: Now,
    seen: Seen,
    texts: BTreeMap<RelPath, Vec<u8>>,
}

fn keeping<'a>(cx: &'a Context<'_>) -> Keeping<'a> {
    let is_encrypted = cx.crypt_state_without_hooks() != CryptState::Off;
    Keeping { versions: cx.git, index: cx.git, is_encrypted }
}

fn is_a_repository(cx: &Context<'_>) -> bool {
    cx.repo.checkout() != Checkout::NotARepository
}

impl Looked {
    fn at(cx: &Context<'_>, shown: &Shown, only: Option<&RelPath>) -> Option<Looked> {
        if !is_a_repository(cx) {
            return None;
        }
        let keeping = keeping(cx);
        let now = Now::of(cx);
        let looked = Looked::with(&keeping, cx.git, shown, now, only);
        looked.map_err(|why| shown.cannot(why.message())).ok()
    }

    fn with(
        keeping: &Keeping<'_>,
        history: &dyn Landings,
        shown: &Shown,
        now: Now,
        only: Option<&RelPath>,
    ) -> Result<Looked, Refusal> {
        let unread = |why: IndexError| Refusal::new(RefusalCode::BadValue, why.to_string());
        let mut seen = keeping.read().map_err(unread)?;
        if seen.is_first {
            keeping.first(now.held.iter().map(|(path, held)| (path.clone(), held.version.clone())).collect())?;
            seen = keeping.read().map_err(unread)?;
        }
        let waiting: Vec<Edit> = sees(shown.waiting.borrow().iter());
        if !waiting.is_empty() {
            keeping.keep(&|_| Ok(waiting.clone()))?;
            shown.waiting.borrow_mut().clear();
            seen = keeping.read().map_err(unread)?;
        }
        let is_new = |path: &RelPath| !seen.pages.contains_key(path);
        let is_asked = |path: &RelPath| only.is_none_or(|only| only == path);
        let new: Vec<&RelPath> = now.held.keys().filter(|path| is_new(path)).collect();
        let listed: BTreeSet<&RelPath> = now.listed.iter().collect();
        let gone: Vec<&RelPath> = seen.pages.keys().filter(|path| !listed.contains(path)).collect();
        let differs = |path: &&RelPath| {
            let held = now.held.get(*path).filter(|_| is_asked(path));
            held.is_some_and(|held| seen.pages[*path].text != digest(&held.version.bytes))
        };
        let mut wanted: Vec<&RelPath> = seen.pages.keys().filter(differs).collect();
        wanted.extend(&gone);
        let mut texts = seen.texts(&wanted, keeping.versions, keeping.is_encrypted).map_err(unread)?;
        let of_the_gone: Vec<_> =
            gone.iter().filter_map(|path| Some(((*path).clone(), texts.get(*path)?.clone()))).collect();
        let of_the_new: Vec<_> =
            new.iter().map(|path| ((*path).clone(), now.held[*path].version.bytes.clone())).collect();
        let Moves { pairs, left } = moved_since(history, &of_the_gone, &of_the_new, &|path| listed.contains(path));
        for (from, to) in &pairs {
            seen.follows(from, to);
            if let Some(text) = texts.remove(from) {
                texts.insert(to.clone(), text);
            }
        }
        if !(pairs.is_empty() && left.is_empty()) {
            let _ = keeping.keep(&|seen| {
                let still =
                    pairs.iter().filter(|(from, to)| seen.pages.contains_key(from) && !seen.pages.contains_key(to));
                let follows = still.map(|(from, to)| Edit::Moved { from: from.clone(), to: to.clone() });
                Ok(follows.chain(left.iter().cloned().map(Edit::Forgets)).collect())
            });
        }
        Ok(Looked { now, seen, texts })
    }

    fn apart(&self) -> Apart {
        let paths: BTreeSet<&RelPath> = self.seen.pages.keys().chain(&self.now.pages_listed).collect();
        Apart::of(paths.into_iter().map(|path| {
            let was = self.seen.pages.get(path).map(|kept| kept.is_apart);
            (path, was, self.now.held.get(path).and_then(|held| held.page.as_ref()))
        }))
    }

    fn compared(&self, path: &RelPath, held: &Held, apart: &Apart, today: Date) -> Compared {
        let before = self.seen.pages.get(path).map(|kept| {
            let is_same = self.seen.is_there(path) && kept.text == digest(&held.version.bytes);
            let text = if is_same { Some(&held.version.bytes) } else { self.texts.get(path) };
            Before { is_same, text: text.map(Vec::as_slice), lines: &kept.lines, is_apart: kept.is_apart }
        });
        Compared::of(&held.current(path), before, apart, &self.now.listed, &reads(&self.now.files, today))
    }

    fn all(&self, today: Date) -> Vec<(&RelPath, &Held, Told)> {
        let apart = self.apart();
        let told = |(path, held)| (path, held, self.compared(path, held, &apart, today).told);
        self.now.held.iter().map(told).filter(|(_, _, told)| told.is_news()).collect()
    }
}

fn reads(files: &Files, today: Date) -> Reads<'_> {
    Reads { files, parts: &parts, today }
}

fn sees<'a>(versions: impl Iterator<Item = (&'a RelPath, &'a Version)>) -> Vec<Edit> {
    versions.map(|(path, version)| Edit::Sees { path: path.clone(), version: version.clone() }).collect()
}

pub fn first_seen(cx: &Context<'_>, shown: &Shown) {
    read_unless_unlocking(
        cx,
        |_| (),
        |cx| {
            if shut_store(cx).is_none() {
                Looked::at(cx, shown, None);
            }
        },
    );
}

pub fn counted(cx: &Context<'_>, shown: &Shown) -> Option<ChangedEntry> {
    Some(ChangedEntry::of(Some(Looked::at(cx, shown, None)?.all(cx.clock.today()).len())))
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
    let looked = Looked::at(cx, shown, Some(path))?;
    let held = looked.now.held.get(path)?;
    let apart = looked.apart();
    let compared = looked.compared(path, held, &apart, cx.clock.today());
    let is_compared = compared.is_compared();
    let Compared { told, was } = compared;
    let fresh = match &told {
        Told::News { lines, .. } => lines.iter().cloned().collect(),
        _ => BTreeSet::new(),
    };
    Some(OnPage { version: shown.shows(path, &held.version), was, fresh, is_compared })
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
        let mut texts = cx.git.one_by_one().ok();
        let mut read = |change: Change| {
            let text = change.old.as_ref().zip(texts.as_mut()).and_then(|(id, texts)| texts.read(id, &change.path));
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
        let looked = Looked::at(cx, shown, None)?;
        let today = cx.clock.today();
        let Now { listed, held, pages, files, .. } = &looked.now;
        let news = looked.all(today);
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
        let lately = dates.into_iter().map(|(path, dated)| {
            let named = Named::of(node(&path), None, false, &index);
            (path, named, dated.date)
        });
        let lately = lately.collect();
        let rows = news.iter().zip(is_committed).map(|((path, held, told), is_committed)| {
            let kept = looked.seen.pages.get(*path);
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
                named: Named::of(node(path), was.as_ref(), kept.is_some_and(|kept: &Kept| kept.is_apart), &index),
                told,
                tells_lines: held.page.as_ref().is_some_and(has_history_told),
                when: landed.get(*path).filter(|_| is_committed).map_or(When::NotCommitted, |at| When::At(*at)),
                version: shown.shows(path, &held.version),
            }
        });
        let rows = rows.collect();
        *shown.gone.borrow_mut() = looked.seen.pages.keys().filter(|path| !held.contains_key(*path)).cloned().collect();
        Some(Screen::changed(ChangedWords::of(rows, lately, today)))
    })
}

pub fn sees_these(cx: &Context<'_>, shown: &Shown, asked: &SeenAsked) {
    let nothing = |_| ();
    read_unless_unlocking(cx, nothing, |cx| {
        if shut_store(cx).is_some() || !is_a_repository(cx) {
            return shown.forgets();
        }
        let version = |of: &VersionShown| {
            let path = RelPath::new(&of.path).ok()?;
            let version = shown.version(&path, &of.version)?;
            Some((path, version))
        };
        let versions: BTreeMap<RelPath, Version> = asked.pages.iter().filter_map(version).collect();
        let listed: BTreeSet<RelPath> = cx.universe.files().into_iter().collect();
        let gone = if asked.all { shown.gone.take() } else { BTreeSet::new() };
        let gone = gone.difference(&listed).cloned().map(Edit::Forgets);
        let edits: Vec<Edit> = sees(versions.iter()).into_iter().chain(gone).collect();
        if let Err(why) = keeping(cx).keep(&|_| Ok(edits.clone())) {
            shown.cannot(why.message());
            shown.waiting.borrow_mut().extend(versions);
        }
    });
}

pub struct Own<'a> {
    pub path: &'a RelPath,
    pub was: &'a str,
    pub now: &'a str,
    pub entry: Option<LogEdit<'a>>,
}

pub fn gives(
    cx: &Context<'_>,
    shown: &Shown,
    own: &Own<'_>,
    back: Option<&Given>,
    edit: &dyn Fn(&str) -> Option<String>,
) -> Option<Given> {
    if !is_a_repository(cx) {
        return None;
    }
    let files = Files::of(&cx.universe.files());
    let Own { path, was, now, entry } = *own;
    let line = entry.map(|entry| match entry {
        LogEdit::Adds(line) => (true, line),
        LogEdit::TakesBack(line) => (false, line),
    });
    let named = line.map(|(_, line)| ByPage::of_the_entry(line)).unwrap_or_default();
    let names = |path: &RelPath| !named.of(path).is_empty();
    let line = line.map(|(is_added, line)| LineEdit { is_added, key: line_key(line, &files), names: &names });
    let own = OwnEdit { path, was, now, edit, line };
    shown.gives(&own);
    keeping(cx).gives(&own, back).ok().flatten()
}

pub fn gives_an_entry(cx: &Context<'_>, shown: &Shown, page: &RelPath, entry: LogEdit<'_>) {
    let text = cx.files.read_text(page).unwrap_or_default();
    let own = Own { path: page, was: &text, now: &text, entry: Some(entry) };
    gives(cx, shown, &own, None, &|seen| Some(seen.to_owned()));
}

fn keeps(cx: &Context<'_>, shown: &Shown, edit: &Edit) {
    if is_a_repository(cx)
        && let Err(why) = keeping(cx).keep(&|_| Ok(vec![edit.clone()]))
    {
        shown.cannot(why.message());
    }
}

pub fn gives_a_page(cx: &Context<'_>, shown: &Shown, page: &RelPath, text: &str, entry: Option<&str>) {
    if let Some(entry) = entry {
        gives_an_entry(cx, shown, page, LogEdit::Adds(entry));
    }
    let files = Files::of(&cx.universe.files());
    let is_apart = is_told_apart(parse(text).as_ref());
    let version = Version::new(
        text.as_bytes().to_vec(),
        entry.map(|entry| line_key(entry, &files)).into_iter().collect(),
        is_apart,
    );
    keeps(cx, shown, &Edit::Sees { path: page.clone(), version });
}

pub fn takes_a_page_back(cx: &Context<'_>, shown: &Shown, page: &RelPath, entry: Option<&str>) {
    if let Some(entry) = entry {
        gives_an_entry(cx, shown, page, LogEdit::TakesBack(entry));
    }
    shown.versions.borrow_mut().remove(page);
    shown.waiting.borrow_mut().remove(page);
    keeps(cx, shown, &Edit::Forgets(page.clone()));
}
