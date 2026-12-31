use std::collections::BTreeSet;
use std::convert::Infallible;
use std::io::Write;

use pinax_commits::hooks::require;
use pinax_commits::reindex_staged::reindex_staged;
use pinax_commits::writeset;
use pinax_config::reports::wanted;
use pinax_config::resolved::Resolved;
use pinax_config::validate::BuiltinFields;
use pinax_encryption::refusal::CommandClass;
use pinax_fs::machine::local_toml;
use pinax_fs::store::is_dir;
use pinax_fs::universe::under;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::notes::{Note, news, untold};
use pinax_lifecycle::ports::SyncRepo as _;
use pinax_lifecycle::sync_apply::{Owners, Stopped, Store, Synced, may_begin, sync};
use pinax_lifecycle::sync_plan::{Codes, Plan, gap, refuse_newer};
use pinax_lifecycle::tasks_move::{self, takes_in_a_move_made_elsewhere};
use pinax_lifecycle::version::{StoreVersion, store_version};
use pinax_links::blanking::texts;
use pinax_pages::milestones::coded;
use pinax_pages::normalize::{Target, normalize};
use pinax_pages::ports::PageUniverse;
use pinax_pages::validate::pages;

use super::check::judged;
use super::hook::sends;
use super::report::turned;
use super::setup::answered;
use super::{Context, Ran, Stop, activity, generated_files, template, unreadable};

#[derive(Debug, clap::Args)]
pub struct SyncArgs {
    /// Print the plan, change nothing.
    #[arg(long)]
    pub dry_run: bool,
}

impl SyncArgs {
    pub fn commits(&self) -> bool {
        !self.dry_run
    }

    pub fn class(&self) -> CommandClass {
        if self.dry_run { CommandClass::PageReader } else { CommandClass::Writer }
    }
}

const WHETHER: &str =
    "Should agents write down what goes wrong with Pinax? They stay in this store, and nothing is sent.";

struct Listed(Vec<RelPath>);

impl PageUniverse for Listed {
    fn files(&self) -> Vec<RelPath> {
        self.0.clone()
    }
}

pub struct Prepared {
    pub plan: Plan,
    pub to_check: Vec<RelPath>,
    pub untold: Vec<&'static Note>,
}

impl Prepared {
    pub fn of(cx: &Context<'_>, takes_in: bool) -> Result<Prepared, Stopped> {
        cx.repository()?;
        let mut version = store_version(cx.files);
        gap(&version)?;
        refuse_newer(cx.files)?;
        let mut present = cx.universe.files();
        let mut plan = planned(cx, &version, &present)?;
        if takes_in && tasks_move::wait(&version, cx.old_tasks) {
            may_begin(&plan, cx.git, &|| require(cx.git))?;
            if takes_in_a_move_made_elsewhere(cx.old_tasks)? {
                version = store_version(cx.files);
                present = cx.universe.files();
                plan = planned(cx, &version, &present)?;
            }
        }
        let plan = plan.giving(codes(cx, &present)?);
        Ok(Prepared { to_check: plan.to_check(cx.files, &present), untold: untold(cx.files), plan })
    }

    fn says(&self, cx: &Context<'_>, out: &mut dyn Write) -> std::io::Result<()> {
        for leftover in by_hand(cx) {
            writeln!(out, "{leftover}")?;
        }
        if !self.to_check.is_empty() {
            writeln!(out, "check against the new manual:")?;
        }
        for path in &self.to_check {
            writeln!(out, "  {path}")?;
        }
        write!(out, "{}", news(&self.untold, &(cx.installed)()))
    }

