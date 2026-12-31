use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pinax_exec::tool::Tool;
use pinax_fs::home::DiskHome;
use pinax_fs::machine::{config_folder, data_folder};
use pinax_lifecycle::ports::{Electron, PersonHome, Timer};
use pinax_lifecycle::reminders::{self, Service};
use pinax_lifecycle::setup::{Act, NOTHING_THERE, Part, Question, Said, is_yes};
use pinax_lifecycle::updates::{OfSetup, Renewed, Updated, Wants, notes};
use pinax_lifecycle::version::Build;
use pinax_lifecycle::{agents, app};
use pinax_timer::launchd::Launchd;
use pinax_timer::systemd::Systemd;
use semver::Version;

use super::hooks::program;
use super::{Context, Ran, Stop, in_the_home};

#[derive(Debug, clap::Args)]
pub struct SetupArgs {
    /// Take away what `pinax setup` wrote, and nothing else.
    #[arg(long)]
    pub remove: bool,
    /// Do it without asking. It does not add the Pinax app unless `--app` says so, since that downloads Electron; it
    /// brings one that is there up to date.
    #[arg(long)]
    pub yes: bool,
    /// Add the Pinax app to your menu, or bring it up to date, without asking about it. It downloads Electron from its
    /// makers. The rest is asked as ever, unless `--yes` is there too.
    #[arg(long, conflicts_with = "remove")]
    pub app: bool,
    /// Leave the reminders as they are, without asking: they are neither started nor taken away.
    #[arg(long, conflicts_with = "remove")]
    pub no_reminders: bool,
    /// Bring what `pinax setup` wrote up to date after Pinax was updated from this version, and add nothing. It asks
    /// nothing. The page of `pinax web` does this when it updates Pinax.
    #[arg(long, value_name = "VERSION", conflicts_with_all = ["remove", "yes", "app", "no_reminders"])]
    pub updated_from: Option<Version>,
}

impl SetupArgs {
    fn without_asking(&self) -> String {
        let given =
            [("--remove", self.remove), ("--yes", true), ("--app", self.app), ("--no-reminders", self.no_reminders)];
        given.into_iter().filter(|(_, is_given)| *is_given).map(|(option, _)| option).collect::<Vec<_>>().join(" ")
    }

    fn says_yes_to(&self, question: Question) -> bool {
        self.yes || self.app && matches!(question, Question::AddTheApp | Question::UpdateTheApp)
    }
}

pub fn run(args: &SetupArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if let Some(from) = &args.updated_from {
        return after_an_update(from, cx, out, err);
    }
    let root = root(cx)?;
    let home = DiskHome::new(root);
    let act = if args.remove { Act::Remove } else { Act::Write };
    let pinax = program(cx)?;
    let timer = timer(cx.timers, &home, pinax);
    let agents = agents::Plan::new(act, &home, pinax);
    let reminders = reminders::Plan::new(act, cx.timers.0, &home, timer.as_ref(), pinax, &(cx.tools_in)(), &timed(cx));
    let of_the_app = AppHomes::new(cx, root);
    let mut parts: Vec<&dyn Part> = vec![&agents, &reminders];
    let is_nix_s = app::is_nix_s_to_add(&(cx.installed)(), &parts);
    let app = of_the_app
        .as_ref()
        .map(|homes| homes.plan(act, cx.electron.as_ref(), pinax))
        .filter(|_| args.remove || !is_nix_s);
    if args.no_reminders {
        parts.pop();
    }
    parts.extend(app.as_ref().map(|app| app as &dyn Part));
    let mut is_whole = true;
    for part in &parts {
        is_whole &= say(&part.stands(), out, err)?;
    }
    if args.no_reminders {
        writeln!(out, "{}", reminders::LEFT_AS_THEY_ARE)?;
    }
    if args.app && app.is_none() {
        is_whole &= say(&[app::why_it_is_not_added(is_nix_s)], out, err)?;
    }
    let is_kept = parts.iter().any(|part| part.is_kept());
    if let Some(app) = app.as_ref().filter(|app| app.is_offered() && !args.app && (args.yes || !cx.stdin_tty)) {
        writeln!(out, "{}", app.how_it_is_added())?;
        parts.pop();
    }
    let changing: Vec<_> = parts.into_iter().filter(|part| !part.proposed().is_empty()).collect();
    if args.remove && changing.is_empty() && !is_kept {
        writeln!(out, "{NOTHING_THERE}")?;
    }
    let is_all_answered = changing.iter().all(|part| args.says_yes_to(part.question()));
    if !(is_all_answered || cx.stdin_tty) {
        for part in changing {
            propose(part, out)?;
        }
        let flags = args.without_asking();
        let said = act.refused();
        writeln!(err, "pinax: {said}: there is no terminal to ask on. `pinax setup {flags}` does it without asking")?;
        return Ok(2);
    }
    for part in changing {
        if args.says_yes_to(part.question()) || is_agreed(part, out)? {
            if let Some(line) = part.begins() {
                writeln!(out, "{line}")?;
                out.flush()?;
            }
            is_whole &= say(&part.carry_out(), out, err)?;
        } else {
            writeln!(out, "{}", part.refused())?;
        }
    }
    Ok(u8::from(!is_whole))
}

fn root<'a>(cx: &Context<'a>) -> Result<&'a Path, Stop> {
    cx.home.ok_or_else(|| Stop::Failed("no home directory, so no place for an agent's folder".to_owned()))
}

