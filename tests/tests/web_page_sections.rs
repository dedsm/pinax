use pinax_spec::page_read::{
    DECIDED, HISTORY, PLACE, SHEETS, TODAY, WORKED, chapters, count_of, fields, first_headings, heading, joined,
    left_by_keyboard, named, near, of, path_of, rows_of, section, sections, store, tells, the_day, told, under_it,
};
use pinax_spec::reading::{BAR, above, at, bar, in_order, never_says, under};
use pinax_spec::waiting::{self, Reading, script, texts};
use pinax_spec::walking::step;
use pinax_spec::workload::{page, project};
use pinax_spec::{Client, words};
use serde_json::{Value, json};

fn being_read(client: &mut Client, section: &str) {
    client.until(&format!(
        "JSON.stringify({BAR}.filter((at) => at.ariaCurrent).map((at) => at.textContent)) === '[\"{section}\"]'"
    ));
}

fn plain_facts(title: &str) -> Reading<Vec<String>> {
    under(title).map(|mut said| {
        let sheet = said.iter().position(|text| text.contains("ext step") || text == SHEETS);
        said.truncate(sheet.unwrap_or(said.len()));
        said
    })
}

#[test]
fn ac138a_ac138c_a_sheet_has_what_to_know_of_its_page_then_the_next_step_the_summary_and_its_sections() {
    let s = store();
    s.write("areas/sea.md", &of("The sea", "area", "active", &[]));
    s.write("goals/sail.md", &of("Sail far", "goal", "blocked", &[("parent", "[[sea]]"), ("due", "2027-01-29")]));
    s.write("projects/fleet.md", &of("The fleet", "initiative", "planned", &[("parent", "[[sail]]")]));
    let boat = [("parent", "[[fleet]]"), ("due", "2026-12-20"), ("attention", "focus")];
    s.write("projects/boat.md", &of("The boat", "project", "active", &boat));
    s.write("projects/late.md", &of("The mast", "project", "active", &[("due", "2026-12-04"), ("parent", "[[boat]]")]));
    s.write("projects/done.md", &of("The keel", "project", "done", &[("parent", "[[sail]]")]));
    s.write("resources/tides.md", &of("The tides", "resource", "active", &[]));
    s.write("raw/notes.md", "In the text.\n");
    let fields = [("next", "Call [[harbour]]"), ("summary", "The way there, by night")];
    let body =
        "\nOpening words.\n\n## How\n\nSlowly.\n\n## Nothing yet\n\n## Why\n\n### Because\n\n## Nothing at the end\n";
    s.write("projects/route.md", &(project("Route planner", &fields) + body));
    s.write("projects/harbour.md", &project("The harbour", &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let worked = "Worked on 38 days ago";
    let (sea, sail) = (["The sea", "/areas/sea.md"], ["Sail far", "/goals/sail.md"]);
    let (fleet, boat) = (["The fleet", "/projects/fleet.md"], ["The boat", "/projects/boat.md"]);
    let is_headed = |client: &mut Client, title: &str, icon: &str, over: &[[&str; 2]], facts: &[&str]| {
        client.has(heading(), json!([title]));
        client.has(above().called(title), json!(over));
        client.has(plain_facts(title), facts);
        let named = format!(
            "[...document.querySelectorAll('main [role=img][aria-label=\"{icon}\"]')].filter((at) => at.checkVisibility()).length"
        );
        client.has(script(&named).called(format!("the icon of {title}")), 1);
    };

    step(client, "the day", |client| the_day(client, &web));
    step(client, "a project in focus with a due date, under three pages", |client| {
        at(client, &web, "projects/boat.md", worked);
        is_headed(
            client,
            "The boat",
            "Project",
            &[sea, sail, fleet],
            &["Active", "Due 20 December", "In focus", worked],
        );
    });
    step(client, "to one of the pages above it: blocked, with no focus to give", |client| {
        client.follow("Sail far");
        client.shows("Due 29 January 2027");
        client.has(path_of(), "/goals/sail.md");
        is_headed(client, "Sail far", "Goal", &[sea], &["Blocked", "Due 29 January 2027", worked]);
    });
    step(client, "a late one that can be put in focus, with no next step", |client| {
        at(client, &web, "projects/late.md", worked);
        is_headed(
            client,
            "The mast",
            "Project",
            &[sea, sail, fleet, boat],
            &["Active", "5 days late", "Put in focus", worked],
        );
        tells(client, &["No next step is set"]);
        never_says(client, "No next step is set", &["Next step"]);
    });
    step(client, "a finished one, which has none", |client| {
        at(client, &web, "projects/done.md", worked);
        is_headed(client, "The keel", "Project", &[sea, sail], &["Done", worked]);
        never_says(client, "The keel", &["ext step"]);
    });
    step(client, "a page that is no work, and a file that is no page", |client| {
        at(client, &web, "resources/tides.md", "Changed 38 days ago");
        is_headed(client, "The tides", "Reference", &[], &["Reference", "Changed 38 days ago"]);
        at(client, &web, "raw/notes.md", SHEETS);
        is_headed(client, "notes", "File", &[], &[]);
    });
    step(
        client,
        "the next step, the summary, the text and the sections that hold something, in this order",
        |client| {
            at(client, &web, "projects/route.md", WORKED);
            in_order(
                client,
                &[
                    WORKED,
                    "Next step",
                    "Call",
                    "The harbour",
                    "The way there, by night",
                    "Opening words.",
                    "How",
                    "Slowly.",
                    "Why",
                    "Because",
                ],
            );
            client.has(first_headings(2), ["How", "Why"]);
            client.has(bar(), ["How", "Why"]);
            never_says(client, "Slowly.", &["Nothing"]);
        },
    );
}

const TOP_OF: &str = "(name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
    .getBoundingClientRect().top";

#[test]
fn ac138b_ac138i_a_bar_goes_to_each_section_and_marks_the_one_being_read_and_back_returns_where_it_was_left() {
    let s = store();
    let route = project("Route planner", &[]);
    let names = ["Why it is", "How it goes", "What is left"];
    s.write("projects/route.md", &(route + &chapters(&names)));
    s.write("projects/one.md", &(project("One section", &[]) + "\nOpening words.\n\n## Why it is\n\nBecause.\n"));
    s.write("projects/two.md", &(project("Two sections", &[]) + "\n## Why it is\n\nBecause.\n"));
    s.write("log.md", "# Log\n\n- 2026-12-08 — began [[two]]\n");
    let long = "What was asked of the harbour master on the first morning of the winter crossing";
    s.write("projects/long.md", &(project("Route", &[]) + &chapters(&["First", long, "Third"])));
    let items: String = (1..=30).map(|n| format!("- Item {n}\n")).collect();
    let body = format!("\n## All of them\n\n{items}\n{}\nThen [[hub]].\n", chapters(&["More"]));
    s.write("projects/left.md", &(project("Left below", &[]) + &body));
    s.write("projects/hub.md", &(project("The hub", &[]) + "\nIts text.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(client, "a name for each section, the first being read", |client| {
        at(client, &web, "projects/route.md", WORKED);
        client.does("globalThis.neverReloaded = true");
        client.has(first_headings(3), names);
        client.has(bar(), names);
        being_read(client, "Why it is");
    });
    step(client, "each is gone to on the page itself", |client| {
        for name in ["What is left", "How it goes"] {
            client.follow(name);
            being_read(client, name);
            client.until(&format!("(({TOP_OF})({name:?}) >= 48) && (({TOP_OF})({name:?}) < innerHeight / 2)"));
            client.has(path_of(), "/projects/route.md");
        }
    });
    step(client, "what is scrolled to is marked", |client| {
        client.does(&format!("scrollBy(0, ({TOP_OF})('What is left') - 100)"));
        being_read(client, "What is left");
        client.does("scrollTo(0, 0)");
        being_read(client, "Why it is");
        client.has("globalThis.neverReloaded === true", true);
    });
    step(client, "a long name is cut short, and none moves when another is read", |client| {
        at(client, &web, "projects/long.md", "Line 1 of it.");
        let cut = "What was asked of the harbour master on the first morning of…";
        client.has(bar(), ["First", cut, "Third"]);
        let whole =
            script(&format!("{BAR}.map((at) => [at.title, at.ariaLabel])")).called("the whole of a name that is cut");
        client.has(whole, json!([["", null], [long, long], ["", null]]));
        assert_eq!(client.violations(), json!([]));
        let lefts = format!("{BAR}.map((at) => at.getBoundingClientRect().left)");
        being_read(client, "First");
        let before = client.waits_for(&lefts, "three places, each past the one before", |lefts| {
            let lefts: Vec<_> = rows_of(lefts).iter().filter_map(Value::as_f64).collect();
            lefts.len() == 3 && lefts.is_sorted_by(|one, next| one < next)
        });
        client.does(&format!("{BAR}[1].click()"));
        being_read(client, cut);
        #[expect(
            clippy::disallowed_methods,
            reason = "the other is told as the one read, and none may have moved as it was"
        )]
        let after = client.eval(&lefts);
        assert_eq!(after, before);
        client.has(first_headings(3), ["First", long, "Third"]);
    });
    step(client, "the history is a section of the bar", |client| {
        at(client, &web, "projects/two.md", WORKED);
        client.has(bar(), ["Why it is", HISTORY]);
        client.follow(HISTORY);
        being_read(client, HISTORY);
    });
    step(client, "one section needs no bar", |client| {
        at(client, &web, "projects/one.md", WORKED);
        let named = "[...document.querySelectorAll('main nav')].some((at) => at.textContent.includes('Why it is'))";
        client.has(named, false);
    });
    step(client, "back returns to a page where it was left, with what was opened of it", |client| {
        at(client, &web, "projects/left.md", WORKED);
        client.click("Show 18 more");
        client.shows("Item 30");
        let left = left_by_keyboard(client, "The hub");
        client.shows("Its text.");
        client.back();
        client.shows("Item 30");
        client.has(PLACE, left);
    });
}

