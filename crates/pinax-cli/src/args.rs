use std::ffi::OsString;
use std::path::PathBuf;

use std::fmt;
use std::str::FromStr;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{ArgGroup, CommandFactory, FromArgMatches, Parser, Subcommand};
use pinax_attention::token::Class;
use pinax_capture::rotate::{KEEP_ENTRIES, MAX_LINES};
use pinax_encryption::refusal::CommandClass;
use pinax_kernel::manual_table::{ManualTable, Table};
use pinax_lifecycle::agents::Agent;
use pinax_meetings::evidence::Flags as EvidenceFlags;
use pinax_meetings::perf::Flags as PerfFlags;
use pinax_meetings::series::Flags;
use pinax_pages::new::Request;
use pinax_pages::schema::{Attention, Horizon, Kind, Status};
use pinax_pages::shapes::{DigestOf, Event, Org, Person, ShapeCreator};
use pinax_tasks::edit::Mark;
use pinax_workspaces::file::SNOOZE_DAYS;

/// A local-first second brain that coding agents keep.
#[derive(Debug, Parser)]
#[command(name = "pinax", version, subcommand_required = true)]
pub struct Cli {
    /// The store for this run (before the verb), as PINAX_DIR sets it; wins over PINAX_DIR.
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
    /// and so is a task added, finished, opened again, dated or put under a page, on the tasks' own branch; the day, a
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
    /// key, or symmetric with --no-gpg), the filter, the stamp and the hooks; nothing is committed.
    Init(InitArgs),
    /// Clone a store, install its hooks, then unlock it (--key-file) or say how.
    Clone(CloneArgs),
    /// Connect your agents to the store: the skill and the hook that tells a session of it, in one folder for each (Claude
    /// Code's, and Antigravity's where it is on this machine). And start the reminders: a timer that looks whether one
    /// is due. Says what it would write and asks, for each of the two; with --remove, takes away what it wrote. Run it
    /// again after an update.
    Setup(SetupArgs),
    /// What an agent's hook runs as a session starts: the store's health and the page its folder belongs to, in the
    /// form that agent reads, from the hook's input on stdin; exit 0 whatever came of it.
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
}

impl Command {
    pub fn commits(&self) -> bool {
        match self {
            Command::Commit(_) => true,
            Command::Sync(args) => !args.dry_run,
            _ => false,
        }
    }

    pub fn never_asks(&self) -> bool {
        match self {
            Command::Encrypt(args) => args.json,
            Command::Links(args) => args.json,
            Command::Meet(args) => args.json,
            Command::Evidence(args) => args.json,
            Command::Perf(args) => args.json,
            Command::Q(args) => args.json,
            Command::Review(args) => args.json,
            Command::Activity(args) => args.json || args.warm,
            Command::Config(args) => args.json,
            Command::Where(args) => args.json || args.hook,
            Command::Task(args) => match &args.command {
                TaskCommand::List(args) => args.json,
                TaskCommand::Show(args) => args.json,
                _ => false,
            },
            _ => false,
        }
    }