    pub fn carried_out(
        &self,
        cx: &Context<'_>,
        sends: &dyn Fn(&mut dyn Write),
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> Result<Synced, Stopped> {
        let generated = generated_files(cx);
        let paths = writeset::generated_files(&generated);
        let owners = Owners {
            hooks: &|| require(cx.git),
            normalize: &|paths| {
                let set = normalize(&Target::Store, &Listed(paths), cx.files, cx.clock.today())
                    .map_err(|e| unreadable(&e.path, e.error))?;
                Ok(set.writes().iter().map(|write| (write.path.clone(), write.text.clone())).collect())
            },
            reindex: &|| reindex_staged(&generated, cx.git, cx.files, cx.writer),
            generated: &paths,
            judge: &|| {
                let judged = judged(cx.git, cx);
                if judged.is_right { Ok(()) } else { Err(judged.said) }
            },
            sends,
            warm: &|| activity::warm(cx),
        };
        let store = Store {
            files: cx.files,
            writer: cx.writer,
            clock: cx.clock,
            is_dir: &|dir| is_dir(&cx.store.join(dir.as_str())),
            under: &|folder| under(cx.store, folder),
        };
        sync(&self.plan, &store, cx.git, cx.old_tasks, &owners, out, err)
    }
}

impl From<Stopped> for Stop {
    fn from(stopped: Stopped) -> Stop {
        match stopped {
            Stopped::Refused(refusal) | Stopped::HalfWay(refusal) => Stop::Refused(refusal),
            Stopped::Uncommitted(dirty) => Stop::Refused(dirty.into()),
            Stopped::Output(error) => Stop::Output(error),
        }
    }
}

pub fn run(args: &SyncArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let prepared = Prepared::of(cx, !args.dry_run)?;
    if args.dry_run {
        write!(out, "{}", prepared.plan.dry_run())?;
        prepared.says(cx, out)?;
        return Ok(0);
    }
    let synced = prepared.carried_out(cx, &|said| sends(cx.git, cx.hook_push, said), out, err)?;
    prepared.says(cx, out)?;
    asks_of_reports(cx, out, err)?;
    Ok(synced.exit_status())
}

pub fn nobody_answered(cx: &Context<'_>) -> bool {
    cx.config().is_ok_and(|config| config.errors().is_empty() && wanted(&config).is_none())
}

// D-110
fn asks_of_reports(cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if !nobody_answered(cx) {
        return Ok(0);
    }
    if !cx.stdin_tty {
        let whether = WHETHER.replacen('S', "s", 1);
        writeln!(out, "ask the person: {whether}\n  yes: pinax report --on\n  no: pinax report --off")?;
        return Ok(0);
    }
    match answered(WHETHER, out)? {
        Some(is_on) => turned(is_on, cx, out, err),
        None => Ok(0),
    }
}

fn planned(cx: &Context<'_>, version: &StoreVersion, present: &[RelPath]) -> Result<Plan, Refusal> {
    let moves = tasks_move::are_to_move(version, cx.old_tasks);
    let is_dir = |dir: &RelPath| is_dir(&cx.store.join(dir.as_str()));
    Ok(Plan::make(gap(version)?, template()?, cx.files, present, &is_dir, moves))
}

// D-101
fn codes(cx: &Context<'_>, present: &[RelPath]) -> Result<Vec<Codes>, Refusal> {
    let tracked = cx.git.tracked().map_err(|why| Refusal::new(RefusalCode::BadValue, why))?;
    let tracked: BTreeSet<RelPath> = tracked.into_iter().collect();
    let given = |path: &RelPath| {
        let text = cx.files.read_text(path).ok()?;
        let Ok(coded) = coded(&texts(&text), || Ok::<_, Infallible>(Vec::new()));
        coded.map(|coded| Codes { path: path.clone(), text: coded.text, given: coded.given.len() })
    };
    Ok(pages(present).iter().filter(|path| tracked.contains(*path)).filter_map(given).collect())
}

pub fn by_hand(cx: &Context<'_>) -> Vec<String> {
    let Some(path) = local_toml(cx.config_home, cx.home) else { return Vec::new() };
    let Ok(bytes) = cx.machine.read_local() else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let local = Resolved::resolve(None, Some(&text), cx.store, cx.machine, BuiltinFields(&[]));
    local.leftovers().iter().map(|leftover| format!("delete by hand: {}: {leftover}", path.display())).collect()
}
