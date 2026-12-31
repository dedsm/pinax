pub mod milestone;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::title;
use pinax_pages::change::Change;
use pinax_pages::page::{Page, strip};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Kind, Status};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::page::{is_in_focus, is_kept_with_a_meeting, kind_of, status_of, status_said};
use crate::words::{ago, counted, dated, month};
use crate::work::said_of;

const WEEK: i64 = 7;

/// Where open work stands, as the app says and changes it: an idea and what is planned are both not started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    Active,
    Blocked,
    Waiting,
}

/// How work that is no longer open was closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ClosedAs {
    Done,
    Aside,
}

/// A status the menu offers: its name, whether the page has it, and the change that choosing it asks for.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct StatusOffered {
    pub name: String,
    pub held: bool,
    pub wanted: Wanted,
}

/// A day a date can be moved to: how far it is, the day in words, and as a page writes it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct DayOffered {
    pub name: String,
    pub said: String,
    pub on: String,
}

/// What the app changes of a project, an initiative or a goal: its status, and while it is `open` the rest.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Changeable {
    pub path: String,
    pub title: String,
    pub statuses: Vec<StatusOffered>,
    pub open: Option<OpenWork>,
}

/// What the app changes of open work besides: what each fact holds, its date in words too, and what the date can
/// become. A goal has no focus. `quiet` is active work nobody worked on for longer than it may rest. A step `stays` when
/// its words are not all shown, so that it cannot be changed.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct OpenWork {
    pub standing: Standing,
    pub step: Option<String>,
    pub stays: bool,
    pub due: Option<String>,
    pub said: Option<String>,
    pub focus: Option<bool>,
    pub days: Vec<DayOffered>,
    pub quiet: bool,
}