    pub fn class(&self) -> CommandClass {
        match self {
            Command::Today | Command::Encrypt(_) | Command::Check(_) => CommandClass::Other,
            Command::Hooks(_) | Command::Hook(_) => CommandClass::Other,
            Command::Init(_) => CommandClass::Other,
            Command::Clone(_) => CommandClass::Other,
            Command::Setup(_) | Command::SessionStart(_) => CommandClass::Other,
            Command::Where(args) if args.hook => CommandClass::Other,
            Command::Where(_) => CommandClass::PageReader,
            Command::Task(args) => match args.command {
                TaskCommand::List(_) | TaskCommand::Show(_) => CommandClass::PageReader,
                _ => CommandClass::Writer,
            },
            Command::Track(_) | Command::Ignore(_) | Command::Snooze(_) => CommandClass::Writer,
            Command::Day(_) | Command::Web(_) => CommandClass::Other,
            Command::Health(_) => CommandClass::Other,
            Command::Notify(_) => CommandClass::Other,
            Command::Version(args) if args.stamp => CommandClass::Writer,
            Command::Sync(args) if args.dry_run => CommandClass::PageReader,
            Command::Sync(_) => CommandClass::Writer,
            Command::Version(_) => CommandClass::Other,
            Command::Config(args) if args.defaults => CommandClass::Other,
            Command::Config(_) => CommandClass::PageReader,
            Command::Normalize(_) => CommandClass::Writer,
            Command::Links(args) if args.page().is_some() && args.json => CommandClass::ContractRead,
            Command::Links(_) => CommandClass::PageReader,
            Command::Meet(args) if args.reads() && args.json => CommandClass::ContractRead,
            Command::Meet(args) if args.reads() => CommandClass::PageReader,
            Command::Meet(_) => CommandClass::Writer,
            Command::Evidence(args) if args.list && args.json => CommandClass::ContractRead,
            Command::Evidence(args) if args.list => CommandClass::PageReader,
            Command::Evidence(_) => CommandClass::Writer,
            Command::Perf(args) if args.list && args.json => CommandClass::ContractRead,
            Command::Perf(args) if args.list => CommandClass::PageReader,
            Command::Perf(args) if args.new || args.write => CommandClass::Writer,
            Command::Perf(_) => CommandClass::PageReader,
            Command::Reindex(args) if args.check && !args.staged => CommandClass::PageReader,
            Command::Reindex(_) => CommandClass::Writer,
            Command::Q(_) | Command::Activity(_) | Command::Review(_) => CommandClass::PageReader,
            Command::Capture(_) => CommandClass::Writer,
            Command::Log(args) if args.page().is_some() => CommandClass::PageReader,
            Command::Log(_) => CommandClass::Writer,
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

#[derive(Debug, clap::Args)]
pub struct VersionArgs {
    /// Write the stamp: .pinax-version, at the format this CLI writes.
    #[arg(long)]
    pub stamp: bool,
}

#[derive(Debug, clap::Args)]
pub struct SyncArgs {
    /// Print the plan, change nothing.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Debug, clap::Args)]
#[command(group(
    ArgGroup::new("mode").required(true).args(["status", "unlock", "lock", "verify_key", "repoint", "deep"])
))]
pub struct EncryptArgs {
    /// Unlocked, locked or plain, why, and the remedy.
    #[arg(long)]
    pub status: bool,
    /// Install the key (from --key-file, the one here, a linked worktree's main checkout, or the store's GPG
    /// recipients through gpg) and decrypt the working files.
    #[arg(long)]
    pub unlock: bool,
    /// Make the working tree ciphertext again and remove the key from this checkout.
    #[arg(long)]
    pub lock: bool,
    /// Check that each GPG recipient of the store decrypts to this checkout's key.
    #[arg(long)]
    pub verify_key: bool,
    /// Point the git-crypt filter at git-crypt by its absolute path again, and require it.
    #[arg(long)]
    pub repoint: bool,
    /// The state, then the gate's findings over every ref's history (P1) and the attribute sources (G5).
    #[arg(long)]
    pub deep: bool,
    /// With --status or --deep: as JSON.
    #[arg(long)]
    pub json: bool,
    /// With --unlock: the git-crypt key file to unlock with.
    #[arg(long, value_name = "F")]
    pub key_file: Option<PathBuf>,
}

#[derive(Debug, clap::Args)]
pub struct NormalizeArgs {
    /// The files to normalize, from the working directory; none: every page, and every empty .gitkeep.
    pub paths: Vec<PathBuf>,
}

#[derive(Debug, clap::Args)]
pub struct LinksArgs {
    /// List the pages linking to PAGE (a slug or a path) instead of linting.
    #[arg(long, value_name = "PAGE")]
    pub to: Option<String>,
    /// Relative markdown links (warnings) fail the lint too.
    #[arg(long)]
    pub strict: bool,
    /// The lint's errors and warnings as JSON; with --to, the pinax.links/1 document.
    #[arg(long)]
    pub json: bool,
}

impl LinksArgs {
    pub fn page(&self) -> Option<&str> {
        self.to.as_deref().filter(|to| !to.is_empty())
    }
}

#[derive(Debug, clap::Args)]
pub struct MeetArgs {
    /// A series ID, or the person a 1:1 series is with.
    pub reference: Option<String>,
    /// The meeting's date (default: today; with --topic, the next meeting).
    #[arg(long, value_name = "YYYY-MM-DD|today")]
    pub date: Option<String>,
    /// Add a topic to the series' next meeting (the earliest planned page, else the date its cadence gives; created
    /// when it does not exist).
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub topic: Option<String>,
    /// Read only: last and next, open topics, promises, last decisions.
    #[arg(long, group = "meet_read")]
    pub prep: bool,
    /// Read only: the series' meetings, newest first.
    #[arg(long, group = "meet_read")]
    pub list: bool,
    /// Read only: every series, with where each stands.
    #[arg(long, group = "meet_read")]
    pub series: bool,
    /// With --series, --prep or --list: the document (pinax.series/2, pinax.prep/3, pinax.meetings/1).
    #[arg(long)]
    pub json: bool,
}

impl MeetArgs {
    pub fn reads(&self) -> bool {
        self.prep || self.list || self.series
    }

