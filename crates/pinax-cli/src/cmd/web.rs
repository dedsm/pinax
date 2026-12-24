use std::io::{ErrorKind, Write};

use pinax_encryption::refusal::{CommandClass, refusal};
use pinax_fs::store::store_key;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::title;
use pinax_pages::page::Page;
use pinax_promises::people::persons;
use pinax_views::day_text::{PageWords, Titles};
use pinax_views::head::no_store;
use pinax_web::door::Door;
use pinax_web::screen::{Screen, port_taken};
use pinax_web::site::Site;
use pinax_web_server::files::file;
use pinax_web_server::secrets::SystemSecrets;
use pinax_web_server::server::listen;

use super::day::{Read, read};
use super::{Context, Ran, Stop};
use crate::args::WebArgs;

pub fn run(args: &WebArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let listening = listen(args.port).map_err(|why| match args.port {
        Some(port) if why.kind() == ErrorKind::AddrInUse => Stop::Refused(port_taken(port)),
        Some(port) => Stop::Failed(format!("port {port} cannot be served at ({why})")),
        None => Stop::Failed(format!("no port can be served at ({why})")),
    })?;
    let door = Door::at(listening.port(), &SystemSecrets).map_err(Stop::Failed)?;
    writeln!(out, "{}", door.address())?;
    out.flush()?;
    let mut site = Site { door, file: &file, day: &|| screen(cx) };
    let why = listening.serve(&mut |request| site.answer(request), interrupted);
    Err(Stop::Failed(format!("serving stopped ({why})")))
}

fn interrupted() -> ! {
    std::process::exit(0)
}

fn titles(pages: &[(RelPath, Page)]) -> Titles {
    let titled = |(path, page): &(RelPath, Page)| title(path, page).to_owned();
    Titles {
        pages: pages.iter().map(|page| (page.0.to_string(), titled(page))).collect(),
        people: persons(pages).into_iter().map(|(slug, page)| (slug.to_owned(), titled(page))).collect(),
    }
}

fn screen(cx: &Context<'_>) -> Screen {
    let repo = cx.git.remembering_nothing();
    let cx = &Context { universe: &repo, repo: &repo, revisions: &repo, git: &repo, ..*cx };
    if let Err(refused) = cx.unlock().await_in_progress(&mut std::io::stderr()) {
        return Screen::locked(&refused);
    }
    repo.forget();
    let Read { doc, tokens, pages, locked, .. } = read(cx, false);
    if doc.store.is_none() {
        return Screen::Absent(no_store(&store_key(cx.store)));
    }
    match refusal(CommandClass::PageReader, &cx.crypt_state()) {
        Some(refused) => Screen::locked(&refused),
        None if locked => screen(cx),
        None => {
            let words = PageWords::of(&doc, &tokens, &titles(&pages));
            Screen::day(words)
        }
    }
}
