use std::fs;

use pinax_spec::day_shown::{
    ALSO, COMING, FOCUS, LATE, NOTHING, NOW, OWED, SOON, TIME, TODAY, WAITING, all_groups, coming, dated, grouped,
    list, meets, no_pick, outside, owed, person, quiet, text, token, with_due, with_milestone, worded,
};
use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{Reading, items, leaves, page_text, script, the_page};
use pinax_spec::walking::step;
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Sandbox, broken, fm, meeting_with};
use serde_json::{Value, json};

const GROUPS: [&str; 4] = [LATE, SOON, FOCUS, TIME];

const CARRY: &str = "How much you carry";

const ABOUT: &str = "About your store";

fn rows(named: &str) -> Reading<Vec<String>> {
    items(named).map(|rows| rows.iter().map(|leaves| leaves.join(" | ")).collect())
}

fn titles(named: &str) -> Reading<Vec<String>> {
    items(named).map(|rows| rows.iter().map(|leaves| leaves[0].clone()).collect())
}

fn stand_in_order(leaves: &[String], words: &[&str]) -> bool {
    let places: Option<Vec<usize>> = words.iter().map(|word| leaves.iter().position(|leaf| leaf == word)).collect();
    places.is_some_and(|places| places.is_sorted())
}

#[track_caller]
fn counted(client: &mut Client, name: &str, count: &str) {
    client.waits_for(leaves(), &format!("with {name} {count}"), |leaves| {
        leaves.windows(2).any(|pair| pair == [name, count])
    });
}

fn told_apart(s: &Sandbox) {
    s.write(
        "pinax.toml",
        "[day]\npick_max = 20\n[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 3\n",
    );
    person(s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Customs pilot", &[("due", "2026-12-04"), ("next", "sign the agreement")]));
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write(
        "projects/route.md",
        &project("Route planner", &[("attention", "focus"), ("due", "2026-12-30"), ("next", "decide")]),
    );
    s.write("projects/berth.md", &page("Berth data feed", "project", "blocked", "2026-12-01", &[("next", "ask")]));
    s.write("projects/handbook.md", &page("Support handbook", "project", "active", "2026-11-15", &[]));
    s.write(
        "goals/cut.md",
        &with_milestone(
            page("Cut delays", "goal", "active", "2026-12-01", &[]),
            "2026-12-13",
            "First port plans a week",
        ),
    );
    s.write("goals/dutch.md", &page("Speak Dutch", "goal", "active", "2026-10-01", &[]));
    s.write("resources/review-me.md", &fm("Review", "resource", "planned", &["perf-review"], "due: 2026-12-15\n"));
    meets(
        s,
        "n-abc123",
        "1:1 with Ines",
        &["ines"],
        "2026-12-09",
        &["The winter rota", "The fuel dock", "↩ 2026-12-02#abc123 — The crane"],
    );
    s.write(
        "resources/n-abc123/2026-12-02-n-abc123.md",
        &meeting_with("n-abc123", "2026-12-02", "done", &[], &["Send dstask:00000001 to Ines"]),
    );
    let mut booked = owed(2, "Book a room", &["they-wait", "ines"], "2026-12-07");
    booked["project"] = json!("berth");
    person(s, "sam", "Sam Roe");
    s.write("projects/sign.md", &project("Sign the form", &[("due", "2026-12-09")]));
    s.write("projects/keys.md", &project("Return the keys", &[("due", "2026-12-08")]));
    s.write("projects/far.md", &project("Far works", &[("due", "2027-01-29")]));
    for (path, title, says) in [
        ("resources/2026-12-01-notes", "Harbour notes", "dstask:00000004 and dstask:00000002"),
        ("resources/2026-12-03-kickoff", "Kickoff", "dstask:00000004"),
        ("resources/loose", "Loose ends", "dstask:00000005"),
    ] {
        s.write(&format!("{path}.md"), &(fm(title, "resource", "active", &[], "") + &format!("\nSee {says}.\n")));
    }
    s.tasks(&json!([
        owed(1, "Send the rota", &["they-wait", "ines"], "2026-12-02"),
        booked,
        owed(3, "Two names", &["i-wait", "ines"], "2026-12-04"),
        owed(4, "Lend the drill", &["they-wait", "ines", "sam"], "2026-12-08"),
        owed(5, "Find the photo", &["they-wait", "sam"], "2026-12-07"),
    ]));
}

fn carried(limit: &Value) -> String {
    [&limit["name"], &limit["said"], &limit["over"]].into_iter().filter_map(text).collect::<Vec<_>>().join(" | ")
}

fn row_of(named: &str, title: &'static str) -> Reading<Option<String>> {
    rows(named).map(move |rows| rows.into_iter().find(|row| row.split(" | ").next() == Some(title)))
}

const LOOK: &str = "(word) => {
    const at = [...document.querySelectorAll('li *')].filter((at) => at.textContent.trim() === word).at(-1);
    return getComputedStyle(at).color.match(/[\\d.]+/g).slice(0, 3).map(Number);
}";

