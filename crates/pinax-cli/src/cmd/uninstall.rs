use std::io::Write;
use std::path::{Path, PathBuf};

use pinax_commits::hooks::written;
use pinax_encryption::ports::{Checkout, RepoProbe};
use pinax_fs::home::DiskHome;
use pinax_fs::machine::{config_folder, local_toml};
use pinax_fs::store::{DiskStore, store_key};
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_lifecycle::notes::Installed;
use pinax_lifecycle::ports::PersonHome;
use pinax_lifecycle::setup::{Act, Part, Said};
use pinax_lifecycle::uninstall::{self, AGAIN, DONE, Places, QUESTION};
use pinax_lifecycle::version::STAMP;
use pinax_lifecycle::{agents, reminders};

use super::hooks::program;
use super::setup::{AppHomes, propose, say, says_yes, timed, timer};
use super::{Context, Ran, Stop};
use crate::root::DEFAULT_STORE;

#[derive(Debug, clap::Args)]
pub struct UninstallArgs {
    /// Do it without asking.
    #[arg(long)]
    pub yes: bool,
}

pub fn run(args: &UninstallArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let no_home = || Stop::Failed("no home directory, so nothing of an installer's".to_owned());
    let root = cx.home.ok_or_else(no_home)?;
    let pinax = program(cx)?;
    let home = DiskHome::new(root);
    let config = DiskHome::new(&config_folder(cx.config_home, cx.home).ok_or_else(no_home)?);
    let Installed::ByTheScript { folder } = (cx.installed)() else {
        writeln!(err, "pinax: {}", uninstall::not_the_installers(pinax))?;
        return Ok(1);
    };
    let folder = DiskHome::new(&folder);
    let zsh = cx.zsh_home.filter(|zsh| store_key(zsh) != store_key(root)).map(DiskHome::new);
    let zsh = zsh.as_ref().map(|zsh| zsh as &dyn PersonHome);
    let installer = uninstall::Plan::new(Places { root, home: &home, config: &config, zsh, program: &folder });
    let timer = timer(cx.timers, &home, pinax);
    let agents = agents::Plan::new(Act::Remove, &home, pinax);
    let reminders =
        reminders::Plan::new(Act::Remove, cx.timers.0, &home, timer.as_ref(), pinax, &(cx.tools_in)(), &timed(cx));
    let of_the_app = AppHomes::new(cx, root);
    let app = of_the_app.as_ref().map(|homes| homes.plan(Act::Remove, cx.electron.as_ref(), pinax));
    let mut parts: Vec<&dyn Part> = vec![&agents, &reminders];
    parts.extend(app.as_ref().map(|app| app as &dyn Part));
    for part in &parts {
        say(&part.stands(), out, err)?;
    }
    if parts.iter().any(|part| part.is_out_of_reach()) {
        writeln!(err, "pinax: {}. {AGAIN}", Act::Remove.refused())?;
        return Ok(1);
    }
    if !args.yes {
        for part in &parts {
            propose(*part, out)?;
        }
        for record in kept(cx) {
            writeln!(out, "{}", record.says("would be taken away"))?;
        }
        installer.proposed().iter().try_for_each(|line| writeln!(out, "{line}"))?;
    }
    for line in what_stays(cx, root) {
        writeln!(out, "{line}")?;
    }
    if !(args.yes || cx.stdin_tty) {
        let said = Act::Remove.refused();
        writeln!(err, "pinax: {said}: there is no terminal to ask on. `pinax uninstall --yes` does it without asking")?;
        return Ok(2);
    }
    if !(args.yes || says_yes(QUESTION, out)?) {
        writeln!(out, "{}", Act::Remove.refused())?;
        return Ok(0);
    }
    let mut is_whole = true;
    for part in parts {
        is_whole &= say(&part.carry_out(), out, err)?;
    }
    is_whole &= say(&forgotten(cx), out, err)?;
    if !(is_whole && say(&installer.carry_out(), out, err)?) {
        writeln!(err, "pinax: {AGAIN}")?;
        return Ok(1);
    }
    writeln!(out, "{DONE}")?;
    Ok(0)
}

struct Record<'a> {
    what: &'static str,
    path: PathBuf,
    forget: Box<dyn Fn() -> Result<(), String> + 'a>,
}

fn kept<'a>(cx: &'a Context<'_>) -> Vec<Record<'a>> {
    let mut kept = Vec::new();
    if cx.ledger.is_there() {
        let ledger = cx.ledger.path();
        let path = ledger.parent().map(Path::to_path_buf).unwrap_or(ledger);
        let forget = Box::new(|| cx.ledger.forget().map_err(|why| why.to_string()));
        kept.push(Record { what: "reminders shown", path, forget });
    }
    if cx.looks.is_there() {
        let forget = Box::new(|| cx.looks.forget());
        kept.push(Record { what: "the newest Pinax that was seen", path: cx.looks.path(), forget });
    }
    kept
}

impl Record<'_> {
    fn says(&self, is: &str) -> String {
        format!("{}: {} — {is}", self.what, self.path.display())
    }
}

fn forgotten(cx: &Context<'_>) -> Vec<Said> {
    let forget = |record: Record<'_>| match (record.forget)() {
        Ok(()) => Said::Out(record.says("taken away")),
        Err(why) => Said::LeftOut(record.says(&format!("left out: {why}"))),
    };
    kept(cx).into_iter().map(forget).collect()
}

fn what_stays(cx: &Context<'_>, home: &Path) -> Vec<String> {
    let mut stays = Vec::new();
    if cx.machine.read_local() != Err(ReadError::Missing) {
        stays.extend(local_toml(cx.config_home, cx.home).map(|local| uninstall::settings_stay(&local)));
    }
    let usual = home.join(DEFAULT_STORE);
    let another = Some(cx.store).filter(|store| store_key(store) != store_key(&usual));
    for store in [usual.as_path()].into_iter().chain(another) {
        let repo = cx.git.at_folder(store.to_path_buf());
        let is_store = DiskStore::new(store).read_raw(&STAMP).is_ok();
        if is_store && let Checkout::Repository { has_key } = repo.checkout() {
            stays.push(uninstall::store_stays(store, has_key, &written(&repo)));
        }
    }
    stays
}
