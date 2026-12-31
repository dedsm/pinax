mod changed;
mod computer;
mod day;
mod find;
mod inbox;
mod lists;
mod meetings;
mod newest;
mod page;
mod reports;
mod reviews;
mod sessions;
mod shared;
mod start;
mod tasks;
mod updating;
mod work;

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{BufRead as _, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use pinax_activity::ports::{History, Repository};
use pinax_capture::report::REPORTS;
use pinax_commits::ports::SeenNote;
use pinax_commits::seen::digest;
use pinax_config::validate::STORE_FILE;
use pinax_fs::store::has_store;
use pinax_fs::watch::DiskChanges;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{StoreFiles, StoreWriter, WriteError};
use pinax_lifecycle::version::Build;
use pinax_pages::discover;
use pinax_tasks::ports::TASKS;
use pinax_views::privacy::{NamesKept, Veil};
use pinax_web::app::{Features, Site};
use pinax_web::privacy::Asks;
use pinax_web::shared::answer::{App, Reply, Request};
use pinax_web::shared::changes::{News, Reading, Wrote};
use pinax_web::shared::closed::Shut;
use pinax_web::shared::curtain::Curtain;
use pinax_web::shared::door::{Door, port_taken};
use pinax_web::shared::ports::{StoreChanges, Tell};
use pinax_web::shared::run::{Run, UnlockEnds};
use pinax_web::shared::saving::Undos;
use pinax_web_server::files;
use pinax_web_server::secrets::SystemSecrets;
use pinax_web_server::server::{Serving, listen};

use self::changed::first_seen;
use self::computer::tells_by;
use self::newest::Daily;
use self::shared::eyes::Shown;
use self::shared::writing::no_change_half_written;
use self::shared::{Served, bringing, is_shut, read_unless_unlocking};
use self::start::{Came, NewStore};
pub use self::tasks::known;
use self::updating::{as_it_was_started, updating};
use super::{Context, Ran, Stop};

#[derive(Debug, clap::Args)]
pub struct WebArgs {
    /// The port to serve at, from 1 to 65535 (default: a free one each run). On a computer other people use too, keep
    /// the default: one of them can serve a fixed port first and leave a page in your browser that takes the next
    /// run's key.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
    pub port: Option<u16>,
    #[arg(long, hide = true, requires = "port")]
    pub goes_on: bool,
    #[arg(long, hide = true)]
    pub hidden: bool,
}

// D-108
const LETS_THE_ANSWERS_OUT: Duration = Duration::from_secs(5);

fn key_told() -> Result<String, Stop> {
    let mut told = String::new();
    std::io::stdin().lock().read_line(&mut told)?;
    Ok(told.trim().to_owned())
}

pub fn run(args: &WebArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let listening = listen(args.port).map_err(|why| match args.port {
        Some(port) if why.kind() == ErrorKind::AddrInUse => Stop::Refused(port_taken(port)),
        Some(port) => Stop::Failed(format!("port {port} cannot be served at ({why})")),
        None => Stop::Failed(format!("no port can be served at ({why})")),
    })?;
    let port = listening.port();
    let door = if args.goes_on {
        Door::that_goes_on(port, &key_told()?, &SystemSecrets)
            .map_err(|why| Stop::Refused(Refusal::new(RefusalCode::BadValue, format!("--goes-on: {why}"))))?
    } else {
        Door::at(port, &SystemSecrets).map_err(Stop::Failed)?
    };
    let eyes = seen_first(cx);
    updating::begins(cx);
    let curtain = Curtain::that_is(args.hidden);
    if args.goes_on {
        let version = Build::running().version;
        writeln!(out, "Pinax is updated to {version}. It goes on in the page that updated it.")?;
    } else {
        writeln!(out, "{}", door.address())?;
    }
    out.flush()?;
    let mut serving = listening.starts(interrupted);
    let daily = Daily::begins(cx, serving.told_of_the_hour());
    let began = Began { door, eyes, before: None, came: Came::BeforeTheRun, curtain: curtain.clone() };
    let mut next = serves(cx, &daily, began, &mut serving);
    while let Some((store, went)) = next.take() {
        (cx.elsewhere)(&store, &mut |cx| {
            next = went.take().and_then(|(door, before, came)| {
                let eyes = seen_first(cx);
                let began = Began { door, eyes, before: Some(before), came, curtain: curtain.clone() };
                serves(cx, &daily, began, &mut serving)
            });
        });
    }
    let next = updating().next().map(|(program, key)| (program.to_owned(), key.to_owned()));
    match next {
        Some((program, key)) => {
            let args = as_it_was_started(cx, port, curtain.is_drawn());
            Err(Stop::Failed(gives_way(cx, &program, &args, &key, serving)))
        }
        None => Err(Stop::Failed(format!("serving stopped ({})", serving.ended()))),
    }
}

// D-108
fn gives_way(cx: &Context<'_>, program: &Path, args: &[OsString], key: &str, serving: Serving) -> String {
    serving.finishes_within(LETS_THE_ANSWERS_OUT);
    bringing::bringing().stops();
    let _whole = no_change_half_written();
    let why = cx.updater.gives_way(program, args, key);
    format!("the newer Pinax is in place, and did not start ({why}): run `pinax web` again")
}

fn seen_first(cx: &Context<'_>) -> Shown {
    let eyes = Shown::default();
    first_seen(cx, &eyes);
    eyes
}

struct Began {
    door: Door,
    eyes: Shown,
    before: Option<News>,
    came: Came,
    curtain: Curtain,
}

type Went = (PathBuf, Cell<Option<(Door, News, Came)>>);

fn serves(cx: &Context<'_>, daily: &Daily, began: Began, serving: &mut Serving) -> Option<Went> {
    let Began { door, eyes, before, came, curtain } = began;
    let mut changes = DiskChanges::new(cx.store);
    let followed = has_store(cx.store).then(|| changes.follow(serving.told_of_changes()));
    if let Some(Err(why)) = &followed {
        eprintln!("pinax: the store cannot be watched ({why}): a change shows when the page is loaded again");
    }
    let store_alone = cx;
    let noting = Noting { files: cx.files, writer: cx.writer, wrote: RefCell::default() };
    let cx = &Context { writer: &noting, ..*cx };
    let sessions = cx.store_sessions();
    let tidied = sessions.clone();
    std::thread::spawn(move || tidied.tidy());
    let served = Served { cx, eyes: &eyes, names: &NamesKept::default() };
    let made = RefCell::default();
    let tells = Arc::new(serving.told_of_changes());
    daily.looks_when_due(cx, tells_by(&tells));
    let mut run = running(served, &noting, (door, curtain), matches!(followed, Some(Ok(()))));
    if let Some(before) = &before {
        run.news = run.news.after(before);
    }
    let site = Site {
        run,
        features: Features {
            changed: changed::asks(served),
            computer: computer::asks(served, &tells),
            day: day::asks(served),
            find: find::asks(served),
            inbox: inbox::asks(served),
            lists: lists::asks(served),
            meetings: meetings::asks(served),
            page: page::asks(served),
            privacy: Asks { turned: serving.told_of_changes() },
            reports: reports::asks(served, &tells),
            reviews: reviews::asks(served),
            sessions: sessions::asks(served, sessions),
            start: start::asks(store_alone, came, &made, serving.told_of_changes()),
            tasks: tasks::asks(served),
            work: work::asks(served),
        },
        file: Box::new(files::file),
    };
    let mut asked = AskedAnew { site, cx, made: &made, daily, tells };
    serving.serve(&mut asked);
    let Run { door, news, .. } = asked.site.run;
    let NewStore { at, came } = made.take()?;
    Some((at, Cell::new(Some((door, news, came)))))
}

struct AskedAnew<'c> {
    site: Site<'c>,
    cx: &'c Context<'c>,
    made: &'c RefCell<Option<NewStore>>,
    daily: &'c Daily,
    tells: Arc<Tell>,
}