fn color(word: &str) -> Reading<[u64; 3]> {
    script(&format!("({LOOK})({word:?})"))
        .map(|found| std::array::from_fn(|at| found[at].as_f64().expect("a colour").round() as u64))
        .called(format!("the colour of {word:?}"))
}

fn is_amber([red, green, blue]: &[u64; 3]) -> bool {
    *red > *green && *green > *blue + 20 && *red < 2 * *green
}

#[track_caller]
fn colours(client: &mut Client) {
    for late in ["5 days late", "Owed for 7 days"] {
        client.waits_for(color(late), "red", |[red, green, blue]| *red > 2 * *green && *red > 2 * *blue);
    }
    for soon in ["Due tomorrow", "Today"] {
        client.waits_for(color(soon), "amber", is_amber);
    }
    client.waits_for(color("Owed for 1 day"), "plain", |[red, green, blue]| {
        red.abs_diff(*blue) < 60 && red.abs_diff(*green) < 60
    });
}

#[track_caller]
fn accessible(client: &mut Client, scheme: &str) {
    let audit = client.audit();
    assert_eq!(broken(&audit), json!([]), "in {scheme}");
    assert_eq!(audit["incomplete"], json!([]), "in {scheme}");
    let passed: Vec<&Value> = list(&audit["passes"]).iter().map(|rule| &rule["id"]).collect();
    for rule in ["color-contrast", "document-title", "html-has-lang"] {
        assert!(passed.contains(&&json!(rule)), "{rule} judged nothing in {scheme}: {passed:?}");
    }
}

const OVERFLOW: &str = "document.documentElement.scrollWidth - document.documentElement.clientWidth";

const BESIDE: &str = "(() => {
    const named = (name) => [...document.querySelectorAll('ul, ol')].find((list) => name ===
        (list.getAttribute('aria-label') ?? document.getElementById(list.getAttribute('aria-labelledby'))?.textContent));
    const [pane, sheet, low] = ['Coming up', 'Late', 'Also open'].map((name) => named(name).getBoundingClientRect());
    return pane.left >= sheet.right ? 'beside' : pane.top >= low.bottom ? 'below' : 'elsewhere';
})()";

const BACKDROP: &str = "(() => {
    let at = document.querySelector('main li');
    while (at && /^(transparent|rgba\\(.*, 0\\))$/.test(getComputedStyle(at).backgroundColor)) at = at.parentElement;
    const [red, green, blue] = getComputedStyle(at ?? document.body).backgroundColor.match(/[\\d.]+/g).map(Number);
    return (red + green + blue) / 3;
})()";

const OPENS: &str = "(says) => {
    const at = [...document.querySelectorAll('main li *')].find((at) => at.childElementCount === 0 && at.textContent === says);
    at.scrollIntoView({ block: 'center' });
    const { left, top, width, height } = at.getBoundingClientRect();
    return document.elementFromPoint(left + width / 2, top + height / 2).closest('a')?.getAttribute('href') ?? null;
}";

const ENDS_IN_VIEW: &str = "new Promise((done) => {
    const last = [...document.querySelectorAll('main li')].filter((at) => at.checkVisibility()).at(-1);
    let frames = 0;
    const look = () => {
        const reached = last.getBoundingClientRect().bottom <= innerHeight;
        if (reached || ++frames > 120) done(reached);
        else requestAnimationFrame(look);
    };
    look();
})";

const CONTROLS: &str = "[...document.querySelectorAll('a, button, input, select, textarea, summary, [role=button], [role=link], \
                        [tabindex]')].filter((at) => at.checkVisibility() && at.tabIndex >= 0).length";

const CLICKABLE_BUT_UNREACHABLE: &str = "[...document.querySelectorAll('body *')].filter((at) => \
                                         getComputedStyle(at).cursor === 'pointer' && \
                                         !at.closest('a, button, input, select, textarea, summary, label, [tabindex=\"0\"]')\
                                         ).map((at) => at.outerHTML)";

const FOCUSED: &str = "(() => {
    const seen = (globalThis.reached ??= new Set());
    if (document.activeElement && document.activeElement !== document.body) seen.add(document.activeElement);
    return seen.size;
})()";