const NAMED: &str = "nav[aria-label=\"Sections\"]";

const STANDING: &str = "[...document.querySelectorAll('nav[aria-label=\"Sections\"] a')].filter((at) => {
    if (!at.checkVisibility({ visibilityProperty: true })) return false;
    const [link, bar] = [at, at.closest('nav')].map((one) => one.getBoundingClientRect());
    return link.left >= bar.left - 1 && link.right <= bar.right + 1 && link.top >= bar.top && link.bottom <= bar.bottom;
})";

const ROOM_LEFT: &str = "(() => {
    const bar = document.querySelector('nav[aria-label=\"Sections\"]');
    const box = (at) => at.getBoundingClientRect();
    const links = [...bar.querySelectorAll('a')];
    const standing = links.filter((at) => at.checkVisibility({ visibilityProperty: true }));
    const next = links[standing.length];
    return box(bar.querySelector('button')).left - box(standing.at(-1)).right - box(next).width;
})()";

fn in_the_bar() -> Reading<Vec<String>> {
    texts(&format!("({STANDING}).map((at) => at.textContent)")).called("the names in the bar")
}

#[track_caller]
fn all_stand_in_the_bar(client: &mut Client, names: &[&str], when: &str) {
    client.stands_still();
    client.has(in_the_bar().called(when), names);
    let more = format!("[...document.querySelectorAll('{NAMED} button')].some((at) => at.checkVisibility())");
    client.has(script(&more).called(format!("{when}: no More")), false);
}

