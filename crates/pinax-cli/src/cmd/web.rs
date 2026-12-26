use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::io::{ErrorKind, Write};

use pinax_activity::clock::Dating;
use pinax_activity::ports::{History, Repository};
use pinax_attention::health::{now_on, now_on_task};
use pinax_capture::log::entries_for;
use pinax_commits::ports::SeenNote;
use pinax_commits::seen::digest;
use pinax_config::registry::label;
use pinax_config::resolved::Resolved;
use pinax_config::validate::STORE_FILE;
use pinax_encryption::refusal::{CommandClass, refusal};
use pinax_encryption::state::UNLOCK_COMMAND;
use pinax_fs::store::{has_store, store_key};
use pinax_fs::watch::DiskChanges;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::{RelPath, RelPathError};
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter, WriteError};
use pinax_links::graph::ancestors;
use pinax_links::lint::backlinks;
use pinax_links::resolved::Files;
use pinax_meetings::cycles::{Cycle, cycles};
use pinax_meetings::meet::{self, title};
use pinax_meetings::sensitive::{Outward, outward, set};
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, stem};
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_tasks::people::persons;
use pinax_tasks::task::{TASKS_BRANCH, reference};
use pinax_views::day_text::{Around, PageWords};
use pinax_views::find::{self, Among, FoundWords};
use pinax_views::head::{BRINGS_A_STORE, MAKES_A_STORE};
use pinax_views::inbox::takes_notes;
use pinax_views::page::{fields, heading, is_plain, named, named_in_words, unsaid};
use pinax_views::privacy::{NamesKept, Veil};
use pinax_views::work::{self, ListName, SideWords, Work};
use pinax_web::change::Undos;
use pinax_web::changes::{News, Reading, Wrote};
use pinax_web::door::Door;
use pinax_web::page::{Above, Beside, FieldShown, Laid, Linked, Logged, PageScreen, Plain, Templates, Titled, body};
use pinax_web::ports::StoreChanges;
use pinax_web::privacy::{AloneShown, Curtain, Sight};
use pinax_web::screen::{Drawn, Screen, port_taken};
use pinax_web::session::{Agent, On, Titles};
use pinax_web::sheet::Lines;
use pinax_web::site::{Site, UnlockEnds, kept_id};
use pinax_web_server::files;
use pinax_web_server::secrets::SystemSecrets;
use pinax_web_server::server::listen;

use super::change::{change, no_change_half_written};
use super::change_task::change_task;
use super::changed::{Shown, changed, counted, first_seen, on_page, sees_these, uncounted};
use super::day::{Read, read};
use super::inbox::{capture, file, inbox, waiting};
use super::meeting::meeting;
use super::perf::config;
use super::sheet::{self, Named, sheet};
use super::state::{Ask, activity, briefed, budget};
use super::tasks_shown::{self, known};
use super::{Context, Ran, Stop};
use crate::args::WebArgs;
use crate::root::{PAGE_VAR, STORE_VAR, TASK_VAR};

