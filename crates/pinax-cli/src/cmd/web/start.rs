use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_config::resolved::{can_name_the_store, name_the_store};
use pinax_encryption::copy::{Became, Place as CopyPlace, copy_the_key};
use pinax_encryption::fixed::KEY_COPY;
use pinax_encryption::password::is_easy;
use pinax_encryption::ports::{KeyHere, NotWritten};
use pinax_exec::tool::on_path;
use pinax_fs::store::{has_store, store_key};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::first_start::{Steps, Unfit, Wanted, make_to_its_end};
use pinax_lifecycle::init::Key;
use pinax_lifecycle::needs::{GIT, GIT_CRYPT, install};
use pinax_lifecycle::ports::RepoSetup;
use pinax_web::start::{
    Asks, At, Begins, Copied, CopyAsked, Install, Kept, Key as KeyShown, Made, MakeAsked, Opens, PlaceAsked, Program,
    Settled,
};

use super::shared::writing::no_change_half_written;
use crate::cmd::commit::first_commit;
use crate::cmd::hook::after_a_commit;
use crate::cmd::init::made;
use crate::cmd::{Context, in_the_home};
use crate::root::expand_user;

const BEGINS_WRONG: &str = "Type a folder that begins with / or with ~/.";

const COPY_BEGINS_WRONG: &str = "Type a place that begins with / or with ~/.";

pub struct NewStore {
    pub at: PathBuf,
    pub copies: bool,
}

pub fn asks<'a>(cx: &'a Context<'a>, copies: bool, made: &'a RefCell<Option<NewStore>>) -> Asks<'a> {
    Asks {
        is_to_be_made: Box::new(|| !has_store(cx.store)),
        begins: Box::new(|| begins(cx)),
        words: Box::new(|| cx.passwords.words()),
        is_easy: Box::new(|password| is_easy(cx.passwords, password)),
        places: Box::new(|PlaceAsked { place }| match settled(cx, &place) {
            Ok(place) => Settled::Settled(in_the_home(cx, &place)),
            Err(NotThere::Taken(place)) => Settled::Taken(in_the_home(cx, &place)),
            Err(NotThere::Refused(why)) => Settled::Refused(why),
        }),
        makes: Box::new(|asked| match makes(cx, &asked) {
            Ok(at) => {
                let place = in_the_home(cx, &at);
                *made.borrow_mut() = Some(NewStore { at, copies: asked.opens == Opens::File });
                Made::Made(At { place })
            }
            Err(why) => Made::Refused(why),
        }),
        copies: copies.then(|| -> Box<dyn Fn(CopyAsked) -> Copied> { Box::new(|asked| copied(cx, &asked)) }),
    }
}

fn begins(cx: &Context<'_>) -> Begins {
    let has_git = cx.git.without_git().is_none();
    let programs = [(GIT, has_git), (GIT_CRYPT, cx.gitcrypt.program().is_ok())];
    let missing: Vec<&str> = programs.iter().filter(|(_, is_here)| !is_here).map(|(need, _)| need.name).collect();
    let is_mac = cfg!(target_os = "macos");
    let installs = install(&missing, is_mac, &|name| on_path(Path::new(name), cx.path).is_some());
    Begins {
        place: in_the_home(cx, cx.store),
        programs: programs
            .map(|(need, is_here)| Program { name: need.name.to_owned(), does: need.does.to_owned(), is_here })
            .to_vec(),
        install: installs.map(|installs| Install { line: installs.line, needs_homebrew: installs.needs_homebrew }),
        is_named: has_git && git_knows_who_commits(cx),
        keys: cx.keyring.keys_here().into_iter().map(shown).collect(),
        copy: format!("~/{KEY_COPY}"),
        is_mac,
    }
}

// D-042
fn git_knows_who_commits(cx: &Context<'_>) -> bool {
    let mut knows = false;
    (cx.elsewhere)(Path::new("/"), &mut |cx| knows = cx.git.knows_who_commits());
    knows
}

fn shown(KeyHere { fingerprint, name, address }: KeyHere) -> KeyShown {
    let said = [name, address].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>();
    KeyShown { id: fingerprint, whose: said.join(", ") }
}

fn named(cx: &Context<'_>, typed: &str) -> Option<PathBuf> {
    let typed = typed.trim();
    let path = expand_user(Path::new(typed), cx.home).clean();
    (typed.starts_with('/') || typed.starts_with("~/") && path.is_absolute()).then_some(path)
}

enum NotThere {
    Taken(PathBuf),
    Refused(String),
}

fn wanted<'a>(cx: &'a Context<'_>, at: &'a Path) -> Wanted<'a> {
    Wanted { at, usual: cx.store, is_named_by_the_run: cx.is_store_named }
}

