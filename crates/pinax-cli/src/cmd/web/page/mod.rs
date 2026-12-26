mod sheet;

use pinax_capture::log::entries_for;
use pinax_encryption::state::UNLOCK_COMMAND;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_links::graph::ancestors;
use pinax_links::lint::backlinks;
use pinax_links::resolved::Files;
use pinax_meetings::meet::{self};
use pinax_meetings::sensitive::{Outward, outward, set};
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_views::inbox::takes_notes;
use pinax_views::page::{fields, heading, is_plain, named_in_words, unsaid};
use pinax_views::privacy::Veil;
use pinax_views::work::ListName;
use pinax_web::app::Screen;
use pinax_web::meetings::Shows;
use pinax_web::page::{Above, AloneShown, Asks, Beside, FieldShown, Laid, Linked, Logged, PageScreen, Plain};
use pinax_web::shared::body::{Templates, body};
use pinax_web::shared::closed::Shut;
use pinax_web::shared::curtain::Sight;
use pinax_web::shared::following::Drawn;
use pinax_web::shared::sheet::Titled;

use self::sheet::sheet;
use super::shared::eyes::{Shown, on_page};
use super::shared::sheet::{Named, titled};
use super::shared::{Served, read_unless_unlocking, shut_store};
use crate::cmd::Context;

pub fn asks(served: Served<'_>) -> Asks<'_, Screen> {
    Asks {
        page: Box::new(move |sight, path| served.seen(sight, |cx| page(cx, served.eyes, path))),
        alone: Box::new(move |path, shows| alone(served, path, shows)),
    }
}

fn alone(served: Served<'_>, path: &str, shows: Shows) -> Option<AloneShown<Screen>> {
    let is_shown = |veil: &Veil<'_>| RelPath::new(path).is_ok_and(|path| veil.shows(&path));
    let drawn = served.seen(Sight::Alone(path), |cx| {
        let is_one =
            read_unless_unlocking(cx, |_| true, |cx| shut_store(cx).is_some() || cx.veil.is_some_and(is_shown));
        is_one.then(|| page(cx, served.eyes, path)).flatten()
    });
    drawn?.now.alone(shows)
}

fn page(cx: &Context<'_>, eyes: &Shown, named: &str) -> Option<Drawn<Screen>> {
    let shut = |shut: Shut| Some(Drawn::from(Screen::from(shut)));
    read_unless_unlocking(cx, shut, |cx| {
        if let Some(screen) = shut_store(cx) {
            return shut(screen);
        }
        let listed = cx.universe.files();
        let path = discover::markdown(&listed).find(|path| path.as_str() == named)?;
        match cx.files.read_text(path) {
            Ok(text) => shown(cx, eyes, path, &text, &listed).map_or_else(|| page(cx, eyes, named), Some),
            Err(ReadError::Missing) => None,
            Err(ReadError::Locked) => shut(Shut::page_locked(&[UNLOCK_COMMAND])),
            Err(ReadError::NotText) => shut(Shut::not_text(path.as_str())),
            Err(why) => shut(Shut::unreadable(path.as_str(), &why.to_string())),
        }
    })
}

fn shown(cx: &Context<'_>, eyes: &Shown, path: &RelPath, text: &str, listed: &[RelPath]) -> Option<Drawn<Screen>> {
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
            let (now, seen) = sheet(cx, &of, listed, on_page.as_ref())?;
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
    Some(Drawn { now: Screen::page(now), seen: seen.map(Screen::page), is_compared })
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

fn above(path: &RelPath, pages: &[(RelPath, Page)]) -> Vec<Titled> {
    let Some(page) = pages.iter().find(|(at, _)| at == path) else { return Vec::new() };
    ancestors(page, &RefIndex::of(pages)).into_iter().map(|(at, page)| titled(at, Some(page))).collect()
}