#[track_caller]
fn the_rest_are_in_more(client: &mut Client, names: &[&str], when: &str) {
    client.stands_still();
    let filled = script(&format!("[({STANDING}).map((at) => at.textContent), {ROOM_LEFT}]"))
        .map(|read| serde_json::from_value::<(Vec<String>, f64)>(read).expect("the names in the bar and the room left"))
        .called(format!("{when}: the names in the bar, and the room beside the last"));
    let (stand, _) =
        client.waits_for(filled, "some of them, with no room for the first link in More", |(stand, left)| {
            !stand.is_empty() && stand.len() < names.len() && *left < 24.0
        });
    client.does(&format!("document.querySelector('{NAMED} button').click()"));
    let rest =
        texts("[...document.querySelectorAll('[role=menu] [role=menuitem]')].map((at) => at.textContent.trim())");
    client
        .has(rest.map(move |rest| [stand.clone(), rest].concat()).called(format!("{when}: the bar, then More")), names);
    client.press_on(&waiting::at("[role=menu]"), "Escape");
    client.until("document.querySelector('[role=menu]') === null");
}

#[test]
fn ac197a_section_links_that_fit_all_stand_in_their_bar_and_the_rest_are_in_more() {
    let s = store();
    let names = ["Why it is", "How it goes", "What is left", "Milestones", "Decisions", "Current state", "Costs"];
    let more = [&names[..], &["What the harbour asked"]].concat();
    s.write("projects/route.md", &(project("Route planner", &[]) + &chapters(&names)));
    s.write("projects/long.md", &(project("Long planner", &[]) + &chapters(&more)));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "wide, they all stand in it", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows(TODAY);
        at(client, &web, "projects/route.md", WORKED);
        all_stand_in_the_bar(client, &names, "at 1440");
    });
    step(client, "and once the window went to 760 px, where they fit", |client| {
        client.resize(760, 900);
        all_stand_in_the_bar(client, &names, "from 1440 to 760");
    });
    step(client, "narrower they do not fit, and the rest are in More until they do", |client| {
        client.resize(560, 900);
        the_rest_are_in_more(client, &names, "at 560");
        client.focuses(&waiting::named("link", names[0]));
        client.resize(760, 900);
        all_stand_in_the_bar(client, &names, "from 560 to 760");
        client.is_focused(&waiting::named("link", names[0]));
    });
    step(client, "with one that does not fit at 760 px the rest are in More, until it is taken out", |client| {
        at(client, &web, "projects/long.md", WORKED);
        the_rest_are_in_more(client, &more, "one too many");
        s.write("projects/long.md", &(project("Long planner", &[]) + &chapters(&names)));
        client.until(&format!("document.querySelectorAll('{NAMED} a').length === {}", names.len()));
        all_stand_in_the_bar(client, &names, "with one fewer");
    });
}