/// A change from what the screen shows to what is chosen: a date is a day, or none, and a step a line, or none. A step
/// there was is a step done. Work is finished with the last `step` when that was done, and with none when it was not.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Wanted {
    Standing(FromTo<Standing>),
    Due(FromTo<Option<String>>),
    Focus(FromTo<bool>),
    Step(FromTo<Option<String>>),
    Finish(Finishing),
    Aside(Leaving),
    Reopen(Reopening),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FromTo<T> {
    #[serde(deserialize_with = "T::deserialize", bound(deserialize = "T: Deserialize<'de>"))]
    pub was: T,
    #[serde(deserialize_with = "T::deserialize", bound(deserialize = "T: Deserialize<'de>"))]
    pub to: T,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Finishing {
    pub was: Standing,
    #[serde(deserialize_with = "Option::deserialize")]
    pub step: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Leaving {
    pub was: Standing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Reopening {
    pub was: ClosedAs,
    pub to: Standing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    Standing(FromTo<Standing>),
    Due(FromTo<Option<Date>>),
    Focus(FromTo<bool>),
    FirstStep(String),
    StepDone { step: String, next: Option<String> },
    Finish(Finishing),
    Aside(Standing),
    Reopen(Reopening),
}

impl Chosen {
    pub fn changes_the_step(&self) -> bool {
        match self {
            Chosen::FirstStep(_) | Chosen::StepDone { .. } => true,
            Chosen::Finish(Finishing { step, .. }) => step.is_some(),
            Chosen::Standing(_) | Chosen::Due(_) | Chosen::Focus(_) | Chosen::Aside(_) | Chosen::Reopen(_) => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meets {
    Free,
    Already,
    Another(String),
}

impl Standing {
    const ALL: [Standing; 3] = [Standing::Active, Standing::Blocked, Standing::Waiting];

    fn name(self) -> &'static str {
        status_said(self.status()).1
    }

    fn of(page: &Page) -> Option<Standing> {
        match page.text("status")?.parse().ok()? {
            Status::Active => Some(Standing::Active),
            Status::Blocked => Some(Standing::Blocked),
            Status::Idea | Status::Planned => Some(Standing::Waiting),
            Status::Done | Status::Archived => None,
        }
    }

    fn status(self) -> Status {
        match self {
            Standing::Active => Status::Active,
            Standing::Blocked => Status::Blocked,
            Standing::Waiting => Status::Planned,
        }
    }
}

impl ClosedAs {
    const ALL: [ClosedAs; 2] = [ClosedAs::Done, ClosedAs::Aside];

    fn of(page: &Page) -> Option<ClosedAs> {
        ClosedAs::ALL.into_iter().find(|closed| page.text("status") == Some(closed.status().name()))
    }

    fn status(self) -> Status {
        match self {
            ClosedAs::Done => Status::Done,
            ClosedAs::Aside => Status::Archived,
        }
    }

    fn from(self, was: Standing) -> Wanted {
        match self {
            ClosedAs::Done => Wanted::Finish(Finishing { was, step: None }),
            ClosedAs::Aside => Wanted::Aside(Leaving { was }),
        }
    }
}

fn statuses(page: &Page) -> Option<Vec<StatusOffered>> {
    let open = |held: Option<Standing>, wanted: &dyn Fn(Standing) -> Wanted| {
        Standing::ALL
            .map(|to| StatusOffered { name: to.name().to_owned(), held: held == Some(to), wanted: wanted(to) })
            .to_vec()
    };
    if let Some(was) = Standing::of(page) {
        let closed = ClosedAs::ALL.map(|closed| StatusOffered {
            name: status_said(closed.status()).1.to_owned(),
            held: false,
            wanted: closed.from(was),
        });
        return Some([open(Some(was), &|to| Wanted::Standing(FromTo { was, to })), closed.into()].concat());
    }
    let was = ClosedAs::of(page)?;
    Some(open(None, &|to| Wanted::Reopen(Reopening { was, to })))
}

fn step_of(page: &Page) -> Option<String> {
    said_of(page, "next")
}

fn due_of(page: &Page) -> Option<Date> {
    page.text("due")?.parse().ok()
}

pub fn can_change(page: &Page, index: &RefIndex<'_>) -> bool {
    matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative | Kind::Project))
        && !is_review_or_evidence(page)
        && !is_kept_with_a_meeting(page, index)
}

pub fn no_work(path: &str) -> String {
    format!("`{path}` is gone, or is no work any more. If it was moved or renamed, open it from where it is now.")
}

fn has_focus(page: &Page) -> bool {
    kind_of(page) != Some(Kind::Goal)
}

#[derive(Clone, Copy, Debug)]
pub struct Is {
    pub quiet: bool,
    pub held_to_its_step: bool,
}

impl Changeable {
    pub fn of(path: &RelPath, page: &Page, index: &RefIndex<'_>, today: Date, is: Is) -> Option<Changeable> {
        if !can_change(page, index) {
            return None;
        }
        let due = due_of(page);
        let open = Standing::of(page).map(|standing| OpenWork {
            standing,
            step: step_of(page),
            stays: is.held_to_its_step,
            due: due.map(|due| due.to_string()),
            said: due.map(|due| said(due, today)),
            focus: has_focus(page).then(|| is_in_focus(page)),
            days: days(due, today),
            quiet: is.quiet && standing == Standing::Active,
        });
        Some(Changeable {
            path: path.to_string(),
            title: title(path, page).to_owned(),
            statuses: statuses(page)?,
            open,
        })
    }
}

pub(crate) fn said(due: Date, today: Date) -> String {
    let on = dated(due, Some(today.year()));
    match due.days_since(today) {
        0 => format!("It is due today, {on}."),
        ahead if ahead > 0 => format!("It is due {on}, in {}.", counted(ahead)),
        late => format!("It is due {on}, {}.", ago(-late)),
    }
}

pub(crate) fn days(due: Option<Date>, today: Date) -> Vec<DayOffered> {
    let ahead = due.filter(|due| *due > today);
    let from = ahead.unwrap_or(today);
    let [week, weeks] =
        if ahead.is_some() { ["A week later", "Two weeks later"] } else { ["In a week", "In two weeks"] };
    let first = |months| Date::new(from.year(), from.month(), 1).ok()?.add_months(months);
    let end = first(2).and_then(|next| next.add_days(-1));
    let month = end.map(|end| format!("End of {}", month(end)));
    [(Some(week.to_owned()), from.add_days(WEEK)), (Some(weeks.to_owned()), from.add_days(2 * WEEK)), (month, end)]
        .into_iter()
        .filter_map(|(name, on)| {
            let (name, on) = (name?, on?);
            let weekday: String = on.weekday_name().chars().take(3).collect();
            Some(DayOffered { name, said: format!("{weekday} {}", dated(on, Some(today.year()))), on: on.to_string() })
        })
        .collect()
}

pub fn a_line(step: &str) -> Option<Option<String>> {
    let is_a_break = |c: char| c.is_control() || ['\u{2028}', '\u{2029}'].contains(&c);
    let step = strip(step);
    (!step.contains(is_a_break)).then(|| Some(step.to_owned()).filter(|step| !step.is_empty()))
}

impl Wanted {
    pub fn chosen(&self) -> Option<Chosen> {
        Some(match self {
            Wanted::Standing(wanted) => Chosen::Standing(*wanted),
            Wanted::Due(FromTo { was, to }) => Chosen::Due(FromTo::of(was.as_deref(), to.as_deref())?),
            Wanted::Focus(wanted) => Chosen::Focus(*wanted),
            Wanted::Step(FromTo { was, to }) => {
                let next = a_line(to.as_deref().unwrap_or_default())?;
                match was {
                    Some(step) => Chosen::StepDone { step: step.clone(), next },
                    None => Chosen::FirstStep(next?),
                }
            }
            Wanted::Finish(finishing) => Chosen::Finish(finishing.clone()),
            Wanted::Aside(Leaving { was }) => Chosen::Aside(*was),
            Wanted::Reopen(reopening) => Chosen::Reopen(*reopening),
        })
    }
}

fn due_said(due: Option<Date>, today: Date) -> String {
    due.map_or_else(|| "is without a date".to_owned(), |due| format!("is due on {}", dated(due, Some(today.year()))))
}

fn focus_said(is_in_focus: bool) -> &'static str {
    if is_in_focus { "is in focus" } else { "is not in focus" }
}

fn step_said(step: Option<&str>) -> String {
    step.map_or_else(|| "has no next step".to_owned(), |step| format!("has “{step}” as its next step"))
}

fn standing_said(page: &Page) -> String {
    status_of(page).map_or_else(|| "is without a status".to_owned(), |(_, said)| format!("is {}", said.to_lowercase()))
}

fn met(is_held: bool) -> Option<Meets> {
    is_held.then_some(Meets::Free)
}

impl<T: PartialEq> FromTo<T> {
    fn meets(&self, held: &T) -> Option<Meets> {
        (*held == self.was).then(|| if *held == self.to { Meets::Already } else { Meets::Free })
    }
}

impl FromTo<Option<Date>> {
    pub fn of(was: Option<&str>, to: Option<&str>) -> Option<FromTo<Option<Date>>> {
        let day = |on: Option<&str>| on.map(str::parse::<Date>).transpose().ok();
        Some(FromTo { was: day(was)?, to: day(to)? })
    }

    pub fn meets_a_task(&self, text: &str, due: Option<Date>, today: Date) -> Meets {
        self.meets(&due).unwrap_or_else(|| Meets::Another(another(text, &due_said(due, today))))
    }

    pub fn made(&self, today: Date) -> String {
        let day = |due| dated(due, Some(today.year()));
        match self {
            FromTo { was: Some(_), to: Some(due) } => format!("Moved to {}", day(*due)),
            FromTo { was: None, to: Some(due) } => format!("Due on {}", day(*due)),
            FromTo { to: None, .. } => "It has no date any more".to_owned(),
        }
    }

    pub fn undone(&self, text: &str, today: Date) -> String {
        again(text, &due_said(self.was, today))
    }
}

fn another(title: &str, holds: &str) -> String {
    format!("“{title}” {holds} now.")
}

fn again(title: &str, holds: &str) -> String {
    format!("Undone: “{title}” {holds} again")
}

impl Chosen {
    pub fn change(&self) -> Change {
        match self {
            Chosen::Standing(FromTo { to, .. }) => Change::Status(to.status()),
            Chosen::Due(FromTo { to, .. }) => Change::Due(*to),
            Chosen::Focus(FromTo { to, .. }) => Change::Focus(*to),
            Chosen::FirstStep(step) => Change::Next(Some(step.clone())),
            Chosen::StepDone { next, .. } => Change::Next(next.clone()),
            Chosen::Finish(Finishing { step, .. }) => Change::Finish { with_its_step: step.is_some() },
            Chosen::Aside(_) => Change::Status(Status::Archived),
            Chosen::Reopen(Reopening { to, .. }) => Change::Reopen(to.status()),
        }
    }

    pub fn is_of(&self, page: &Page) -> bool {
        has_focus(page) || !matches!(self, Chosen::Focus(_))
    }

    pub fn logged(&self, named: &str) -> Option<String> {
        let says = match self {
            Chosen::StepDone { step, .. } => format!("done: {step}"),
            Chosen::Finish(Finishing { step: Some(step), .. }) => format!("finished, the last step: {step}"),
            Chosen::Finish(Finishing { step: None, .. }) => "finished".to_owned(),
            Chosen::Aside(_) => "set aside".to_owned(),
            Chosen::Standing(_) | Chosen::Due(_) | Chosen::Focus(_) | Chosen::FirstStep(_) | Chosen::Reopen(_) => {
                return None;
            }
        };
        Some(format!("[[{named}]]: {says}"))
    }

    fn holds(&self, page: &Page, today: Date) -> String {
        match self {
            Chosen::Standing(_) | Chosen::Finish(_) | Chosen::Aside(_) | Chosen::Reopen(_) => standing_said(page),
            Chosen::Due(_) => due_said(due_of(page), today),
            Chosen::Focus(_) => focus_said(is_in_focus(page)).to_owned(),
            Chosen::FirstStep(_) | Chosen::StepDone { .. } => step_said(step_of(page).as_deref()),
        }
    }

    pub fn meets(&self, title: &str, page: &Page, today: Date) -> Meets {
        let step = step_of(page);
        let another = |holds: String| Meets::Another(another(title, &holds));
        let meets = match self {
            Chosen::Standing(chosen) => Standing::of(page).and_then(|held| chosen.meets(&held)),
            Chosen::Due(chosen) => chosen.meets(&due_of(page)),
            Chosen::Focus(chosen) => chosen.meets(&is_in_focus(page)),
            Chosen::FirstStep(_) => met(step.is_none()),
            Chosen::StepDone { step: done, .. } => met(step.as_ref() == Some(done)),
            Chosen::Finish(Finishing { was, step: done }) => {
                if Standing::of(page) == Some(*was) && done.is_some() && step != *done {
                    return another(step_said(step.as_deref()));
                }
                met(Standing::of(page) == Some(*was))
            }
            Chosen::Aside(was) => met(Standing::of(page) == Some(*was)),
            Chosen::Reopen(Reopening { was, .. }) => met(ClosedAs::of(page) == Some(*was)),
        };
        meets.unwrap_or_else(|| another(self.holds(page, today)))
    }

    pub fn made(&self, title: &str, today: Date) -> String {
        match self {
            Chosen::Due(chosen) => chosen.made(today),
            Chosen::Focus(FromTo { to: true, .. }) => format!("“{title}” is now in focus"),
            Chosen::Focus(FromTo { to: false, .. }) => format!("“{title}” is no longer in focus"),
            Chosen::Standing(FromTo { to, .. }) => format!("“{title}” is now {}", to.name().to_lowercase()),
            Chosen::FirstStep(_) => "The next step is set".to_owned(),
            Chosen::StepDone { next: Some(_), .. } => "Step done, the next one is set".to_owned(),
            Chosen::StepDone { next: None, .. } => "Step done".to_owned(),
            Chosen::Finish(_) => format!("“{title}” is done"),
            Chosen::Aside(_) => format!("“{title}” is set aside"),
            Chosen::Reopen(_) => opened_again(title),
        }
    }

    pub fn undone(&self, title: &str, page: &Page, today: Date) -> String {
        again(title, &self.holds(page, today))
    }
}

/// The task a row's button finishes, by its permanent id, and what the button is called.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Settles {
    pub task: String,
    pub name: String,
}

pub fn settled_as(owed: bool, waiting: bool) -> &'static str {
    match (owed, waiting) {
        (true, _) => "Sent",
        (false, true) => "Got it",
        (false, false) => "Done",
    }
}

