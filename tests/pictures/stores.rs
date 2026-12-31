use std::fs;

use pinax_spec::noted::news;
use pinax_spec::waiting::{Part, field, the_page};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{
    Client, HERDR_ON_PATH, Sandbox, Serving, evidence_page, fm, meeting_with, review_page, series_page, task,
};
use serde_json::{Value, json};

use crate::Draw;

const NOW: &str = "2026-12-09T09:00:00Z";

const TODAY: &str = "Wednesday 9 December";

const ROUTE: &str = "projects/route.md";

const THE_ONE_NEW: &str = "ST221.new.md";

const LONG: &str = "Agree with the harbour master on the winter berths, the fuel dock and the new timetable for 2027";

const PLAN: &str = "
The harbour closes at **six** in winter, so the last boat leaves at five. The timetable follows from [[winter-hours]].

## The plan

1. Ask the harbour master for the winter hours
2. Draw the route on the chart
   - North side first, it is the sheltered one
3. Sail it once with [[sam-roe]]

> A route nobody has sailed is a drawing.

| Port | Boats | Last departure |
| --- | --- | --- |
| North | 12 | 17:00 |
| South | 4 | 16:30 |

## Milestones

- [x] 2026-12-01 — winter hours agreed
- [ ] 2026-12-20 — route sailed once
- [ ] 2027-01-15 — timetable printed

## Current state

The north side is drawn. The south side waits for the tide tables.

## Decisions

### Leave the south port for spring — 2026-12-04

The tables come in March, and a timetable without tides is wrong. [[crew]] knows.

### ~~Print the timetable first~~ — 2026-11-20

It would have been out of date by January.

### Sail by day only — 2026-11-28
";

fn store() -> Sandbox {
    clean_store(NOW).with_hc()
}

fn at(s: &Sandbox, address: &str, shows: &str) -> Client {
    let mut client = s.client();
    client.open(address);
    client.shows(shows);
    client
}

fn on_page(s: &Sandbox, web: &Serving<'_>, path: &str, shows: &str) -> Client {
    let mut client = at(s, web.address(), TODAY);
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
    client
}

fn owed(uuid: &str, summary: &str, tag: &str, created: &str) -> Value {
    let mut task = task(uuid, 1, &[tag, "pat-doe"], "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

fn busy() -> Sandbox {
    let s = store();
    s.write(
        "pinax.toml",
        "[due]\nlead_days = 3\n[day]\npick_max = 8\n[limits.focus]\nmax = 2\n[limits.active]\nmax = 6\n[tasks]\n\
         owed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 3\n",
    );
    for (slug, name) in [("pat-doe", "Pat Doe"), ("sam-roe", "Sam Roe")] {
        s.write(&format!("resources/{slug}.md"), &fm(name, "resource", "active", &["person"], ""));
    }
    for (slug, title, fields) in [
        ("lease", "Renew the lease", &[("due", "2026-12-05"), ("next", "call the bank")][..]),
        ("keys", "Return the keys of the old workshop", &[("due", "2026-12-08")]),
        ("talk", "Write the talk", &[("attention", "focus"), ("next", "the outline")]),
        ("train", "Book the train", &[("due", "2026-12-11")]),
        ("berths", LONG, &[("due", "2026-12-12"), ("next", "send the draft to the harbour master")]),
        ("shelves", "Order the shelves", &[("due", "2026-12-20")]),
        ("lamps", "Choose the lamps", &[("due", "2026-12-22")]),
        ("market", "Watch the market", &[("attention", "tracking")]),
    ] {
        s.write(&format!("projects/{slug}.md"), &project(title, fields));
    }
    s.write("projects/sail.md", &page("Learn to sail", "project", "active", "2026-09-01", &[]));
    s.write("projects/hall.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    s.tasks(&json!([
        owed("11111111-1111-4111-8111-111111111111", "Send Pat the notes", "they-wait", "2026-12-02"),
        owed("22222222-2222-4222-8222-222222222222", "Get the keys back", "i-wait", "2026-12-04"),
    ]));
    for (sid, title, who) in [("n-abc123", "Pat / me", "pat-doe"), ("n-abc124", "Harbour weekly", "sam-roe")] {
        s.series(sid, title, &[who]);
        s.write(&format!("resources/{sid}/2026-12-09-{sid}.md"), &meeting_with(sid, "2026-12-09", "planned", &[], &[]));
    }
    s
}

pub fn busy_day(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    draw(&mut at(&s, web.address(), TODAY));
}

pub fn day_of_a_manual_behind(draw: Draw<'_>) {
    let s = busy();
    s.write("AGENTS.md", "# An older manual\n");
    let web = s.serve(&[]);
    draw(&mut at(&s, web.address(), "About your store"));
}

pub fn day_of_a_pinax_behind(draw: Draw<'_>) {
    let s = busy();
    s.synced_by("99.0.0", "2026-01-01T00:00:00Z");
    let web = s.serve(&[]);
    draw(&mut at(&s, web.address(), "About your store"));
}

pub fn day_of_what_is_new(draw: Draw<'_>) {
    let s = busy();
    let news = news();
    s.was_told(news.iter().filter(|note| note.name != THE_ONE_NEW));
    let web = s.serve(&[]);
    draw(&mut at(&s, web.address(), "1 new in Pinax"));
}

pub fn stopped_day(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.clock_says("2026-12-09T14:32:00");
    web.interrupt().ok();
    client.shows("Pinax has stopped");
    draw(&mut client);
}

pub fn quiet_day(draw: Draw<'_>) {
    let s = store();
    s.write("projects/hall.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[("next", "ask again")]));
    s.write("projects/shed.md", &page("Build a shed", "project", "planned", "2026-12-01", &[]));
    let web = s.serve(&[]);
    draw(&mut at(&s, web.address(), "Nothing is late"));
}

pub fn changed_day(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    s.write("projects/lease.md", &project("Renew the lease", &[("due", "2026-12-04"), ("next", "sign it")]));
    client.shows("sign it");
    draw(&mut client);
}

fn saved(s: Sandbox) -> Sandbox {
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.commit_on("2026-12-08", "store: the pages");
    s
}

pub fn day_menu(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.open_menu_of("Write the talk");
    client.shows("Give it a date…");
    draw(&mut client);
}

pub fn day_menu_of_quiet_work(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.open_menu_of("Learn to sail");
    client.shows("Set aside");
    draw(&mut client);
}

pub fn step_dialog(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.open_menu_of("Renew the lease");
    client.choose("menuitem", "Step done, what next…");
    client.shows("What comes next?");
    draw(&mut client);
}

pub fn day_after_a_step(draw: Draw<'_>) {
    let s = saved(busy());
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.open_menu_of("Renew the lease");
    client.choose("menuitem", "Step done, what next…");
    client.fill("What comes next?", "send the bank the signed form");
    client.press_on(&field("What comes next?"), "Enter");
    client.shows("Step done, the next one is set");
    draw(&mut client);
}

fn with_real_tasks(s: Sandbox) -> Sandbox {
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.tasks(&json!([]));
    s.keeps_task("Send Pat the notes", &["they-wait", "pat-doe"], "2026-12-02");
    s.keeps_task("Ask for a room for the talk", &["they-wait", "pat-doe"], "2026-12-07");
    s.keeps_task("Two names of who could learn the crane", &["i-wait", "pat-doe"], "2026-12-04");
    s
}

pub fn settled_day(draw: Draw<'_>) {
    let s = with_real_tasks(busy());
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.choose("button", "Sent: Send Pat the notes");
    client.until("document.querySelector('[data-line]')?.textContent.includes('Undo')");
    draw(&mut client);
}

pub fn unsettled_day(draw: Draw<'_>) {
    let s = with_real_tasks(busy());
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    s.git(&["config", "commit.gpgsign", "true"]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
    client.choose("button", "Sent: Send Pat the notes");
    client.shows("Your tasks could not be saved.");
    draw(&mut client);
}

pub fn settled_person(draw: Draw<'_>) {
    let s = with_real_tasks(talked());
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, PAT, "Between you");
    client.choose("button", "Got it: Two names of who could learn the crane");
    client.until("document.querySelector('[data-line]')?.textContent.includes('Undo')");
    draw(&mut client);
}

pub fn first_step_dialog(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "projects/train.md", "No next step is set");
    client.choose("button", "Set the next step");
    client.shows("What comes next?");
    draw(&mut client);
}

