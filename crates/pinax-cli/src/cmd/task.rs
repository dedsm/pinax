use std::collections::BTreeSet;
use std::io::Write;

use clap::Subcommand;
use pinax_config::resolved::Resolved;
use pinax_encryption::refusal::CommandClass;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_meetings::sensitive::set as sensitive_set;
use pinax_pages::page::stem;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_tasks::change::{Change, Keeper, Outcome, TaskError};
use pinax_tasks::edit::{Edit, Mark, Wanted, modification, new_task, person_tag, project_name};
use pinax_tasks::list::{Filter, Store};
use pinax_tasks::people::{People, Tags};
use pinax_tasks::task::{Remedy, Task};
use pinax_views::tasks::{TaskList, TaskShown};

use super::hook::after_a_change_of_tasks;
use super::meet::head;
use super::tasks_kept::{TasksKept, keep};
use super::{Context, Ran, json};

#[derive(Debug, clap::Args)]
pub struct TaskArgs {
    #[command(subcommand)]
    pub command: TaskCommand,
}

impl TaskArgs {
    pub fn never_asks(&self) -> bool {
        match &self.command {
            TaskCommand::List(args) => args.json,
            TaskCommand::Show(args) => args.json,
            _ => false,
        }
    }

    pub fn class(&self) -> CommandClass {
        match self.command {
            TaskCommand::List(_) | TaskCommand::Show(_) => CommandClass::PageReader,
            _ => CommandClass::Writer,
        }
    }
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
pub struct TaskIdArgs {
    /// The task: its permanent id or a start of it of eight characters or more, with task: before it or not.
    pub id: String,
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

const NONE: &str = "none";

fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

pub(super) fn refusal(error: TaskError) -> Refusal {
    let message = error.to_string();
    let (code, remedy) = match &error {
        TaskError::NoTask(_) => (RefusalCode::NotFound, None),
        TaskError::Ambiguous { .. } => (RefusalCode::Ambiguous, None),
        TaskError::NeedsWith(_) => (RefusalCode::MissingArgument, None),
        TaskError::Off => (RefusalCode::ContextOff, Some("set tasks.enabled = true in local.toml")),
        TaskError::Unread(unread) => (RefusalCode::BadValue, unread.remedy.as_ref().map(Remedy::as_str)),
        _ => (RefusalCode::BadValue, None),
    };
    match remedy {
        Some(remedy) => Refusal::new(code, format!("{message} — {remedy}")),
        None => Refusal::new(code, message),
    }
}

struct Run<'c, 'a> {
    cx: &'c Context<'a>,
    config: Resolved,
    pages: Vec<Node>,
}

struct Asked<'a> {
    marks: &'a Marks,
    with: Option<&'a str>,
    page: Option<&'a str>,
    due: Option<&'a str>,
    tags: &'a [String],
    untags: &'a [String],
    text: Option<&'a str>,
    note: Option<&'a str>,
    clears: bool,
}

impl<'c, 'a> Run<'c, 'a> {
    fn of(cx: &'c Context<'a>) -> Run<'c, 'a> {
        let config = cx.config().unwrap_or_else(|_| Resolved::defaults());
        let pages = store_pages(&cx.universe.files(), cx.files);
        Run { cx, config, pages }
    }

    fn keeper(&self) -> Keeper<'_> {
        self.cx.keeper(&self.config)
    }