fn settled(cx: &Context<'_>, typed: &str) -> Result<PathBuf, NotThere> {
    let Some(path) = named(cx, typed) else { return Err(NotThere::Refused(BEGINS_WRONG.to_owned())) };
    let mut fit = Ok(());
    (cx.elsewhere)(&path, &mut |there| {
        fit = wanted(cx, &path).is_fit(there.git, &|| can_name_the_store(cx.machine));
    });
    match fit {
        Ok(()) => Ok(path),
        Err(Unfit::Taken) => Err(NotThere::Taken(path)),
        Err(Unfit::NotNoted(why)) => Err(NotThere::Refused(not_noted(&why))),
        Err(Unfit::NamedByTheRun) => Err(NotThere::Refused(format!(
            "PINAX_DIR, or --store, says where your brain is for this run, and goes before your settings: {}. Keep it \
             there, or start Pinax without it.",
            cx.store.display()
        ))),
    }
}

fn not_noted(why: &str) -> String {
    format!(
        "Pinax cannot note that place in your settings on this computer ({why}). Keep the place it had, or mend that file."
    )
}

fn makes(cx: &Context<'_>, asked: &MakeAsked) -> Result<PathBuf, String> {
    let path = settled(cx, &asked.place).map_err(|why| match why {
        NotThere::Taken(at) => format!("There are files in {} already.", in_the_home(cx, &at)),
        NotThere::Refused(why) => why,
    })?;
    let (key, password) = match &asked.opens {
        Opens::Password(password) if password.is_empty() => return Err("Type a password.".to_owned()),
        Opens::Password(password) => (Key::Password, password.as_str()),
        Opens::Gpg(id) if cx.keyring.keys_here().iter().any(|key| key.fingerprint == *id) => (Key::Given(id), ""),
        Opens::Gpg(_) => return Err("That GPG key is not on this computer.".to_owned()),
        Opens::File => (Key::None, ""),
    };
    let there = |does: &dyn Fn(&Context<'_>) -> Result<(), Refusal>| {
        let mut done = Ok(());
        (cx.elsewhere)(&path, &mut |new| done = does(new));
        done
    };
    let _whole = no_change_half_written();
    there(&|new| {
        let steps = Steps {
            make: &|| made(new, key, &|_| Ok(password.to_owned()), &mut io::sink()).map(drop),
            who: asked.who.as_ref().map(|who| (who.name.as_str(), who.address.as_str())),
            first_commit: &|| there(&first_commit),
            note_the_place: &|| {
                name_the_store(cx.machine, &in_the_home(cx, &path))
                    .map_err(|why| Refusal::new(RefusalCode::BadValue, not_noted(&why)))
            },
        };
        make_to_its_end(wanted(cx, &path), new.git, &steps)
    })
    .map_err(|why| why.to_string())?;
    (cx.elsewhere)(&path, &mut |new| after_a_commit(new, &mut io::sink()));
    Ok(path)
}

fn copied(cx: &Context<'_>, asked: &CopyAsked) -> Copied {
    let Some(to) = named(cx, &asked.to) else { return Copied::Unwritten(COPY_BEGINS_WRONG.to_owned()) };
    let (CopyPlace { at, stick }, became) =
        match copy_the_key(cx.repo, cx.gitcrypt, &store_key(cx.store), &to, asked.replaces) {
            Ok(copied) => copied,
            Err(why) => return Copied::Unwritten(format!("The key of your brain cannot be read ({why}).")),
        };
    let folder = in_the_home(cx, at.parent().unwrap_or(&at));
    let place = stick.clone().unwrap_or_else(|| folder.clone());
    let on = if stick.is_some() { format!("on {place}") } else { format!("in {place}") };
    match became {
        Became::Whole => Copied::Whole(Kept {
            file: at.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
            at: in_the_home(cx, &at),
            stick,
        }),
        Became::NotTheSame => Copied::Different(format!(
            "Pinax read the file back from {place}, and it is not the same as your key. Do not rely on that file. Save \
             it again, best on another stick."
        )),
        Became::NotWritten(why) => Copied::Unwritten(match why {
            NotWritten::IsThere => {
                format!("There is a file of that name {on} already. Pinax leaves it as it is: type another name.")
            }
            NotWritten::InTheStore => {
                format!(
                    "{folder} is inside your brain, where a copy of its key helps nobody. Save it in another place."
                )
            }
            NotWritten::NoFolder => {
                format!("There is no folder {folder}. If it is on a stick, put the stick in, and save the copy again.")
            }
            NotWritten::NoRoom => {
                format!("There is no room left {on}. Make some room there, or save the copy in another place.")
            }
            NotWritten::Failed(why) => format!("Pinax cannot write it {on} ({why}). Save the copy in another place."),
        }),
    }
}