    pub fn named(&self) -> Option<&str> {
        self.reference.as_deref().filter(|r| !r.is_empty())
    }
}

#[derive(Debug, clap::Args)]
pub struct TaskArgs {
    #[command(subcommand)]
    pub command: TaskCommand,
}

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    /// Add one task; its text is kept as given.
    Add(AddTaskArgs),
    /// The open tasks, oldest first; every filter given must keep a task.
    List(ListArgs),
    /// Finish a task.
    Done(TaskIdArgs),
    /// Start a task.
    Start(TaskIdArgs),
    /// Stop a started task.
    Stop(TaskIdArgs),
    /// Make a finished task open again, as it was before it was finished.
    Reopen(TaskIdArgs),
    /// Change a task's text, marks, person, page, due date, tags or notes.
    Set(SetTaskArgs),
    /// Print one task whole, open or finished: what list prints for it, its state, when it was made, its other
    /// fields and its notes.
    Show(ShowTaskArgs),
}

#[derive(Debug, clap::Args)]
pub struct TaskIdArgs {
    /// The task: its permanent id or a start of it of eight characters or more, with task: before it or not.
    pub id: String,
}

#[derive(Debug, clap::Args)]
pub struct ShowTaskArgs {
    /// The task, as `task done` takes it.
    pub id: String,
    /// The document (pinax.task/1).
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, clap::Args)]
pub struct Marks {
    /// You owe it to the person: the tag tasks.owed_tag names.
    #[arg(long, conflicts_with = "waiting")]
    pub owed: bool,
    /// The person owes it to you: the tag tasks.waiting_tag names.
    #[arg(long)]
    pub waiting: bool,
}