pub fn finished_page(draw: Draw<'_>) {
    let s = saved(sailing(PLAN));
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.choose("button", "Step done");
    client.choose("button", "That was all of it: finish");
    client.shows("“Route planner” is done");
    client.choose("button", "Done");
    client.shows("Not started");
    draw(&mut client);
}

pub fn moved_day(draw: Draw<'_>) {
    let s = saved(busy());
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.open_menu_of("Renew the lease");
    client.choose("menuitem", "Move the date…");
    client.click("In a week");
    client.shows("Moved to 16 December");
    draw(&mut client);
}

pub fn refused_day(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.open_menu_of("Renew the lease");
    client.choose("menuitem", "It is blocked");
    client.shows("pinax commit projects/lease.md");
    draw(&mut client);
}

pub fn date_dialog(draw: Draw<'_>) {
    let s = sailing(PLAN);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.choose("button", "Due 20 December");
    client.shows("Another day");
    draw(&mut client);
}

pub fn status_menu(draw: Draw<'_>) {
    let s = sailing(PLAN);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.choose("button", "Active");
    client.shows("Not started");
    draw(&mut client);
}

pub fn blocked_page(draw: Draw<'_>) {
    let s = saved(sailing(PLAN));
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.choose("button", "Active");
    client.choose("menuitemradio", "Blocked");
    client.shows("“Route planner” is now blocked");
    draw(&mut client);
}

fn sailing(body: &str) -> Sandbox {
    let s = store();
    let fields = [
        ("due", "2026-12-20"),
        ("next", "Call the harbour"),
        ("attention", "focus"),
        ("tags", "[sea, boats]"),
        ("summary", "A winter timetable the crew can keep"),
        ("parent", "[[far]]"),
        ("verified", "2026-12-02"),
    ];
    s.write(ROUTE, &(project("Route planner", &fields) + body));
    s.write("areas/sailing.md", &page("Sailing", "area", "active", "2026-12-01", &[]));
    let year = [("horizon", "year"), ("parent", "[[sailing]]")];
    s.write("goals/far.md", &page("Sail far", "goal", "active", "2026-12-01", &year));
    let sam = "summary: Harbour master, north side\n";
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], sam));
    s.write("resources/winter-hours.md", &fm("Winter hours", "resource", "active", &["reference"], ""));
    s.write("projects/crew.md", &(project("Find a crew", &[]) + "\nNobody signs on before [[route]] is drawn.\n"));
    let lines: String = [
        ("2026-12-04", "winter hours agreed with the harbour"),
        ("2026-12-02", "the north side drawn"),
        ("2026-11-28", "by day only"),
        ("2026-11-24", "the first chart thrown away"),
        ("2026-11-20", "the timetable waits for the route"),
        ("2026-11-02", "begun with [[sam-roe]]"),
    ]
    .iter()
    .map(|(day, said)| format!("- {day} — [[route]]: {said}\n"))
    .collect();
    s.write("log.md", &format!("# Log\n\n{lines}"));
    s
}

pub fn project_page(draw: Draw<'_>) {
    let s = sailing(PLAN);
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, ROUTE, "Sail it once"));
}

pub fn changed_page(draw: Draw<'_>) {
    let s = sailing(PLAN);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    s.pinax(&["set", "route", "next", "Send the harbour the chart"]).ok();
    client.shows("Send the harbour the chart");
    draw(&mut client);
}

fn gone_on(s: &Sandbox) {
    s.write(
        ROUTE,
        &s.read(ROUTE).replace("due: 2026-12-20", "due: 2026-12-29").replace("Sail it once", "Sail it twice"),
    );
    let sailed = "- 2026-12-09 — [[route]]: sailed by day, with two aboard\n";
    s.write("log.md", &s.read("log.md").replacen("- 2026-12-04", &format!("{sailed}- 2026-12-04"), 1));
    s.write("projects/chart.md", &(project("Buy the chart", &[]) + "\nOf the north side.\n"));
    s.write("resources/sam-roe.md", &(s.read("resources/sam-roe.md") + "\n## Context\n\nAway in January.\n"));
}

pub fn what_changed(draw: Draw<'_>) {
    let s = saved(sailing(PLAN));
    drop(s.serve(&[]));
    gone_on(&s);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "lists/changed", "Not seen yet");
    client.click("Already seen");
    draw(&mut client);
}

pub fn nothing_changed(draw: Draw<'_>) {
    let s = saved(sailing(PLAN));
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "lists/changed", "Nothing is new since you last looked."));
}

pub fn page_changed_since(draw: Draw<'_>) {
    let s = saved(sailing(PLAN));
    drop(s.serve(&[]));
    gone_on(&s);
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, ROUTE, "Sail it twice"));
}

pub fn page_not_compared(draw: Draw<'_>) {
    let s = saved(sailing(PLAN));
    drop(s.serve(&[]));
    gone_on(&s);
    let committed = s.git(&["rev-parse", &format!("HEAD:{ROUTE}")]).ok().stdout;
    let id = committed.trim();
    s.git(&["add", ROUTE]).ok();
    s.commit_past_hooks("projects: 1 file");
    fs::remove_file(s.store().join(".git/objects").join(&id[..2]).join(&id[2..])).expect("the version, gone");
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, ROUTE, "It cannot be compared with what you saw"));
}

pub fn long_page(draw: Draw<'_>) {
    let s = store();
    let many: String = (1..=40).map(|day| format!("- Berth {day}: asked, answered and written down\n")).collect();
    let chapters: String = ["What the harbour master asked for", "Fuel dock", "What the winter crew can do", "Costs"]
        .map(|name| format!("\n## {name}\n\nStill to be told in full.\n"))
        .concat();
    s.write(ROUTE, &format!("{}\n## Berths\n\n{many}{chapters}", project(LONG, &[("due", "2026-12-05")])));
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, ROUTE, "Berth 12"));
}

pub fn plain_page(draw: Draw<'_>) {
    let s = store();
    s.write("projects/bare.md", "# Plain\n\nNo fields at all, and one line of text.\n");
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "projects/bare.md", "No fields at all"));
}

const PAT: &str = "resources/pat-doe.md";