pub fn run(args: &WebArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let listening = listen(args.port).map_err(|why| match args.port {
        Some(port) if why.kind() == ErrorKind::AddrInUse => Stop::Refused(port_taken(port)),
        Some(port) => Stop::Failed(format!("port {port} cannot be served at ({why})")),
        None => Stop::Failed(format!("no port can be served at ({why})")),
    })?;
    let door = Door::at(listening.port(), &SystemSecrets).map_err(Stop::Failed)?;
    let eyes = Shown::default();
    first_seen(cx, &eyes);
    writeln!(out, "{}", door.address())?;
    out.flush()?;
    let mut changes = DiskChanges::new(cx.store);
    let followed = has_store(cx.store).then(|| changes.follow(listening.told_of_changes()));
    if let Some(Err(why)) = &followed {
        eprintln!("pinax: the store cannot be watched ({why}): a change shows when the page is loaded again");
    }
    let noting = Noting { files: cx.files, writer: cx.writer, wrote: RefCell::default() };
    let cx = &Context { writer: &noting, ..*cx };
    let sessions = cx.store_sessions();
    let tidied = sessions.clone();
    std::thread::spawn(move || tidied.tidy());
    let names = NamesKept::default();
    let mut site = Site {
        curtain: Curtain::default(),
        turned: listening.told_of_changes(),
        is_meeting: &|path| {
            let is_one =
                |cx: &Context<'_>| shut_store(cx).is_none() && veiled(cx, &names, |veil| veil.is_a_meeting(path));
            read_unless_unlocking(cx, |_| false, is_one)
        },
        is_shown: &|path| {
            let is_told = |veil: &Veil<'_>| RelPath::new(path).is_ok_and(|path| veil.shows(&path));
            read_unless_unlocking(cx, |_| false, |cx| shut_store(cx).is_none() && veiled(cx, &names, is_told))
        },
        shown_of: &|mut pages| {
            veiled(cx, &names, |veil| {
                pages.retain(|page| RelPath::new(&page.path).is_ok_and(|path| veil.shows(&path)));
                pages
            })
        },
        in_words: &|sight, said| {
            behind(cx, &names, sight, |veil| veil.map_or(said.to_owned(), |veil| veil.reworded(said)))
        },
        alone: &|path, shows| {
            let drawn = seen(cx, &names, Sight::Alone(path), |cx| {
                let is_one = read_unless_unlocking(
                    cx,
                    |_| true,
                    |cx| {
                        let is_shown = |veil: &Veil<'_>| RelPath::new(path).is_ok_and(|path| veil.shows(&path));
                        shut_store(cx).is_some() || cx.veil.is_some_and(is_shown)
                    },
                );
                is_one.then(|| page(cx, &eyes, path)).flatten()
            });
            AloneShown::of(drawn?, shows)
        },
        door,
        file: &files::file,
        unlocking: &|| unlocking(cx),
        day: &|sight| seen(cx, &names, sight, day),
        page: &|sight, path| seen(cx, &names, sight, |cx| page(cx, &eyes, path)),
        side: &|sight| seen(cx, &names, sight, |cx| side(cx, &eyes)),
        list: &|sight, name| seen(cx, &names, sight, |cx| list(cx, name)),
        changed: &|sight| seen(cx, &names, sight, |cx| changed(cx, &eyes)),
        sees: &|sight, asked| seen(cx, &names, sight, |cx| sees_these(cx, &eyes, asked)),
        inbox: &|| inbox(cx),
        find: &|sight, words, among| seen(cx, &names, sight, |cx| find(cx, words, among)),
        titles: &|pages| titles(cx, pages),
        evidence: &|of| evidence(cx, of),
        read: &|| {
            cx.git.as_it_stands(&cx.universe.files());
            if shut_store(cx).is_some() {
                eyes.forgets();
            }
            reading(cx)
        },
        news: if matches!(followed, Some(Ok(()))) { News::from(reading(cx)) } else { News::of_none_followed() },
        is_shut: &|| read_unless_unlocking(cx, |_| true, |cx| shut_store(cx).is_some()),
        wrote: &|| {
            let mut wrote = noting.wrote.take();
            if let (Some(moved), Ok(branch)) = (cx.tasks.moved(), tasks_branch()) {
                wrote.puts(&branch, moved.was.as_deref().map(str::as_bytes), Some(moved.now.as_bytes()));
            }
            wrote
        },
        change: &|sight, path, chosen| behind(cx, &names, sight, |veil| change(cx, &eyes, veil, path, chosen)),
        capture: &|sight, asked| behind(cx, &names, sight, |veil| capture(cx, &eyes, veil, asked)),
        file_note: &|asked| file(cx, &eyes, asked),
        task: &|uuid| tasks_shown::task(cx, uuid),
        change_task: &|asked| change_task(cx, asked),
        meeting: &|sight, path, asked| behind(cx, &names, sight, |veil| meeting(cx, &eyes, veil, path, asked)),
        undos: Undos::default(),
        secrets: &SystemSecrets,
        sessions,
        agent: &|on| agent(cx, on),
        now_on: &|on| match on {
            On::Day => None,
            On::Page(page) => there(cx, page).then(|| now_on(page)).flatten(),
            On::Task(id) => known(cx, id).map(|_| now_on_task(id)),
        },
    };
    let why = listening.serve(&mut site, interrupted);
    Err(Stop::Failed(format!("serving stopped ({why})")))
}

