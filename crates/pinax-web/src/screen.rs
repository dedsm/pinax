use pinax_kernel::refusal::{Refusal, RefusalCode};
use std::collections::BTreeMap;

use pinax_views::changed::{ChangedWords, NOT_COMPARED};
use pinax_views::day_text::{GroupWords, PageWords, RowWords};
use pinax_views::find::{Among, FoundWords};
use pinax_views::inbox::InboxWords;
use pinax_views::task_text::TasksWords;
use pinax_views::work::{ListWords, SideWords};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::change::{Answered, CaptureAsked, ChangeAsked, MeetingAsked, NoteAsked, TaskAsked, UndoAsked};
use crate::changes::{Changes, OwnStep};
use crate::page::{Laid, PageScreen};
use crate::privacy::{AloneShown, Privacy, PrivacyAsked, Shows};
use crate::session::{Listed, Settled, Started, Titles, TitlesAsked};
use crate::sheet::Lines;
use crate::task::TaskScreen;

/// A screen that cannot show its page: what is so and what to do, then what follows, said only while what it needs
/// holds. What stands between backquotes is a path or a command, between as many of them as CommonMark asks of a code span.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Closed {
    pub title: String,
    pub says: String,
    pub then: String,
    pub needs: Needs,
}

/// What a sentence takes for granted: that the run goes on, or that it follows the store too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Needs {
    Run,
    Following,
}

/// What `/api/day`, `/api/list` and `/api/task` answer when first asked: the day, a list, the tasks, what changed, the
/// Inbox or one task, or why it cannot be shown,
/// and what is `now` of a page: the store is locked, another command is unlocking it, there is none, or the page cannot be read.
/// `/api/unlocked` answers one too, when its wait for that command passes the bound: the store, locked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    Day(Box<PageWords>),
    Page(Box<PageScreen>),
    List(Box<ListWords>),
    Changed(Box<ChangedWords>),
    Inbox(Box<InboxWords>),
    Tasks(Box<TasksWords>),
    Task(Box<TaskScreen>),
    Locked(Closed),
    Unlocking(Closed),
    Absent(Closed),
    Unreadable(Closed),
}

/// The screen as it was shown, which what changed is told from, and the browser's own change of the store, if it made one.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Since {
    pub was: Screen,
    pub own: Option<OwnChange>,
}

/// A change the browser made: the screen as it stood before it, and when the store changed by it, or was last heard to.
/// What differs since then is its own: on the day it is told of as shown already, and on a page so too, unless the page
/// had something marked, beside which it then shows. When the store changed again since, nothing is taken for its own.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OwnChange {
    pub stood: Screen,
    pub at: u64,
}

/// How the store changed by what was seen, or none when another program changed it in that moment too.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SeenKept {
    pub step: Option<OwnStep>,
}

/// What they answer when given the screen as it was shown: the screen now, the same with what changed marked, if
/// anything did, and, past a change of the browser's own, what is told from next. A page first asked for is told from
/// the version last seen, `was`, and `uncompared` says that it cannot be read any more.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Followed {
    pub now: Screen,
    pub marked: Option<Marked>,
    pub was: Option<Screen>,
    pub uncompared: Option<String>,
}

pub struct Drawn {
    pub now: Screen,
    pub seen: Option<PageScreen>,
    pub is_compared: bool,
}

/// The pages whose version shown is the one seen from now on, and whether they are all a list had.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeenAsked {
    pub pages: Vec<VersionShown>,
    pub all: bool,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VersionShown {
    pub path: String,
    pub version: String,
}

impl From<Screen> for Drawn {
    fn from(now: Screen) -> Drawn {
        Drawn { now, seen: None, is_compared: true }
    }
}

/// What changed on a screen: on the day the rows, each by its id, and on a page each block.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Marked {
    Day(Vec<DayMark>),
    Page(Box<PageScreen>),
}

/// A row of the day that was not on the screen, or read differently there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DayMark {
    pub id: String,
    pub new: bool,
}

/// What a key is exchanged for.
#[derive(Serialize, JsonSchema)]
pub struct Token<'a> {
    pub token: &'a str,
}

/// The words typed to find a page, in the body of what asks for them, and among which pages it is sought.
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Sought {
    pub words: String,
    pub among: Among,
}