impl Marks {
    pub fn mark(&self) -> Option<Mark> {
        match (self.owed, self.waiting) {
            (true, _) => Some(Mark::Owed),
            (_, true) => Some(Mark::Waiting),
            _ => None,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct AddTaskArgs {
    /// What is to be done, on one line.
    pub text: String,
    #[command(flatten)]
    pub marks: Marks,
    /// The person it is with: their tag is put.
    #[arg(long, value_name = "PERSON")]
    pub with: Option<String>,
    /// The page it is tied to.
    #[arg(long, value_name = "P")]
    pub page: Option<String>,
    /// When it is due.
    #[arg(long, value_name = "YYYY-MM-DD|today")]
    pub due: Option<String>,
    /// A tag to put (repeatable).
    #[arg(long, value_name = "T")]
    pub tag: Vec<String>,
    /// Its notes, of any number of lines: `pinax task show` and its screen in the web app alone show them.
    #[arg(long, value_name = "TEXT")]
    pub note: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct SetTaskArgs {
    /// The task, as `task done` takes it.
    pub id: String,
    /// What it says, on one line, in place of what it said.
    #[arg(long, value_name = "TEXT")]
    pub text: Option<String>,
    #[command(flatten)]
    pub marks: Marks,
    /// The person it is with, in place of who it was; none: nobody.
    #[arg(long, value_name = "PERSON|none")]
    pub with: Option<String>,
    /// The page it is tied to; none: no page.
    #[arg(long, value_name = "P|none")]
    pub page: Option<String>,
    /// When it is due; none: no date.
    #[arg(long, value_name = "YYYY-MM-DD|today|none")]
    pub due: Option<String>,
    /// A tag to put (repeatable).
    #[arg(long, value_name = "T")]
    pub tag: Vec<String>,
    /// A tag to take off (repeatable).
    #[arg(long, value_name = "T")]
    pub untag: Vec<String>,
    /// Its notes, of any number of lines, in place of those it had; an empty one takes them away.
    #[arg(long, value_name = "TEXT")]
    pub note: Option<String>,
}

impl SetTaskArgs {
    pub fn any(&self) -> bool {
        self.marks.mark().is_some()
            || self.text.is_some()
            || self.note.is_some()
            || self.with.is_some()
            || self.page.is_some()
            || self.due.is_some()
            || !self.tag.is_empty()
            || !self.untag.is_empty()
    }
}

#[derive(Debug, clap::Args)]
pub struct ListArgs {
    /// Only the tasks you owe.
    #[arg(long)]
    pub owed: bool,
    /// Only the tasks owed to you.
    #[arg(long)]
    pub waiting: bool,
    /// Only the tasks with this person.
    #[arg(long, value_name = "PERSON")]
    pub with: Option<String>,
    /// Only the tasks tied to this page.
    #[arg(long, value_name = "P")]
    pub page: Option<String>,
    /// Only the tasks with this tag.
    #[arg(long, value_name = "T")]
    pub tag: Option<String>,
    /// The document (pinax.tasks/1).
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, clap::Args)]
pub struct EvidenceArgs {
    /// [<person>] "<what happened, impact>": a first word naming a person page is the subject, else it is you.
    pub words: Vec<String>,
    /// A page the line points at.
    #[arg(long, value_name = "REF")]
    pub page: Option<String>,
    /// The person it came from.
    #[arg(long = "from", value_name = "PERSON")]
    pub from_: Option<String>,
    /// The line's date (default: today).
    #[arg(long, value_name = "YYYY-MM-DD|today")]
    pub date: Option<String>,
    /// Read only: the subject's evidence lines, newest first.
    #[arg(long)]
    pub list: bool,
    /// With --list: the document (pinax.evidence/1).
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, clap::Args)]
pub struct PerfArgs {
    /// The review page to gather for; with --new, the person it is for (none: you).
    pub page: Option<String>,
    /// Keep the generated Evidence region in the review page.
    #[arg(long)]
    pub write: bool,
    /// The document (pinax.perf/2, or with --list pinax.reviews/2).
    #[arg(long)]
    pub json: bool,
    /// Read every subject's reviews.
    #[arg(long)]
    pub list: bool,
    /// Create the page the declared cycle calls for.
    #[arg(long)]
    pub new: bool,
}

#[derive(Debug, clap::Args)]
pub struct CheckArgs {
    /// The pages to check, from the working directory; none: every page, then the store's links and PERSONAL.md.
    pub paths: Vec<PathBuf>,
    /// Judge the staged tree, what the commit records: the commit gate.
    #[arg(long)]
    pub staged: bool,
    /// Warnings fail the check too.
    #[arg(long)]
    pub strict: bool,
    /// G6 only: the commit message in FILE is a generated one.
    #[arg(long, value_name = "FILE")]
    pub commit_msg: Option<PathBuf>,
    /// P1: what git's pre-push lines on stdin would send to REMOTE (the pre-push hook).
    #[arg(long, num_args = 2, value_names = ["REMOTE", "URL"])]
    pub pre_push: Option<Vec<String>>,
}

#[derive(Debug, clap::Args)]
pub struct SetArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// A settable field of the registry.
    pub field: String,
    /// Its value (it may start with a dash); `today` for a date field.
    #[arg(allow_hyphen_values = true)]
    pub value: String,
}

#[derive(Debug, clap::Args)]
pub struct UnsetArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// The field to remove: any but a required one.
    pub field: String,
}

#[derive(Debug, clap::Args)]
pub struct PageArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
}

#[derive(Debug, clap::Args)]
pub struct TagArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// The changes: +tag to add, -tag to remove.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub changes: Vec<String>,
}

#[derive(Debug, clap::Args)]
pub struct MvArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// Where it goes: <bucket>/<slug> (e.g. archive/foo); .md optional.
    pub dest: Option<String>,
    /// Adopt a note you wrote for yourself, mis-filed in raw/, as an event page.
    #[arg(long)]
    pub event: bool,
    /// With --event: the page it serves.
    #[arg(long, value_name = "P")]
    pub parent: Option<String>,
    /// Give a readable sensitive page (a series, its meetings, a review or evidence about a person) its neutral ID.
    #[arg(long)]
    pub neutral: bool,
}