const SHOWS_ALL: &str = "[...document.querySelectorAll('main button')].filter((at) => at.textContent.startsWith('Show ')).forEach((at) => at.click())";

const TOLD_APART: [(&str, &str); 17] = [
    (LATE, "Customs pilot | Next: sign the agreement | 5 days late"),
    (LATE, "Send the rota | To Ines Carvalho, from your 1:1 on 2 December | Owed for 7 days"),
    (SOON, "1:1 with Ines | 3 topics, 1 carried over from last time | Today"),
    (SOON, "Book the train | Due tomorrow"),
    (SOON, "First port plans a week | A milestone of Cut delays | Due in 4 days"),
    (SOON, "Your review | Covers 1 December to 15 December | Due in 6 days"),
    (FOCUS, "Route planner | Next: decide | Due 30 December"),
    (LATE, "Return the keys | 1 day late"),
    (SOON, "Sign the form | Today"),
    (TIME, "Book a room | To Ines Carvalho, for Berth data feed | Owed for 2 days"),
    (TIME, "Lend the drill | To Ines Carvalho and Sam Roe, from Kickoff | Owed for 1 day"),
    (TIME, "Find the photo | To Sam Roe | Owed for 2 days"),
    (ALSO, "Far works | Due 29 January 2027"),
    (TIME, "Support handbook | Quiet for 24 days"),
    (WAITING, "Berth data feed | Blocked | Next: ask"),
    (WAITING, "Two names | From Ines Carvalho | For 5 days"),
    (ALSO, "Speak Dutch | Stalled | No live work serves it"),
];

fn told_apart_with_a_long_title() -> Sandbox {
    let s = quiet();
    told_apart(&s);
    s.write("projects/long.md", &project(&"Unbroken".repeat(20), &[]));
    s.write("projects/far-off.md", &project("Far off", &[("due", "2027-03-01")]));
    s
}

#[test]
fn ac137c_ac137h_ac137i_the_day_is_told_apart_opened_and_reached_by_keyboard_in_light_and_wide() {
    let s = told_apart_with_a_long_title();
    let web = s.serve(&[]);
    let (scheme, width) = SHAPES[0];
    let client = &mut s.client();

    step(client, "the day reads, what is beside the sheet beside it", |client| {
        client.open_as(web.address(), scheme, (width, 900));
        client.shows(TODAY);
        client.shows("Customs pilot");
        accessible(client, scheme);
        client.has(OVERFLOW, 0);
        client.has(BESIDE, "beside");
        client.waits_for(BACKDROP, "light", |backdrop| backdrop.as_f64().is_some_and(|backdrop| backdrop > 200.0));
    });
    step(client, "what is late, soon and neither has its colour", colours);
    step(client, "the whole row opens its page, and a task its screen", |client| {
        for says in ["Customs pilot", "Next: sign the agreement", "5 days late"] {
            client.has(script(&format!("({OPENS})({says:?})")).called(says), "/projects/o1.md");
        }
        client.waits_for(&format!("({OPENS})('Owed for 2 days')"), "the address of a task", |opens| {
            opens.as_str().is_some_and(|at| at.starts_with("/tasks/"))
        });
    });
    step(client, "each row has its title, one second line and one time", |client| {
        client.does(SHOWS_ALL);
        for (named, row) in TOLD_APART {
            let title = row.split(" | ").next().expect("a title");
            client.has(row_of(named, title), Some(row.to_owned()));
        }
    });
    step(client, "the End key brings the last row of a low window into view", |client| {
        client.resize(1024, 260);
        client.does("scrollTo(0, 0)");
        client.has(script(ENDS_IN_VIEW).called("the day is taller than the window"), false);
        client.press_on(&the_page(), "End");
        client.has(script(ENDS_IN_VIEW).called("the End key brings the last row into view"), true);
    });
    step(client, "Tab reaches each control", |client| {
        client.has(CLICKABLE_BUT_UNREACHABLE, json!([]));
        let controls =
            client.waits_for(script(CONTROLS).map(|count| count.as_u64()), "one for each row at least", |count| {
                count.is_some_and(|count| count >= TOLD_APART.len() as u64)
            });
        for _ in 0..controls.expect("a count") {
            #[expect(clippy::disallowed_methods, reason = "Tab goes on from wherever the one before it went")]
            client.press("Tab");
            client.does(FOCUSED);
        }
        client.has(script(FOCUSED).called("Tab reaches each control"), json!(controls));
    });
}