/// Every answer the app reads, and what it sends to find a page, to follow a screen, to change a page, to
/// hide what is private, to capture, to empty the Inbox, to change a meeting or a task and to name the pages of sessions.
#[derive(Serialize, JsonSchema)]
pub struct Answers<'a> {
    pub screen: Screen,
    pub side: SideWords,
    pub sought: Sought,
    pub found: FoundWords,
    pub since: Since,
    pub seen: SeenAsked,
    pub kept: SeenKept,
    pub evidence: Lines,
    pub followed: Followed,
    pub change: ChangeAsked,
    pub capture: CaptureAsked,
    pub note: NoteAsked,
    pub task: TaskAsked,
    pub meeting: MeetingAsked,
    pub undo: UndoAsked,
    pub answered: Answered,
    pub changes: Changes,
    pub token: Token<'a>,
    pub listed: Listed,
    pub started: Started,
    pub settled: Settled,
    pub pages: TitlesAsked,
    pub titles: Titles,
    pub privacy: Privacy,
    pub hides: PrivacyAsked,
    pub alone: AloneShown,
}

impl Followed {
    pub(crate) fn opened(Drawn { now, seen, is_compared }: Drawn) -> Followed {
        let uncompared = (!is_compared).then(|| NOT_COMPARED.to_owned());
        match seen {
            Some(seen) => {
                let was = Screen::page(seen);
                let Followed { now, marked, .. } = Followed::since(Since { was: was.clone(), own: None }, now);
                Followed { now, marked, was: Some(was), uncompared }
            }
            None => Followed { now, marked: None, was: None, uncompared },
        }
    }

    pub(crate) fn since(Since { was, own }: Since, now: Screen) -> Followed {
        let own = own.map(|own| told(&was, own.stood, &now));
        let marked = match (own.as_ref().unwrap_or(&was), &now) {
            (Screen::Day(was), Screen::Day(now)) => {
                let marked = marked_rows(was, now);
                (!marked.is_empty()).then_some(Marked::Day(marked))
            }
            (Screen::Page(was), Screen::Page(now)) => {
                let marked = now.since(was);
                (marked != **now).then(|| Marked::Page(Box::new(marked)))
            }
            _ => None,
        };
        Followed { now, marked, was: own, uncompared: None }
    }
}

fn told(was: &Screen, stood: Screen, now: &Screen) -> Screen {
    match (was, stood, now) {
        (Screen::Day(was), Screen::Day(stood), Screen::Day(now)) => Screen::day(told_day(was, &stood, now)),
        (Screen::Page(then), Screen::Page(stood), Screen::Page(_)) if stood.since(then) != *stood => was.clone(),
        _ => now.clone(),
    }
}

fn told_day(was: &PageWords, stood: &PageWords, now: &PageWords) -> PageWords {
    let by_id = |words| rows(words).map(|row| (row.id.as_str(), row)).collect::<BTreeMap<&str, &RowWords>>();
    let (was, stood) = (by_id(was), by_id(stood));
    let told = |row: &RowWords| match stood.get(row.id.as_str()) {
        Some(stood) if stood.reads_as(row) => was.get(row.id.as_str()).map(|row| (*row).clone()),
        _ => Some(row.clone()),
    };
    let groups = |groups: &[GroupWords]| -> Vec<GroupWords> {
        let told = groups
            .iter()
            .map(|group| GroupWords { rows: group.rows.iter().filter_map(told).collect(), ..group.clone() });
        told.collect()
    };
    PageWords { groups: groups(&now.groups), lists: groups(&now.lists), ..now.clone() }
}

fn rows(words: &PageWords) -> impl Iterator<Item = &RowWords> {
    words.groups.iter().chain(&words.lists).flat_map(|group| &group.rows)
}

fn marked_rows(was: &PageWords, now: &PageWords) -> Vec<DayMark> {
    let shown: BTreeMap<&str, &RowWords> = rows(was).map(|row| (row.id.as_str(), row)).collect();
    rows(now)
        .filter(|row| shown.get(row.id.as_str()).is_none_or(|was| !was.reads_as(row)))
        .map(|row| DayMark { id: row.id.clone(), new: !shown.contains_key(row.id.as_str()) })
        .collect()
}

