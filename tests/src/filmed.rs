use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::site::steps_of;
use crate::walking::Named;
use crate::workload::{build_clean_store, page};
use crate::{Client, Sandbox, meeting_with, path_of_meeting, review_page, series_page, task};

const NOW: &str = "2026-12-24T09:00:00Z";

pub const DAY: &str = "Thursday 24 December";

pub const SIZE: (u32, u32) = (1280, 800);

const INES: &str = "n-2cb487";

const NIGHTS: &str = "Who covers the nights in January";

const LEFT_OPEN: &str = "The crane inspection";

const CARRIED: &str = "↩ 2026-12-17#b9c279 — The crane inspection";

const A_SCREEN_IS_READ: Duration = Duration::from_millis(2600);

const A_LETTER_IS_TYPED: Duration = Duration::from_millis(45);

#[derive(Debug)]
pub enum Does {
    Sees,
    Opens,
    Presses(&'static str),
    Ticks,
    Writes(&'static str),
    IsShown(&'static str),
}

use Does::{IsShown, Opens, Presses, Sees, Ticks, Writes};

pub struct Walk {
    pub name: &'static str,
    does: &'static [Does],
}

pub const WALKS: [Walk; 2] = [
    Walk {
        name: "hold-a-one-to-one",
        does: &[
            Sees,
            Opens,
            Sees,
            Presses("checkbox"),
            IsShown("Undo"),
            Writes("Bo takes the first week."),
            Presses("button"),
            Writes("Bo covers the nights until the 24th"),
            Presses("button"),
            IsShown("Bo covers the nights until the 24th"),
            Presses("button"),
            Sees,
            Presses("button"),
            IsShown("Meeting closed"),
        ],
    },
    Walk {
        name: "tour",
        does: &[
            Sees,
            Opens,
            Presses("checkbox"),
            IsShown("Undo"),
            Presses("button"),
            Presses("button"),
            IsShown("Meeting closed"),
            Opens,
            Presses("button"),
            Writes("Order the winter gloves"),
            Presses("button"),
            IsShown("Task added:"),
            Ticks,
            IsShown("Done: Order the winter gloves"),
            Opens,
            Presses("button"),
            IsShown("Added to the history of"),
            Presses("button"),
            Presses("menuitem"),
            Sees,
        ],
    },
];

#[track_caller]
pub fn walk(name: &str) -> &'static Walk {
    let known = || WALKS.map(|walk| walk.name).join(", ");
    WALKS.iter().find(|walk| walk.name == name).unwrap_or_else(|| panic!("no walk {name}: one of {}", known()))
}

impl Walk {
    #[track_caller]
    pub fn begins(&self, s: &Sandbox, address: &str, day: &str) -> Client {
        let mut client = s.client();
        client.open_as(address, "light", SIZE);
        client.shows(day);
        client.stands_still();
        client
    }

    #[track_caller]
    pub fn is_walked(&self, client: &mut Client, page: &str, text: &str) {
        self.goes(client, page, text, None);
    }

    #[track_caller]
    pub fn is_recorded(&self, client: &mut Client, page: &str, text: &str, to: &Path) {
        client.records(to, |client| {
            client.lingers(A_SCREEN_IS_READ);
            self.goes(client, page, text, Some(A_SCREEN_IS_READ));
        });
    }

    #[track_caller]
    fn goes(&self, client: &mut Client, page: &str, text: &str, pause: Option<Duration>) {
        let steps = steps_of(text);
        for (step, names) in &steps {
            assert!(!names.is_empty(), "{}: step {step} names nothing, so the video cannot show it", page);
        }
        let mut names = steps.iter().flat_map(|(step, names)| names.iter().map(move |name| (step, name)));
        for does in self.does {
            if let IsShown(what) = does {
                client.shows(what);
                continue;
            }
            let named = names.next();
            let (step, name) = named.unwrap_or_else(|| panic!("{}: no step names what is done next: {does:?}", page));
            let _named = Named(format!("{}, step {step}, “{name}”", page));
            match does {
                Opens => client.opens(name),
                Presses(role) => client.presses(role, name),
                Ticks => client.ticks(name),
                Writes(what) => client.writes(name, what, pause.map(|_| A_LETTER_IS_TYPED)),
                Sees | IsShown(_) => client.sees(name),
            }
            client.stands_still();
            if let (Some(pause), false) = (pause, matches!(does, Sees)) {
                client.lingers(pause);
            }
        }
        let left: Vec<String> = names.map(|(step, name)| format!("step {step}, “{name}”")).collect();
        assert!(left.is_empty(), "{}: named and never come to: {left:?}", page);
        assert_eq!(client.complaints(), Vec::<String>::new(), "{}", page);
    }
}

pub fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_hc();
    s.built_once("the port's work", build);
    s
}

type PageOfThePort = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)]);

