use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use path_clean::PathClean;
use pinax_config::resolved::{can_be_edited, name_the_store};
use pinax_encryption::copy::{Became, Place as CopyPlace, copy_the_key};
use pinax_encryption::fixed::KEY_COPY;
use pinax_encryption::keys::keys_to_lock_with;
use pinax_encryption::password::is_easy;
use pinax_encryption::ports::{KeyHere, NotWritten};
use pinax_encryption::unlock::{NotOpenedHere, Opener, Stopped};
use pinax_exec::tool::on_path;
use pinax_fs::home::DiskHome;
use pinax_fs::store::store_key;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::agents;
use pinax_lifecycle::bringing::Arrival;
use pinax_lifecycle::clone::NotCloned;
use pinax_lifecycle::first_start::{Steps, Unfit, Wanted, Who, keep_what_came, make_to_its_end};
use pinax_lifecycle::init::Key;
use pinax_lifecycle::needs::{GIT, GIT_CRYPT, install};
use pinax_lifecycle::ports::RepoSetup;
use pinax_lifecycle::reminders;
use pinax_lifecycle::setup::{Act, Connection};
use pinax_web::shared::ports::Tell;
use pinax_web::start::{
    AgentStands, Asks, At, Begins, BringAsked, Brought, ConnectAsked, Connections, Copied, CopyAsked, Install, Kept,
    Key as KeyShown, Made, MakeAsked, Names, OpenAsked, Opened, Opens, PlaceAsked, Program, Ready, Settled, Stands,
    Who as WhoShown,
};

use super::shared::bringing::bringing;
use super::shared::writing::no_change_half_written;
use super::shared::{is_shut, is_there, whose};
use crate::cmd::commit::first_commit;
use crate::cmd::hook::after_a_commit;
use crate::cmd::hooks::program;
use crate::cmd::init::made;
use crate::cmd::setup::{timed, timer};
use crate::cmd::{Context, in_the_home, install_hooks};
use crate::root::{expand_user, same_path};

const BEGINS_WRONG: &str = "Type a folder that begins with / or with ~/.";

const COPY_BEGINS_WRONG: &str = "Type a place that begins with / or with ~/.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    BeforeTheRun,
    Made { copies: bool },
    Brought,
}

pub struct NewStore {
    pub at: PathBuf,
    pub came: Came,
}

pub fn asks<'a>(cx: &'a Context<'a>, came: Came, made: &'a RefCell<Option<NewStore>>, turned: Tell) -> Asks<'a> {
    let turned = Arc::new(turned);
    let tells = Arc::clone(&turned);
    Asks {
        is_to_be_made: Box::new(|| !is_there(cx)),
        begins: Box::new(|| begins(cx)),
        words: Box::new(|| cx.passwords.words()),
        is_easy: Box::new(|password| is_easy(cx.passwords, password)),
        places: Box::new(|PlaceAsked { place }| told(cx, settled(cx, &place))),
        makes: Box::new(|asked| match makes(cx, &asked) {
            Ok((at, who)) => {
                let ready = ready(cx, &at, who);
                *made.borrow_mut() = Some(NewStore { at, came: Came::Made { copies: asked.opens == Opens::File } });
                Made::Made(ready)
            }
            Err(why) => Made::Refused(why),
        }),
        copies: (came == Came::Made { copies: true })
            .then(|| -> Box<dyn Fn(CopyAsked) -> Copied> { Box::new(|asked| copied(cx, &asked)) }),
        brings: Box::new(move |BringAsked { address, place }| {
            told(cx, settled(cx, &place).and_then(|at| begun(cx, address.trim(), at, &turned)))
        }),
        brought: Box::new(|| {
            Some(match bringing().became()? {
                Arrival::Here(at) => Brought::Here(At { place: in_the_home(cx, at) }),
                Arrival::NotFetched(says) => Brought::Unfetched(says.clone()),
                Arrival::NotKept(why) => Brought::Refused(why.clone()),
                Arrival::Stopped => Brought::Stopped,
            })
        }),
        stops: Box::new(move || {
            bringing().stops();
            tells();
        }),
        opens: Box::new(|asked, names| opens(cx, asked, names)),
        connections: Box::new(|| (!is_shut(cx)).then(|| stands_now(cx))),
        connects: Box::new(|asked| (!is_shut(cx)).then(|| connected(cx, &asked))),
    }
}

