use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::title;
use pinax_pages::change::Change;
use pinax_pages::page::Page;
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Kind, Status};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::page::{is_in_focus, is_plain, kind_of, status_of, status_said};
use crate::words::{ago, counted, dated};

const WEEK: i64 = 7;

/// Where open work stands, as the app says and changes it: an idea and what is planned are both not started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    Active,
    Blocked,
    Waiting,
}

/// What a status can be changed to, and its name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct StandingOffered {
    pub name: String,
    pub to: Standing,
}

/// A day a date can be moved to: how far it is, the day in words, and as a page writes it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct DayOffered {
    pub name: String,
    pub said: String,
    pub on: String,
}

/// What the app changes of an open project, initiative or goal: what each holds, its date in words too, and what its
/// status and its date can become. A goal has no focus.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Changeable {
    pub path: String,
    pub title: String,
    pub standing: Standing,
    pub standings: Vec<StandingOffered>,
    pub due: Option<String>,
    pub said: Option<String>,
    pub focus: Option<bool>,
    pub days: Vec<DayOffered>,
}

/// A change of one fact, from what the screen shows to what is chosen: a date is a day, or none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Wanted {
    Standing(FromTo<Standing>),
    Due(FromTo<Option<String>>),
    Focus(FromTo<bool>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FromTo<T> {
    #[serde(deserialize_with = "T::deserialize", bound(deserialize = "T: Deserialize<'de>"))]
    pub was: T,
    #[serde(deserialize_with = "T::deserialize", bound(deserialize = "T: Deserialize<'de>"))]
    pub to: T,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chosen {
    Standing(FromTo<Standing>),
    Due(FromTo<Option<Date>>),
    Focus(FromTo<bool>),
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

fn due_of(page: &Page) -> Option<Date> {
    page.text("due")?.parse().ok()
}

pub fn can_change(page: &Page, index: &RefIndex<'_>) -> bool {
    matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative | Kind::Project))
        && !is_review_or_evidence(page)
        && !is_plain(page, index)
}

pub fn no_work(path: &str) -> String {
    format!("`{path}` is gone, or is no work any more. If it was moved or renamed, open it from where it is now.")
}

fn has_focus(page: &Page) -> bool {
    kind_of(page) != Some(Kind::Goal)
}

impl Changeable {
    pub fn of(path: &RelPath, page: &Page, index: &RefIndex<'_>, today: Date) -> Option<Changeable> {
        if !can_change(page, index) || is_finished(page) {
            return None;
        }
        let due = due_of(page);
        Some(Changeable {
            path: path.to_string(),
            title: title(path, page).to_owned(),
            standing: Standing::of(page)?,
            standings: Standing::ALL.map(|to| StandingOffered { name: to.name().to_owned(), to }).into(),
            due: due.map(|due| due.to_string()),
            said: due.map(|due| said(due, today)),
            focus: has_focus(page).then(|| is_in_focus(page)),
            days: days(due, today),
        })
    }
}

fn said(due: Date, today: Date) -> String {
    let on = dated(due, Some(today.year()));
    match due.days_since(today) {
        0 => format!("It is due today, {on}."),
        ahead if ahead > 0 => format!("It is due {on}, in {}.", counted(ahead)),
        late => format!("It is due {on}, {}.", ago(-late)),
    }
}

fn days(due: Option<Date>, today: Date) -> Vec<DayOffered> {
    let ahead = due.filter(|due| *due > today);
    let from = ahead.unwrap_or(today);
    let [week, weeks] =
        if ahead.is_some() { ["A week later", "Two weeks later"] } else { ["In a week", "In two weeks"] };
    let first = |months| Date::new(from.year(), from.month(), 1).ok()?.add_months(months);
    let end = first(2).and_then(|next| next.add_days(-1));
    let month = end.map(|end| format!("End of {}", end.worded().split_once(' ').map_or("", |(_, month)| month)));
    [(Some(week.to_owned()), from.add_days(WEEK)), (Some(weeks.to_owned()), from.add_days(2 * WEEK)), (month, end)]
        .into_iter()
        .filter_map(|(name, on)| {
            let (name, on) = (name?, on?);
            let weekday: String = on.weekday_name().chars().take(3).collect();
            Some(DayOffered { name, said: format!("{weekday} {}", dated(on, Some(today.year()))), on: on.to_string() })
        })
        .collect()
}

impl Wanted {
    pub fn chosen(&self) -> Option<Chosen> {
        let day =
            |on: &Option<String>| on.as_ref().map(|on| on.parse::<Date>().ok()).map_or(Some(None), |on| on.map(Some));
        Some(match self {
            Wanted::Standing(wanted) => Chosen::Standing(*wanted),
            Wanted::Due(FromTo { was, to }) => Chosen::Due(FromTo { was: day(was)?, to: day(to)? }),
            Wanted::Focus(wanted) => Chosen::Focus(*wanted),
        })
    }
}

fn due_said(due: Option<Date>, today: Date) -> String {
    due.map_or_else(|| "without a date".to_owned(), |due| format!("due on {}", dated(due, Some(today.year()))))
}

fn focus_said(is_in_focus: bool) -> &'static str {
    if is_in_focus { "in focus" } else { "not in focus" }
}