fn talked() -> Sandbox {
    let s = store();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n");
    s.write("resources/works.md", &fm("The harbour works", "resource", "active", &["org"], ""));
    let about = "\n## Context\n\nWants to lead without managing. Knows [[winter-hours]] by heart.\n";
    let pat = "parent: \"[[works]]\"\nsummary: Runs the crane, and is the person others ask.\nreview_cycle: 6m\n";
    s.write(PAT, &(fm("Pat Doe", "resource", "active", &["person"], pat) + about));
    s.write("resources/winter-hours.md", &fm("Winter hours", "resource", "active", &["reference"], ""));
    s.write(
        "projects/crew.md",
        &(project("Find a crew", &[]) + "\nNobody signs on before [[pat-doe]] has met them.\n"),
    );
    s.write("log.md", "# Log\n\n- 2026-12-02 — the crane is Pat's to teach, with [[pat-doe]]\n");
    s.tasks(&json!([
        owed("11111111-1111-4111-8111-111111111111", "Send Pat the notes", "they-wait", "2026-12-02"),
        owed("33333333-3333-4333-8333-333333333333", "Ask for a room for the talk", "they-wait", "2026-12-07"),
        owed("22222222-2222-4222-8222-222222222222", "Two names of who could learn the crane", "i-wait", "2026-12-04"),
    ]));
    let one = series_page("1:1 with Pat Doe", &["pat-doe"], "parent: \"[[pat-doe]]\"\n");
    s.write("resources/n-abc123.md", &one.replace("cadence: 1w", "cadence: 2w"));
    let meeting = |date: &str, status: &str, topics: &[&str], decisions: &[&str]| {
        let text = meeting_with("n-abc123", date, status, topics, decisions);
        s.write(&format!("resources/n-abc123/{date}-n-abc123.md"), &text);
    };
    meeting("2026-12-16", "planned", &["Who learns the crane next", "The talk in February: what goes in it"], &[]);
    let (topics, decisions) = (
        ["Tides for the north side", "Time off in the new year", "Who learns the crane next"],
        ["The north side is sailed with its own tide table", "Pat is away from 28 December to 4 January"],
    );
    meeting("2026-12-02", "done", &topics, &decisions);
    meeting(
        "2026-11-18",
        "done",
        &["The table filled by hand", "Two ships in one berth"],
        &["The crew reads the table"],
    );
    for n in 1..=14 {
        meeting(&format!("2026-{:02}-{:02}", 10 - n / 3, 28 - (n % 3) * 9), "done", &["How the week went"], &[]);
    }
    s
}

pub fn person_page(draw: Draw<'_>) {
    let s = talked();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, PAT, "Between you"));
}

pub fn person_met_twice(draw: Draw<'_>) {
    let s = talked();
    s.series("n-abc124", "Walks along the quay", &["pat-doe"]);
    s.meeting("n-abc124", "2026-12-08");
    s.series("n-abc125", "Harbour weekly", &["pat-doe", "sam-roe"]);
    s.series("n-abc126", "Port managers", &["pat-doe", "sam-roe"]);
    let topics = ["The rota", "The fuel dock", "Winter hours", "The buoys", "The ferry", "The bell"];
    let late = meeting_with("n-abc125", "2026-12-07", "planned", &topics, &[]);
    s.write("resources/n-abc125/2026-12-07-n-abc125.md", &late);
    s.tasks(&json!([owed("22222222-2222-4222-8222-222222222222", "Two names", "i-wait", "2026-12-04")]));
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, PAT, "Between you"));
}

pub fn changed_person(draw: Draw<'_>) {
    let s = talked();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, PAT, "Between you");
    let path = "resources/n-abc123/2026-12-16-n-abc123.md";
    s.write(path, &meeting_with("n-abc123", "2026-12-16", "done", &["Who learns the crane next"], &["Sam learns it"]));
    client.shows("Sam learns it");
    draw(&mut client);
}

pub fn regular_meeting(draw: Draw<'_>) {
    let s = talked();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "resources/n-abc123.md", "Held"));
}

const MET_TODAY: &str = "resources/n-abc123/2026-12-09-n-abc123.md";

fn meets_today() -> Sandbox {
    let s = talked();
    for held in fs::read_dir(s.store().join("resources/n-abc123")).expect("the meetings") {
        let held = held.expect("a meeting").path();
        let text = fs::read_to_string(&held).expect("a meeting read");
        if text.contains("status: done") {
            fs::write(&held, text.replace("- [ ] ", "- [x] ")).expect("a meeting whose topics were talked about");
        }
    }
    let topics = [
        "↩ 2026-12-02#abc123 — Who learns the crane next",
        "Who else signs on for [[crew]]",
        "~~The room for the talk~~",
        "The talk in February: what goes in it",
    ];
    let text = meeting_with("n-abc123", "2026-12-09", "planned", &topics, &[]);
    let notes = "## Notes\n\nThe room is found: the hall by the quay, until four.\n";
    s.write(MET_TODAY, &text.replace("## Notes\n", notes).replace("- [ ] The talk", "- [x] The talk"));
    s
}

pub fn meeting_today(draw: Draw<'_>) {
    let s = meets_today();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, MET_TODAY, "Decided last time, 2 December"));
}

const PRIVACY: &str = "Privacy";

const PRIVACY_ON: &str = "Privacy, on";

const HIDES: &str = "Control+Shift+H";

pub fn meeting_with_the_menu_of_the_eye(draw: Draw<'_>) {
    let s = meets_today();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, MET_TODAY, "Decided last time, 2 December");
    client.choose("button", PRIVACY);
    client.shows("Show only this page");
    draw(&mut client);
}

fn alone(draw: Draw<'_>, then: fn(&mut Client)) {
    let s = meets_today();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, MET_TODAY, "Decided last time, 2 December");
    client.choose("button", PRIVACY);
    client.pick("Show only this page");
    client.offers("button", PRIVACY_ON);
    client.shows("Show");
    then(&mut client);
    draw(&mut client);
}

pub fn meeting_alone(draw: Draw<'_>) {
    alone(draw, |_| {});
}

pub fn meeting_alone_with_all_it_holds(draw: Draw<'_>) {
    alone(draw, |client| {
        client.does("[...document.querySelectorAll('main button')].filter((at) => at.textContent === 'Show').forEach((at) => at.click())");
        client.shows("The room is found: the hall by the quay, until four.");
        client.until("[...document.querySelectorAll('main button')].every((at) => at.textContent !== 'Show')");
    });
}

pub fn hidden_meeting(draw: Draw<'_>) {
    let s = meets_today();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.press_on(&the_page(), HIDES);
    client.offers("button", PRIVACY_ON);
    client.goto(&format!("{}/{MET_TODAY}", web.origin()));
    client.shows("There is no page here");
    client.choose("button", PRIVACY_ON);
    client.shows("Show this page");
    draw(&mut client);
}

fn hidden(draw: Draw<'_>, then: fn(&mut Client)) {
    let s = busy();
    s.write("projects/keys.md", &project("Return the keys to Sam", &[("due", "2026-12-08"), ("next", "ask Sam when")]));
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.press_on(&the_page(), HIDES);
    client.shows("Return the keys to someone");
    then(&mut client);
    draw(&mut client);
}

pub fn hidden_day(draw: Draw<'_>) {
    hidden(draw, |_| {});
}

pub fn hidden_day_menu(draw: Draw<'_>) {
    hidden(draw, |client| {
        client.choose("button", PRIVACY_ON);
        client.shows("Show everything");
    });
}

pub fn topic_refused(draw: Draw<'_>) {
    let s = meets_today();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, MET_TODAY, "Decided last time, 2 December");
    client.fill("Add a topic", "Who learns the crane next");
    client.press_on(&field("Add a topic"), "Enter");
    client.shows("Nothing was changed");
    draw(&mut client);
}