pub fn stands_now(cx: &Context<'_>) -> Connections {
    connected(cx, &ConnectAsked { agents: false, reminders: false })
}

fn connected(cx: &Context<'_>, asked: &ConnectAsked) -> Connections {
    let every_minutes = reminders::every_minutes();
    let timed = timed(cx);
    let is_of_another = cx.store_with_no_variable.is_some_and(|other| !same_path(other, cx.store));
    let reminds_of = is_of_another.then(|| timed.clone());
    let (Some(root), Ok(pinax)) = (cx.home, program(cx)) else {
        return Connections { agents: Vec::new(), reminders: Stands::Left, every_minutes, reminds_of };
    };
    let home = DiskHome::new(root);
    let agents = agents::Plan::new(Act::Write, &home, pinax);
    let agents = if asked.agents { agents.connects() } else { agents.connections() };
    let (service, timer) = (cx.timers.0, timer(cx.timers, &home, pinax));
    let reminders = reminders::Plan::new(Act::Write, service, &home, timer.as_ref(), pinax, &(cx.tools_in)(), &timed);
    let reminders = if asked.reminders { reminders.connects() } else { reminders.connection() };
    let agents = agents
        .into_iter()
        .map(|(agent, connection)| AgentStands { name: agent.name().to_owned(), stands: stands(connection) });
    Connections { agents: agents.collect(), reminders: stands(reminders), every_minutes, reminds_of }
}

fn stands(connection: Connection) -> Stands {
    match connection {
        Connection::Offered => Stands::Offered,
        Connection::Connected => Stands::Connected,
        Connection::ByHomeManager => Stands::Configured,
        Connection::Failed(why) => Stands::Failed(why),
        Connection::Left => Stands::Left,
    }
}

fn begun(cx: &Context<'_>, address: &str, at: PathBuf, turned: &Arc<Tell>) -> Result<PathBuf, NotThere> {
    let mut begun = Ok(());
    (cx.elsewhere)(&at, &mut |there| {
        let tells = Arc::clone(turned);
        begun = bringing().starts((address, &at), cx.cwd, there.git, Box::new(move || tells()));
    });
    match begun {
        Ok(()) => Ok(at),
        Err(NotCloned::Taken) => Err(NotThere::Taken(at)),
        Err(NotCloned::NoGit(why)) => Err(NotThere::Refused(why)),
    }
}

fn told(cx: &Context<'_>, settled: Result<PathBuf, NotThere>) -> Settled {
    match settled {
        Ok(at) => Settled::Settled(in_the_home(cx, &at)),
        Err(NotThere::Taken(at)) => Settled::Taken(in_the_home(cx, &at)),
        Err(NotThere::Refused(why)) => Settled::Refused(why),
    }
}

fn noted(cx: &Context<'_>, at: &Path) -> Result<(), Refusal> {
    name_the_store(cx.machine, &in_the_home(cx, at)).map_err(|why| Refusal::new(RefusalCode::BadValue, not_noted(&why)))
}

pub fn kept_what_came(cx: &Context<'_>) -> Option<PathBuf> {
    bringing().keeps_what_came(|at, before| {
        let mut kept = Ok(None);
        (cx.elsewhere)(at, &mut |there| {
            kept = keep_what_came(wanted(cx, at), before, there.git, &|| install_hooks(there), &|| noted(cx, at));
        });
        kept
    })
}

fn ready(cx: &Context<'_>, at: &Path, who: Option<Who>) -> Ready {
    let named = who.map(|Who { name, address }| WhoShown { name, address });
    Ready { place: in_the_home(cx, at), named }
}