const STEPS: &str = "(() => {
    const named = (list) => document.getElementById(list.getAttribute('aria-labelledby'))?.textContent;
    const list = [...document.querySelectorAll('main ol')].find((at) => named(at) === 'Milestones');
    return [...list.children].map((at) => [at.ariaCurrent === 'step', at.querySelector('[aria-label=Reached]') !== null]);
})()";

const MILESTONES: &str = "
## Milestones

Set with the crew.

- [x] 2026-11-20 — Two ships in *one* berth
- [ ] 2027-01-12 — Tides in [[hub]]
- [ ] 2026-12-20 — The bell
- by the way, bring rope
- [ ] Without a date
- [ ] 2026-13-01 — No such day

And that is all.

## Later

- [ ] 2026-12-10 — not a milestone
";

const PARTED: &str = "\n# Part one\n\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-20 — two\n  - [ ] 2026-12-12 — nested\n\n\
                      1. [ ] counted nowhere\n\n# Part two\n\n## Numbered\n\nText.\n";

const LOGGED: &str = "# Log\n\n- 2026-12-05 — [[projects/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n\
                      - 2026-12-06 — [[p]] sailed by [[q|there]]\n- 2026-12-04 — caulked [[p]]\n\
                      - 2026-12-03 — [[bare]]: begun with [[other]]\n";