pub fn decision_dialog(draw: Draw<'_>) {
    let s = meets_today();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, MET_TODAY, "Decided last time, 2 December");
    client.choose("button", "Add a decision");
    client.fill("What was decided?", "Sam learns the crane");
    draw(&mut client);
}

fn writes_notes(draw: Draw<'_>, meanwhile: impl FnOnce(&Sandbox), says: &str) {
    let s = saved(meets_today());
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, MET_TODAY, "Decided last time, 2 December");
    client.fill(
        "Notes",
        "The hall is ours until four.\n\n- Sam brings the charts\n- Pat asks the port about the *north* berth",
    );
    meanwhile(&s);
    client.press_on(&field("Notes"), "Control+Enter");
    client.shows(says);
    draw(&mut client);
}

pub fn notes_saved(draw: Draw<'_>) {
    writes_notes(draw, |_| {}, "Saved");
}

pub fn notes_changed(draw: Draw<'_>) {
    let theirs = |s: &Sandbox| {
        let text = s.read(MET_TODAY).replace("until four.", "until four.\n\n- The port wants a list of who comes");
        s.write(MET_TODAY, &text);
    };
    writes_notes(draw, theirs, "What is there now");
}

fn closing(s: &Sandbox, draw: Draw<'_>, then: impl FnOnce(&mut Client)) {
    let web = s.serve(&[]);
    let mut client = on_page(s, &web, MET_TODAY, "Decided last time, 2 December");
    client.choose("button", "Close the meeting");
    client.shows("Close this meeting");
    then(&mut client);
    draw(&mut client);
}

fn meets_today_and_no_other_is_planned() -> Sandbox {
    let s = meets_today();
    fs::remove_file(s.store().join("resources/n-abc123/2026-12-16-n-abc123.md")).expect("a meeting removed");
    s
}

pub fn closing_dialog(draw: Draw<'_>) {
    closing(&meets_today_and_no_other_is_planned(), draw, |_| {});
}

pub fn closing_dialog_of_one_planned(draw: Draw<'_>) {
    closing(&meets_today(), draw, |_| {});
}

pub fn closing_dialog_with_no_date(draw: Draw<'_>) {
    closing(&meets_today_and_no_other_is_planned(), draw, |client| {
        client.fill("You meet again on", "");
        client.shows("no page is made");
    });
}

pub fn meeting_ahead(draw: Draw<'_>) {
    let s = talked();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "resources/n-abc123/2026-12-16-n-abc123.md", "To come"));
}

const LEADS: &str = "resources/n-abc124.md";

fn work_of(series: &str, title: &str, kind: &str, status: &str, next: &str, more: &str) -> String {
    page(title, kind, status, "2026-10-05", &[("next", next)]) + &format!("\nTalked about in [[{series}]].\n{more}")
}

fn moved_since(series: &str) -> Sandbox {
    let s = talked();
    let reached = |ticked: &str| format!("\n## Milestones\n\n- [{ticked}] The first port plans a whole week\n");
    let decided = "\n## Decisions\n\n### The old solver stays as a fallback until March — 2026-12-06\n";
    s.git_init();
    s.write(ROUTE, &work_of(series, "Route planner rewrite", "project", "active", "Compare the two solvers", ""));
    s.write("projects/customs.md", &work_of(series, "Customs pilot", "project", "active", "Write to Halmsund", ""));
    s.write(
        "goals/delays.md",
        &work_of(series, "Cut port delays by a third", "goal", "active", "Ask the second port", &reached(" ")),
    );
    s.commit_on("2026-12-01", "store: the pages");
    s.write(ROUTE, &work_of(series, "Route planner rewrite", "project", "active", "Plan one real day", decided));
    s.write(
        "projects/customs.md",
        &work_of(series, "Customs pilot", "project", "blocked", "Halmsund signs the data agreement", ""),
    );
    s.write(
        "goals/delays.md",
        &work_of(series, "Cut port delays by a third", "goal", "active", "Ask the second port", &reached("x")),
    );
    s.commit_on("2026-12-07", "store: what moved");
    let done = |uuid: &str, summary: &str, tag: &str, on: &str| {
        let mut task = owed(uuid, summary, tag, "2026-12-02");
        task["status"] = json!("resolved");
        task["resolved"] = json!(format!("{on}T10:00:00Z"));
        task
    };
    s.resolved(&json!([
        done("44444444-4444-4444-8444-444444444444", "The cost of the second port", "they-wait", "2026-12-08"),
        done("55555555-5555-4555-8555-555555555555", "Who signs for Halmsund", "i-wait", "2026-12-04"),
    ]));
    s
}

pub fn meeting_prepared(draw: Draw<'_>) {
    let s = moved_since("n-abc123");
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "resources/n-abc123/2026-12-16-n-abc123.md", "Since you last met"));
}

pub fn regular_meeting_with_no_next_date(draw: Draw<'_>) {
    let s = moved_since("n-abc124");
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], ""));
    s.write(LEADS, &series_page("Platform leads", &["pat-doe", "sam-roe"], "").replace("cadence: 1w\n", ""));
    let met = meeting_with("n-abc124", "2026-12-02", "done", &["How the week went"], &[]);
    let names = "## Notes\n\nPat asked for the notes (task:11111111), and names two (task:22222222).\n";
    s.write("resources/n-abc124/2026-12-02-n-abc124.md", &met.replace("## Notes\n", names));
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, LEADS, "No next date"));
}

pub fn person_unplanned(draw: Draw<'_>) {
    let s = talked();
    s.series("n-abc125", "Harbour weekly", &["pat-doe", "sam-roe"]);
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, PAT, "You meet"));
}

pub fn meeting_held(draw: Draw<'_>) {
    let s = talked();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "resources/n-abc123/2026-12-02-n-abc123.md", "Tides for the north side"));
}

const REVIEW: &str = "resources/n-abc130.md";

const LAST: &str = "resources/n-abc131.md";

const SAVED: &str = "resources/n-abc132.md";

const YOURS: &str = "resources/my-winter.md";

const JUDGED: &str = "\n## What is judged\n\nThe captain's level of the [[route|ladder]]:\n\n\
                      - Solves what nobody here has solved before.\n- Says early when a plan will not hold.\n";

const ASSESSED: &str = "\n## Assessment\n\nPat does the hardest work we have, and does it well. What is missing is \
                        the second point: too much of the crane is in one head.\n";

fn review(due: &str, status: &str, body: &str) -> String {
    review_page(due, status, Some("pat-doe"), "2026-01-21", body)
}

