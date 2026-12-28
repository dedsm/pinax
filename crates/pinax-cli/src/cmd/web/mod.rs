mod changed;
mod day;
mod find;
mod inbox;
mod lists;
mod meetings;
mod page;
mod reviews;
mod sessions;
mod shared;
mod tasks;
mod work;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::{ErrorKind, Write};

use pinax_activity::ports::{History, Repository};
use pinax_commits::ports::SeenNote;
use pinax_commits::seen::digest;
use pinax_config::validate::STORE_FILE;
use pinax_fs::store::has_store;
use pinax_fs::watch::DiskChanges;
use pinax_kernel::relpath::{RelPath, RelPathError};
use pinax_kernel::store::{StoreFiles, StoreWriter, WriteError};
use pinax_pages::discover;
use pinax_tasks::task::TASKS_BRANCH;
use pinax_views::privacy::{NamesKept, Veil};
use pinax_web::app::{Features, Site};
use pinax_web::privacy::Asks;
use pinax_web::shared::answer::{App, Reply, Request};
use pinax_web::shared::changes::{News, Reading, Wrote};
use pinax_web::shared::closed::Shut;
use pinax_web::shared::curtain::Curtain;
use pinax_web::shared::door::{Door, port_taken};
use pinax_web::shared::ports::StoreChanges;
use pinax_web::shared::run::{Run, UnlockEnds};
use pinax_web::shared::saving::Undos;
use pinax_web_server::files;
use pinax_web_server::secrets::SystemSecrets;
use pinax_web_server::server::listen;

use self::changed::first_seen;
use self::shared::eyes::Shown;
use self::shared::writing::no_change_half_written;
use self::shared::{Served, read_unless_unlocking, shut_store};
pub use self::tasks::known;
use super::{Context, Ran, Stop};

#[derive(Debug, clap::Args)]
pub struct WebArgs {
    /// The port to serve at, from 1 to 65535 (default: a free one each run). On a computer other people use too, keep
    /// the default: one of them can serve a fixed port first and leave a page in your browser that takes the next
    /// run's key.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
    pub port: Option<u16>,
}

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
    let served = Served { cx, eyes: &eyes, names: &NamesKept::default() };
    let site = Site {
        run: running(served, &noting, door, matches!(followed, Some(Ok(())))),
        features: Features {
            changed: changed::asks(served),
            day: day::asks(served),
            find: find::asks(served),
            inbox: inbox::asks(served),
            lists: lists::asks(served),
            meetings: meetings::asks(served),
            page: page::asks(served),
            privacy: Asks { turned: listening.told_of_changes() },
            reviews: reviews::asks(served),
            sessions: sessions::asks(served, sessions),
            tasks: tasks::asks(served),
            work: work::asks(served),
        },
        file: Box::new(files::file),
    };
    let why = listening.serve(&mut AskedAnew { site, cx }, interrupted);
    Err(Stop::Failed(format!("serving stopped ({why})")))
}

struct AskedAnew<'c> {
    site: Site<'c>,
    cx: &'c Context<'c>,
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
        self.site.changed();
    }
}

fn running<'c>(served: Served<'c>, noting: &'c Noting<'_>, door: Door, is_followed: bool) -> Run<'c> {
    let Served { cx, eyes, .. } = served;
    let looks = move |path: &str, look: fn(&Veil<'_>, &str) -> bool| {
        let look = |cx: &Context<'_>| shut_store(cx).is_none() && served.veiled(|veil| look(veil, path));
        read_unless_unlocking(cx, |_| false, look)
    };
    Run {
        door,
        curtain: Curtain::default(),
        unlocking: Box::new(|| unlocking(cx)),
        read: Box::new(|| {
            cx.git.reads_the_files_again();
            cx.git.as_it_stands(&cx.universe.files());
            if shut_store(cx).is_some() {
                eyes.forgets();
            }
            reading(cx)
        }),
        news: if is_followed { News::from(reading(cx)) } else { News::of_none_followed() },
        wrote: Box::new(|| {
            let mut wrote = noting.wrote.take();
            if let (Some(moved), Ok(branch)) = (cx.tasks.moved(), tasks_branch()) {
                wrote.puts(&branch, moved.was.as_deref().map(str::as_bytes), Some(moved.now.as_bytes()));
            }
            wrote
        }),
        is_shut: Box::new(|| read_unless_unlocking(cx, |_| true, |cx| shut_store(cx).is_some())),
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

fn unlocking(cx: &Context<'_>) -> Option<UnlockEnds> {
    let repo = cx.git.remembering_nothing();
    let another = Context { repo: &repo, revisions: &repo, git: &repo, ..*cx }.unlock().in_progress()?;
    another.say(&mut std::io::stderr());
    Some(Box::new(move || another.wait().err().map(|_| Shut::still_unlocking())))
}