const OF_THE_PORT: [PageOfThePort; 16] = [
    ("areas/port", "Port operations", "area", &[("summary", "Ships in and out on time, and nobody hurt")]),
    ("areas/people", "The people I lead", "area", &[("summary", "Each one knows what comes next for them")]),
    (
        "goals/delays",
        "Cut port delays by a third",
        "goal",
        &[("due", "2027-01-29"), ("parent", "[[port]]"), ("summary", "Ships waited 31 hours. They are to wait 20.")],
    ),
    (
        "goals/leads",
        "Two people ready to lead by summer",
        "goal",
        &[("horizon", "year"), ("parent", "[[people]]"), ("due", "2027-06-30")],
    ),
    ("projects/plan", "One way to plan every port", "initiative", &[("parent", "[[delays]]")]),
    (
        "projects/customs",
        "Customs pre-clearance pilot",
        "project",
        &[("parent", "[[delays]]"), ("due", "2026-12-19"), ("next", "get Halmsund's signed data agreement")],
    ),
    (
        "projects/route",
        "Route planner rewrite",
        "project",
        &[
            ("parent", "[[plan]]"),
            ("due", "2027-01-29"),
            ("attention", "focus"),
            ("next", "decide whether the old solver stays as a fallback"),
        ],
    ),
    (
        "projects/berth",
        "Berth data feed",
        "project",
        &[("parent", "[[plan]]"), ("due", "2027-01-15"), ("next", "ask the port for test credentials")],
    ),
    (
        "projects/hours",
        "One number for how long a ship has waited",
        "project",
        &[("parent", "[[delays]]"), ("due", "2027-01-08"), ("next", "send the draft to the harbour master")],
    ),
    (
        "projects/handover",
        "Bo runs the January planning",
        "project",
        &[("parent", "[[leads]]"), ("attention", "focus"), ("due", "2027-01-22"), ("next", "sit in on the first one")],
    ),
    ("projects/drills", "Winter safety drills", "project", &[("parent", "[[port]]"), ("due", "2026-12-28")]),
    ("projects/gate", "A second gate for lorries", "project", &[("parent", "[[port]]"), ("attention", "tracking")]),
    (
        "resources/ines-carvalho",
        "Ines Carvalho",
        "resource",
        &[("tags", "[person]"), ("summary", "Runs the port of Halmsund")],
    ),
    ("resources/ravi-menon", "Ravi Menon", "resource", &[("tags", "[person]"), ("summary", "Leads the planners")]),
    ("resources/bo-dahl", "Bo Dahl", "resource", &[("tags", "[person]"), ("summary", "Plans the berths")]),
    ("resources/noor-haddad", "Noor Haddad", "resource", &[("tags", "[person]"), ("summary", "Leads the platform")]),
];