#[derive(Debug, clap::Args)]
pub struct CaptureArgs {
    /// The capture, or '-' to read stdin.
    pub text: Option<String>,
    /// The capture as an option (for a caller that cannot use stdin).
    #[arg(long = "text", id = "text_option", value_name = "TEXT")]
    pub text_option: Option<String>,
    /// Write raw/YYYY-MM-DD-SLUG.md instead of an inbox capture (a source file a digest may pin; --about is its only
    /// other option).
    #[arg(long, value_name = "SLUG")]
    pub title: Option<String>,
    /// The page the capture is about: written as `about: [[<page>]]`.
    #[arg(long, value_name = "REF")]
    pub about: Option<String>,
    /// The item it is about (a path, task:<id>, …); a task's page is what it is about when --about
    /// is not given.
    #[arg(long, value_name = "ITEM")]
    pub item: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct LogArgs {
    /// The entry: `- <today> — MESSAGE`.
    pub message: Option<String>,
    /// List the entries of log.md and its archives that link to PAGE (a slug or a path) instead of writing one.
    #[arg(long = "for", value_name = "PAGE")]
    pub for_page: Option<String>,
}

impl LogArgs {
    pub fn page(&self) -> Option<&str> {
        self.for_page.as_deref().filter(|page| !page.is_empty())
    }
}

#[derive(Debug, clap::Args)]
pub struct RotateLogArgs {
    /// Rotate only when log.md is longer than LINES.
    #[arg(long, value_name = "LINES", default_value_t = MAX_LINES)]
    pub threshold: usize,
    /// The newest entries to keep in log.md.
    #[arg(long, value_name = "N", default_value_t = KEEP_ENTRIES)]
    pub keep: usize,
    /// Rotate even within the threshold.
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, clap::Args)]
pub struct ReindexArgs {
    /// Write nothing: exit 1, naming the stale files, when reindex would change any.
    #[arg(long)]
    pub check: bool,
    /// Regenerate from the staged tree and stage the result, as every commit of Pinax's does: other sessions' unsaved
    /// pages stay out.
    #[arg(long)]
    pub staged: bool,
}

#[derive(Debug, clap::Args)]
pub struct HooksArgs {
    /// Write each hook's shim and pin this store's core.hooksPath to the hooks directory, then check them.
    #[arg(long)]
    pub install: bool,
    /// Say whether git runs the hooks, naming every problem; repair nothing.
    #[arg(long)]
    pub check: bool,
}

#[derive(Debug, clap::Args)]
pub struct InitArgs {
    /// Where to make the store (absent: the store this run names); nothing may be there but an empty directory.
    pub dir: Option<PathBuf>,
    /// The GPG key git-crypt encrypts the store's key to, passed to `git-crypt add-gpg-user` as given; without it,
    /// git's user.signingkey.
    #[arg(long, value_name = "K", conflicts_with = "no_gpg")]
    pub gpg_key: Option<String>,
    /// No GPG recipient: the store's key stays symmetric, for you to export yourself (git-crypt export-key).
    #[arg(long)]
    pub no_gpg: bool,
}

#[derive(Debug, clap::Args)]
pub struct CloneArgs {
    /// The store's repository, as git clone takes it (a path is read from the working directory).
    pub url: String,
    /// Where to clone it (absent: the store this run names); nothing may be there but an empty directory.
    pub dir: Option<PathBuf>,
    /// Unlock the clone with this exported git-crypt key; without it, the clone stays locked and the next step is
    /// printed.
    #[arg(long, value_name = "F")]
    pub key_file: Option<PathBuf>,
}

#[derive(Debug, clap::Args)]
pub struct SetupArgs {
    /// Take away what `pinax setup` wrote, and nothing else.
    #[arg(long)]
    pub remove: bool,
    /// Do it without asking.
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, clap::Args)]
pub struct SessionStartArgs {
    /// The agent whose hook this is.
    #[arg(value_parser = agent())]
    pub agent: Agent,
}

#[derive(Debug, clap::Args)]
pub struct WhereArgs {
    /// The folder to resolve (default: the working directory).
    #[arg(long, value_name = "D")]
    pub dir: Option<PathBuf>,
    /// The workspace and its state as JSON.
    #[arg(long)]
    pub json: bool,
    /// What a session here should be told, or nothing (for a harness's session-start wrapper; never fails).
    #[arg(long)]
    pub hook: bool,
    /// With --hook: the session's reference, for filing it later.
    #[arg(long, value_name = "HARNESS:ID")]
    pub session: Option<String>,
    /// Every tracked, ignored and snoozed workspace.
    #[arg(long)]
    pub all: bool,
}

#[derive(Debug, clap::Args)]
pub struct PlaceArgs {
    /// The folder (default: the working directory).
    #[arg(long, value_name = "D")]
    pub dir: Option<PathBuf>,
    /// Only this subfolder of the repository (repo//path).
    #[arg(long)]
    pub subdir: bool,
}

#[derive(Debug, clap::Args)]
pub struct TrackArgs {
    /// The page that claims the workspace.
    pub page: String,
    #[command(flatten)]
    pub place: PlaceArgs,
}