#[test]
fn ac138d_ac138e_milestones_decisions_long_lists_and_the_history_are_drawn_a_few_at_first_then_the_rest() {
    let s = store();
    s.write("projects/steps.md", &(project("Route planner", &[]) + MILESTONES));
    s.write("projects/hub.md", &project("the plan", &[]));
    let many: String = (10..=24).map(|day| format!("- [ ] 2026-12-{day} — Step {day}\n")).collect();
    s.write("projects/many.md", &(project("Many steps", &[]) + "\n## Milestones\n\n" + &many));
    s.write("goals/parted.md", &(page("Route", "goal", "active", "2026-12-01", &[("due", "soon")]) + PARTED));
    let few = DECIDED.replace("\n### Hire one — 2025-11-01\n", "");
    s.write("projects/few.md", &(project("Few", &[]) + &few));
    let ahead = "\n### Still ahead — 2026-12-31\n\n## Next one\n\nText.\n";
    s.write("projects/decided.md", &(project("Decided", &[]) + DECIDED + ahead));
    let bullets = |from: usize, to: usize| (from..=to).map(|n| format!("- Item {n}\n")).collect::<String>();
    let numbered: String = (3..=16).map(|n| format!("{n}. Turn {n}\n")).collect();
    let body =
        format!("\n## Current state\n\n{}\n\nThen\n\n{numbered}\n\n## Whole\n\n{}", bullets(1, 13), bullets(21, 32));
    s.write("projects/state.md", &(project("The state", &[("verified", "2026-12-02")]) + &body));
    s.write("projects/p.md", &(project("The boat", &[]) + "\nIts text.\n"));
    s.write("projects/q.md", &project("Elsewhere", &[]));
    s.write("log.md", LOGGED);
    s.write(
        "log-archive/2025.md",
        "- 2025-03-01 — began [[p]]\n- 2025-02-01 — drew [[p]]\n- 2025-01-05 — thought of [[p]]\n",
    );
    let web = s.serve(&[]);
    let client = &mut s.client();
    let read = |ahead: &[&str], after: &[&str]| -> Vec<String> {
        let table = ["Read a", "table", "by hand", "2 December", "The rewrite should not wait.", "And a list"];
        let whole =
            [&["Written as we go."][..], ahead, &["Rewrite, do not patch", "8 December"], &table, after].concat();
        whole.into_iter().map(str::to_owned).collect()
    };
    let (odd, buy, hire) =
        (["Ask the port", "It has no date."], ["Buy one", "20 November"], ["Hire one", "1 November 2025"]);
    let patch = ["Patch the old solver", "11 November", "The patch was small."];

    step(client, "the day", |client| the_day(client, &web));
    step(client, "milestones are a line of steps with the next one marked and their dates at the right", |client| {
        at(client, &web, "projects/steps.md", "1 of 5 reached");
        client.has(
            joined("Milestones"),
            [
                "Two ships in one berth 20 November",
                "Tides in the plan 12 January 2027",
                "The bell 20 December",
                "by the way, bring rope",
                "Without a date",
                "2026-13-01 — No such day",
            ],
        );
        let is = |next: bool, reached: bool| json!([next, reached]);
        let marked =
            [is(false, true), is(false, false), is(true, false), is(false, false), is(false, false), is(false, false)];
        client.has(STEPS, json!(marked));
        in_order(
            client,
            &["Milestones", "1 of 5 reached", "Set with the crew.", "Two ships in", "And that is all.", "Later"],
        );
        client.has(under("Later"), ["2026-12-10 — not a milestone"]);
        let right = "(() => {
            const at = (says) => [...document.querySelectorAll('main li *')].findLast((at) => at.textContent.trim() === says)
                .getBoundingClientRect();
            return at('20 December').left > at('The bell').right && at('20 December').right === at('12 January 2027').right;
        })()";
        client.has(script(right).called("the dates stand at the right"), true);
    });
    step(client, "twelve steps, then the rest", |client| {
        at(client, &web, "projects/many.md", "0 of 15 reached");
        client.has(count_of("Milestones"), 12);
        client.click("Show 3 more");
        client.shows("Step 24");
        client.has(count_of("Milestones"), 15);
    });
    step(client, "nothing is lost where the sections and the steps are not the usual ones", |client| {
        at(client, &web, "goals/parted.md", "1 of 3 reached");
        client.has(first_headings(4), ["Part one", "Milestones", "Part two", "Numbered"]);
        client.has(
            script(STEPS).called("the step that holds the next is the next"),
            json!([[false, true], [true, false]]),
        );
        client.shows("counted nowhere");
        client.waits_for(fields(), "with a date that is none as it is", |fields| {
            rows_of(fields).contains(&json!(["Due", "soon"]))
        });
    });
    step(client, "decisions stand newest first, and what was struck after as many as were before it", |client| {
        at(client, &web, "projects/few.md", WORKED);
        client.has(under("Decisions"), read(&[], &[&buy[..], &odd, &patch].concat()));
        let struck = "[...document.querySelectorAll('main del')].map((at) => at.textContent)";
        client.has(struck, json!(["Buy one", "Patch the old solver"]));
    });
    step(client, "five decisions, then the rest", |client| {
        at(client, &web, "projects/decided.md", WORKED);
        let ahead = ["Still ahead", "31 December"];
        let five = read(&ahead, &[&odd[..], &hire, &buy].concat());
        client.has(under("Decisions"), [&five[..], &["Show 1 more".to_owned()]].concat());
        client.click("Show 1 more");
        client.shows("Patch the old solver");
        client.has(under("Decisions"), read(&ahead, &[&odd[..], &hire, &buy, &patch].concat()));
        client.has(under("Next one"), ["Text."]);
    });
    step(client, "twelve items of each list, then the rest, and the date it was verified beside the state", |client| {
        at(client, &web, "projects/state.md", WORKED);
        let so_many = |of: &[String], named: &str| of.iter().filter(|text| text.starts_with(named)).count();
        client.waits_for(under("Current state"), "its date, then 12 items and 12 turns", |state| {
            state.first().is_some_and(|first| first == "Checked 2 December")
                && (so_many(state, "Item"), so_many(state, "Turn")) == (12, 12)
        });
        client.waits_for(under("Whole"), "12 items, and no more to show", |whole| {
            (so_many(whole, "Item"), so_many(whole, "Show")) == (12, 0)
        });
        client.waits_for(fields(), "some, without the date that is said once", |fields| {
            !rows_of(fields).is_empty() && !fields.to_string().contains("Last checked")
        });
        client.click("Show 1 more");
        client.shows("Item 13");
        client.click("Show 2 more");
        client.shows("Turn 16");
        client.waits_for(under("Current state"), "13 items, 14 turns, and no more to show", |state| {
            (so_many(state, "Item"), so_many(state, "Turn"), so_many(state, "Show")) == (13, 14, 0)
        });
        client.has("[...document.querySelectorAll('main ol')].map((at) => at.start)", json!([3]));
    });
    step(client, "the lines of the log, newest first, five then the rest", |client| {
        at(client, &web, "projects/p.md", "Its text.");
        let mut history = [
            "8 December moved The boat past Elsewhere",
            "6 December The boat sailed by there",
            "5 December The boat",
            "4 December caulked The boat",
            "1 March 2025 began The boat",
        ]
        .to_vec();
        client.has(joined(HISTORY), history.clone());
        client.click("Show 2 more");
        client.shows("thought of");
        history.extend(["1 February 2025 drew The boat", "5 January 2025 thought of The boat"]);
        client.has(joined(HISTORY), history);
    });
    step(client, "to a page a line of it names", |client| {
        client.follow("Elsewhere");
        client.shows(WORKED);
        client.has(path_of(), "/projects/q.md");
        client.has(joined(HISTORY), ["8 December moved The boat past Elsewhere"]);
    });
}