fn judged() -> Sandbox {
    let s = talked();
    for date in ["2026-11-25", "2026-11-18", "2026-11-11", "2026-11-04", "2026-10-28", "2026-10-21", "2026-10-14"] {
        s.write(&format!("resources/n-abc123/{date}-n-abc123.md"), &meeting_with("n-abc123", date, "done", &[], &[]));
    }
    s.write(ROUTE, &project("Route planner rewrite", &[("started", "2026-10-05"), ("parent", "[[crane-crew]]")]));
    s.write(
        "projects/hall.md",
        &page(
            "The new boat hall",
            "project",
            "done",
            "2026-11-20",
            &[("started", "2026-08-03"), ("finished", "2026-11-20"), ("parent", "[[crane-crew]]")],
        ),
    );
    s.write("areas/crane-crew.md", &page("Crane crew", "area", "active", "2026-12-01", &[]));
    let lines = [
        "- 2026-12-05 — Planned a whole day with two shared berths, and nobody did it by hand — [[route]]",
        "- 2026-11-20 — Sat with Sam until the crane could be read alone. It held a week later (from [[sam-roe]])",
        "- 2026-10-14 — The port managers asked Pat, not me, how waiting should be counted",
        "- 2026-05-19 — The crane stood still while Pat was away. Nobody else could change it",
    ];
    let saved = evidence_page(Some("pat-doe"), &lines).replace("created: 2026-12-01", "created: 2026-01-01");
    s.write(SAVED, &saved);
    s.write("resources/n-abc133.md", &review("2026-01-20", "done", "\n## Outcome\n\nStays a mate.\n"));
    let outcome = "\n## Outcome\n\nMeets the level, but for the second point. We agreed on time to write it down.\n";
    let finished = format!("{JUDGED}{ASSESSED}\n## Evidence\n{outcome}");
    s.write(LAST, &review("2026-07-20", "planned", &finished));
    s.tasks(&json!([]));
    s.pinax(&["perf", LAST, "--write"]).ok();
    s.write(LAST, &s.read(LAST).replace("status: planned", "status: done"));
    s.write(REVIEW, &review("2026-12-22", "planned", &format!("{JUDGED}\n## Assessment\n\n## Outcome\n")));
    let mine = review_page("2026-12-15", "planned", None, "2026-07-01", "").replace("example-area", "crane-crew");
    s.write(YOURS, &mine);
    let own = evidence_page(None, &["- 2026-12-01 — Planned the winter berths alone"]);
    s.write("resources/mine.md", &own.replace("created: 2026-12-01", "created: 2026-07-01"));
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], ""));
    s.write(
        "log.md",
        "# Log\n\n- 2026-12-06 — [[route]]: the first day planned end to end\n- 2026-11-20 — [[hall]]: opened\n",
    );
    s.write("resources/ada-lind.md", &fm("Ada Lind", "resource", "active", &["person"], &cycle("2026-12-12")));
    s.tasks(&json!([
        owed("11111111-1111-4111-8111-111111111111", "Ask for a room for the crane talk", "they-wait", "2026-12-07"),
        owed("22222222-2222-4222-8222-222222222222", "Two names of who could learn it", "i-wait", "2026-12-04"),
        owed("33333333-3333-4333-8333-333333333333", "Read the crane's design", "they-wait", "2026-11-20"),
    ]));
    s
}

fn cycle(anchor: &str) -> String {
    format!("summary: Harbour office, Vik\nreview_cycle: 6m\nreview_anchor: {anchor}\n")
}

fn judged_page(draw: Draw<'_>, path: &str, shows: &str) {
    let s = judged();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, path, shows));
}

pub fn review_list(draw: Draw<'_>) {
    judged_page(draw, "lists/reviews", "Past");
}

pub fn person_evidence(draw: Draw<'_>) {
    let s = judged();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, PAT, "Performance");
    client.click("Show evidence");
    client.shows("All that was ever saved");
    draw(&mut client);
}

pub fn person_review_missing(draw: Draw<'_>) {
    judged_page(draw, "resources/ada-lind.md", "no page yet");
}

pub fn review_open(draw: Draw<'_>) {
    judged_page(draw, REVIEW, "What you saved");
}

fn begun() -> String {
    review("2026-12-22", "planned", &format!("{JUDGED}{ASSESSED}\n## Outcome\n"))
}

pub fn review_begun(draw: Draw<'_>) {
    let s = judged();
    s.write(REVIEW, &begun());
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, REVIEW, "in one head"));
}

pub fn review_changed(draw: Draw<'_>) {
    let s = judged();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, REVIEW, "What you saved");
    s.write(REVIEW, &begun());
    client.shows("in one head");
    draw(&mut client);
}

pub fn review_finished(draw: Draw<'_>) {
    judged_page(draw, LAST, "Meets the level");
}

pub fn review_yours(draw: Draw<'_>) {
    judged_page(draw, YOURS, "Work started or finished");
}

pub fn evidence_saved(draw: Draw<'_>) {
    judged_page(draw, SAVED, "About Pat Doe");
}

pub fn goal_page(draw: Draw<'_>) {
    let s = worked();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "goals/port.md", "The work under it"));
}

pub fn milestone_reached(draw: Draw<'_>) {
    let s = saved(worked());
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "goals/port.md", "The work under it");
    client.choose("button", "Reached: a full week planned");
    client.shows("a full week planned: reached.");
    client.shows("2 of 3 reached");
    draw(&mut client);
}

pub fn milestone_dialog(draw: Draw<'_>) {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "goals/port.md", "The work under it");
    client.choose("button", "Add a milestone");
    client.fill("What is reached", "all three ports plan a full week");
    client.choose("button", "Add it");
    client.shows("Say by which day.");
    draw(&mut client);
}

pub fn milestone_day_dialog(draw: Draw<'_>) {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "goals/port.md", "The work under it");
    client.choose("button", "20 December: a full week planned");
    client.shows("By which day");
    draw(&mut client);
}

pub fn no_milestones(draw: Draw<'_>) {
    let s = busy();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "projects/train.md", "None yet."));
}

pub fn area_page(draw: Draw<'_>) {
    let s = worked();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "areas/house.md", "Open work"));
}

pub fn absent(draw: Draw<'_>) {
    let s = Sandbox::new().at(NOW);
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), "There is no store here");
    client.does(
        "(() => {
            const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
            while (texts.nextNode()) {
                const text = texts.currentNode;
                text.data = text.data.replace(/\\/\\S+\\/store/g, '/home/pat/pinax');
            }
        })()",
    );
    client.shows("/home/pat/pinax");
    draw(&mut client);
}

pub fn missing(draw: Draw<'_>) {
    let s = store();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, "projects/none.md", "There is no page here"));
}

pub fn locked(draw: Draw<'_>) {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    let web = s.serve(&[]);
    draw(&mut at(&s, web.address(), "Your store is locked"));
}

pub fn unreadable(draw: Draw<'_>) {
    let s = store();
    s.write(ROUTE, "");
    std::fs::write(s.store().join(ROUTE), b"# Route \xff\n").expect("a page that is not text");
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, ROUTE, "This page cannot be read"));
}

pub fn used_address(draw: Draw<'_>) {
    let s = store();
    let web = s.serve(&[]);
    at(&s, web.address(), TODAY);
    draw(&mut at(&s, web.address(), "already used"));
}

pub fn no_key(draw: Draw<'_>) {
    let s = store();
    let web = s.serve(&[]);
    draw(&mut at(&s, web.origin(), "does not open Pinax"));
}

fn waiting(draw: Draw<'_>, path: &str, asks: &str) {
    let s = sailing(PLAN);
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.hold_answers(asks);
    client.goto(&format!("{}{path}", web.origin()));
    client.until("document.querySelector('[aria-busy=\"true\"]') !== null");
    draw(&mut client);
}

pub fn waiting_day(draw: Draw<'_>) {
    waiting(draw, "/", "/api/day");
}

pub fn waiting_list(draw: Draw<'_>) {
    waiting(draw, "/lists/projects", "/api/list?*");
}

pub fn waiting_page(draw: Draw<'_>) {
    waiting(draw, "/projects/route.md", "/api/page?**");
}

pub fn unlocking(draw: Draw<'_>) {
    let s = Sandbox::new().at(NOW);
    s.crypt_store();
    let web = s.serve(&[]);
    let _lock = s.hold_unlock_lock(&s.store());
    draw(&mut at(&s, web.address(), "Another command is unlocking it"));
}

