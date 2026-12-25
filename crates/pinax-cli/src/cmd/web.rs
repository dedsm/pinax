use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::io::{ErrorKind, Write};

use pinax_activity::clock::Dating;
use pinax_capture::log::entries_for;
use pinax_config::registry::label;
use pinax_config::resolved::Resolved;
use pinax_config::validate::STORE_FILE;
use pinax_encryption::refusal::{CommandClass, refusal};
use pinax_encryption::state::UNLOCK_COMMAND;
use pinax_fs::store::{has_store, store_key};
use pinax_fs::watch::DiskChanges;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_links::graph::ancestors;
use pinax_links::lint::backlinks;
use pinax_links::resolved::Files;
use pinax_meetings::cycles::cycles;
use pinax_meetings::meet::title;
use pinax_meetings::sensitive::{Outward, outward, set};
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, stem};
use pinax_pages::ports::PageUniverse;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_promises::people::persons;
use pinax_views::change::no_work;
use pinax_views::day_text::{Around, PageWords};
use pinax_views::find::{self, FoundWords};
use pinax_views::head::{BRINGS_A_STORE, MAKES_A_STORE};
use pinax_views::page::{fields, heading, is_plain, named, unsaid};
use pinax_views::work::{self, ListName, SideWords, Work};
use pinax_web::change::Undos;
use pinax_web::changes::{News, Reading};
use pinax_web::door::Door;
use pinax_web::page::{Above, Beside, FieldShown, Laid, Linked, Logged, PageScreen, Plain, Templates, Titled, body};
use pinax_web::ports::StoreChanges;
use pinax_web::screen::{Screen, port_taken};
use pinax_web::session::{Agent, StoreSessions};
use pinax_web::sheet::Lines;
use pinax_web::site::{Site, UnlockEnds, kept_id};
use pinax_web_server::files::file;
use pinax_web_server::secrets::SystemSecrets;
use pinax_web_server::server::listen;

use super::change::{change, no_change_half_written};
use super::day::{Read, read};
use super::perf::config;
use super::settle::finish;
use super::sheet::{self, Named, sheet};
use super::state::{Ask, activity, briefed, budget};
use super::{Context, Ran, Stop};
use crate::args::WebArgs;
use crate::root::{PAGE_VAR, STORE_VAR};

pub fn run(args: &WebArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let listening = listen(args.port).map_err(|why| match args.port {
        Some(port) if why.kind() == ErrorKind::AddrInUse => Stop::Refused(port_taken(port)),
        Some(port) => Stop::Failed(format!("port {port} cannot be served at ({why})")),
        None => Stop::Failed(format!("no port can be served at ({why})")),
    })?;
    let door = Door::at(listening.port(), &SystemSecrets).map_err(Stop::Failed)?;
    writeln!(out, "{}", door.address())?;
    out.flush()?;
    let mut changes = DiskChanges::new(cx.store);
    let followed = has_store(cx.store).then(|| changes.follow(listening.told_of_changes()));
    if let Some(Err(why)) = &followed {
        eprintln!("pinax: the store cannot be watched ({why}): a change shows when the page is loaded again");
    }
    let sessions = StoreSessions { store: store_text(cx), sessions: cx.sessions.clone() };
    let mut site = Site {
        door,
        file: &file,
        unlocking: &|| unlocking(cx),
        day: &|| day(cx),
        page: &|path| page(cx, path),
        side: &|| side(cx),
        list: &|name| list(cx, name),
        find: &|words| find(cx, words),
        titles: &|pages| titles(cx, pages),
        evidence: &|of| evidence(cx, of),
        read: &|| reading(cx),
        news: if matches!(followed, Some(Ok(()))) { News::from(reading(cx)) } else { News::of_none_followed() },
        change: &|path, chosen| change(cx, path, chosen),
        gone: &no_work,
        finish: &|uuid| finish(cx, uuid),
        undos: Undos::default(),
        secrets: &SystemSecrets,
        sessions,
        agent: &|page| agent(cx, page),
    };
    let why = listening.serve(&mut site, interrupted);
    Err(Stop::Failed(format!("serving stopped ({why})")))
}

fn interrupted() -> ! {
    let _whole = no_change_half_written();
    std::process::exit(0)
}

fn reading(cx: &Context<'_>) -> Reading {
    let listed = cx.git.remembering_nothing().files();
    let pages: BTreeSet<RelPath> = discover::pages(&listed).into_iter().collect();
    let shown: BTreeSet<RelPath> = discover::markdown(&listed).cloned().chain([STORE_FILE]).collect();
    let mut read = Reading::default();
    for path in listed {
        let bytes = if shown.contains(&path) { cx.files.read_raw(&path).ok() } else { None };
        match bytes {
            Some(bytes) if pages.contains(&path) => read.page(path, &bytes),
            bytes => read.file(path, bytes.as_deref()),
        }
    }
    read
}

fn store_text(cx: &Context<'_>) -> String {
    store_key(cx.store).to_string_lossy().into_owned()
}

