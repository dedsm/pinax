use std::collections::BTreeSet;
use std::convert::Infallible;
use std::io::Write;

use pinax_commits::hooks::require;
use pinax_commits::reindex_staged::reindex_staged;
use pinax_commits::writeset;
use pinax_config::resolved::Resolved;
use pinax_config::validate::BuiltinFields;
use pinax_encryption::refusal::CommandClass;
use pinax_fs::machine::local_toml;
use pinax_fs::store::is_dir;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::notes::{news, untold};
use pinax_lifecycle::ports::SyncRepo as _;
use pinax_lifecycle::sync_apply::{Owners, Stopped, Store, sync};
use pinax_lifecycle::sync_plan::{Codes, Plan, gap, refuse_newer};
use pinax_lifecycle::version::store_version;
use pinax_links::blanking::texts;
use pinax_pages::milestones::coded;
use pinax_pages::normalize::{Target, normalize};
use pinax_pages::ports::PageUniverse;
use pinax_pages::validate::pages;

use super::check::judged;
use super::hook::sends;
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

struct Listed(Vec<RelPath>);

impl PageUniverse for Listed {
    fn files(&self) -> Vec<RelPath> {
        self.0.clone()
    }
}

pub fn run(args: &SyncArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    cx.repository()?;
    let gap = gap(&store_version(cx.files))?;
    refuse_newer(cx.files)?;
    let is_dir = |dir: &RelPath| is_dir(&cx.store.join(dir.as_str()));
    let present = cx.universe.files();
    let plan = Plan::make(gap, template()?, cx.files, &present, &is_dir).giving(codes(cx, &present)?);
    let to_check = plan.to_check(cx.files, &present);
    let news = news(&untold(cx.files), cx.installed);
    if args.dry_run {
        write!(out, "{}", plan.dry_run())?;
        by_hand(cx, out)?;
        write!(out, "{to_check}{news}")?;
        return Ok(0);
    }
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
        sends: &|said| sends(cx.git, cx.hook_push, said),
        warm: &|| activity::warm(cx),
    };
    let store = Store { files: cx.files, writer: cx.writer, clock: cx.clock, is_dir: &is_dir };
    match sync(&plan, &store, cx.git, &owners, out, err) {
        Ok(synced) => {
            by_hand(cx, out)?;
            write!(out, "{to_check}{news}")?;
            Ok(synced.exit_status())
        }
        Err(Stopped::Refused(refusal)) => Err(Stop::Refused(refusal)),
        Err(Stopped::Output(error)) => Err(Stop::Output(error)),
    }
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

fn by_hand(cx: &Context<'_>, out: &mut dyn Write) -> std::io::Result<()> {
    let Some(path) = local_toml(cx.config_home, cx.home) else { return Ok(()) };
    let Ok(bytes) = cx.machine.read_local() else { return Ok(()) };
    let text = String::from_utf8_lossy(&bytes);
    let local = Resolved::resolve(None, Some(&text), cx.store, cx.machine, BuiltinFields(&[]));
    for leftover in local.leftovers() {
        writeln!(out, "delete by hand: {}: {leftover}", path.display())?;
    }
    Ok(())
}