impl AloneShown {
    pub fn of(drawn: Drawn, asked: Shows) -> Option<AloneShown> {
        let screen = match drawn.now {
            Screen::Page(page) => {
                let PageScreen { title, laid, .. } = *page;
                let Laid::Sheet(sheet) = laid else { return None };
                Screen::page(PageScreen {
                    picked: title.clone(),
                    title,
                    retitled: None,
                    tab: None,
                    list: None,
                    is_page: true,
                    takes_notes: false,
                    version: None,
                    laid: Laid::Sheet(Box::new(sheet.alone(asked)?)),
                })
            }
            shut @ (Screen::Locked(_) | Screen::Unlocking(_) | Screen::Absent(_)) => shut,
            Screen::Day(_)
            | Screen::List(_)
            | Screen::Changed(_)
            | Screen::Inbox(_)
            | Screen::Tasks(_)
            | Screen::Task(_)
            | Screen::Unreadable(_) => return None,
        };
        Some(AloneShown(screen))
    }
}

impl Screen {
    pub fn day(words: PageWords) -> Screen {
        Screen::Day(Box::new(words))
    }

    pub fn page(page: PageScreen) -> Screen {
        Screen::Page(Box::new(page))
    }

    pub fn list(words: ListWords) -> Screen {
        Screen::List(Box::new(words))
    }

    pub fn changed(words: ChangedWords) -> Screen {
        Screen::Changed(Box::new(words))
    }

    pub fn inbox(words: InboxWords) -> Screen {
        Screen::Inbox(Box::new(words))
    }

    pub fn tasks(words: TasksWords) -> Screen {
        Screen::Tasks(Box::new(words))
    }

    pub fn task(task: TaskScreen) -> Screen {
        Screen::Task(Box::new(task))
    }

    pub fn in_a_line(&self) -> String {
        match self {
            Screen::Locked(shut) | Screen::Unlocking(shut) | Screen::Absent(shut) | Screen::Unreadable(shut) => {
                format!("{}. {}", shut.title, shut.says)
            }
            Screen::Day(_)
            | Screen::Page(_)
            | Screen::List(_)
            | Screen::Changed(_)
            | Screen::Inbox(_)
            | Screen::Tasks(_)
            | Screen::Task(_) => String::new(),
        }
    }

    pub fn unlocking() -> Screen {
        Screen::Unlocking(Closed { needs: Needs::Run, ..unlockable(LOCKED, "Another command is unlocking it.") })
    }

    pub fn still_unlocking() -> Screen {
        Screen::Locked(reloaded(LOCKED, "Another command has not finished unlocking it. Let it finish."))
    }

    pub fn locked(typed: &[&str]) -> Screen {
        Screen::Locked(unlockable(LOCKED, &to_type(typed)))
    }

    pub fn page_locked(typed: &[&str]) -> Screen {
        Screen::Locked(unlockable("This page is still locked", &to_type(typed)))
    }

    pub fn untold(why: &str, remedy: &str) -> Screen {
        let says = format!("{}. To put it right: {remedy}.", capitalised(why));
        Screen::Locked(reloaded("Pinax cannot tell whether your store is locked", &says))
    }

    pub fn absent(store: &str, makes: &str, brings: &str) -> Screen {
        let says = format!(
            "Pinax looked for it at {}. Run {} to make one, or {} to bring one here.",
            code(store),
            code(makes),
            code(brings)
        );
        Screen::Absent(reloaded("There is no store here", &says))
    }

    pub fn not_text(path: &str) -> Screen {
        let says = format!(
            "{} is not saved as UTF\u{2011}8 text. Open it in an editor and save it with the encoding UTF\u{2011}8.",
            code(path)
        );
        Screen::Unreadable(reloaded(UNREADABLE, &says))
    }

    pub fn unreadable(path: &str, why: &str) -> Screen {
        let says = format!("This computer does not let Pinax open {} ({why}). Check the file.", code(path));
        Screen::Unreadable(reloaded(UNREADABLE, &says))
    }

    pub fn task_unread(why: &str) -> Screen {
        Screen::Unreadable(reloaded("This task cannot be read", why))
    }
}