pub fn settled(name: &str, text: &str) -> String {
    format!("{name}: {text}")
}

pub fn unsettled(text: &str) -> String {
    again(text, "is open")
}

pub fn opened_again(text: &str) -> String {
    format!("“{text}” is open again")
}

pub fn done_again(text: &str) -> String {
    again(text, "is done")
}

pub fn put_under(text: &str, page: &str) -> String {
    format!("“{text}” is now under “{page}”")
}

pub fn under_nothing_again(text: &str) -> String {
    again(text, "is under no page")
}

pub fn has_its_place(text: &str) -> String {
    another(text, "is with a person or under a page")
}

pub fn holds_no_task(path: &str) -> String {
    format!("A task cannot be put under `{path}`: it is no open project, initiative, goal or area.")
}

pub fn added(text: &str) -> String {
    format!("Task added: {text}")
}

pub fn taken_away_again(text: &str) -> String {
    again(text, "is taken away")
}

pub enum NotSaved {
    Git(String),
    Taken(String),
    Unread(String),
}

impl NotSaved {
    pub fn said(&self) -> String {
        let to_do = match self {
            NotSaved::Git(_) => "Put right what git says below, then try again.",
            NotSaved::Taken(_) => "Another program is using git: let it finish, then try again.",
            NotSaved::Unread(_) => "They cannot be read: put right what is said below, then try again.",
        };
        format!("Your tasks could not be saved. {to_do}")
    }