fn opens(cx: &Context<'_>, asked: OpenAsked, names: Names) -> Option<Opened> {
    let unlock = cx.unlock();
    if !is_there(cx) || unlock.opens_here().is_none() {
        return None;
    }
    let with = match &asked {
        OpenAsked::Password(typed) => Opener::Password(typed),
        OpenAsked::Gpg => Opener::Gpg,
        OpenAsked::File(key) => Opener::KeyFile(key.clone()),
    };
    let mut whole = None;
    Some(
        match unlock.open_with(with, &mut || {
            whole = Some(no_change_half_written());
            install_hooks(cx)
        }) {
            Ok(()) => {
                let named = bringing().is_opened();
                Opened::Opened(ready(cx, cx.store, named))
            }
            Err(NotOpenedHere::Wrong) => Opened::Wrong,
            Err(NotOpenedHere::NotByItsGpgKey(why)) => Opened::Unopened(why.message().to_owned()),
            Err(NotOpenedHere::Refused(why)) => Opened::Refused(why.message().to_owned()),
            Err(NotOpenedHere::Halted(Stopped { why, naming_no_page })) => Opened::Halted(match names {
                Names::Pages => why.message().to_owned(),
                Names::NoPage => naming_no_page,
            }),
        },
    )
}

fn begins(cx: &Context<'_>) -> Begins {
    let programs = [(GIT, cx.git.without_git().is_none()), (GIT_CRYPT, cx.gitcrypt.program().is_ok())];
    let missing: Vec<&str> = programs.iter().filter(|(_, is_here)| !is_here).map(|(need, _)| need.name).collect();
    let is_mac = cfg!(target_os = "macos");
    let installs = install(&missing, is_mac, &|name| on_path(Path::new(name), cx.path).is_some());
    Begins {
        place: in_the_home(cx, cx.store),
        programs: programs
            .map(|(need, is_here)| Program { name: need.name.to_owned(), does: need.does.to_owned(), is_here })
            .to_vec(),
        install: installs.map(|installs| Install { line: installs.line, needs_homebrew: installs.needs_homebrew }),
        keys: keys_to_lock_with(cx.keyring).into_iter().map(shown).collect(),
        copy: format!("~/{KEY_COPY}"),
        is_mac,
        bringing: bringing()
            .on_its_way()
            .map(|(address, at)| BringAsked { address: address.to_owned(), place: in_the_home(cx, at) }),
    }
}

fn shown(key: KeyHere) -> KeyShown {
    KeyShown { whose: whose(&key), id: key.fingerprint }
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
        fit = wanted(cx, &path).is_fit(there.git, &|| can_be_edited(cx.machine));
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

fn makes(cx: &Context<'_>, asked: &MakeAsked) -> Result<(PathBuf, Option<Who>), String> {
    if let Some((_, at)) = bringing().on_its_way() {
        return Err(format!("A brain is on its way to {} already. Stop that one first.", in_the_home(cx, at)));
    }
    let path = settled(cx, &asked.place).map_err(|why| match why {
        NotThere::Taken(at) => format!("There are files in {} already.", in_the_home(cx, &at)),
        NotThere::Refused(why) => why,
    })?;
    let (key, password) = match &asked.opens {
        Opens::Password(password) if password.is_empty() => return Err("Type a password.".to_owned()),
        Opens::Password(password) => (Key::Password, password.as_str()),
        Opens::Gpg(id) if keys_to_lock_with(cx.keyring).iter().any(|key| key.fingerprint == *id) => {
            (Key::Given(id), "")
        }
        Opens::Gpg(_) => return Err("That GPG key could not open your brain again on this computer.".to_owned()),
        Opens::File => (Key::None, ""),
    };
    let there = |does: &dyn Fn(&Context<'_>) -> Result<(), Refusal>| {
        let mut done = Ok(());
        (cx.elsewhere)(&path, &mut |new| done = does(new));
        done
    };
    let _whole = no_change_half_written();
    let mut named = Ok(None);
    (cx.elsewhere)(&path, &mut |new| {
        let steps = Steps {
            make: &|| made(new, key, &|_| Ok(password.to_owned()), &mut io::sink()).map(drop),
            first_commit: &|| there(&first_commit),
            note_the_place: &|| noted(cx, &path),
        };
        named = make_to_its_end(wanted(cx, &path), new.git, &steps);
    });
    let named = named.map_err(|why| why.to_string())?;
    (cx.elsewhere)(&path, &mut |new| after_a_commit(new, &mut io::sink()));
    Ok((path, named))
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