const LOCKED: &str = "Your store is locked";

const UNREADABLE: &str = "This page cannot be read";

fn unlockable(title: &str, says: &str) -> Closed {
    let then = "This page opens by itself once it is unlocked.".to_owned();
    Closed { title: title.to_owned(), says: says.to_owned(), then, needs: Needs::Following }
}

fn reloaded(title: &str, says: &str) -> Closed {
    let then = "Then reload this page.".to_owned();
    Closed { title: title.to_owned(), says: says.to_owned(), then, needs: Needs::Run }
}

fn code(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let (fence, pad) = ("`".repeat(longest + 1), if longest > 0 { " " } else { "" });
    format!("{fence}{pad}{text}{pad}{fence}")
}

fn to_type(commands: &[&str]) -> String {
    let commands: Vec<String> = commands.iter().map(|command| format!("`{command}`")).collect();
    format!("Run {} in a terminal.", commands.join(", then "))
}

fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

pub fn port_taken(port: u16) -> Refusal {
    Refusal::new(
        RefusalCode::PortTaken,
        format!("port {port} is taken: give another with --port, or none for a free one"),
    )
}

#[cfg(test)]
mod tests {
    use pinax_views::day_text::DayKind;

    use super::*;

    #[test]
    fn past_the_bound_of_an_unlock_the_store_is_locked_and_nothing_opens_by_itself() {
        let Screen::Locked(Closed { title, says, then, needs }) = Screen::still_unlocking() else {
            panic!("a locked store")
        };
        assert_eq!(title, "Your store is locked");
        assert_eq!(says, "Another command has not finished unlocking it. Let it finish.");
        assert_eq!((then.as_str(), needs), ("Then reload this page.", Needs::Run));
    }

    #[test]
    fn a_path_is_told_apart_from_the_words_whatever_backquotes_it_holds() {
        assert_eq!(code("projects/a.md"), "`projects/a.md`");
        assert_eq!(code("a`b``.md"), "``` a`b``.md ```");
    }

    #[test]
    fn a_row_is_marked_new_or_changed_by_its_id_wherever_it_stands() {
        let row = |id: &str, line: &str| RowWords {
            id: id.to_owned(),
            kind: DayKind::Project,
            title: id.to_owned(),
            path: None,
            flags: Vec::new(),
            line: Some(line.to_owned()),
            at: None,
            change: None,
            settles: None,
        };
        let day = |groups: &[(&str, &str)], lists: &[(&str, &str)]| {
            let under = |rows: &[(&str, &str)]| {
                let rows: Vec<RowWords> = rows.iter().map(|(id, line)| row(id, line)).collect();
                vec![GroupWords { name: String::new(), shown: rows.len(), rows }]
            };
            Screen::day(PageWords {
                date: String::new(),
                said: String::new(),
                nothing: None,
                groups: under(groups),
                lists: under(lists),
                coming: None,
                carry: None,
                about: None,
            })
        };
        let was = day(&[("a", "x"), ("b", "x")], &[("c", "x")]);
        let now = day(&[("c", "x"), ("b", "y")], &[("d", "x")]);
        let mark = |id: &str, new: bool| DayMark { id: id.to_owned(), new };
        let marks = |was: &Screen, stood: Option<&Screen>, now: Screen| {
            let followed = Followed::since(
                Since { was: was.clone(), own: stood.cloned().map(|stood| OwnChange { stood, at: 0 }) },
                now,
            );
            let marked = match followed.marked {
                Some(Marked::Day(marked)) => marked,
                _ => Vec::new(),
            };
            (marked, followed.was)
        };
        assert_eq!(marks(&was, None, now.clone()).0, [mark("b", false), mark("d", true)]);
        let same = day(&[("b", "x"), ("a", "x")], &[]);
        assert_eq!(marks(&was, None, same).0, []);
        let after = day(&[("d", "x"), ("b", "y")], &[("c", "z")]);
        let (marked, told) = marks(&was, Some(&now), after.clone());
        assert_eq!(marked, [mark("d", true), mark("b", false)], "what others changed stays marked, one's own is not");
        assert_eq!(marks(&told.expect("what is told from next"), None, after).0, marked, "and is told from there next");
    }
}