#[derive(Debug, clap::Args)]
pub struct SnoozeArgs {
    #[command(flatten)]
    pub place: PlaceArgs,
    /// How many days until a session asks again.
    #[arg(long, value_name = "N", default_value_t = SNOOZE_DAYS, allow_negative_numbers = true)]
    pub days: i64,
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

#[derive(Debug, clap::Args)]
pub struct HookArgs {
    /// pre-push.
    pub name: String,
    /// git's arguments to the hook: the remote and its URL.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub rest: Vec<String>,
}

#[derive(Debug, clap::Args)]
pub struct CommitArgs {
    /// The commit message; without it one is generated from the staged paths (`projects: 2 files, log`), naming no
    /// page.
    #[arg(short = 'm', long = "message")]
    pub message: Option<String>,
    /// This session's log.md entry (dated from the clock), committed without anyone else's uncommitted entries.
    #[arg(long, value_name = "ENTRY")]
    pub log: Option<String>,
    /// The files this session wrote or moved (both sides of a move).
    pub paths: Vec<PathBuf>,
    /// Read NUL-separated store paths from stdin and make one commit of them.
    #[arg(long)]
    pub paths_from_stdin: bool,
}

#[derive(Debug, clap::Args)]
pub struct QueryArgs {
    #[arg(long, value_parser = one_of::<Status>(Status::NAMES))]
    pub status: Option<Status>,
    #[arg(long, value_parser = one_of::<Kind>(Kind::NAMES))]
    pub kind: Option<Kind>,
    /// An item of `tags` (a part of `tags` written as text).
    #[arg(long)]
    pub tag: Option<String>,
    /// Due before today and not done.
    #[arg(long)]
    pub overdue: bool,
    /// Due before DATE and not done (compared as text: `2027` is before `2027-01-01`).
    #[arg(long, value_name = "YYYY-MM-DD")]
    pub due_before: Option<String>,
    /// Dated today through DAYS from now (a due date or an unticked dated milestone), soonest first; overdue and done
    /// are left out.
    #[arg(long, value_name = "DAYS", value_parser = days, allow_negative_numbers = true)]
    pub due_within: Option<u64>,
    #[arg(long, value_parser = one_of::<Attention>(Attention::NAMES))]
    pub attention: Option<Attention>,
    /// Live work not verified within DAYS (default: ever).
    #[arg(long, value_name = "DAYS", num_args = 0..=1, default_missing_value = "0", allow_negative_numbers = true)]
    pub unverified: Option<i64>,
    /// Live work with no activity for more than DAYS (the activity clock: body, status and log, not stamps; add
    /// --all for every kind).
    #[arg(long, value_name = "DAYS", value_parser = days, allow_negative_numbers = true)]
    pub stale: Option<u64>,
    /// With --stale, don't restrict to live work.
    #[arg(long)]
    pub all: bool,
    /// Only pages whose parent chain reaches PAGE (an area's goals, their projects, and those projects' children).
    #[arg(long, value_name = "PAGE")]
    pub under: Option<String>,
    /// The rows as JSON: a list, one object a page (its reference, its slug and the frontmatter fields a list shows).
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, clap::Args)]
pub struct ActivityArgs {
    /// Build the activity cache in full (no time budget).
    #[arg(long)]
    pub warm: bool,
    /// The clock's state and each page's date and evidence as JSON.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, clap::Args)]
pub struct WebArgs {
    /// The port to serve at, from 1 to 65535 (default: a free one each run). On a computer other people use too, keep
    /// the default: one of them can serve a fixed port first and leave a page in your browser that takes the next
    /// run's key.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
    pub port: Option<u16>,
}

#[derive(Debug, clap::Args)]
pub struct DayArgs {
    /// The pinax.day/3 document.
    #[arg(long)]
    pub json: bool,
    /// Every section, not just the pick list.
    #[arg(long)]
    pub full: bool,
    /// Do not read the tasks.
    #[arg(long)]
    pub no_tasks: bool,
}

#[derive(Debug, clap::Args)]
#[command(group = ArgGroup::new("out_mode").multiple(false))]
pub struct HealthArgs {
    /// Gone-quiet threshold for every page, overriding pinax.toml and the pages' own `quiet_days` (default: each
    /// page's own).
    #[arg(long, value_name = "DAYS")]
    pub stale: Option<i64>,
    /// Skip the remote ahead/behind check's fetch.
    #[arg(long)]
    pub no_fetch: bool,
    /// The pinax.health/2 document.
    #[arg(long)]
    pub json: bool,
    /// Only tokens of this class.
    #[arg(long, value_parser = token_class())]
    pub class: Option<Class>,
    /// The SessionStart text: store lines, one Workload line, the PERSONAL.md pointer.
    #[arg(long, group = "out_mode")]
    pub hook: bool,
    /// Every token, workload first, for a notification (with notify.repeat = change: only when a token or a count
    /// changed, new ones marked `new:`).
    #[arg(long, group = "out_mode")]
    pub notify: bool,
}

#[derive(Debug, clap::Args)]
#[command(group = ArgGroup::new("mode").required(true).multiple(false))]
pub struct NotifyArgs {
    /// Exit 0 and claim the slot when one is due, 3 when none is.
    #[arg(long, group = "mode")]
    pub claim: bool,
    /// The schedule, the last claimed slot and the next one.
    #[arg(long, group = "mode")]
    pub status: bool,
    /// Claim the slot when one is due, and show what the store needs as a notification of the desktop.
    #[arg(long, group = "mode")]
    pub show: bool,
    /// With --show: the command that shows the message in the desktop's place, given it as its last argument.
    #[arg(last = true, value_name = "COMMAND", requires = "show", conflicts_with_all = ["claim", "status"])]
    pub sender: Vec<OsString>,
}

#[derive(Debug, clap::Args)]
pub struct ReviewArgs {
    /// Window mode: what moved in the last DAYS (at most a century).
    #[arg(long, value_name = "DAYS", value_parser = clap::value_parser!(i64).range(0..=36_500))]
    pub since: Option<i64>,
    /// Gone-quiet threshold for every page, overriding pinax.toml and the pages' own `quiet_days` (default: each
    /// page's own).
    #[arg(long, value_name = "DAYS")]
    pub stale: Option<i64>,
    /// How many log entries to show.
    #[arg(long, value_name = "N", default_value_t = 5)]
    pub log: usize,
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, clap::Args)]
#[command(group = ArgGroup::new("shape").multiple(false))]
pub struct NewArgs {
    #[arg(value_parser = one_of::<Kind>(Kind::NAMES))]
    pub kind: Kind,
    /// The page's slug; it may carry directories (scripts/deploy).
    pub slug: Option<String>,
    #[arg(long)]
    pub title: Option<String>,
    #[arg(long, value_parser = one_of::<Status>(Status::NAMES))]
    pub status: Option<Status>,
    #[arg(long, value_parser = one_of::<Attention>(Attention::NAMES))]
    pub attention: Option<Attention>,
    #[arg(long)]
    pub summary: Option<String>,
    /// The single next concrete move.
    #[arg(long)]
    pub next: Option<String>,
    #[arg(long)]
    pub due: Option<String>,
    /// Goals only: how far ahead the goal reaches (default quarter).
    #[arg(long, value_parser = one_of::<Horizon>(Horizon::NAMES))]
    pub horizon: Option<Horizon>,
    #[arg(long)]
    pub parent: Option<String>,
    /// Comma-separated.
    #[arg(long)]
    pub tags: Option<String>,
    /// A person page (resource + tags:[person], person skeleton).
    #[arg(long, group = "shape")]
    pub person: bool,
    /// An organisation page (resource + tags:[org]; mocs/orgs.md).
    #[arg(long, group = "shape")]
    pub org: bool,
    /// A dated note you wrote for yourself (resource + tags:[event]; the file name gets today's date; default status
    /// done).
    #[arg(long, group = "shape")]
    pub event: bool,
    /// The compiled reading of a raw/ file (resource + tags:[digest], source + sha256 pinned).
    #[arg(long, group = "shape", value_name = "RAW_FILE")]
    pub digest_of: Option<String>,
    /// A recurring 1:1 or group meeting (resource + tags:[series], a neutral ID for its name; needs --with).
    #[arg(long, group = "shape")]
    pub series: bool,
    /// With --series: the person, or a comma list of people, it is with.
    #[arg(long = "with", value_name = "P")]
    pub with_: Option<String>,
    /// With --series: how often it meets, Nd, Nw or Nm.
    #[arg(long)]
    pub cadence: Option<String>,
    /// With --series: days it may run past its next meeting before it is overdue.
    #[arg(long, value_name = "N")]
    pub grace_days: Option<String>,
    /// With --series: the tag of the tasks that belong to it.
    #[arg(long, value_name = "TAG")]
    pub task_tag: Option<String>,
    /// The dated lines collected about you, or with --subject a person (resource + tags:[evidence]; a neutral ID for
    /// a person's).
    #[arg(long, group = "shape")]
    pub evidence: bool,
    /// With --evidence or --perf-review: who it is about, a person page or me (the default).
    #[arg(long, value_name = "P")]
    pub subject: Option<String>,
    /// A performance review (resource + tags:[perf-review], one per review date: needs --due; a neutral ID for a
    /// person's, with --subject).
    #[arg(long, group = "shape")]
    pub perf_review: bool,
}