fn behind<T>(cx: &Context<'_>, names: &NamesKept, sight: Sight<'_>, look: impl FnOnce(Option<&Veil<'_>>) -> T) -> T {
    let alone = match sight {
        Sight::Whole => return look(None),
        Sight::Shared => None,
        Sight::Alone(path) => Some(path),
    };
    look(Some(&Veil::over(cx.files, cx.universe, alone, names)))
}

fn veiled<T>(cx: &Context<'_>, names: &NamesKept, look: impl FnOnce(&Veil<'_>) -> T) -> T {
    look(&Veil::over(cx.files, cx.universe, None, names))
}

fn seen<T>(cx: &Context<'_>, names: &NamesKept, sight: Sight<'_>, look: impl FnOnce(&Context<'_>) -> T) -> T {
    behind(cx, names, sight, |veil| match veil {
        Some(veil) => look(&Context { files: veil, universe: veil, veil: Some(veil), ..*cx }),
        None => look(cx),
    })
}

struct Noting<'a> {
    files: &'a dyn StoreFiles,
    writer: &'a dyn StoreWriter,
    wrote: RefCell<Wrote>,
}

impl Noting<'_> {
    fn notes(
        &self,
        path: &RelPath,
        now: Option<&[u8]>,
        write: impl FnOnce() -> Result<(), WriteError>,
    ) -> Result<(), WriteError> {
        let was = self.files.read_raw(path).ok();
        write()?;
        self.wrote.borrow_mut().puts(path, was.as_deref(), now);
        Ok(())
    }
}

impl StoreWriter for Noting<'_> {
    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        self.notes(path, Some(bytes), || self.writer.write(path, bytes))
    }

    fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
        self.notes(path, None, || self.writer.remove(path))
    }

    fn remove_empty_dir(&self, path: &RelPath) -> Result<(), WriteError> {
        self.writer.remove_empty_dir(path)
    }

    fn replace(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        self.notes(path, Some(bytes), || self.writer.replace(path, bytes))
    }
}

fn interrupted() -> ! {
    let _whole = no_change_half_written();
    std::process::exit(0)
}

fn tasks_branch() -> Result<RelPath, RelPathError> {
    RelPath::new(&format!(".git/{TASKS_BRANCH}"))
}

fn reading(cx: &Context<'_>) -> Reading {
    let listed = cx.universe.files();
    cx.git.as_it_stands(&listed);
    let pages: BTreeSet<RelPath> = discover::pages(&listed).into_iter().collect();
    let shown: BTreeSet<RelPath> = discover::markdown(&listed).cloned().chain([STORE_FILE]).collect();
    let commit = match cx.git.repository(None) {
        Ok(Repository::Ready { head }) => Some(head),
        _ => None,
    };
    let mut read = Reading::of(cx.git.read().ok().flatten().map(|note| digest(&note)), commit);
    for path in listed {
        let bytes = if shown.contains(&path) { cx.files.read_raw(&path).ok() } else { None };
        match bytes {
            Some(bytes) if pages.contains(&path) => read.page(path, &bytes),
            bytes => read.file(path, bytes.as_deref()),
        }
    }
    if let Ok(branch) = tasks_branch() {
        read.file(branch, cx.tasks.tip().as_deref().map(str::as_bytes));
    }
    read
}