    pub fn detail(self) -> String {
        match self {
            NotSaved::Git(why) | NotSaved::Unread(why) => why,
            NotSaved::Taken(lock) => format!("It holds `{lock}`. If no program is running, remove that file."),
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;

    fn page(fields: &str) -> Page {
        parse(&format!("---\ntitle: A\n{fields}\n---\n")).expect("a page")
    }

    fn today() -> Date {
        "2026-12-09".parse().expect("a date")
    }

    fn changeable(fields: &str) -> Option<Changeable> {
        let path = RelPath::new("projects/a.md").expect("a path");
        Changeable::of(&path, &page(fields), &RefIndex::of(&[]), today(), Is { quiet: true, held_to_its_step: false })
    }

    fn chosen(wanted: &str) -> Option<Chosen> {
        serde_json::from_str::<Wanted>(wanted).ok()?.chosen()
    }

    #[test]
    fn only_open_work_that_keeps_its_name_is_changed_whole_and_a_goal_has_no_focus() {
        let told = |fields: &str| changeable(fields)?.open.map(|held| (held.standing, held.due, held.focus));
        let due = Some("2026-12-20".to_owned());
        for (fields, held) in [
            ("kind: project\nstatus: idea\ndue: 2026-12-20", Some((Standing::Waiting, due, Some(false)))),
            ("kind: initiative\nstatus: blocked\nattention: focus", Some((Standing::Blocked, None, Some(true)))),
            ("kind: goal\nstatus: active\ndue: soon\nattention: focus", Some((Standing::Active, None, None))),
            ("kind: project\nstatus: done", None),
            ("kind: project\nstatus: archived", None),
            ("kind: project\nstatus: strange", None),
            ("kind: area\nstatus: active", None),
            ("kind: project\nstatus: active\ntags: [perf-review]", None),
            ("kind: goal\nstatus: active\ntags: [evidence]", None),
            ("kind: resource\nstatus: active\ntags: [person]", None),
        ] {
            assert_eq!(told(fields), held, "{fields}");
        }
    }

    #[test]
    fn open_work_is_closed_or_moved_from_its_status_and_closed_work_only_opened() {
        let offered = |fields: &str| -> Vec<(String, bool)> {
            let statuses = changeable(fields).expect("work").statuses.into_iter();
            statuses.map(|offered| (offered.name, offered.held)).collect()
        };
        let open = |held: &str| ["Active", "Blocked", "Not started"].map(|name| (name.to_owned(), name == held));
        let closed = ["Done", "Set aside"].map(|name| (name.to_owned(), false));
        assert_eq!(offered("kind: project\nstatus: idea"), [open("Not started").to_vec(), closed.to_vec()].concat());
        for status in ["done", "archived"] {
            assert_eq!(offered(&format!("kind: goal\nstatus: {status}")), open(""), "{status}");
        }
        for (status, quiet) in [("active", true), ("blocked", false), ("planned", false)] {
            let work = changeable(&format!("kind: project\nstatus: {status}")).expect("work");
            assert_eq!(work.open.map(|open| open.quiet), Some(quiet), "{status}");
        }
    }

    #[test]
    fn a_step_is_one_line_and_none_before_and_after_is_no_change() {
        let step = |was: &str, to: &str| chosen(&format!(r#"{{"step":{{"was":{was},"to":{to}}}}}"#));
        let done = |next: Option<&str>| Chosen::StepDone { step: "a".to_owned(), next: next.map(str::to_owned) };
        assert_eq!(step(r#""a""#, r#"" b ""#), Some(done(Some("b"))));
        assert_eq!(step(r#""a""#, "null"), Some(done(None)));
        assert_eq!(step(r#""a""#, r#""  ""#), Some(done(None)));
        assert_eq!(step("null", r#""b""#), Some(Chosen::FirstStep("b".to_owned())));
        for (was, to) in [("null", "null"), ("null", r#"" ""#), ("null", r#""a\nb""#), (r#""a""#, r#""b\u2028c""#)] {
            assert_eq!(step(was, to), None, "{was} to {to}");
        }
    }

    #[test]
    fn a_date_is_said_with_how_far_it_is() {
        for (due, want) in [
            ("2026-12-09", "It is due today, 9 December."),
            ("2026-12-10", "It is due 10 December, in 1 day."),
            ("2027-01-01", "It is due 1 January 2027, in 23 days."),
            ("2026-12-08", "It is due 8 December, yesterday."),
            ("2026-12-04", "It is due 4 December, 5 days ago."),
        ] {
            assert_eq!(said(due.parse().expect("a date"), today()), want);
        }
    }

    #[test]
    fn the_days_run_from_the_date_ahead_or_from_today_and_end_with_the_next_month() {
        let said = |due: &str| -> Vec<String> {
            let days = days(due.parse().ok(), today()).into_iter();
            days.map(|day| format!("{} {} {}", day.name, day.said, day.on)).collect()
        };
        let from_today = [
            "In a week Wed 16 December 2026-12-16",
            "In two weeks Wed 23 December 2026-12-23",
            "End of January Sun 31 January 2027 2027-01-31",
        ];
        for due in ["", "2026-12-09", "2026-11-01"] {
            assert_eq!(said(due), from_today, "{due}");
        }
        assert_eq!(
            said("2027-01-31"),
            [
                "A week later Sun 7 February 2027 2027-02-07",
                "Two weeks later Sun 14 February 2027 2027-02-14",
                "End of February Sun 28 February 2027 2027-02-28",
            ]
        );
        assert!(said("9999-12-31").is_empty(), "no day is offered past the calendar");
    }

    #[test]
    fn a_request_names_one_of_these_changes_whole_or_none() {
        for none in [
            r#"{"due":{"was":null}}"#,
            r#"{"due":{"to":"2026-12-20"}}"#,
            r#"{"due":{"was":null,"to":"2026-02-30"}}"#,
            r#"{"due":{"was":null,"to":"2026-12-20","also":1}}"#,
            r#"{"standing":{"was":"active","to":"done"}}"#,
            r#"{"focus":{"was":false,"to":"tracking"}}"#,
            r#"{"next":{"was":null,"to":"a"}}"#,
            r#"{"step":{"to":"a"}}"#,
            r#"{"finish":{"was":"active"}}"#,
            r#"{"finish":{"was":"done","step":null}}"#,
            r#"{"aside":{"was":"done"}}"#,
            r#"{"reopen":{"was":"active","to":"active"}}"#,
            r#"{"due":{"was":null,"to":null},"focus":{"was":false,"to":true}}"#,
        ] {
            assert_eq!(chosen(none), None, "{none}");
        }
        let due = chosen(r#"{"due":{"was":null,"to":"2026-12-20"}}"#).expect("a change");
        assert_eq!(due.change(), Change::Due("2026-12-20".parse().ok()));
    }

    #[test]
    fn a_change_meets_the_fact_the_screen_shows_and_says_what_it_holds_instead() {
        let meets = |wanted: &str, fields: &str| {
            chosen(wanted).expect("a change").meets("A", &page(&format!("kind: project\n{fields}")), today())
        };
        let start = r#"{"standing":{"was":"waiting","to":"active"}}"#;
        assert_eq!(meets(start, "status: idea"), Meets::Free);
        assert_eq!(meets(start, "status: active"), Meets::Another("“A” is active now.".to_owned()));
        assert_eq!(meets(start, "status: done"), Meets::Another("“A” is done now.".to_owned()));
        assert_eq!(meets(r#"{"standing":{"was":"waiting","to":"waiting"}}"#, "status: idea"), Meets::Already);
        let moved = r#"{"due":{"was":"2026-12-10","to":"2026-12-20"}}"#;
        assert_eq!(meets(moved, "due: 2026-12-11"), Meets::Another("“A” is due on 11 December now.".to_owned()));
        assert_eq!(meets(moved, "status: idea"), Meets::Another("“A” is without a date now.".to_owned()));
        let finish = r#"{"finish":{"was":"active","step":"a"}}"#;
        assert_eq!(meets(finish, "status: active\nnext: a"), Meets::Free);
        let another = Meets::Another("“A” has “b” as its next step now.".to_owned());
        assert_eq!(meets(finish, "status: active\nnext: b"), another);
        assert_eq!(meets(finish, "status: done\nnext: b"), Meets::Another("“A” is done now.".to_owned()));
        assert_eq!(meets(r#"{"finish":{"was":"active","step":null}}"#, "status: active\nnext: b"), Meets::Free);
        assert_eq!(meets(r#"{"step":{"was":null,"to":"a"}}"#, "next: b"), another);
        let none = Meets::Another("“A” has no next step now.".to_owned());
        assert_eq!(meets(r#"{"step":{"was":"a","to":"a"}}"#, "status: active"), none);
        assert_eq!(meets(r#"{"step":{"was":"a","to":"a"}}"#, "next: a"), Meets::Free, "a step may be done twice");
        assert_eq!(meets(r#"{"reopen":{"was":"aside","to":"active"}}"#, "status: archived"), Meets::Free);
        let focus = r#"{"focus":{"was":false,"to":true}}"#;
        assert_eq!(meets(focus, "attention: focus"), Meets::Another("“A” is in focus now.".to_owned()));
        assert_eq!(meets(focus, "attention: tracking"), Meets::Free);
    }

    #[test]
    fn a_change_and_its_undoing_are_named() {
        for (wanted, fields, made, undone) in [
            (
                r#"{"due":{"was":null,"to":"2027-01-02"}}"#,
                "status: idea",
                "Due on 2 January 2027",
                "Undone: “A” is without a date again",
            ),
            (
                r#"{"due":{"was":"2026-12-10","to":null}}"#,
                "due: 2026-12-10",
                "It has no date any more",
                "Undone: “A” is due on 10 December again",
            ),
            (
                r#"{"standing":{"was":"active","to":"waiting"}}"#,
                "status: active",
                "“A” is now not started",
                "Undone: “A” is active again",
            ),
            (
                r#"{"focus":{"was":true,"to":false}}"#,
                "attention: focus",
                "“A” is no longer in focus",
                "Undone: “A” is in focus again",
            ),
            (r#"{"step":{"was":"a","to":null}}"#, "next: a", "Step done", "Undone: “A” has “a” as its next step again"),
            (
                r#"{"reopen":{"was":"aside","to":"active"}}"#,
                "status: archived",
                "“A” is open again",
                "Undone: “A” is set aside again",
            ),
        ] {
            let chosen = chosen(wanted).expect("a change");
            assert_eq!(chosen.made("A", today()), made);
            assert_eq!(chosen.undone("A", &page(fields), today()), undone);
        }
    }
}