impl NewArgs {
    pub fn request(&self) -> Request {
        Request {
            kind: self.kind,
            slug: self.slug.clone(),
            title: self.title.clone(),
            status: self.status,
            attention: self.attention,
            summary: self.summary.clone(),
            next: self.next.clone(),
            due: self.due.clone(),
            horizon: self.horizon,
            parent: self.parent.clone(),
            tags: self.tags.clone(),
        }
    }

    pub fn series(&self) -> Flags<'_> {
        Flags {
            series: self.series,
            with: self.with_.as_deref(),
            cadence: self.cadence.as_deref(),
            grace_days: self.grace_days.as_deref(),
            task_tag: self.task_tag.as_deref(),
        }
    }

    pub fn perf_review(&self) -> PerfFlags<'_> {
        PerfFlags { perf_review: self.perf_review, due: self.due.as_deref(), subject: self.subject.as_deref() }
    }

    pub fn evidence(&self) -> EvidenceFlags<'_> {
        EvidenceFlags { evidence: self.evidence, subject: self.subject.as_deref(), perf_review: self.perf_review }
    }

    pub fn shape(&self) -> Option<Box<dyn ShapeCreator>> {
        if self.person {
            Some(Box::new(Person))
        } else if self.org {
            Some(Box::new(Org))
        } else if self.event {
            Some(Box::new(Event))
        } else {
            self.digest_of
                .clone()
                .filter(|raw| !raw.is_empty())
                .map(|raw| Box::new(DigestOf(raw)) as Box<dyn ShapeCreator>)
        }
    }
}