fn with_sessions() -> Sandbox {
    with_pages(store())
}

fn with_pages(s: Sandbox) -> Sandbox {
    s.write(ROUTE, &(project("Route planner", &[("due", "2026-12-20")]) + PLAN));
    s.write("resources/winter-hours.md", &fm("Winter hours", "resource", "active", &["reference"], ""));
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], ""));
    s.write("projects/crew.md", &project("Find a crew", &[]));
    s
}

pub fn sessions_off(draw: Draw<'_>) {
    let s = Sandbox::new().at(NOW).without_hc();
    s.clean_store();
    let s = with_pages(s);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.shows("Agent sessions are off");
    draw(&mut client);
}

const CLAUDE: [&str; 1] = ["claude"];

pub fn session(draw: Draw<'_>) {
    let s = with_sessions();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.shows("Start a session");
    draw(&mut client);
}

pub fn session_open(draw: Draw<'_>) {
    let s = with_sessions();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.shows("Start a session");
    client.choose("button", "Start a session");
    client.shows("ready");
    draw(&mut client);
}

const CHECKS: [&str; 3] = ["sh", "-c", "printf '\\033]2;Check the winter hours\\007'; exec claude"];

const ASKS: [&str; 3] = ["sh", "-c", "printf '\\033]2;Ask who can sail in May\\007'; exec claude"];

fn beside_one_that_waits(s: &Sandbox, web: &Serving<'_>) -> Client {
    s.tell(&s.session(Some("projects/crew.md"), &ASKS), "wait");
    s.tell(&s.session(Some(ROUTE), &CHECKS), "wait");
    let mut client = on_page(s, web, ROUTE, "Sail it once");
    client.shows("2 sessions wait for you");
    client.choose("button", "Show the session");
    client.shows("did wait");
    client.shows("Check the winter hours");
    client
}

pub fn session_waiting(draw: Draw<'_>) {
    let s = with_sessions();
    let web = s.serve(&[]);
    draw(&mut beside_one_that_waits(&s, &web));
}

pub fn session_large(draw: Draw<'_>) {
    let s = with_sessions();
    let web = s.serve(&[]);
    let mut client = beside_one_that_waits(&s, &web);
    client.choose("button", "Open it large");
    client.shows("did wait");
    draw(&mut client);
}

pub fn session_menu(draw: Draw<'_>) {
    let s = with_sessions();
    s.tell(&s.session(Some("resources/winter-hours.md"), &CLAUDE), "fail");
    s.tell(&s.session(Some("projects/crew.md"), &ASKS), "work");
    s.session(None, &CLAUDE);
    s.tell(&s.session(Some(ROUTE), &CHECKS), "wait");
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.shows("1 session waits for you");
    client.choose("button", "1 session waits for you");
    client.shows("Working");
    draw(&mut client);
}

pub fn session_of_the_day(draw: Draw<'_>) {
    let s = with_sessions();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), "Wednesday 9 December");
    client.shows("Start a session");
    client.choose("button", "Start a session");
    client.shows("Working on your day");
    client.shows("ready");
    draw(&mut client);
}

fn beside_another_page(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = on_page(s, web, "projects/crew.md", "Find a crew");
    client.shows("Sessions");
    client.choose("button", "Sessions");
    client.pick("Route planner");
    client.shows("Work on this page");
    client.shows("ready");
    client
}

pub fn session_to_move(draw: Draw<'_>) {
    let s = with_sessions();
    s.session(Some(ROUTE), &CLAUDE);
    let web = s.serve(&[]);
    draw(&mut beside_another_page(&s, &web));
}

pub fn session_not_told(draw: Draw<'_>) {
    let s = with_sessions();
    let session = s.session(Some(ROUTE), &CLAUDE);
    let web = s.serve(&[]);
    let mut client = beside_another_page(&s, &web);
    s.tell(&session, "wait");
    client.shows("1 session waits for you");
    client.choose("button", "Work on this page");
    client.shows("Answer it first.");
    draw(&mut client);
}

pub fn session_to_end(draw: Draw<'_>) {
    let s = with_sessions();
    s.session(Some(ROUTE), &CLAUDE);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.choose("button", "Show the session");
    client.shows("ready");
    client.choose("button", "End the session");
    client.shows("End this session?");
    draw(&mut client);
}

pub fn session_ended(draw: Draw<'_>) {
    let s = with_sessions();
    let session = s.session(Some(ROUTE), &CLAUDE);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.choose("button", "Show the session");
    client.shows("ready");
    s.tell(&session, "fail");
    client.shows("Ended");
    draw(&mut client);
}

pub fn session_outside(draw: Draw<'_>) {
    let s = with_sessions().with_herdr();
    s.herdr(HERDR_ON_PATH).is_closed();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.choose("button", "Start a session");
    client.shows("Not in herdr's window");
    client.shows("ready");
    draw(&mut client);
}

pub fn session_others(draw: Draw<'_>) {
    let s = with_sessions();
    s.tell(&s.session(Some(ROUTE), &CLAUDE), "work");
    s.session(Some(ROUTE), &CLAUDE);
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.shows("Show the session");
    client.choose("button", "More sessions of this page");
    client.shows("Start another");
    draw(&mut client);
}

pub fn session_not_started(draw: Draw<'_>) {
    let s = with_sessions();
    s.write_local(&format!("[stores.\"{}\".web]\nagent = \"not-there\"\n", s.store().display()));
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, ROUTE, "Sail it once");
    client.shows("Start a session");
    client.choose("button", "Start a session");
    client.shows("cannot be run");
    draw(&mut client);
}

pub fn session_page_shown(draw: Draw<'_>) {
    let s = with_sessions();
    s.tell(&s.session(Some(ROUTE), &CLAUDE), "wait");
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "projects/crew.md", "Find a crew");
    client.shows("1 session waits for you");
    client.choose("button", "1 session waits for you");
    client.pick("Route planner");
    client.shows("did wait");
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    draw(&mut client);
}

fn worked() -> Sandbox {
    let s = busy();
    s.write(
        "areas/house.md",
        &(page("House", "area", "active", "2026-12-01", &[("summary", "The house through the year")])
            + "\n## The line I hold\n\nNothing big is begun in winter.\n\n- One room at a time\n- Whoever is cold may say so\n"),
    );
    for n in 1..=9 {
        let fields = [("parent", "[[house]]"), ("next", "measure it")];
        s.write(&format!("projects/shelf-{n}.md"), &project(&format!("Shelf {n} of the workshop"), &fields));
    }
    let roof = [("parent", "[[house]]"), ("finished", "2026-11-14")];
    s.write("projects/roof.md", &page("Mend the roof", "project", "done", "2026-11-01", &roof));
    s.write(
        "areas/sailing.md",
        &page("Sailing", "area", "active", "2026-12-01", &[("summary", "Keep the boats sound")]),
    );
    let aims = [("due", "2027-01-29"), ("summary", "Ships waited 31 hours. By the end of January they wait 20.")];
    let port = page("Cut port delays by a third", "goal", "active", "2026-12-01", &aims);
    s.write(
        "goals/port.md",
        &format!(
            "{port}\n## Why this goal\n\nWaiting ships are the first thing every customer brings up.\n\n## Milestones\n\n\
             - [x] 2026-12-01 — one port\n- [ ] 2026-12-20 — a full week planned\n- [ ] 2027-01-15 — two ports live\n"
        ),
    );
    s.write(
        "goals/warm.md",
        &page(
            "A house that is warm for less",
            "goal",
            "active",
            "2026-12-01",
            &[("horizon", "year"), ("parent", "[[house]]")],
        ),
    );
    s.write(
        "projects/plan.md",
        &page("One way to plan every port", "initiative", "active", "2026-12-01", &[("parent", "[[port]]")]),
    );
    let customs = [("parent", "[[port]]"), ("due", "2026-12-04"), ("next", "get the data agreement signed")];
    s.write("projects/customs.md", &project("Customs pre-clearance pilot", &customs));
    let feed = [("parent", "[[port]]"), ("next", "ask the port for test credentials")];
    s.write("projects/feed.md", &page("Tide feed", "project", "blocked", "2026-12-01", &feed));
    s.write("projects/hours.md", &project(LONG, &[("parent", "[[port]]"), ("due", "2027-01-08")]));
    s.write(
        "projects/route.md",
        &project(
            "Route planner rewrite",
            &[("parent", "[[plan]]"), ("attention", "focus"), ("next", "decide the fallback")],
        ),
    );
    s.write(
        "projects/berth.md",
        &page("Berth data feed", "project", "blocked", "2026-12-01", &[("parent", "[[plan]]")]),
    );
    s.write(
        "projects/windows.md",
        &project("Windows in the north rooms", &[("parent", "[[warm]]"), ("due", "2027-01-20")]),
    );
    s.write(
        "projects/essay.md",
        &page("Essay on tides", "project", "idea", "2026-12-01", &[("parent", "[[sailing]]")]),
    );
    s
}

