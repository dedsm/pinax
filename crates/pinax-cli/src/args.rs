use std::ffi::OsString;
use std::fmt;
use std::str::FromStr;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use pinax_encryption::refusal::CommandClass;
use pinax_kernel::manual_table::{ManualTable, Table};

use crate::cmd::activity::ActivityArgs;
use crate::cmd::capture::CaptureArgs;
use crate::cmd::check::CheckArgs;
use crate::cmd::clone::CloneArgs;
use crate::cmd::commit::CommitArgs;
use crate::cmd::config::ConfigArgs;
use crate::cmd::day::DayArgs;
use crate::cmd::edit::{PageArgs, SetArgs, TagArgs, UnsetArgs};
use crate::cmd::encrypt::EncryptArgs;
use crate::cmd::evidence::EvidenceArgs;
use crate::cmd::find::FindArgs;
use crate::cmd::health::HealthArgs;
use crate::cmd::hook::HookArgs;
use crate::cmd::hooks::HooksArgs;
use crate::cmd::init::InitArgs;
use crate::cmd::links::LinksArgs;
use crate::cmd::log::LogArgs;
use crate::cmd::meet::MeetArgs;
use crate::cmd::milestone::MilestoneArgs;
use crate::cmd::mv::MvArgs;
use crate::cmd::new::NewArgs;
use crate::cmd::normalize::NormalizeArgs;
use crate::cmd::notify::NotifyArgs;
use crate::cmd::perf::PerfArgs;
use crate::cmd::q::QueryArgs;
use crate::cmd::reindex::ReindexArgs;
use crate::cmd::report::ReportArgs;
use crate::cmd::review::ReviewArgs;
use crate::cmd::rotate_log::RotateLogArgs;
use crate::cmd::session::SessionStartArgs;
use crate::cmd::setup::SetupArgs;
use crate::cmd::sync::SyncArgs;
use crate::cmd::task::TaskArgs;
use crate::cmd::uninstall::UninstallArgs;
use crate::cmd::version::VersionArgs;
use crate::cmd::web::WebArgs;
use crate::cmd::workspaces::{PlaceArgs, SnoozeArgs, TrackArgs, WhereArgs};
/// A local-first second brain that coding agents keep.
#[derive(Debug, Parser)]
#[command(name = "pinax", version, subcommand_required = true)]
pub struct Cli {
    /// The store for this run (before the verb), as PINAX_DIR sets it; wins over PINAX_DIR, which wins over `store` in this machine's local.toml.
    ///
    /// Taken as given, an empty value included: an empty one is refused (`--store needs a path`, exit 1).
    #[arg(long, value_name = "PATH")]
    pub store: Option<OsString>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Today's date (YYYY-MM-DD) on the clock this run uses: the authoritative "now", never inferred from the store.
    Today,
    /// The CLI's store format and the store's stamp (.pinax-version): exits 0 only when they are equal; with
    /// --stamp, writes the stamp.
    Version(VersionArgs),
    /// Mechanical template refresh: the fixed files, the manual and the missing scaffold brought up to this CLI's
    /// templates, the pages normalized, newly ignored files untracked and the index rebuilt, in one mechanical commit.
    /// --dry-run prints the plan.
    Sync(SyncArgs),
    /// The settings in force (pinax.toml, then this machine's local.toml): each value and where it came from.
    Config(ConfigArgs),
    /// The store's encryption: its state (off, plain, locked or unlocked), why, and the remedy.
    Encrypt(EncryptArgs),
    /// Repair-on-drift in place: rewrite pages' frontmatter canonically (synonyms, sorted tags, owner, references,
    /// scaffold dates) and fill empty .gitkeep files.
    Normalize(NormalizeArgs),
    /// Lint the store's internal links (broken or ambiguous [[wikilinks]] are errors, relative markdown links
    /// warnings); with --to, list the pages that link to a page instead.
    Links(LinksArgs),
    /// Validate the store (the gate): its configuration, every page's frontmatter, its links and PERSONAL.md; a
    /// locked or plain store fails.
    Check(CheckArgs),
    /// Rebuild the generated files: index.md's generated region from the pages' frontmatter, and the "Where they
    /// appear" column of mocs/people.md and mocs/orgs.md; with --check, say what is stale instead; with --staged,
    /// rebuild them from the staged tree and stage them.
    Reindex(ReindexArgs),
    /// Structured query over frontmatter: the pages passing every filter given, soonest first (--due-within N, then
    /// due), as text rows or --json.
    Q(QueryArgs),
    /// What speaks of some words, log and raw/ too; with --changed, the pages a change of a page may have left out of date.
    Find(FindArgs),
    /// Write one file under raw/inbox/ (or '-' from stdin); with --title, a named raw file instead.
    Capture(CaptureArgs),
    /// Prepend a dated entry to log.md (the date from the clock); with --for, list a page's entries instead.
    Log(LogArgs),
    /// Move log.md's older entries into log-archive/<year>.md (mechanical), and print the commit line that commits
    /// them.
    RotateLog(RotateLogArgs),
    /// Create a schema-perfect page: its kind's body skeleton (or its shape's), its path printed.
    New(NewArgs),
    /// Set one frontmatter field, coerced and validated: a page the write would break is refused.
    Set(SetArgs),
    /// Remove one optional frontmatter field.
    Unset(UnsetArgs),
    /// Mark a page done: its status, and its finished date unless it has one.
    Done(PageArgs),
    /// A page's milestones: add, reach, reopen or list them, each told by the code at the end of its line.
    Milestone(MilestoneArgs),
    /// Add and remove tags: pinax tag PAGE +a -b.
    Tag(TagArgs),
    /// Move or rename a page, rewriting the [[links]] to it store-wide; a note of raw/ leaves it only as an event
    /// page (--event).
    Mv(MvArgs),
    /// Commit only the given paths (and the --log entry), with a message that names no page.
    Commit(CommitArgs),
    /// The activity clock: each page's last substantive activity (a body or status change, a log entry naming it, an
    /// uncommitted change, else its created date) and its evidence.
    Activity(ActivityArgs),
    /// The daily view: what to pick up, and what is due, quiet or over its limit (read-only; never fetches).
    Day(DayArgs),
    /// Serve the day and its pages to this machine's browser: prints the address to open, which works once, and serves
    /// until interrupted. It writes only what you change there: a page's change is a commit, pushed as any commit is,
    /// and so is a task added, finished, opened again, dated or put under a page; the day, a
    /// page or a task can also start an agent (web.agent) in hc, which works in the store as you do.
    Web(WebArgs),
    /// Store vitals and workload tokens; exit 1 when something needs attention (2 on an internal error).
    Health(HealthArgs),
    /// Reminders of what the store needs: --show shows one when it is due, which a timer runs (`pinax setup` starts it);
    /// --claim says whether a slot is due (exit 0 and claims it, 3 not due or disabled, 1 error); --status shows the
    /// schedule, the last claimed slot and the next one.
    Notify(NotifyArgs),
    /// The read-only briefing: goals, horizon, focus, blocked, overdue, quiet and the store's upkeep; with --since,
    /// what moved in the last N days.
    Review(ReviewArgs),
    /// The commit gate's git hooks: with --install, write them and pin this store's core.hooksPath; otherwise (or
    /// with --check) say whether git runs them, repairing nothing.
    Hooks(HooksArgs),
    /// What the pre-push hook's shim runs, on the repository git runs it in.
    Hook(HookArgs),
    /// Make a new encrypted store: its manual and files, a git repository on main, git-crypt's key (encrypted to a GPG
    /// key, locked with a password with --password, or symmetric with --no-gpg), the filter, the stamp and the hooks; nothing is committed.
    Init(InitArgs),
    /// Clone a store, install its hooks, then unlock it (--key-file) or say how.
    Clone(CloneArgs),
    /// Connect your agents to the store: the skill and the hook that tells a session of it, in one folder for each
    /// (Claude Code's, and Antigravity's where it is on this machine). And start the reminders: a timer that looks
    /// whether one is due. And add the Pinax app to your menu, on Linux and on a Mac, but for who installed Pinax with
    /// Nix: it downloads Electron. Says what it would write and asks, for each of the three; with --remove, takes away
    /// what it wrote. Run it again after an update.
    Setup(SetupArgs),
    /// Take Pinax off this machine: what `pinax setup` wrote, its record of the reminders shown and of the newest Pinax it saw, what its installer wrote
    /// in your shells' settings and beside them, and the program last. Says what it would take away and asks. It takes
    /// off only a Pinax the installer put there; no store is changed, and your local.toml stays.
    Uninstall(UninstallArgs),
    /// What an agent's hook runs as a session starts: the store's health, that reports of Pinax are wanted where
    /// a person said so, and the page its folder belongs to, in the form that agent reads, from the hook's input on stdin;
    /// exit 0 whatever came of it.
    SessionStart(SessionStartArgs),
    /// Which page this folder's work belongs to: its workspace (normalised remote, root commit or path from the home)
    /// and whether a page tracks it, workspaces.md ignores or snoozes it, or it is undecided; with --hook, what a
    /// session starting there is told.
    Where(WhereArgs),
    /// Claim this repository or folder for a page: its workspace added to the page's repos.
    Track(TrackArgs),
    /// Never ask about this repository or folder again (workspaces.md).
    Ignore(PlaceArgs),
    /// Ask about this repository or folder again later: in --days N days (30 by default; workspaces.md).
    Snooze(SnoozeArgs),
    /// A meeting of a 1:1 or group series: create or refresh its page (open topics carried, promises listed).
    Meet(MeetArgs),
    /// Prepend one evidence line to a person's (or your own) evidence page; --list [--json] reads a subject's
    /// evidence (pinax.evidence/1).
    Evidence(EvidenceArgs),
    /// Performance reviews: gather a review's evidence, list the reviews, create the next one.
    Perf(PerfArgs),
    /// Your tasks, kept in the store: add, list, show, change, finish or reopen.
    Task(TaskArgs),
    /// What went wrong with Pinax: what agents wrote down of it in this store, the newest first. They write one (fault, wish
    /// or around) where a person turned it on with --on; done takes one away. A report is sent nowhere.
    Report(ReportArgs),
}