#[test]
fn ac137c_ac137i_the_day_reads_in_dark_and_narrow_where_what_is_beside_the_sheet_falls_below_it() {
    let s = told_apart_with_a_long_title();
    let web = s.serve(&[]);
    let (scheme, width) = SHAPES[1];
    let client = &mut s.client();

    step(client, "the day reads, what is beside the sheet below it", |client| {
        client.open_as(web.address(), scheme, (width, 900));
        client.shows(TODAY);
        client.shows("Customs pilot");
        accessible(client, scheme);
        client.has(OVERFLOW, 0);
        client.has(BESIDE, "below");
        client.waits_for(BACKDROP, "dark", |backdrop| backdrop.as_f64().is_some_and(|backdrop| backdrop < 60.0));
    });
    step(client, "what is late, soon and neither has its colour", colours);
}

fn holds_now(s: &Sandbox, fills: fn(&Sandbox)) {
    for folder in ["projects", "goals", "areas", "resources"] {
        let _ = fs::remove_dir_all(s.store().join(folder));
    }
    s.write("pinax.toml", "");
    s.tasks(&json!([]));
    fills(s);
}

fn carries(s: &Sandbox) {
    s.write("pinax.toml", "[limits.focus]\nmax = 1\n[limits.active]\nmax = 4\n[limits.tracking]\nmax = 1\n");
    for (slug, attention) in [("f1", "focus"), ("f2", "focus"), ("t1", "tracking"), ("t2", "tracking")] {
        s.write(&format!("projects/{slug}.md"), &project(slug, &[("attention", attention), ("next", "x")]));
    }
    with_due(s, &[("Book the train", "2026-12-10")]);
}

#[track_caller]
fn is_drawn(client: &mut Client, day: &Value) {
    client.waits_for(leaves(), &format!("with {} under the date", day["said"]), |leaves| {
        let under = leaves.iter().skip_while(|leaf| *leaf != TODAY).nth(1);
        under.is_some_and(|said| day["said"] == *said)
    });
    for group in all_groups(day) {
        let name = group["name"].as_str().expect("a name");
        let (words, shown) = (list(&group["rows"]), group["shown"].as_u64().expect("a count") as usize);
        let words: Vec<String> = words.iter().map(worded).collect();
        client.has(rows(name), &words[..shown.min(words.len())]);
        counted(client, name, &words.len().to_string());
    }
    if !day["coming"].is_null() {
        let dates: Vec<String> = list(&day["coming"]["dates"]).iter().map(dated).collect();
        let shown = day["coming"]["shown"].as_u64().expect("a count") as usize;
        client.has(rows(COMING), &dates[..shown.min(dates.len())]);
    }
    if !day["carry"].is_null() {
        let limits: Vec<String> = list(&day["carry"]["limits"]).iter().map(carried).collect();
        client.has(rows(CARRY), limits);
    }
}

