use pinax_config::resolved::Resolved;
use pinax_kernel::date::Date;
use pinax_pages::resolve::store_pages;
use pinax_tasks::change::{Keeper, Made, Planned, TaskError, Undoing};
use pinax_tasks::edit::{Edit, Modification, Wanted, new_task, project_name};
use pinax_tasks::people::{People, Tags};
use pinax_tasks::task::{PermanentId, Task};
use pinax_views::change::{
    FromTo, Meets, NotSaved, added, done_again, has_its_place, holds_no_task, opened_again, put_under, settled,
    settled_as, taken_away_again, under_nothing_again, unsettled,
};
use pinax_views::find::Among;
use pinax_views::page::named;
use pinax_views::task_text::{is_unfiled, task_path};
use pinax_web::shared::closed::Shut;
use pinax_web::shared::saving::{Outcome, Undo, Undone};
use pinax_web::tasks::OfATask;

use crate::cmd::Context;
use crate::cmd::perf::config;
use crate::cmd::task::refusal;
use crate::cmd::tasks_kept::{TasksKept, keep};
use crate::cmd::web::shared::writing::{and_what_is_left, no_change_half_written, send_tasks};
use crate::cmd::web::shared::{read_unless_unlocking, shut_store};

type Node = (pinax_kernel::relpath::RelPath, pinax_pages::page::Page);

fn asked<T>(
    cx: &Context<'_>,
    stopped: impl Fn(String) -> T,
    ask: impl FnOnce(&Context<'_>, &Resolved, Keeper<'_>) -> T,
) -> T {
    let shut = |shut: Shut| stopped(shut.in_a_line());
    read_unless_unlocking(cx, shut, |now| {
        if let Some(screen) = shut_store(now) {
            return shut(screen);
        }
        let _whole = no_change_half_written();
        let config = config(now);
        ask(now, &config, now.keeper(&config))
    })
}

pub(super) fn why(error: TaskError) -> String {
    refusal(error).message().to_owned()
}

fn not_saved(error: TaskError) -> Result<NotSaved, String> {
    Ok(match error {
        TaskError::NotChanged(why) => NotSaved::Git(why),
        TaskError::Taken(lock) => NotSaved::Taken(lock),
        unread @ TaskError::Unread(_) => NotSaved::Unread(why(unread)),
        other => return Err(why(other)),
    })
}

fn stopped<'c>(error: TaskError) -> Outcome<'c> {
    match not_saved(error) {
        Ok(not_saved) => Outcome::NotSaved { said: not_saved.said(), detail: not_saved.detail() },
        Err(said) => Outcome::Stopped(said),
    }
}

fn not_undone(error: TaskError) -> Undone {
    match not_saved(error) {
        Ok(not_saved) => Undone::NotSaved { said: not_saved.said(), detail: not_saved.detail() },
        Err(said) => Undone::Stopped(said),
    }
}

struct Said {
    made: Planned<Made>,
    said: String,
    undone: String,
    path: Option<String>,
}

impl Said {
    fn new(made: Planned<Made>, said: String, undone: String) -> Said {
        Said { made, said, undone, path: None }
    }
}

enum Halt {
    Says(String),
    Task(TaskError),
}

impl From<TaskError> for Halt {
    fn from(error: TaskError) -> Halt {
        Halt::Task(error)
    }
}

type Changed = Result<Option<Said>, Halt>;

fn finish(keeper: Keeper<'_>, tags: &Tags, id: &PermanentId) -> Changed {
    Ok(keeper.finish(id)?.map(|made| {
        let (task, text) = (&made.then.task, made.then.task.summary.clone());
        let said = settled(settled_as(tags.owed(task), tags.waiting(task)), &text);
        Said::new(made, said, unsettled(&text))
    }))
}

fn reopen(keeper: Keeper<'_>, id: &PermanentId) -> Changed {
    Ok(keeper.open_again(id)?.map(|made| {
        let text = made.then.task.summary.clone();
        Said::new(made, opened_again(&text), done_again(&text))
    }))
}

