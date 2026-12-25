use pinax_promises::change::{Finished, Keeper, Outcome as Reopened, TaskError};
use pinax_promises::people::Tags;
use pinax_promises::ports::Finishing;
use pinax_promises::read::Settings;
use pinax_promises::task::Task;
use pinax_views::change::{settled, settled_as, unsettled};
use pinax_web::change::{Outcome, Undo, Undone};
use pinax_web::screen::Screen;

use super::Context;
use super::change::no_change_half_written;
use super::perf::config;
use super::task::refusal;
use super::web::{read_unless_unlocking, shut_store};

fn asked<T>(
    cx: &Context<'_>,
    stopped: impl Fn(String) -> T,
    ask: impl FnOnce(&Context<'_>, &Tags, Keeper<'_>) -> T,
) -> T {
    let shut = |shut: Screen| stopped(shut.in_a_line());
    read_unless_unlocking(cx, shut, |now| {
        if let Some(screen) = shut_store(now) {
            return shut(screen);
        }
        let _whole = no_change_half_written();
        let config = config(now);
        ask(now, &Tags::of(&config), Keeper { settings: Settings::of(&config), tasks: now.tasks })
    })
}

fn why(error: TaskError) -> String {
    refusal(error).message().to_owned()
}

pub fn finish<'c>(cx: &'c Context<'_>, uuid: &str) -> Outcome<'c> {
    asked(cx, Outcome::Stopped, |_, tags, keeper| match keeper.finish(uuid) {
        Ok(None) => Outcome::Already,
        Ok(Some(Finished { task, finishing })) => Outcome::Made {
            said: settled(settled_as(tags.owed(&task), tags.waiting(&task)), &task.summary),
            path: None,
            undo: finishing.map(|finishing| undo(cx, task, finishing)),
        },
        Err(error) if error.leaves_unsure() => Outcome::Unsure(why(error)),
        Err(error) => Outcome::Stopped(why(error)),
    })
}

fn undo<'c>(cx: &'c Context<'_>, task: Task, finishing: Finishing) -> Undo<'c> {
    Box::new(move || {
        asked(cx, Undone::Stopped, |_, _, keeper| match keeper.take_back(&task.uuid, &finishing) {
            Ok(Reopened::Done(task)) => Undone::Made(unsettled(&task.summary)),
            Ok(Reopened::Already(task, how)) => Undone::ChangedSince(format!("{} {how}", task.reference())),
            Err(error) if error.leaves_unsure() => Undone::Unsure(why(error)),
            Err(error @ TaskError::Unreached { .. }) => Undone::Stopped(why(error)),
            Err(error) => Undone::ChangedSince(why(error)),
        })
    })
}