fn store_text(cx: &Context<'_>) -> String {
    store_key(cx.store).to_string_lossy().into_owned()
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

fn cycles_told<'c>(cx: &Context<'_>, pages: &'c [(RelPath, Page)], config: &Resolved, today: Date) -> Vec<Cycle<'c>> {
    if cx.veil.is_some() { Vec::new() } else { cycles(pages, &RefIndex::of(pages), config, today) }
}

fn words(cx: &Context<'_>, read: &Read) -> PageWords {
    let Read { doc, tokens, pages, listed, tasks, today, meetings_on, resolved, unpicked, .. } = read;
    let cycles = cycles_told(cx, pages, resolved, *today);
    let held_to_a_step = &cx.veil.map(Veil::steps_that_stay).unwrap_or_default();
    let people: BTreeMap<String, String> = persons(pages)
        .into_iter()
        .map(|(slug, (path, page))| (slug.to_owned(), title(path, page).to_owned()))
        .collect();
    let around = Around {
        today: *today,
        listed,
        tasks,
        cycles: &cycles,
        meetings: *meetings_on,
        people: &people,
        unpicked,
        held_to_a_step,
    };
    PageWords::of(doc, tokens, around)
}

fn unlocking(cx: &Context<'_>) -> Option<UnlockEnds> {
    let repo = cx.git.remembering_nothing();
    let another = Context { repo: &repo, revisions: &repo, git: &repo, ..*cx }.unlock().in_progress()?;
    another.say(&mut std::io::stderr());
    Some(Box::new(move || another.wait().err().map(|_| Screen::still_unlocking())))
}

pub(super) fn read_unless_unlocking<T>(
    cx: &Context<'_>,
    shut: impl Fn(Screen) -> T,
    read: impl FnOnce(&Context<'_>) -> T,
) -> T {
    if cx.unlock().in_progress().is_some() {
        return shut(Screen::unlocking());
    }
    cx.git.as_it_stands(&cx.whole().universe.files());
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
                None => Screen::day(words(cx, &read)),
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

fn side(cx: &Context<'_>, eyes: &Shown) -> SideWords {
    let told = |side: SideWords| if cx.veil.is_some() { side.while_shared() } else { side };
    let shut = || told(SideWords { changed: uncounted(cx, eyes), ..SideWords::shut() });
    read_unless_unlocking(
        cx,
        |_| shut(),
        |cx| {
            if shut_store(cx).is_some() {
                return shut();
            }
            let pages = store_pages(&cx.universe.files(), cx.files);
            let today = cx.clock.today();
            let config = config(cx);
            let cycles = cycles_told(cx, &pages, &config, today);
            let changed = counted(cx, eyes);
            if cx.veil.is_some() {
                return told(SideWords { changed, ..work::side(&pages, &cycles, None, today, &kept_id) });
            }
            let inbox = Some(waiting(cx));
            let tasks = tasks_shown::count(cx, &config);
            SideWords { changed, inbox, ..work::side(&pages, &cycles, tasks, today, &kept_id) }
        },
    )
}

fn list(cx: &Context<'_>, name: ListName) -> Screen {
    if name == ListName::Tasks {
        return tasks_shown::tasks(cx);
    }
    read_unless_unlocking(
        cx,
        |shut| shut,
        |cx| {
            if let Some(shut) = shut_store(cx) {
                return shut;
            }
            let read = briefed(cx, Ask { no_tasks: true, no_remote: true, ..Ask::default() });
            if read.locked {
                return list(cx, name);
            }
            let quiet = read.briefing.rollup.quiet.iter().cloned().collect();
            let (today, pages) = (cx.clock.today(), &read.pages);
            let cycles = cycles_told(cx, pages, &read.resolved, today);
            let held_to_a_step = cx.veil.map(Veil::steps_that_stay).unwrap_or_default();
            Work::new(&read.listed, today, &quiet)
                .holding_to_a_step(&held_to_a_step)
                .list(name, &cycles)
                .map_or_else(|| tasks_shown::tasks(cx), Screen::list)
        },
    )
}

fn find(cx: &Context<'_>, words: &str, among: Among) -> FoundWords {
    read_unless_unlocking(
        cx,
        |_| FoundWords::shut(),
        |cx| {
            if shut_store(cx).is_some() {
                return FoundWords::shut();
            }
            let pages = store_pages(&cx.universe.files(), cx.files);
            if !find::is_blank(words) || among.is_listed_whole() {
                return find::find(&pages, words, among, cx.clock.today());
            }
            let dating: Vec<Dating<'_>> = pages.iter().map(|(path, page)| (path, Some(page))).collect();
            let config = cx.config().unwrap_or_else(|_| Resolved::defaults());
            let dates = activity(cx, budget(&config), &dating).dates;
            let dates = dates.into_iter().map(|(path, dated)| (path, dated.date)).collect();
            find::lately(&pages, &dates, cx.clock.today())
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
            Some((path.as_str().to_owned(), title.to_owned()))
        });
        titled.collect()
    };
    let read: BTreeMap<String, String> = read_unless_unlocking(cx, |_| BTreeMap::new(), read);
    let missed = asked.iter().filter(|page| !read.contains_key(*page)).cloned().collect();
    let mut titles = unread(&missed);
    titles.extend(read);
    Titles { titles, unread: missed }
}

fn evidence(cx: &Context<'_>, of: &str) -> Option<Lines> {
    read_unless_unlocking(
        cx,
        |_| None,
        |cx| shut_store(cx).is_none().then(|| sheet::evidence(cx, of, &cx.universe.files())).flatten(),
    )
}

fn page(cx: &Context<'_>, eyes: &Shown, named: &str) -> Option<Drawn> {
    let shut = |shut: Screen| Some(Drawn::from(shut));
    read_unless_unlocking(cx, shut, |cx| {
        if let Some(screen) = shut_store(cx) {
            return shut(screen);
        }
        let listed = cx.universe.files();
        let path = discover::markdown(&listed).find(|path| path.as_str() == named)?;
        match cx.files.read_text(path) {
            Ok(text) => shown(cx, eyes, path, &text, &listed).map_or_else(|| page(cx, eyes, named), Some),
            Err(ReadError::Missing) => None,
            Err(ReadError::Locked) => shut(Screen::page_locked(&[UNLOCK_COMMAND])),
            Err(ReadError::NotText) => shut(Screen::not_text(path.as_str())),
            Err(why) => shut(Screen::unreadable(path.as_str(), &why.to_string())),
        }
    })
}

fn shown(cx: &Context<'_>, eyes: &Shown, path: &RelPath, text: &str, listed: &[RelPath]) -> Option<Drawn> {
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
    let on_page = if is_page { on_page(cx, eyes, path) } else { None };
    let was = on_page.as_ref().and_then(|on_page| on_page.was.as_ref());
    let (laid, laid_then) = match &held {
        Some(page) if is_page && node.is_some_and(|node| is_plain(node, &index)) => {
            let now = plain(cx, path, page, &title, listed, &pages);
            let then = on_page.as_ref().zip(was).map(|(on_page, was)| {
                let mut then = plain(cx, path, &was.page, meet::title(path, &was.page), listed, &pages);
                then.beside = now.beside.clone();
                then.beside.log =
                    logged(&entries_for(path, listed, cx.files), |line| !on_page.fresh.contains(line), listed);
                Laid::Plain(then)
            });
            (Laid::Plain(now), then)
        }
        _ => {
            let body = held.as_ref().map_or(text, Page::body);
            let page = held.as_ref().filter(|_| is_page);
            let of = Named { path, page, is_page, title: &title, body };
            let sheet::Drawn { now, seen } = sheet(cx, &of, listed, on_page.as_ref())?;
            (Laid::Sheet(Box::new(now)), seen.map(|then| Laid::Sheet(Box::new(then))))
        }
    };
    let headed = |page: &Page| heading(&(path.clone(), page.clone()), &index);
    let version = on_page.as_ref().map(|on_page| on_page.version.clone());
    let now = PageScreen {
        picked: match node {
            Some(node) if takes_notes(&node.1) => named_in_words(node, &index, cx.clock.today()),
            Some((_, page)) => headed(page),
            None => title.clone(),
        },
        tab,
        list,
        title: node.map_or(title, |(_, page)| headed(page)),
        retitled: None,
        is_page,
        takes_notes: is_page && node.is_some_and(|(_, page)| takes_notes(page)),
        version,
        laid,
    };
    let seen = laid_then.zip(was).map(|(laid, was)| PageScreen { title: headed(&was.page), laid, ..now.clone() });
    let is_compared = on_page.is_none_or(|on_page| on_page.is_compared);
    Some(Drawn { now: Screen::page(now), seen, is_compared })
}

fn logged(entries: &[String], is_told: impl Fn(&String) -> bool, listed: &[RelPath]) -> Vec<Logged> {
    let files = Files::of(listed);
    entries.iter().filter(|line| is_told(line)).map(|line| Logged::new(line, &files)).collect()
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
            log: logged(&entries_for(path, listed, cx.files), |_| true, listed),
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