fn listing(draw: Draw<'_>, list: &str, shows: &str) {
    let s = worked();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, list, shows));
}

pub fn project_list(draw: Draw<'_>) {
    listing(draw, "lists/projects", "Route planner rewrite");
}

pub fn goal_list(draw: Draw<'_>) {
    listing(draw, "lists/goals", "This year");
}

pub fn area_list(draw: Draw<'_>) {
    listing(draw, "lists/areas", "All areas");
}

fn peopled() -> Sandbox {
    let s = worked();
    for (slug, name, summary) in [
        ("pat-doe", "Pat Doe", "Crane crew, Ostrand"),
        ("sam-roe", "Sam Roe", "Head of operations"),
        ("ada-lind", "Ada Lind", "Harbour office, Vik"),
        ("kim-berg", "Kim Berg", "Shipping agent"),
    ] {
        s.write(
            &format!("resources/{slug}.md"),
            &fm(name, "resource", "active", &["person"], &format!("summary: {summary}\n")),
        );
    }
    let topics = ["The winter rota", "↩ 2026-12-02#abc123 — The fuel dock"];
    for (sid, date, topics) in [
        ("n-abc123", "2026-12-08", &topics[..]),
        ("n-abc123", "2026-12-16", &topics[..1]),
        ("n-abc124", "2026-12-23", &[]),
    ] {
        s.write(&format!("resources/{sid}/{date}-{sid}.md"), &meeting_with(sid, date, "planned", topics, &[]));
    }
    s.write("resources/vik.md", &fm("Port of Vik", "resource", "active", &["org"], ""));
    s.write("resources/kestrel.md", &fm("Kestrel Legal", "resource", "active", &["org"], "summary: Contracts\n"));
    s.write("resources/tides.md", &fm("How the tide tables work", "resource", "active", &[], ""));
    s.write("resources/books.md", &fm("Books to lend", "resource", "active", &[], "summary: And who has them now\n"));
    s.write("resources/n-abc125.md", &evidence_page(Some("pat-doe"), &["- 2026-12-02 — kept the berths open"]));
    s.write("resources/n-abc126.md", &review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", ""));
    s
}

fn people_listing(draw: Draw<'_>, list: &str, shows: &str) {
    let s = peopled();
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, list, shows));
}

pub fn people_list(draw: Draw<'_>) {
    people_listing(draw, "lists/people", "Everyone else");
}

pub fn meeting_list(draw: Draw<'_>) {
    people_listing(draw, "lists/meetings", "Regular meetings");
}

pub fn other_list(draw: Draw<'_>) {
    people_listing(draw, "lists/other", "Reference");
}

fn finding(draw: Draw<'_>, typed: &str, shows: &str) {
    let s = peopled();
    let web = s.serve(&[]);
    let mut client = at(&s, web.address(), TODAY);
    client.shows("Find a page");
    client.click("Find a page");
    client.shows("Worked on lately");
    client.type_on(&field("Title or name"), typed);
    client.shows(shows);
    draw(&mut client);
}

pub fn find_lately(draw: Draw<'_>) {
    finding(draw, "", "Worked on lately");
}

pub fn find_found(draw: Draw<'_>) {
    finding(draw, "pat", "About Pat Doe");
}

pub fn find_none(draw: Draw<'_>) {
    finding(draw, "zebra", "No page has these words");
}

fn with_notes() -> Sandbox {
    let s = saved(worked());
    s.pinax(&["hooks", "--install"]).ok();
    for (at, args) in [
        ("2026-12-06T10:00:00Z", &["--about", "shelf-1", "Oak would do for the top one"][..]),
        ("2026-12-08T19:12:00Z", &["Ask the chimney sweep:\n\n- does the flue take a wood stove?\n- who else is due?"]),
        (
            "2026-12-09T08:40:00Z",
            &["--about", "route", "Ines's team could test Ostrand in January, two people for a week"],
        ),
    ] {
        s.pinax_with_env(&[&["capture"], args].concat(), "PINAX_NOW", at).ok();
    }
    s.write("raw/inbox/by-hand.md", "---\ncolour: blue\n---\nWritten by hand, with nothing that says when\n");
    s
}

const SWEEP: &str = "Ask the chimney sweep";

fn in_the_inbox(draw: Draw<'_>, shown: fn(&mut Client)) {
    let s = with_notes();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "lists/inbox", SWEEP);
    shown(&mut client);
    draw(&mut client);
}

fn press_on(client: &mut Client, note: &str, button: &str) {
    client.until(&format!(
        "[...([...document.querySelectorAll('main li')].find((at) => at.checkVisibility() && at.textContent.includes({note:?}))
            ?.querySelectorAll('button') ?? [])].filter((at) => at.textContent.trim() === {button:?}).map((at) => at.click()).length === 1"
    ));
}

pub fn inbox_notes(draw: Draw<'_>) {
    in_the_inbox(draw, |_| ());
}

pub fn inbox_empty(draw: Draw<'_>) {
    listing(draw, "lists/inbox", "Nothing is waiting");
}

pub fn inbox_picking(draw: Draw<'_>) {
    in_the_inbox(draw, |client| {
        press_on(client, SWEEP, "Where does it belong?");
        client.shows("Route planner rewrite");
        client.type_on(&field("Which page?"), "port");
        client.shows("One way to plan every port");
    });
}

pub fn inbox_menu(draw: Draw<'_>) {
    in_the_inbox(draw, |client| {
        press_on(client, SWEEP, "Something else");
        client.shows("Take it off");
    });
}

pub fn inbox_filed(draw: Draw<'_>) {
    in_the_inbox(draw, |client| {
        press_on(client, "two people for a week", "Add to its history");
        client.shows("Added to the history of");
    });
}

pub fn capture_dialog(draw: Draw<'_>) {
    in_the_inbox(draw, |client| {
        client.press_on(&the_page(), "n");
        client.shows("What is it?");
    });
}