fn agent(cx: &Context<'_>, page: &str) -> Option<Result<Agent, String>> {
    let repo = cx.git.remembering_nothing();
    discover::markdown(&repo.files()).find(|path| path.as_str() == page)?;
    Some(cx.config().map_err(|why| why.to_string()).and_then(|config| configured(cx, page, &config)))
}

fn configured(cx: &Context<'_>, page: &str, config: &Resolved) -> Result<Agent, String> {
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
        environment: [(STORE_VAR, store_text(cx)), (PAGE_VAR, page.to_owned())]
            .map(|(name, value)| (name.to_owned(), value))
            .into(),
    })
}

fn words(read: &Read) -> PageWords {
    let Read { doc, tokens, pages, listed, tasks, today, meetings_on, resolved, unpicked, .. } = read;
    let cycles = cycles(pages, &RefIndex::of(pages), resolved, *today);
    let people: BTreeMap<String, String> = persons(pages)
        .into_iter()
        .map(|(slug, (path, page))| (slug.to_owned(), title(path, page).to_owned()))
        .collect();
    let around =
        Around { today: *today, listed, tasks, cycles: &cycles, meetings: *meetings_on, people: &people, unpicked };
    PageWords::of(doc, tokens, around)
}

fn unlocking(cx: &Context<'_>) -> Option<UnlockEnds> {
    let repo = cx.git.remembering_nothing();
    let another =
        Context { universe: &repo, repo: &repo, revisions: &repo, git: &repo, ..*cx }.unlock().in_progress()?;
    another.say(&mut std::io::stderr());
    Some(Box::new(move || another.wait().err().map(|_| Screen::still_unlocking())))
}

pub(super) fn read_unless_unlocking<T>(
    cx: &Context<'_>,
    shut: impl Fn(Screen) -> T,
    read: impl FnOnce(&Context<'_>) -> T,
) -> T {
    let repo = cx.git.remembering_nothing();
    let cx = &Context { universe: &repo, repo: &repo, revisions: &repo, git: &repo, ..*cx };
    if cx.unlock().in_progress().is_some() {
        return shut(Screen::unlocking());
    }
    repo.forget();
    read(cx)
}

fn day(cx: &Context<'_>) -> Screen {
    read_unless_unlocking(
        cx,
        |shut| shut,
        |cx| {
            let read = read(cx, false);
            if read.doc.store.is_none() {
                return Screen::absent(&store_text(cx), MAKES_A_STORE, BRINGS_A_STORE);
            }
            match locked(cx) {
                Some(shut) => shut,
                None if read.locked => day(cx),
                None => Screen::day(words(&read)),
            }
        },
    )
}

fn locked(cx: &Context<'_>) -> Option<Screen> {
    let state = cx.crypt_state();
    refusal(CommandClass::PageReader, &state)?;
    let remedy = state.remedy()?;
    let typed = remedy.typed();
    let told = !typed.is_empty();
    Some(if told { Screen::locked(&typed) } else { Screen::untold(&state.detail(), &remedy.to_string()) })
}

pub(super) fn shut_store(cx: &Context<'_>) -> Option<Screen> {
    if has_store(cx.store) { locked(cx) } else { Some(Screen::absent(&store_text(cx), MAKES_A_STORE, BRINGS_A_STORE)) }
}

fn side(cx: &Context<'_>) -> SideWords {
    read_unless_unlocking(
        cx,
        |_| SideWords::shut(),
        |cx| {
            if shut_store(cx).is_some() {
                return SideWords::shut();
            }
            let pages = store_pages(&cx.universe.files(), cx.files);
            let today = cx.clock.today();
            work::side(&pages, &cycles(&pages, &RefIndex::of(&pages), &config(cx), today), today, &kept_id)
        },
    )
}

fn list(cx: &Context<'_>, name: ListName) -> Screen {
    read_unless_unlocking(
        cx,
        |shut| shut,
        |cx| {
            if let Some(shut) = shut_store(cx) {
                return shut;
            }
            let read = briefed(cx, Ask { no_dstask: true, ..Ask::default() });
            if read.locked {
                return list(cx, name);
            }
            let quiet = read.briefing.rollup.quiet.iter().cloned().collect();
            let (today, pages) = (cx.clock.today(), &read.pages);
            let cycles = cycles(pages, &RefIndex::of(pages), &read.resolved, today);
            Screen::list(Work::new(&read.listed, today, &quiet).list(name, &cycles))
        },
    )
}

fn find(cx: &Context<'_>, words: &str) -> FoundWords {
    read_unless_unlocking(
        cx,
        |_| FoundWords::shut(),
        |cx| {
            if shut_store(cx).is_some() {
                return FoundWords::shut();
            }
            let pages = store_pages(&cx.universe.files(), cx.files);
            if !find::is_blank(words) {
                return find::find(&pages, words);
            }
            let dating: Vec<Dating<'_>> = pages.iter().map(|(path, page)| (path, Some(page))).collect();
            let config = cx.config().unwrap_or_else(|_| Resolved::defaults());
            let dates = activity(cx, budget(&config), &dating).dates;
            find::lately(&pages, &dates.into_iter().map(|(path, dated)| (path, dated.date)).collect())
        },
    )
}

fn unread(asked: &BTreeSet<String>) -> BTreeMap<String, String> {
    let named = asked.iter().filter_map(|asked| match outward(&RelPath::new(asked).ok()?, &BTreeMap::new()) {
        Outward::Neutral(id) => Some((asked.clone(), id.to_owned())),
        Outward::Title | Outward::Nameless => None,
    });
    named.collect()
}

fn titles(cx: &Context<'_>, asked: &BTreeSet<String>) -> BTreeMap<String, String> {
    let read = |cx: &Context<'_>| {
        if shut_store(cx).is_some() {
            return BTreeMap::new();
        }
        let listed = cx.universe.files();
        let there = discover::markdown(&listed).filter(|path| asked.contains(path.as_str()));
        let titled = there.filter_map(|path| {
            let held = parse(&cx.files.read_text(path).ok()?);
            let title = held.as_ref().map_or_else(|| stem(path.as_str()), |page| named(path, page));
            Some((path.as_str().to_owned(), title.to_owned()))
        });
        titled.collect()
    };
    let mut titles = unread(asked);
    titles.extend(read_unless_unlocking(cx, |_| BTreeMap::new(), read));
    titles
}

