use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

use pinax_config::resolved::Resolved;
use pinax_dstask::parse::Repository;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_meetings::sensitive::set as sensitive_set;
use pinax_pages::page::stem;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_promises::change::{Change, ImportCounts, Keeper, Outcome, TaskError};
use pinax_promises::edit::{Edit, Mark, Wanted, modification, new_task, person_tag, project_name};
use pinax_promises::list::{Filter, Store};
use pinax_promises::people::{People, Tags};
use pinax_promises::ports::TasksElsewhere;
use pinax_promises::task::Task;
use pinax_views::tasks::{TaskList, TaskShown};

use super::hook::after_a_change_of_tasks;
use super::meet::head;
use super::{Context, Ran, Stop, json};
use crate::args::{ListArgs, Marks, SetTaskArgs, ShowTaskArgs, TaskArgs, TaskCommand};
use crate::root::expand_user;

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
        TaskError::Unread(unread) => (RefusalCode::BadValue, unread.remedy.as_deref()),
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
    let ran = ran(args, cx, out)?;
    if !matches!(args.command, TaskCommand::List(_) | TaskCommand::Show(_)) && cx.tasks.moved().is_some() {
        out.flush()?;
        after_a_change_of_tasks(cx, err);
    }
    Ok(ran)
}

fn ran(args: &TaskArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    cx.repository()?;
    let run = Run::of(cx);
    match &args.command {
        TaskCommand::Add(add) => {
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
            let task = run.keeper().add(&new).map_err(refusal)?;
            said(out, "added", &task)
        }
        TaskCommand::List(list) => listed(list, &run, out),
        TaskCommand::Done(task) => changed(&run, &task.id, &Change::Done, "done", out),
        TaskCommand::Start(task) => changed(&run, &task.id, &Change::Start, "started", out),
        TaskCommand::Stop(task) => changed(&run, &task.id, &Change::Stop, "stopped", out),
        TaskCommand::Reopen(task) => {
            let outcome = run.keeper().reopen(&task.id).map_err(refusal)?;
            outcome_said(out, "reopened", outcome)
        }
        TaskCommand::Set(set) => modify(set, &run, out),
        TaskCommand::Show(show) => shown(show, &run, out),
        TaskCommand::Import(args) => imported(&args.folder, &run, out),
    }
}

fn said(out: &mut dyn Write, verb: &str, task: &Task) -> Ran {
    writeln!(out, "{verb} {} {}", task.reference(), task.summary)?;
    Ok(0)
}

fn outcome_said(out: &mut dyn Write, verb: &str, outcome: Outcome) -> Ran {
    match outcome {
        Outcome::Done(task) => said(out, verb, &task),
        Outcome::Already(task, how) => {
            writeln!(out, "{} {how}", task.reference())?;
            Ok(0)
        }
    }
}

fn changed(run: &Run<'_, '_>, id: &str, change: &Change, verb: &str, out: &mut dyn Write) -> Ran {
    let outcome = run.keeper().change(id, change).map_err(refusal)?;
    outcome_said(out, verb, outcome)
}

fn modify(args: &SetTaskArgs, run: &Run<'_, '_>, out: &mut dyn Write) -> Ran {
    if !args.any() {
        return Err(Stop::from(Refusal::new(
            RefusalCode::MissingArgument,
            "set needs a flag saying what to change: --text, --owed, --waiting, --with, --page, --due, --tag, --untag or --note",
        )));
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
    outcome_said(out, "changed", keeper.change(&args.id, &change).map_err(refusal)?)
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

fn imported(folder: &Path, run: &Run<'_, '_>, out: &mut dyn Write) -> Ran {
    let folder = run.cx.cwd.join(expand_user(folder, run.cx.home));
    let tasks = Repository { folder }.tasks().map_err(bad)?;
    let ImportCounts { imported, here } = run.keeper().import(tasks).map_err(refusal)?;
    writeln!(out, "imported {imported} task(s), {here} already here")?;
    Ok(0)
}