pub fn capture_refused(draw: Draw<'_>) {
    let s = with_notes();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, "projects/route.md", "decide the fallback");
    fs::write(s.store().join(".git/index.lock"), "").expect("a lock");
    client.press_on(&the_page(), "n");
    client.shows("What is it?");
    client.type_on(&field("What is it?"), "Ask Ines who else could test it");
    client.press_on(&field("What is it?"), "Control+Enter");
    client.shows("index.lock");
    draw(&mut client);
}

pub fn project_dialog(draw: Draw<'_>) {
    in_the_inbox(draw, |client| {
        press_on(client, SWEEP, "Something else");
        client.choose("menuitem", "Start a project from it");
        client.shows("What is it called?");
    });
}

const ROTA: &str = "aaaaaaaa-1111-4111-8111-111111111111";

const CRANE: &str = "aaaaaaaa-2222-4222-8222-222222222222";

const METER: &str = "aaaaaaaa-3333-4333-8333-333333333333";

const ROPE: &str = "aaaaaaaa-4444-4444-8444-444444444444";

const SCREWS: &str = "aaaaaaaa-5555-4555-8555-555555555555";

const NOTED: &str = "Pat needs it before planning January, so that [[berth]] is never without a name.\n\n\
                     - Two people a night, never the same two weeks running.\n- Sam cannot take the first week.\n\
                     - The old rota is a good start: only the names change.\n";

fn kept(uuid: &str, text: &str, created: &str, fields: &[(&str, &str)]) -> Value {
    let mut task = task(uuid, 1, &[], "");
    task["summary"] = json!(text);
    task["priority"] = json!("");
    task["created"] = json!(format!("{created}T10:00:00Z"));
    for (field, value) in fields {
        task[*field] = json!(value);
    }
    task
}

fn tasked() -> Sandbox {
    let s = worked();
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let with = |tags: &[&str], mut task: Value| {
        task["tags"] = json!(tags);
        task
    };
    s.tasks(&json!([
        with(&["they-wait", "pat-doe"], kept(ROTA, "Send the on-call rota draft", "2026-11-25", &[("notes", NOTED)])),
        with(&["i-wait", "pat-doe"], kept(CRANE, "Two names of who could learn the crane", "2026-12-04", &[])),
        kept(
            METER,
            "Read the meter on the first of the month",
            "2026-12-01",
            &[("due", "2027-01-01T00:00:00Z"), ("project", "warm")]
        ),
        kept(ROPE, "Buy nine metres of rope", "2026-12-03", &[]),
        with(
            &["they-wait", "sam-roe"],
            kept("aaaaaaaa-6666-4666-8666-666666666666", LONG, "2026-12-07", &[("project", "berth")]),
        ),
        with(&["pat-doe"], kept("aaaaaaaa-7777-4777-8777-777777777777", "Speak of the year", "2026-12-04", &[])),
        kept(
            "aaaaaaaa-8888-4888-8888-888888888888",
            "Ask two firms for a price on the attic",
            "2026-11-19",
            &[("project", "warm")]
        ),
        with(
            &["they-wait", "pat-doe"],
            kept("aaaaaaaa-9999-4999-8999-999999999999", "Share the January calendar", "2026-12-07", &[]),
        ),
    ]));
    let done = |n: u32, text: &str, on: &str| {
        kept(
            &format!("bbbbbbbb-{n:04}-4111-8111-111111111111"),
            text,
            "2026-11-01",
            &[("resolved", &format!("{on}T09:00:00Z"))],
        )
    };
    let chores = (1..=21).map(|n| done(n, &format!("Oil the winch of boat {n}"), "2026-12-03"));
    let mut finished: Vec<Value> = chores.collect();
    finished.push(done(30, "Lend the drill to Sam", "2026-11-28"));
    finished.push(kept(
        SCREWS,
        "Order the brass screws",
        "2026-11-20",
        &[("resolved", "2026-12-08T09:00:00Z"), ("project", "warm")],
    ));
    s.resolved(&json!(finished));
    s
}

fn with_tasks(draw: Draw<'_>, path: &str, shows: &str, then: fn(&mut Client)) {
    let s = tasked();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, path, shows);
    then(&mut client);
    draw(&mut client);
}

fn of_a_task(draw: Draw<'_>, uuid: &str, shows: &str, then: fn(&mut Client)) {
    with_tasks(draw, &format!("tasks/{uuid}"), shows, then);
}

const TASKS: &str = "lists/tasks";

const ROW: &str = "Buy nine metres of rope";

pub fn tasks_open(draw: Draw<'_>) {
    with_tasks(draw, TASKS, ROW, |_| {});
}

pub fn tasks_finished(draw: Draw<'_>) {
    with_tasks(draw, TASKS, ROW, |client| {
        client.does("document.querySelectorAll('[aria-label=\"Which tasks\"] button')[1].click()");
        client.shows("November 2026");
    });
}

pub fn tasks_none(draw: Draw<'_>) {
    let s = worked();
    s.tasks(&json!([]));
    let web = s.serve(&[]);
    draw(&mut on_page(&s, &web, TASKS, "No tasks here yet"));
}

fn what_is_to_be_done() -> Part {
    field("What is to be done?")
}

pub fn new_task_dialog(draw: Draw<'_>) {
    with_tasks(draw, TASKS, ROW, |client| {
        client.choose("button", "New task");
        client.shows("What is to be done?");
    });
}

pub fn new_task_refused(draw: Draw<'_>) {
    let s = tasked();
    let web = s.serve(&[]);
    let mut client = on_page(&s, &web, TASKS, ROW);
    s.git(&["config", "commit.gpgsign", "true"]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
    client.choose("button", "New task");
    client.shows("What is to be done?");
    client.type_on(&what_is_to_be_done(), "Mend the net");
    client.press_on(&what_is_to_be_done(), "Enter");
    client.shows("Your tasks could not be saved.");
    draw(&mut client);
}

pub fn task_added(draw: Draw<'_>) {
    with_tasks(draw, TASKS, ROW, |client| {
        client.choose("button", "New task");
        client.shows("What is to be done?");
        client.type_on(&what_is_to_be_done(), "Mend the net");
        client.press_on(&what_is_to_be_done(), "Enter");
        client.shows("Task added:");
    });
}

pub fn task_owed(draw: Draw<'_>) {
    of_a_task(draw, ROTA, "Two people a night", |_| {});
}

pub fn task_of_nobody(draw: Draw<'_>) {
    of_a_task(draw, ROPE, "Nothing is noted yet.", |_| {});
}

pub fn task_for_a_page(draw: Draw<'_>) {
    of_a_task(draw, METER, "Also for", |_| {});
}

pub fn task_finished(draw: Draw<'_>) {
    of_a_task(draw, SCREWS, "Open it again", |_| {});
}

pub fn task_dated(draw: Draw<'_>) {
    of_a_task(draw, METER, "Also for", |client| {
        client.choose("button", "Due 1 January 2027");
        client.shows("Another day");
    });
}

pub fn task_under(draw: Draw<'_>) {
    of_a_task(draw, ROPE, "Nothing is noted yet.", |client| {
        client.choose("button", "Put it under a page");
        client.shows("Pick a page");
    });
}

pub fn goal_with_tasks(draw: Draw<'_>) {
    with_tasks(draw, "goals/warm.md", "Ask two firms", |_| {});
}

pub fn session_on_a_task(draw: Draw<'_>) {
    of_a_task(draw, ROTA, "Start a session", |client| {
        client.choose("button", "Start a session");
        client.shows("ready");
    });
}