// D-082
impl App for AskedAnew<'_> {
    fn takes_a_body(&self, head: &Request) -> bool {
        self.site.takes_a_body(head)
    }

    fn answer(&mut self, request: &Request) -> Reply {
        self.cx.git.reads_the_files_again();
        self.site.answer(request)
    }

    fn changed(&mut self) {
        if let Some(at) = start::kept_what_came(self.cx) {
            *self.made.borrow_mut() = Some(NewStore { at, came: Came::Brought });
        }
        self.site.changed();
        self.rang();
    }

    fn rang(&mut self) {
        self.daily.looks_when_due(self.cx, tells_by(&self.tells));
        if self.daily.is_shown_anew(self.cx) | updating().is_shown_anew() {
            self.site.tells_anew();
        }
    }

    fn is_over(&self) -> bool {
        self.made.borrow().is_some() || updating().next().is_some()
    }
}

fn running<'c>(
    served: Served<'c>,
    noting: &'c Noting<'_>,
    (door, curtain): (Door, Curtain),
    is_followed: bool,
) -> Run<'c> {
    let Served { cx, eyes, .. } = served;
    let looks = move |path: &str, look: fn(&Veil<'_>, &str) -> bool| {
        let look = |cx: &Context<'_>| !is_shut(cx) && served.veiled(|veil| look(veil, path));
        read_unless_unlocking(cx, |_| false, look)
    };
    Run {
        door,
        curtain,
        unlocking: Box::new(|| unlocking(cx)),
        read: Box::new(|| {
            cx.git.reads_the_files_again();
            cx.git.as_it_stands(&cx.universe.files());
            if is_shut(cx) {
                eyes.forgets();
            }
            reading(cx)
        }),
        news: if is_followed { News::from(reading(cx)) } else { News::of_none_followed() },
        wrote: Box::new(|| noting.wrote.take()),
        is_shut: Box::new(|| read_unless_unlocking(cx, |_| true, is_shut)),
        is_meeting: Box::new(move |path| looks(path, |veil, path| veil.is_a_meeting(path))),
        is_shown: Box::new(move |path| looks(path, is_told)),
        shown_of: Box::new(move |mut pages| {
            served.veiled(|veil| {
                pages.retain(|page| is_told(veil, &page.path));
                pages
            })
        }),
        in_words: Box::new(move |sight, said| {
            served.behind(sight, |veil| veil.map_or(said.to_owned(), |veil| veil.reworded(said)))
        }),
        undos: Undos::default(),
        secrets: &SystemSecrets,
    }
}

fn is_told(veil: &Veil<'_>, path: &str) -> bool {
    RelPath::new(path).is_ok_and(|path| veil.shows(&path))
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
    updating::stops();
    bringing::bringing().stops();
    let _whole = no_change_half_written();
    std::process::exit(0)
}

fn reading(cx: &Context<'_>) -> Reading {
    let listed = cx.universe.files();
    cx.git.as_it_stands(&listed);
    let pages: BTreeSet<RelPath> = discover::pages(&listed).into_iter().collect();
    let is_of_no_page = |path: &&RelPath| matches!(path.as_str().split('/').next(), Some(TASKS | REPORTS));
    let of_no_page = listed.iter().filter(is_of_no_page).cloned();
    let shown: BTreeSet<RelPath> = discover::markdown(&listed).cloned().chain([STORE_FILE]).chain(of_no_page).collect();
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
    read
}

fn unlocking(cx: &Context<'_>) -> Option<UnlockEnds> {
    let repo = cx.git.remembering_nothing();
    let another = Context { repo: &repo, revisions: &repo, git: &repo, ..*cx }.unlock().in_progress()?;
    another.say(&mut std::io::stderr());
    Some(Box::new(move || another.wait().err().map(|_| Shut::still_unlocking())))
}