fn one_of<T>(names: &'static [&'static str]) -> impl TypedValueParser<Value = T>
where
    T: FromStr + Clone + Send + Sync + 'static,
    T::Err: fmt::Debug,
{
    PossibleValuesParser::new(names).map(|name| name.parse().expect("a name the schema lists"))
}

fn token_class() -> impl TypedValueParser<Value = Class> {
    PossibleValuesParser::new(Class::all().iter().map(|c| c.name()))
        .map(|name| Class::all().iter().copied().find(|c| c.name() == name).expect("a name the classes list"))
}

fn agent() -> impl TypedValueParser<Value = Agent> {
    PossibleValuesParser::new(Agent::ALL.map(Agent::id))
        .map(|id| Agent::ALL.into_iter().find(|agent| agent.id() == id).expect("an agent the list has"))
}

fn days(text: &str) -> Result<u64, String> {
    let n: i64 = text.parse().map_err(|_| format!("expected a whole number of days, got '{text}'"))?;
    u64::try_from(n).map_err(|_| format!("must be 0 or more, got {n}"))
}

#[derive(Debug, clap::Args)]
pub struct ConfigArgs {
    /// The resolution chain of one page's settings.
    #[arg(long, value_name = "PAGE")]
    pub page: Option<String>,
    /// Validate pinax.toml and local.toml: every error on stderr, exit 1 on any.
    #[arg(long)]
    pub check: bool,
    /// The settings in force as JSON.
    #[arg(long)]
    pub json: bool,
    /// Print the scaffold: every store key and its default, commented out (a new store's pinax.toml).
    #[arg(long)]
    pub defaults: bool,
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
    fn unverified_takes_an_optional_count_of_days() {
        let unverified = |argv: &[&str]| match Cli::try_parse_from(argv).map(|c| c.command) {
            Ok(Command::Q(args)) => Ok(args.unverified),
            Ok(other) => panic!("not q: {other:?}"),
            Err(e) => Err(e.kind()),
        };
        assert_eq!(unverified(&["pinax", "q"]), Ok(None));
        assert_eq!(unverified(&["pinax", "q", "--unverified"]), Ok(Some(0)));
        assert_eq!(unverified(&["pinax", "q", "--unverified", "--json"]), Ok(Some(0)));
        assert_eq!(unverified(&["pinax", "q", "--unverified", "7"]), Ok(Some(7)));
        assert_eq!(unverified(&["pinax", "q", "--unverified", "-1"]), Ok(Some(-1)));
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
        assert_eq!(class(&["pinax", "tag", "p", "-a", "+b"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "mv", "p", "archive/p"]), Some(CommandClass::Writer));
        assert_eq!(
            class(&["pinax", "mv", "raw/n.md", "resources/n", "--event", "--parent", "p"]),
            Some(CommandClass::Writer)
        );
        assert_eq!(class(&["pinax", "encrypt"]), None, "--status is required");
    }
}