impl Command {
    pub fn commits(&self) -> bool {
        match self {
            Command::Commit(_) => true,
            Command::Sync(args) => args.commits(),
            _ => false,
        }
    }

    pub fn never_asks(&self) -> bool {
        match self {
            Command::Encrypt(args) => args.never_asks(),
            Command::Links(args) => args.never_asks(),
            Command::Find(args) => args.never_asks(),
            Command::Meet(args) => args.never_asks(),
            Command::Evidence(args) => args.never_asks(),
            Command::Perf(args) => args.never_asks(),
            Command::Q(args) => args.never_asks(),
            Command::Review(args) => args.never_asks(),
            Command::Activity(args) => args.never_asks(),
            Command::Config(args) => args.never_asks(),
            Command::Where(args) => args.never_asks(),
            Command::Task(args) => args.never_asks(),
            Command::Report(args) => args.never_asks(),
            Command::Milestone(args) => args.never_asks(),
            _ => false,
        }
    }

    pub fn class(&self) -> CommandClass {
        match self {
            Command::Today | Command::Encrypt(_) | Command::Check(_) => CommandClass::Other,
            Command::Hooks(_) | Command::Hook(_) => CommandClass::Other,
            Command::Init(_) => CommandClass::Other,
            Command::Clone(_) => CommandClass::Other,
            Command::Setup(_) | Command::Uninstall(_) | Command::SessionStart(_) => CommandClass::Other,
            Command::Where(args) => args.class(),
            Command::Task(args) => args.class(),
            Command::Report(args) => args.class(),
            Command::Milestone(args) => args.class(),
            Command::Track(_) | Command::Ignore(_) | Command::Snooze(_) => CommandClass::Writer,
            Command::Day(_) | Command::Web(_) => CommandClass::Other,
            Command::Health(_) => CommandClass::Other,
            Command::Notify(_) => CommandClass::Other,
            Command::Version(args) => args.class(),
            Command::Sync(args) => args.class(),
            Command::Config(args) => args.class(),
            Command::Normalize(_) => CommandClass::Writer,
            Command::Links(args) => args.class(),
            Command::Find(args) => args.class(),
            Command::Meet(args) => args.class(),
            Command::Evidence(args) => args.class(),
            Command::Perf(args) => args.class(),
            Command::Reindex(args) => args.class(),
            Command::Q(_) | Command::Activity(_) | Command::Review(_) => CommandClass::PageReader,
            Command::Capture(_) => CommandClass::Writer,
            Command::Log(args) => args.class(),
            Command::RotateLog(_) => CommandClass::Writer,
            Command::New(_)
            | Command::Set(_)
            | Command::Unset(_)
            | Command::Done(_)
            | Command::Tag(_)
            | Command::Mv(_)
            | Command::Commit(_) => CommandClass::Writer,
        }
    }
}

