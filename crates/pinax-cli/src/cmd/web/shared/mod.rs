pub mod bringing;
pub mod eyes;
pub mod sheet;
pub mod writing;

use pinax_capture::inbox::{Note, notes};
use pinax_capture::log::entries_for;
use pinax_config::resolved::Resolved;
use pinax_encryption::ports::KeyHere;
use pinax_encryption::refusal::{CommandClass, refusal};
use pinax_encryption::unlock::OpensHere;
use pinax_fs::store::{has_store, store_key};
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::lint::backlinks;
use pinax_meetings::cycles::{Cycle, cycles};
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_views::head::{BRINGS_A_STORE, MAKES_A_STORE};
use pinax_views::privacy::{NamesKept, Veil};
use pinax_web::shared::closed::{Opening, Shut};
use pinax_web::shared::curtain::Sight;

use self::eyes::Shown;
use crate::cmd::{Context, in_the_home};

#[derive(Clone, Copy)]
pub struct Served<'c> {
    pub cx: &'c Context<'c>,
    pub eyes: &'c Shown,
    pub names: &'c NamesKept,
}

impl Served<'_> {
    pub fn behind<T>(&self, sight: Sight<'_>, look: impl FnOnce(Option<&Veil<'_>>) -> T) -> T {
        let alone = match sight {
            Sight::Whole => return look(None),
            Sight::Shared => None,
            Sight::Alone(path) => Some(path),
        };
        look(Some(&Veil::over(self.cx.files, self.cx.universe, alone, self.names)))
    }

    pub fn veiled<T>(&self, look: impl FnOnce(&Veil<'_>) -> T) -> T {
        look(&Veil::over(self.cx.files, self.cx.universe, None, self.names))
    }

    pub fn seen<T>(&self, sight: Sight<'_>, look: impl FnOnce(&Context<'_>) -> T) -> T {
        self.behind(sight, |veil| match veil {
            Some(veil) => look(&Context { files: veil, universe: veil, veil: Some(veil), ..*self.cx }),
            None => look(self.cx),
        })
    }
}

pub fn cycles_told<'c>(
    cx: &Context<'_>,
    pages: &'c [(RelPath, Page)],
    config: &Resolved,
    today: Date,
) -> Vec<Cycle<'c>> {
    if cx.veil.is_some() { Vec::new() } else { cycles(pages, &RefIndex::of(pages), config, today) }
}

pub fn store_text(cx: &Context<'_>) -> String {
    store_key(cx.store).to_string_lossy().into_owned()
}

pub fn read_unless_unlocking<T>(cx: &Context<'_>, shut: impl Fn(Shut) -> T, read: impl FnOnce(&Context<'_>) -> T) -> T {
    if cx.unlock().in_progress().is_some() {
        return shut(Shut::unlocking());
    }
    cx.git.as_it_stands(&cx.whole().universe.files());
    read(cx)
}

fn locked(cx: &Context<'_>) -> Option<Shut> {
    let state = cx.crypt_state();
    refusal(CommandClass::PageReader, &state)?;
    let remedy = state.remedy()?;
    let typed = remedy.typed();
    let told = !typed.is_empty();
    Some(if told { Shut::locked(&typed) } else { Shut::untold(&state.detail(), &remedy.to_string()) })
}

pub fn is_there(cx: &Context<'_>) -> bool {
    has_store(cx.store) && !bringing::bringing().on_its_way().is_some_and(|(_, at)| at == cx.store)
}

pub fn is_shut(cx: &Context<'_>) -> bool {
    !is_there(cx) || locked(cx).is_some()
}

pub fn shut_store(cx: &Context<'_>) -> Option<Shut> {
    if !is_there(cx) {
        return Some(Shut::absent(&store_text(cx), MAKES_A_STORE, BRINGS_A_STORE));
    }
    locked(cx).map(|shut| shut.opened_by(opening(cx)))
}

fn opening(cx: &Context<'_>) -> Option<Opening> {
    let OpensHere { password, gpg, key_file } = cx.unlock().opens_here()?;
    Some(Opening {
        place: in_the_home(cx, cx.store),
        is_just_brought: bringing::bringing().is_still_shut(),
        password,
        gpg: gpg.map(|key| whose(&key)),
        file: key_file,
        is_mac: cfg!(target_os = "macos"),
    })
}

pub fn whose(KeyHere { name, address, .. }: &KeyHere) -> String {
    [name.as_str(), address].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ")
}

pub fn is_linked(cx: &Context<'_>, page: &RelPath, entry: Option<&str>) -> bool {
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let index = RefIndex::of(&pages);
    let entries = entries_for(page, &listed, cx.files);
    let is_about = |note: Note| {
        let about = note.about.as_deref().and_then(|about| index.resolve(about));
        about.is_some_and(|(path, _)| path == page)
    };
    let is_its_own = |line: &String| entry == Some(line.as_str());
    (entry.is_none() || entries.iter().any(is_its_own))
        && (entries.iter().any(|line| !is_its_own(line))
            || !backlinks(page, &listed, cx.files).is_empty()
            || notes(&listed, cx.files).into_iter().flatten().any(is_about))
}