type TaskOfThePort = (&'static str, &'static [&'static str], &'static str, Option<&'static str>, &'static str);

const TASKS: [TaskOfThePort; 3] = [
    ("Send the on-call rota draft", &["they-wait", "ines-carvalho"], "2026-12-10", None, ""),
    ("The signed data agreement", &["i-wait", "ines-carvalho"], "2026-12-18", None, "customs"),
    ("Book the room for the drills", &[], "2026-12-21", Some("2026-12-28"), "drills"),
];

fn tasks() -> Value {
    let kept = TASKS.iter().enumerate().map(|(n, (text, tags, created, due, under))| {
        let mut task = task(&format!("aaaaaaaa-{n:04}-4111-8111-111111111111"), 0, tags, under);
        task["summary"] = json!(text);
        task["priority"] = json!("");
        task["created"] = json!(format!("{created}T10:00:00Z"));
        task["due"] = json!(due.map(|due| format!("{due}T00:00:00Z")).unwrap_or_default());
        task
    });
    kept.collect()
}

fn meets(s: &Sandbox, series: &str, title: &str, with: &[&str], every: &str, days: &[(&str, &str, &[&str], &[&str])]) {
    let text = series_page(title, with, "").replace("cadence: 1w", &format!("cadence: {every}"));
    s.write(&format!("resources/{series}.md"), &text);
    for (day, status, topics, decisions) in days {
        let meeting = meeting_with(series, day, status, topics, decisions).replace("1:1 with Pat", title);
        let talked = |topic: &&&str| *status == "done" && **topic != LEFT_OPEN;
        let meeting = topics
            .iter()
            .filter(talked)
            .fold(meeting, |held, topic| held.replace(&format!("- [ ] {topic}\n"), &format!("- [x] {topic}\n")));
        s.write(&path_of_meeting(series, day), &meeting);
    }
}

fn build(s: &Sandbox) {
    build_clean_store(s);
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.write(
        "pinax.toml",
        "[due]\nlead_days = 7\n[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 7\n",
    );
    for (path, title, kind, fields) in OF_THE_PORT {
        s.write(&format!("{path}.md"), &page(title, kind, "active", "2026-12-14", fields));
    }
    let review = review_page("2026-12-30", "planned", None, "2026-12-14", "");
    s.write("areas/example-area.md", &page("The year", "area", "active", "2026-12-14", &[]));
    s.write("resources/n-7ab3c2.md", &review.replace("title: Review", "title: Your review"));
    let last = "Bo learns the crane before Easter";
    let one_to_one: [(&str, &str, &[&str], &[&str]); 3] = [
        ("2026-12-24", "planned", &[NIGHTS, CARRIED, "What Halmsund still has to sign"], &[]),
        ("2026-12-17", "done", &["The winter timetable", LEFT_OPEN], &["The night boat goes on until March"]),
        ("2026-12-10", "done", &["Two ships in one berth"], &[last]),
    ];
    meets(s, INES, "1:1 with Ines", &["ines-carvalho"], "1w", &one_to_one);
    meets(
        s,
        "n-3fd201",
        "1:1 with Ravi",
        &["ravi-menon"],
        "1w",
        &[("2026-12-29", "planned", &["The new planner"], &[])],
    );
    let all = ["ines-carvalho", "ravi-menon", "bo-dahl"];
    meets(s, "n-3fd202", "Port managers", &all, "1w", &[("2026-12-30", "planned", &[], &[])]);
    meets(
        s,
        "n-3fd203",
        "1:1 with Bo",
        &["bo-dahl"],
        "2w",
        &[("2026-12-31", "planned", &["January, day by day"], &[])],
    );
    meets(s, "n-3fd204", "1:1 with Noor", &["noor-haddad"], "2w", &[("2027-01-05", "planned", &[], &[])]);
    s.tasks(&tasks());
    s.pinax(&["hooks", "--install"]).ok();
    s.commit_all_past_the_gate("store: the pages");
    for (at, args) in [
        (
            "2026-12-24T07:40:00Z",
            &["--about", "route", "Halmsund could test the planner in January, for two weeks"][..],
        ),
        ("2026-12-23T17:05:00Z", &["The coffee machine on the quay is broken again"]),
    ] {
        s.pinax_with_env(&[&["capture"], args].concat(), "PINAX_NOW", at).ok();
    }
}