fn decisions(of: &[Value]) -> Vec<(bool, String)> {
    let told = |piece: &Value| {
        let held = rows_of(&piece["holds"]);
        let day = piece["at"]["said"].as_str().map(str::to_owned);
        let title = words(&held[0]).into_iter().chain(day).chain(held[1..].iter().flat_map(words));
        (piece["struck"] == true, title.collect::<Vec<_>>().join(" "))
    };
    of.iter().map(told).collect()
}

#[test]
fn ac138d_ac138e_what_is_not_the_usual_in_decisions_steps_fields_and_the_log_is_kept_by_the_server() {
    let s = store();
    let body = "\n## Decisions\n\n### Go by land — 2026-11-01\n\n### Go by air — 2026-13-01\n\nIt has no such month.\n\n\
                ### ~~Row~~ Sail — 2026-12-02\n\n### ~~Swim~~ — 2026-12-05\n";
    s.write("projects/odd.md", &(project("Route planner", &[]) + body));
    let none = project("Not told", &[("verified", "2026-12-02")]) + "\n## Current state\n\n## Why\n\nSo.\n";
    s.write("projects/none.md", &none);
    let parted = page("Route", "goal", "active", "2026-12-01", &[("parent", "[[sail]]"), ("due", "soon")]) + PARTED;
    s.write("goals/parted.md", &parted);
    s.write("goals/sail.md", &page("Sail", "goal", "active", "2026-12-01", &[]));
    s.write("projects/bare.md", "Only words.\n");
    s.write("projects/other.md", &(project("Other", &[]) + "\nIt waits for [[bare]].\n"));
    s.write("log.md", LOGGED);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);

    let odd = decisions(&section(&app.sheet("projects/odd.md")["body"], "Decisions"));
    let order = [
        (false, "Row Sail 2 December"),
        (false, "Go by air — 2026-13-01"),
        (false, "It has no such month."),
        (false, "Go by land 1 November"),
        (true, "Swim 5 December"),
    ];
    assert_eq!(odd, order.map(|(struck, told)| (struck, told.to_owned())));
    let none = app.sheet("projects/none.md");
    assert_eq!(sections(&none["body"]), ["Why"]);
    assert!(!none.to_string().contains("Checked"), "{none}");
    assert!(named(&none["details"]).contains(&["Last checked".to_owned(), "2 December".to_owned()]));
    let sail = app.sheet("goals/sail.md");
    assert_eq!(
        under_it(&sail["work"], "rows"),
        [["Route", "1 of 3 milestones reached. Next: nested"]],
        "the same count"
    );
    let bare = app.sheet("projects/bare.md");
    assert_eq!(told(&bare["history"]), ["3 December begun with Other"]);
    assert_eq!(near(&bare["mentions"]), [["Other", "It waits for bare."]]);
}