// D-108
fn after_an_update(from: &Version, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let (parts, said): (Vec<_>, Vec<_>) = Renews::of(cx)?.renews(&Wants::All).into_iter().unzip();
    if said.is_empty() {
        writeln!(out, "{NOTHING_THERE}")?;
    }
    let noted = notes(cx.looks.as_ref(), &Updated::new(from.clone(), Build::running().version, parts));
    let is_whole = say(&said, out, err)?;
    noted.map_err(Stop::Failed)?;
    Ok(u8::from(!is_whole))
}

pub(super) struct Renews {
    home: DiskHome,
    pinax: String,
    timers: (Service, Tool),
    tools_in: Vec<PathBuf>,
    timed: String,
    app: Option<AppHomes>,
    electron: Arc<dyn Electron + Send + Sync>,
}

impl Renews {
    pub(super) fn of(cx: &Context<'_>) -> Result<Renews, Stop> {
        let root = root(cx)?;
        let (service, tool) = cx.timers;
        Ok(Renews {
            home: DiskHome::new(root),
            pinax: program(cx)?.to_owned(),
            timers: (service, tool.clone()),
            tools_in: (cx.tools_in)(),
            timed: timed(cx),
            app: AppHomes::new(cx, root),
            electron: Arc::clone(cx.electron),
        })
    }

    fn asks<T>(&self, asks: impl FnOnce(&agents::Plan<'_>, &reminders::Plan<'_>, Option<&app::Plan<'_>>) -> T) -> T {
        let Renews { home, pinax, timers: (service, tool), tools_in, timed, app, electron } = self;
        let act = Act::Write;
        let timer = timer((*service, tool), home, pinax);
        let agents = agents::Plan::new(act, home, pinax);
        let reminders = reminders::Plan::new(act, *service, home, timer.as_ref(), pinax, tools_in, timed);
        let app = app.as_ref().map(|app| app.plan(act, electron.as_ref(), pinax));
        asks(&agents, &reminders, app.as_ref())
    }

    pub(super) fn there(&self) -> Vec<OfSetup> {
        self.asks(|agents, reminders, app| {
            agents.there().chain(reminders.there()).chain(app.and_then(app::Plan::there)).collect()
        })
    }

    pub(super) fn renews(&self, wants: &Wants<'_>) -> Vec<(Renewed, Said)> {
        self.asks(|agents, reminders, app| {
            let agents = agents.renews(wants).into_iter();
            agents.chain(reminders.renews(wants)).chain(app.and_then(|app| app.renews(wants))).collect()
        })
    }
}

pub(super) struct AppHomes {
    system: app::System,
    programs: DiskHome,
    settings: DiskHome,
    machine: DiskHome,
}

impl AppHomes {
    pub(super) fn new(cx: &Context<'_>, home: &Path) -> Option<AppHomes> {
        let system = cx.system?;
        let settings = config_folder(cx.config_home, Some(home))?;
        let folders = system.folders(home, data_folder(cx.data_home, home), settings);
        Some(AppHomes {
            system,
            programs: DiskHome::new(&folders.programs),
            settings: DiskHome::new(&folders.settings),
            machine: DiskHome::new(Path::new("/")),
        })
    }

    pub(super) fn plan<'h>(&'h self, act: Act, electron: &'h dyn Electron, pinax: &str) -> app::Plan<'h> {
        let places = app::Places { programs: &self.programs, settings: &self.settings, machine: &self.machine };
        app::Plan::new(act, self.system, places, electron, pinax)
    }
}

pub(super) fn timer((service, tool): (Service, &Tool), home: &DiskHome, pinax: &str) -> Box<dyn Timer> {
    match service {
        Service::Systemd => Box::new(Systemd::new(tool.clone(), reminders::name())),
        Service::Launchd => {
            let agent = service.files(pinax, &[]).first().map(|(path, _)| home.shown(path)).unwrap_or_default();
            Box::new(Launchd::new(tool.clone(), reminders::name(), agent))
        }
    }
}

pub(super) fn propose(part: &dyn Part, out: &mut dyn Write) -> io::Result<()> {
    part.proposed().iter().try_for_each(|line| writeln!(out, "{line}"))
}

fn is_agreed(part: &dyn Part, out: &mut dyn Write) -> io::Result<bool> {
    propose(part, out)?;
    says_yes(&part.asks(), out)
}

pub(super) fn says_yes(question: &str, out: &mut dyn Write) -> io::Result<bool> {
    Ok(answered(question, out)?.unwrap_or(false))
}

pub(super) fn answered(question: &str, out: &mut dyn Write) -> io::Result<Option<bool>> {
    write!(out, "{question} [y/N] ")?;
    out.flush()?;
    let mut answer = String::new();
    let read = io::stdin().lock().read_line(&mut answer)?;
    Ok((read > 0).then(|| is_yes(&answer)))
}

pub(super) fn say(said: &[Said], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<bool> {
    for one in said {
        match one {
            Said::Out(line) => writeln!(out, "{line}")?,
            Said::LeftOut(line) => writeln!(err, "pinax: {line}")?,
        }
    }
    Ok(!said.iter().any(|one| matches!(one, Said::LeftOut(_))))
}

pub(super) fn timed(cx: &Context<'_>) -> String {
    in_the_home(cx, cx.store_with_no_variable.unwrap_or(cx.store))
}