fn date(keeper: Keeper<'_>, id: &PermanentId, chosen: &FromTo<Option<Date>>, today: Date) -> Changed {
    let Task { summary: text, due, .. } = keeper.known_open(id)?;
    match chosen.meets_a_task(&text, due, today) {
        Meets::Already => return Ok(None),
        Meets::Another(said) => return Err(Halt::Says(said)),
        Meets::Free => {}
    }
    let due = chosen.to.map_or(Edit::Clear, Edit::To);
    let made = keeper.modify(id, &Modification { due, ..Modification::default() })?;
    Ok(Some(Said::new(made, chosen.made(today), chosen.undone(&text, today))))
}

fn work<'p>(page: &str, pages: &'p [Node]) -> Result<&'p Node, Halt> {
    let found = pages.iter().find(|(path, held)| path.as_str() == page && Among::Work.holds(held));
    found.ok_or_else(|| Halt::Says(holds_no_task(page)))
}

fn put(keeper: Keeper<'_>, id: &PermanentId, page: &str, pages: &[Node], config: &Resolved) -> Changed {
    let (path, held) = work(page, pages)?;
    let task = keeper.known_open(id)?;
    let text = &task.summary;
    if !is_unfiled(&task, &People::of(pages, config)) {
        return Err(Halt::Says(has_its_place(text)));
    }
    let project = Edit::To(project_name(path, pages)?);
    let made = keeper.modify(id, &Modification { project, ..Modification::default() })?;
    Ok(Some(Said::new(made, put_under(text, named(path, held)), under_nothing_again(text))))
}

fn add(keeper: Keeper<'_>, text: &str, under: Option<&str>, due: Option<Date>, pages: &[Node], tags: &Tags) -> Changed {
    let project = match under {
        Some(page) => Edit::To(project_name(&work(page, pages)?.0, pages)?),
        None => Edit::Keep,
    };
    let wanted = Wanted { project, due: due.map_or(Edit::Keep, Edit::To), ..Wanted::default() };
    let made = keeper.adds(&new_task(text, &wanted, tags)?)?;
    let path = Some(task_path(&made.then.task.uuid));
    Ok(Some(Said { made, said: added(text), undone: taken_away_again(text), path }))
}

fn kept<T>(planned: Planned<T>, cx: &Context<'_>) -> Result<(T, Option<String>), TaskError> {
    let (then, kept) = keep(planned, cx)?;
    let left = kept.and_then(|TasksKept { left, push }| {
        send_tasks(push, cx);
        left
    });
    Ok((then, left))
}

pub fn change_task<'c>(cx: &'c Context<'_>, change: &OfATask) -> Outcome<'c> {
    asked(cx, Outcome::Stopped, |now, config, keeper| {
        let tags = Tags::of(config);
        let pages = || store_pages(&now.universe.files(), now.files);
        let changed = match change {
            OfATask::Finish(id) => finish(keeper, &tags, id),
            OfATask::Reopen(id) => reopen(keeper, id),
            OfATask::Due { task, chosen } => date(keeper, task, chosen, now.clock.today()),
            OfATask::Under { task, page } => put(keeper, task, page, &pages(), config),
            OfATask::Add { text, under, due } => add(keeper, text, under.as_deref(), *due, &pages(), &tags),
        };
        match changed {
            Ok(None) => Outcome::Already,
            Err(Halt::Says(said)) => Outcome::Stopped(said),
            Ok(Some(Said { made, said, undone, path })) => match kept(made, now) {
                Ok((made, left)) => {
                    let undo = made.undo.map(|undoing| undo(cx, undoing, undone));
                    Outcome::Made { said: and_what_is_left(said, left), path, undo }
                }
                Err(error) => stopped(error),
            },
            Err(Halt::Task(error)) => stopped(error),
        }
    })
}

fn undo<'c>(cx: &'c Context<'_>, undoing: Undoing, undone: String) -> Undo<'c> {
    Box::new(move || {
        let take_back = |now: &Context<'_>, keeper: Keeper<'_>| kept(keeper.take_back(&undoing)?, now);
        asked(cx, Undone::Stopped, |now, _, keeper| match take_back(now, keeper) {
            Ok(((), left)) => Undone::Made(and_what_is_left(undone.clone(), left)),
            Err(error @ (TaskError::ChangedSince { .. } | TaskError::OpenAlready(_) | TaskError::NoTask(_))) => {
                Undone::ChangedSince(why(error))
            }
            Err(error) => not_undone(error),
        })
    })
}
