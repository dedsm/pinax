mod changing;

use pinax_config::resolved::Resolved;
use pinax_kernel::relpath::RelPath;
use pinax_links::resolved::Files;
use pinax_meetings::state::Node;
use pinax_pages::page::Page;
use pinax_tasks::change::TaskError;
use pinax_tasks::context::{Mention, mentions};
use pinax_tasks::people::{People, Tags};
use pinax_tasks::task::{PermanentId, Task};
use pinax_views::page::{private_pages, titles};
use pinax_views::task_text::{TaskWords, TasksAround, TasksOfPage, TasksWords, unread};
use pinax_web::app::Screen;
use pinax_web::shared::closed::Shut;
use pinax_web::tasks::{Asks, TaskScreen};

use self::changing::{change_task, why};
use super::shared::{Served, read_unless_unlocking, shut_store};
use crate::cmd::Context;
use crate::cmd::perf::config;
use crate::cmd::state::{Briefed, paged};

pub fn asks(served: Served<'_>) -> Asks<'_, Screen> {
    let cx = served.cx;
    Asks {
        tasks: Box::new(|| tasks(cx)),
        task: Box::new(|id| task(cx, id)),
        change: Box::new(|asked| change_task(cx, asked)),
    }
}

struct Read {
    config: Resolved,
    pages: Vec<(RelPath, Page)>,
    mentions: Vec<Mention>,
    files: Files,
}

impl Read {
    fn of(cx: &Context<'_>) -> Read {
        let listed = cx.universe.files();
        let read = paged(cx, &listed);
        let pages: Vec<(RelPath, Page)> = read.pages.into_iter().map(|listed| (listed.path, listed.page)).collect();
        Read {
            config: config(cx),
            mentions: mentions(pages.iter().zip(read.bodies.iter().map(String::as_str))),
            files: Files::of(&listed).titled(titles(&pages)),
            pages,
        }
    }

    fn told<T>(&self, cx: &Context<'_>, tell: impl FnOnce(&TasksAround<'_>) -> T) -> T {
        tell(&TasksAround {
            pages: &self.pages,
            people: &People::of(&self.pages, &self.config),
            tags: &Tags::of(&self.config),
            mentions: &self.mentions,
            files: &self.files,
            today: cx.clock.today(),
        })
    }
}

fn unread_as(error: TaskError) -> String {
    match error {
        TaskError::Unread(why) => unread(&why),
        error => why(error),
    }
}

fn shown<T>(cx: &Context<'_>, shut: impl Fn(Shut) -> T, show: impl FnOnce(&Context<'_>) -> T) -> T {
    read_unless_unlocking(cx, &shut, |cx| match shut_store(cx) {
        Some(screen) => shut(screen),
        None => show(cx),
    })
}

fn tasks(cx: &Context<'_>) -> Screen {
    shown(cx, Screen::from, |cx| {
        let config = config(cx);
        let keeper = cx.keeper(&config);
        let read = keeper.open().and_then(|open| Ok((open, keeper.done()?)));
        Screen::tasks(match read {
            Ok((open, done)) => Read::of(cx).told(cx, |around| TasksWords::of(&open, &done, around)),
            Err(error) => TasksWords::unread(Some(unread_as(error))),
        })
    })
}

fn task(cx: &Context<'_>, id: &PermanentId) -> Option<Screen> {
    shown(
        cx,
        |shut| Some(shut.into()),
        |cx| {
            let config = config(cx);
            let keeper = cx.keeper(&config);
            let (task, open) = match keeper.known(id).and_then(|task| Ok((task, keeper.open()?))) {
                Ok(read) => read,
                Err(TaskError::NoTask(_)) => return None,
                Err(error) => return Some(Shut::task_unread(&unread_as(error)).into()),
            };
            let read = Read::of(cx);
            let words = read.told(cx, |around| TaskWords::of(&task, &open, around));
            let private = private_pages(&read.pages);
            Some(Screen::task(TaskScreen::new(words, task.notes.as_deref(), &private, &read.files)))
        },
    )
}

pub fn count(cx: &Context<'_>, config: &Resolved) -> Option<usize> {
    cx.keeper(config).open().ok().map(|open| open.len())
}

pub fn known(cx: &Context<'_>, id: &PermanentId) -> Option<Task> {
    shown(cx, |_| None, |cx| cx.keeper(&config(cx)).known(id).ok())
}

pub fn tasks_of(store: &Briefed, node: &Node, files: &Files, tags: &Tags) -> Option<TasksOfPage> {
    let (pages, today) = (&store.pages, store.today);
    let people = &People::of(pages, &store.resolved);
    TasksOfPage::of(node, &store.tasks, &TasksAround { pages, people, tags, mentions: &[], files, today })
}