    fn placing<T>(&self, place: impl FnOnce(&Store<'_>) -> T) -> T {
        let people = People::of(&self.pages, &self.config);
        let sensitive: BTreeSet<RelPath> = sensitive_set(&self.pages).into_keys().collect();
        let tags = Tags::of(&self.config);
        place(&Store { pages: &self.pages, people: &people, tags: &tags, sensitive: &sensitive })
    }

    fn person(&self, named: &str) -> Result<(RelPath, String), Refusal> {
        let path = self.cx.page(named)?;
        let tag = person_tag(&path, &self.pages).map_err(refusal)?;
        Ok((path, tag))
    }

    fn wanted(&self, asked: &Asked<'_>) -> Result<Wanted, Refusal> {
        let edit = |given: Option<&str>| match given {
            None => Edit::Keep,
            Some(NONE) if asked.clears => Edit::Clear,
            Some(value) => Edit::To(value.to_owned()),
        };
        let person = match edit(asked.with) {
            Edit::To(named) => Edit::To(self.person(&named)?.1),
            Edit::Clear => Edit::Clear,
            Edit::Keep => Edit::Keep,
        };
        let project = match edit(asked.page) {
            Edit::To(named) => Edit::To(project_name(&self.cx.page(&named)?, &self.pages).map_err(refusal)?),
            Edit::Clear => Edit::Clear,
            Edit::Keep => Edit::Keep,
        };
        let due = match edit(asked.due) {
            Edit::To(text) => Edit::To(
                Date::given(&text, self.cx.clock.today())
                    .map_err(|_| bad(format!("'{text}' is not YYYY-MM-DD (or 'today')")))?,
            ),
            Edit::Clear => Edit::Clear,
            Edit::Keep => Edit::Keep,
        };
        Ok(Wanted {
            mark: asked.marks.mark(),
            person,
            project,
            due,
            tags: asked.tags.to_vec(),
            untags: asked.untags.to_vec(),
            text: asked.text.map(str::to_owned),
            notes: match asked.note {
                None => Edit::Keep,
                Some("") => Edit::Clear,
                Some(notes) => Edit::To(notes.to_owned()),
            },
        })
    }
}

pub fn run(args: &TaskArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    cx.repository()?;
    let run = Run::of(cx);
    let changed = match &args.command {
        TaskCommand::List(list) => return listed(list, &run, out),
        TaskCommand::Show(show) => return shown(show, &run, out),
        TaskCommand::Add(add) => added(add, &run)?,
        TaskCommand::Done(task) => changed(&run, &task.id, &Change::Done, "done")?,
        TaskCommand::Start(task) => changed(&run, &task.id, &Change::Start, "started")?,
        TaskCommand::Stop(task) => changed(&run, &task.id, &Change::Stop, "stopped")?,
        TaskCommand::Reopen(task) => {
            let (outcome, kept) = keep(run.keeper().reopen(&task.id).map_err(refusal)?, cx).map_err(refusal)?;
            (outcome_said("reopened", &outcome), kept)
        }
        TaskCommand::Set(set) => modify(set, &run)?,
    };
    let (said, kept) = changed;
    writeln!(out, "{said}")?;
    if let Some(TasksKept { left, push: _ }) = kept {
        out.flush()?;
        if let Some(left) = left {
            writeln!(err, "pinax: {left}")?;
        }
        after_a_change_of_tasks(cx, err);
    }
    Ok(0)
}

type Changed = Result<(String, Option<TasksKept>), Refusal>;

fn added(add: &AddTaskArgs, run: &Run<'_, '_>) -> Changed {
    let wanted = run.wanted(&Asked {
        marks: &add.marks,
        with: add.with.as_deref(),
        page: add.page.as_deref(),
        due: add.due.as_deref(),
        tags: &add.tag,
        untags: &[],
        text: None,
        note: add.note.as_deref(),
        clears: false,
    })?;
    let new = new_task(&add.text, &wanted, &Tags::of(&run.config)).map_err(refusal)?;
    let (task, kept) = keep(run.keeper().add(&new).map_err(refusal)?, run.cx).map_err(refusal)?;
    Ok((said("added", &task), kept))
}

fn said(verb: &str, task: &Task) -> String {
    format!("{verb} {} {}", task.reference(), task.summary)
}

fn outcome_said(verb: &str, outcome: &Outcome) -> String {
    match outcome {
        Outcome::Done(task) => said(verb, task),
        Outcome::Already(task, how) => format!("{} {how}", task.reference()),
    }
}

fn changed(run: &Run<'_, '_>, id: &str, change: &Change, verb: &str) -> Changed {
    let (outcome, kept) = keep(run.keeper().change(id, change).map_err(refusal)?, run.cx).map_err(refusal)?;
    Ok((outcome_said(verb, &outcome), kept))
}

fn modify(args: &SetTaskArgs, run: &Run<'_, '_>) -> Changed {
    if !args.any() {
        return Err(Refusal::new(
            RefusalCode::MissingArgument,
            "set needs a flag saying what to change: --text, --owed, --waiting, --with, --page, --due, --tag, --untag or --note",
        ));
    }
    let keeper = run.keeper();
    let task = keeper.find(&args.id).map_err(refusal)?;
    let wanted = run.wanted(&Asked {
        marks: &args.marks,
        with: args.with.as_deref(),
        page: args.page.as_deref(),
        due: args.due.as_deref(),
        tags: &args.tag,
        untags: &args.untag,
        text: args.text.as_deref(),
        note: args.note.as_deref(),
        clears: true,
    })?;
    let tags = Tags::of(&run.config);
    let people = People::of(&run.pages, &run.config);
    let change = Change::Modify(modification(&task, &wanted, &tags, &people).map_err(refusal)?);
    changed(run, &args.id, &change, "changed")
}

fn listed(args: &ListArgs, run: &Run<'_, '_>, out: &mut dyn Write) -> Ran {
    let tags = Tags::of(&run.config);
    for (given, mark) in [(args.owed, Mark::Owed), (args.waiting, Mark::Waiting)] {
        if given {
            mark.tag(&tags).map_err(refusal)?;
        }
    }
    let filter = Filter {
        owed: args.owed,
        waiting: args.waiting,
        with: args.with.as_deref().map(|p| run.person(p)).transpose()?.map(|(p, _)| stem(p.as_str()).to_owned()),
        page: args.page.as_deref().map(|p| run.cx.page(p)).transpose()?,
        tag: args.tag.clone(),
    };
    let open = run.keeper().open().map_err(refusal)?;
    let view = run.placing(|store| TaskList { listed: store.list(open, &filter) });
    if args.json {
        let (made, head) = head(run.cx);
        writeln!(out, "{}", json::dumps(&view.document(made, head, run.cx.clock.today())))?;
    } else {
        out.write_all(view.text().as_bytes())?;
    }
    Ok(0)
}

fn shown(args: &ShowTaskArgs, run: &Run<'_, '_>, out: &mut dyn Write) -> Ran {
    let task = run.keeper().find(&args.id).map_err(refusal)?;
    let view = run.placing(|store| TaskShown { placed: store.placed(task, &RefIndex::of(store.pages)) });
    if args.json {
        let (made, head) = head(run.cx);
        writeln!(out, "{}", json::dumps(&view.document(made, head, run.cx.clock.today())))?;
    } else {
        out.write_all(view.text().as_bytes())?;
    }
    Ok(0)
}