#[test]
fn ac137a_ac137d_ac137e_ac137f_ac137g_the_day_is_drawn_as_the_server_words_it_and_more_is_shown_when_asked() {
    let s = clean_store(NOW);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let shows_the_day = |client: &mut Client, fills: fn(&Sandbox), shows: &str| {
        holds_now(&s, fills);
        client.reload();
        client.shows(shows);
        let day = web.asked_beside(&s, client).get("/api/day")["day"].clone();
        is_drawn(client, &day);
    };

    step(client, "a clean store shows only the date and that nothing needs you", |client| {
        assert_eq!(s.day(&[])["tokens"], json!([]));
        client.open_as(web.address(), "light", (1440, 900));
        client.shows(TODAY);
        client.shows(NOTHING);
        #[expect(
            clippy::disallowed_methods,
            reason = "the day is drawn whole, in one answer, and says nothing needs you"
        )]
        let leaves = client.leaves();
        for absent in [LATE, SOON, TIME, WAITING, ALSO, COMING, ABOUT] {
            assert!(!leaves.contains(&absent.to_owned()), "{absent} in {leaves:?}");
        }
        let headed = |pair: &[String]| pair[0] == FOCUS && pair[1].parse::<u32>().is_ok();
        assert!(!leaves.windows(2).any(headed), "{leaves:?}");
    });
    step(client, "about your store says what a source's token does and what to type", |client| {
        s.write("pinax.toml", OWED);
        s.unreadable_task();
        client.reload();
        client.shows(ABOUT);
        for part in token(&s.day(&[]), "tasks") {
            client.waits_for(page_text(), &format!("with {part:?} under {ABOUT}"), |text| {
                text.split_once(ABOUT).is_some_and(|(_, foot)| foot.contains(&part))
            });
        }
        s.readable_again();
    });
    step(client, "with no pick the day says so above what no pick shows", |client| {
        shows_the_day(client, no_pick, "Alpha");
        client.shows(NOTHING);
        counted(client, FOCUS, "1");
        let order = [NOTHING, FOCUS];
        client.waits_for(leaves(), &format!("with {order:?} in that order"), |leaves| stand_in_order(leaves, &order));
        #[expect(clippy::disallowed_methods, reason = "the sheet is drawn, and these words would have come with it")]
        let text = client.text();
        assert!(!text.contains("is below"), "{text}");
    });
    step(client, "the picks stand in one sheet under their groups, in order, each with its count", |client| {
        shows_the_day(client, grouped, "Renew the lease");
        for (name, count) in GROUPS.into_iter().zip(["4", "2", "2", "1"]) {
            counted(client, name, count);
        }
        client.has(rows(LATE), ["Renew the lease | 4 days late", "Return the keys | 3 days late"]);
        for (name, first) in [
            (SOON, "Book the train | Due tomorrow"),
            (FOCUS, "Write the talk | Next: the outline"),
            (TIME, "Lend the drill | To Ines Carvalho | Owed for 2 days"),
        ] {
            client.has(rows(name).called(format!("{name} holds no pick, and shows its first")), [first]);
        }
        client.waits_for(leaves(), &format!("with {GROUPS:?} in that order"), |leaves| stand_in_order(leaves, &GROUPS));
    });
    step(client, "the rest of each group is behind its Show more", |client| {
        let buttons =
            "[...document.querySelectorAll('main button')].filter((at) => at.textContent.startsWith('Show '))";
        client.has(
            &format!("{buttons}.map((at) => at.textContent)"),
            json!(["Show 2 more", "Show 1 more", "Show 1 more"]),
        );
        client.does(&format!("{buttons}.forEach((at) => at.click())"));
        client.has(
            rows(LATE),
            [
                "Renew the lease | 4 days late",
                "Return the keys | 3 days late",
                "Sign the form | 2 days late",
                "Send the notes | To Ines Carvalho | Owed for 7 days",
            ],
        );
        client.has(rows(SOON), ["Book the train | Due tomorrow", "Order the shelves | Due in 7 days"]);
        client.has(rows(FOCUS), ["Write the talk | Next: the outline", "Tune the piano"]);
        client.has(rows(TIME), ["Lend the drill | To Ines Carvalho | Owed for 2 days"]);
    });
    step(client, "what the sheet does not hold stands once in one of two lists, four rows, then Show more", |client| {
        shows_the_day(client, outside, "Sweep the yard");
        counted(client, WAITING, "5");
        counted(client, ALSO, "6");
        client.has(titles(WAITING), ["Paint the hall", "Sweep the yard", "Mend the gate", "Oil the door"]);
        client.has(titles(ALSO), ["Learn to row", "Learn to sail", "Sort the photos", "Cross the Alps"]);
        let under = format!(
            "document.querySelector('ul[aria-label=\"{WAITING}\"]').parentElement.querySelector('button:not([aria-haspopup])')"
        );
        client.has(&format!("{under}.textContent"), "Show 1 more");
        client.does(&format!("{under}.click()"));
        client.click("Show 2 more");
        client.waits_for(titles(WAITING), "five, the last of them \"Get the keys back\"", |waiting| {
            waiting.len() == 5 && waiting[4] == "Get the keys back"
        });
        client.has(
            titles(ALSO),
            ["Learn to row", "Learn to sail", "Sort the photos", "Cross the Alps", "Archive the maps", "Build a shed"],
        );
    });
    step(client, "six dates are coming up, then Show more", |client| {
        shows_the_day(client, coming, "Platform leads");
        client.has(rows(COMING).map(|dates| dates.len()), 6);
        client.offers("button", "Show 2 more");
        client.click("Show 2 more");
        let rest = rows(COMING).map(|dates| dates.into_iter().skip(6).collect::<Vec<_>>());
        client.has(rest, ["Wed | 20 | Jan | Book a room | Task", "Fri | 29 | Jan | Cut delays | Goal"]);
    });
    step(client, "how much you carry has each limit, and how much is over it in amber", |client| {
        shows_the_day(client, carries, CARRY);
        client.has(rows(CARRY), ["In focus | 2 of 1 | 1 over", "Active | 3 of 4", "Tracking | 2 of 1 | 1 over"]);
        let soon = client.waits_for(color("Due tomorrow"), "amber", is_amber);
        client.has(color("1 over").called("over a limit is amber, as soon is"), soon);
    });
}