impl<T: PartialEq> FromTo<T> {
    fn meets(&self, held: &T) -> Option<Meets> {
        (*held == self.was).then(|| if *held == self.to { Meets::Already } else { Meets::Free })
    }
}

impl Chosen {
    pub fn change(self) -> Change {
        match self {
            Chosen::Standing(FromTo { to, .. }) => Change::Status(to.status()),
            Chosen::Due(FromTo { to, .. }) => Change::Due(to),
            Chosen::Focus(FromTo { to, .. }) => Change::Focus(to),
        }
    }

    pub fn is_of(self, page: &Page) -> bool {
        has_focus(page) || !matches!(self, Chosen::Focus(_))
    }

    fn holds(self, page: &Page, today: Date) -> String {
        match self {
            Chosen::Standing(_) => match status_of(page) {
                Some((_, said)) if Standing::of(page).is_none() => said.to_owned(),
                Some((_, said)) => said.to_lowercase(),
                None => "without a status".to_owned(),
            },
            Chosen::Due(_) => due_said(due_of(page), today),
            Chosen::Focus(_) => focus_said(is_in_focus(page)).to_owned(),
        }
    }

    pub fn meets(self, title: &str, page: &Page, today: Date) -> Meets {
        let meets = match self {
            Chosen::Standing(chosen) => Standing::of(page).and_then(|held| chosen.meets(&held)),
            Chosen::Due(chosen) => chosen.meets(&due_of(page)),
            Chosen::Focus(chosen) => chosen.meets(&is_in_focus(page)),
        };
        meets.unwrap_or_else(|| Meets::Another(format!("“{title}” is {} now.", self.holds(page, today))))
    }

    pub fn made(self, title: &str, today: Date) -> String {
        let day = |due| dated(due, Some(today.year()));
        match self {
            Chosen::Due(FromTo { was: Some(_), to: Some(due) }) => format!("Moved to {}", day(due)),
            Chosen::Due(FromTo { was: None, to: Some(due) }) => format!("Due on {}", day(due)),
            Chosen::Due(FromTo { to: None, .. }) => "It has no date any more".to_owned(),
            Chosen::Focus(FromTo { to: true, .. }) => format!("“{title}” is now in focus"),
            Chosen::Focus(FromTo { to: false, .. }) => format!("“{title}” is no longer in focus"),
            Chosen::Standing(FromTo { to, .. }) => format!("“{title}” is now {}", to.name().to_lowercase()),
        }
    }

    pub fn undone(self, title: &str, page: &Page, today: Date) -> String {
        format!("Undone: “{title}” is {} again", self.holds(page, today))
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
        Changeable::of(&path, &page(fields), &RefIndex::of(&[]), today())
    }

    fn chosen(wanted: &str) -> Option<Chosen> {
        serde_json::from_str::<Wanted>(wanted).ok()?.chosen()
    }

    #[test]
    fn only_open_work_that_keeps_its_name_is_changed_and_a_goal_has_no_focus() {
        let told = |fields: &str| changeable(fields).map(|held| (held.standing, held.due, held.focus));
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
        assert_eq!(meets(start, "status: done"), Meets::Another("“A” is Done now.".to_owned()));
        assert_eq!(meets(r#"{"standing":{"was":"waiting","to":"waiting"}}"#, "status: idea"), Meets::Already);
        let moved = r#"{"due":{"was":"2026-12-10","to":"2026-12-20"}}"#;
        assert_eq!(meets(moved, "due: 2026-12-11"), Meets::Another("“A” is due on 11 December now.".to_owned()));
        assert_eq!(meets(moved, "status: idea"), Meets::Another("“A” is without a date now.".to_owned()));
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
        ] {
            let chosen = chosen(wanted).expect("a change");
            assert_eq!(chosen.made("A", today()), made);
            assert_eq!(chosen.undone("A", &page(fields), today()), undone);
        }
    }
}