fn evidence(cx: &Context<'_>, of: &str) -> Option<Lines> {
    read_unless_unlocking(
        cx,
        |_| None,
        |cx| shut_store(cx).is_none().then(|| sheet::evidence(cx, of, &cx.universe.files())).flatten(),
    )
}

fn page(cx: &Context<'_>, named: &str) -> Option<Screen> {
    read_unless_unlocking(cx, Some, |cx| {
        if let Some(shut) = shut_store(cx) {
            return Some(shut);
        }
        let listed = cx.universe.files();
        let path = discover::markdown(&listed).find(|path| path.as_str() == named)?;
        match cx.files.read_text(path) {
            Ok(text) => {
                shown(cx, path, &text, &listed).map_or_else(|| page(cx, named), |shown| Some(Screen::page(shown)))
            }
            Err(ReadError::Missing) => None,
            Err(ReadError::Locked) => Some(Screen::page_locked(&[UNLOCK_COMMAND])),
            Err(ReadError::NotText) => Some(Screen::not_text(path.as_str())),
            Err(why) => Some(Screen::unreadable(path.as_str(), &why.to_string())),
        }
    })
}

fn shown(cx: &Context<'_>, path: &RelPath, text: &str, listed: &[RelPath]) -> Option<PageScreen> {
    let held = parse(text);
    let title = titled(path, held.as_ref()).title;
    let pages = store_pages(listed, cx.files);
    let sensitive = set(&pages);
    let tab = match outward(path, &sensitive) {
        Outward::Title => Some(title.clone()),
        Outward::Neutral(id) => Some(id.to_owned()),
        Outward::Nameless => None,
    };
    let is_page = discover::pages(listed).contains(path);
    let index = RefIndex::of(&pages);
    let node = pages.iter().find(|(at, _)| at == path);
    let list = node.and_then(|node| ListName::of(node, &index));
    let laid = match &held {
        Some(page) if is_page && is_plain(page, &index) => Laid::Plain(plain(cx, path, page, &title, listed, &pages)),
        _ => {
            let body = held.as_ref().map_or(text, Page::body);
            let page = held.as_ref().filter(|_| is_page);
            Laid::Sheet(Box::new(sheet(cx, &Named { path, page, is_page, title: &title, body }, listed)?))
        }
    };
    let title = node.map_or(title, |node| heading(node, &index));
    Some(PageScreen { tab, list, title, retitled: None, laid })
}

fn plain(
    cx: &Context<'_>,
    path: &RelPath,
    page: &Page,
    title: &str,
    listed: &[RelPath],
    pages: &[(RelPath, Page)],
) -> Plain {
    let files = Files::of(listed);
    let held = fields(page, &cx.extra_fields()).into_iter();
    let unsaid = unsaid(page, pages, &RefIndex::of(pages));
    Plain {
        fields: held.map(|field| FieldShown::new(field.name, &field.values, &files)).collect(),
        body: body(page.body(), title, &files, &Templates::default()),
        beside: Beside {
            linked: backlinks(path, listed, cx.files)
                .into_iter()
                .map(|from| Linked {
                    from: titled(&from.path, from.page.as_ref()),
                    fields: from.fields,
                    lines: from.lines,
                    mark: None,
                })
                .collect(),
            above: above(path, pages).into_iter().map(|page| Above { page, mark: None }).collect(),
            log: entries_for(path, listed, cx.files).iter().map(|line| Logged::new(line, &files)).collect(),
        }
        .without(&unsaid, &files),
    }
}

pub(super) fn titled(path: &RelPath, page: Option<&Page>) -> Titled {
    Titled::new(path, page.map_or_else(|| stem(path.as_str()), |page| title(path, page)))
}

fn above(path: &RelPath, pages: &[(RelPath, Page)]) -> Vec<Titled> {
    let Some(page) = pages.iter().find(|(at, _)| at == path) else { return Vec::new() };
    ancestors(page, &RefIndex::of(pages)).into_iter().map(|(at, page)| titled(at, Some(page))).collect()
}