pub struct VerbsTable;

impl ManualTable for VerbsTable {
    fn name(&self) -> &'static str {
        "verbs"
    }

    fn table(&self) -> Table {
        Cli::command().get_subcommands().fold(Table::new(&["Verb", "What it does"]), |table, verb| {
            let about = verb.get_about().map(ToString::to_string).unwrap_or_default();
            let clause = about.split([':', ';']).next().unwrap_or_default().trim().trim_end_matches('.');
            table.row(vec![format!("`pinax {}`", verb.get_name()), clause.to_owned()])
        })
    }
}

pub fn one_of<T>(names: &'static [&'static str]) -> impl TypedValueParser<Value = T>
where
    T: FromStr + Clone + Send + Sync + 'static,
    T::Err: fmt::Debug,
{
    PossibleValuesParser::new(names).map(|name| name.parse().expect("a name the schema lists"))
}

#[derive(Debug)]
pub struct Invocation {
    pub cli: Cli,
    pub verb: String,
}

impl Invocation {
    pub fn parse() -> Invocation {
        let matches = Cli::command().get_matches();
        let verb = matches.subcommand_name().unwrap_or_default().to_owned();
        let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.format(&mut Cli::command()).exit());
        Invocation { cli, verb }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn each_verb_states_its_class() {
        let class = |argv: &[&str]| Cli::try_parse_from(argv).map(|c| c.command.class()).ok();
        assert_eq!(class(&["pinax", "config"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "config", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "config", "--defaults"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "encrypt", "--status"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "today"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "version"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "version", "--stamp"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "normalize"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "normalize", "a.md", "b.md"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "links"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "links", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "links", "--to", "p"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "links", "--to", "p", "--json"]), Some(CommandClass::ContractRead));
        assert_eq!(class(&["pinax", "links", "--to", "", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "find", "w"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "find", "--changed", "p", "w"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "find", "w", "--json"]), Some(CommandClass::ContractRead));
        assert_eq!(class(&["pinax", "check"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "check", "--strict", "projects/p.md"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "reindex"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "reindex", "--check"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "q"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "q", "--under", "p", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "q", "--stale", "5", "--all"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "activity"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "activity", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "capture", "x"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "capture", "--title", "t", "-"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "new", "project", "p"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "log", "x"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "log", "--for", "p"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "log", "--for", ""]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "rotate-log"]), Some(CommandClass::Writer));
        assert_eq!(
            class(&["pinax", "rotate-log", "--force", "--keep", "1", "--threshold", "9"]),
            Some(CommandClass::Writer)
        );
        assert_eq!(class(&["pinax", "set", "p", "next", "-x"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "unset", "p", "next"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "done", "p"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "milestone", "add", "p", "2027-01-31", "x"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "milestone", "done", "p", "^maaaa"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "milestone", "list", "p"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "milestone", "list", "p", "--json"]), Some(CommandClass::ContractRead));
        assert_eq!(class(&["pinax", "report"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "report", "--json"]), Some(CommandClass::ContractRead));
        assert_eq!(class(&["pinax", "report", "--off"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "report", "wish", "x"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "report", "done", "0000"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "tag", "p", "-a", "+b"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "mv", "p", "archive/p"]), Some(CommandClass::Writer));
        assert_eq!(
            class(&["pinax", "mv", "raw/n.md", "resources/n", "--event", "--parent", "p"]),
            Some(CommandClass::Writer)
        );
        assert_eq!(class(&["pinax", "encrypt"]), None, "--status is required");
    }
}
