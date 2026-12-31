use pinax_spec::changing::beside_the_tasks;
use pinax_spec::person_shown::{
    GROUP, MINE, NESTED, NOW, OF_THE_GROUP, ONE, PAT, REVIEW, ROUTE, SAM, SUMMARY, TAGS, THEIRS, held, known, meeting,
    meets, names_it, of_the_group, owed, person, review, store, talked,
};
use pinax_spec::prepared::SINCE;
use pinax_spec::reading::{
    SHAPES, above, at, bar, blocks, headings, in_order, long_lines, never_says, reads_well, shows_a_block, under,
};
use pinax_spec::waiting::{Reading, items, leaves, script, text_of};
use pinax_spec::walking::step;
use pinax_spec::workload::{clean_store, project};
use pinax_spec::{Client, Sandbox, evidence_page, fm, meeting_with, path_of_meeting, series_page};
use serde_json::{Value, json};

const BETWEEN: &str = "Between you";

const TALKS: &str = "1:1s";

const ALSO: &str = "Also in";

const HELD: &str = "Held";

const PERFORMANCE: &str = "Performance";

const SHOW: &str = "Show evidence";

const EVER: &str = "All that was ever saved";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const DAY: &str = "Wednesday 9 December";

fn said(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.iter().map(|leaves| leaves.join(" ")).collect())
}

fn count_of(texts: Reading<Vec<String>>) -> Reading<usize> {
    texts.map(|texts| texts.len())
}

fn first<T>(count: usize, of: Vec<T>) -> Vec<T> {
    of.into_iter().take(count).collect()
}

fn band() -> Reading<String> {
    let before_the_summary = |leaves: Vec<String>| {
        let band = leaves.into_iter().skip_while(|leaf| !leaf.starts_with("Next meeting"));
        band.take_while(|leaf| leaf != SUMMARY).collect::<Vec<_>>().join(" ")
    };
    leaves().map(before_the_summary).called("the band, up to the summary")
}

fn path_of() -> Reading<String> {
    text_of("location.pathname")
}

fn color_of(words: &str) -> Reading<[u64; 3]> {
    let color = script(&format!(
        "getComputedStyle([...document.querySelectorAll('main *')].findLast((at) => at.textContent.trim() === {words:?}))
            .color.match(/[\\d.]+/g).slice(0, 3).map(Number)"
    ));
    color.map(|color| serde_json::from_value(color).expect("red, green and blue"))
}

fn names_of_icon(name: &str) -> Reading<Value> {
    script(&format!(
        "[...document.querySelectorAll('main [role=img][aria-label=\"{name}\"]')].filter((at) => at.checkVisibility()).length"
    ))
}

const NAMED: [&str; 4] = ["in private", "ecret words", "See ", " see "];

#[track_caller]
fn no_word_is_sent(client: &mut Client) {
    let mut sent = client.traffic();
    sent.retain(|answer| !answer.url.contains("/assets/"));
    assert!(!sent.iter().any(|at| NAMED.iter().any(|word| at.body.contains(word))), "{sent:?}");
}

#[test]
fn ac139f_a_review_is_told_beside_a_person_and_their_1_1_by_its_neutral_path_alone() {
    let s = known(true);
    names_it(&s);
    s.write("projects/pay.md", &(project("Pay", &[]) + "\nFor [[pat-doe]] see [[n-abc127]]. And [[pat-doe]] again.\n"));
    s.write("projects/crew.md", &(project("Crew", &[]) + "\nWith [[pat-doe]]. See [[n-abc127]].\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let written_beside = |client: &mut Client| {
        for name in ["resources/n-abc127.md", "resources/n-abc128.md"] {
            s.write(name, &(s.read(name) + "\nMore secret words of [[pat-doe]].\n"));
            client.shows(&format!("{name} changed."));
        }
        client.has_by_then("resources/n-abc128.md changed.", blocks(CHANGED), Vec::<String>::new());
        never_says(client, "resources/n-abc128.md changed.", &["in private", "ecret words"]);
        no_word_is_sent(client);
    };
    step(client, "the person's page, which names no topic, decision, task or sentence of a review", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, "Likes tea, says n-abc127.");
        client.has(band(), "Next meeting Today 9 December The rota Add");
        client.has(said("You owe Pat"), ["Send the notes 1 day Sent"]);
        client.has(said(TALKS), ["2 December Go by sea Tides"]);
        client.has(under(PERFORMANCE), ["Next review", "20 December", "in 11 days"]);
        client.has(items("Mentioned in"), [vec!["Crew", "With Pat Doe."], vec!["Pay"]]);
        let sent = client.traffic();
        assert!(sent.iter().any(|answer| answer.body.contains("With ")), "the page's own answer is read");
        no_word_is_sent(client);
    });
    step(client, "both written beside the person's page", written_beside);
    step(client, "both written beside the page of their 1:1", |client| {
        at(client, &web, &format!("resources/{ONE}.md"), HELD);
        client.has(said(HELD), ["2 December Go by sea Tides"]);
        written_beside(client);
    });
}

const PORT: &str = "resources/port.md";

const ADA: &str = "resources/ada.md";

fn at_work() -> Sandbox {
    let s = clean_store(NOW);
    let about = "\n## Context\n\nWants to lead [[route]].\n\nAsks [[sam-roe]].\n\n## Nothing yet\n\n## Likes\n\nTea.\n";
    s.write(PORT, &fm("The port", "resource", "active", &["org"], ""));
    s.write(SAM, &person("Sam Roe", ""));
    s.write(PAT, &(person("Pat Doe", "parent: \"[[port]]\"\nreview_cycle: 6m\n") + about));
    s.write(ROUTE, &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]] alone.\n"));
    let series = series_page("Pat and me", &["pat-doe"], "parent: \"[[pat-doe]]\"\n");
    s.write(&format!("resources/{ONE}.md"), &(series + "\n## Purpose\n\nTo talk.\n"));
    talked(&s);
    held(&s, ONE, "2026-11-25", &["What [[pat-doe]] saw"], &[]);
    held(&s, ONE, "2026-11-18", &[], &[]);
    held(&s, ONE, "2025-11-25", &["A year ago"], &[]);
    meeting(&s, ONE, "2026-12-16", "planned", &["Still ahead"], &["Not yet"]);
    meets(&s, GROUP, "Harbour weekly", &["sam-roe", "pat-doe"]);
    of_the_group(&s);
    held(&s, GROUP, "2026-12-08", &["Not with Pat alone"], &["Not theirs"]);
    let now_and_then = series_page("Crane crew", &["sam-roe", "pat-doe"], "").replace("cadence: 1w\n", "");
    s.write("resources/n-abc126.md", &now_and_then);
    s.write("projects/talks.md", &(project("Better talks", &[]) + &format!("\nIt began in [[{ONE}|our talks]].\n")));
    s.write("log.md", &format!("# Log\n\n- 2026-12-07 — met [[pat-doe]]\n- 2026-12-06 — began [[{ONE}]]\n"));
    s.write(ADA, &person("Ada Lind", ""));
    meets(&s, "n-abc125", "Walks with Ada", &["ada"]);
    meets(&s, "n-abc127", "Ada and me", &["ada"]);
    held(&s, "n-abc125", "2026-11-25", &["Second"], &NESTED);
    s.write("resources/bo.md", &person("Bo Dahl", "owed_alert_days: 9\n"));
    meets(&s, "n-abc128", "Bo and me", &["bo"]);
    s.commit_on("2026-12-01", "all of it");
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([
        owed(1, "Send the notes", &MINE, "2026-12-04"),
        owed(2, "Ask for a room", &MINE, "2026-12-03"),
        owed(3, "Two names", &THEIRS, "2026-11-01"),
        owed(4, "Say which day", &["i-wait", "ada"], "2026-12-08"),
    ]));
    s
}

#[test]
fn ac139a_ac139b_ac139c_ac139e_a_person_s_page_has_what_is_planned_owed_held_and_written_with_them() {
    let s = at_work();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let series = format!("resources/{ONE}.md");
    step(client, "the person's page, in the order of a page of work, with no status and no details", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, SUMMARY);
        client.has(above(), json!([["The port", format!("/{PORT}")]]));
        client.has(names_of_icon("Person"), 1);
        client.has(under("Pat Doe"), ["Changed 8 days ago"]);
        in_order(client, &["Changed 8 days ago", "Next meeting, in 2 days", SUMMARY, BETWEEN]);
        let sections = [BETWEEN, TALKS, "Context", "Likes", "History"];
        client.has(bar(), sections);
        client
            .has(headings().called("no list of persons beside a person"), [&sections[..], &["Mentioned in"]].concat());
        client.has(under("Context"), ["Wants to lead", "The route", ".", "Asks", "Sam Roe", "."]);
        client.has(said("History"), ["7 December met Pat Doe"]);
        let mentions =
            items("Mentioned in").called("a page that stands on this one already, only when its text names it");
        client.has(
            mentions,
            [["The route", "It is drawn by Pat Doe alone."], ["1:1 with Pat — 2026-11-25", "What Pat Doe saw"]],
        );
        never_says(
            client,
            "What Pat Doe saw",
            &["Details", "Active", "Owner", "Status", "Review", "6m", "Nothing yet"],
        );
    });
    step(client, "what each owes the other, side by side, what is too long in red", |client| {
        client.has(said("You owe Pat"), ["Ask for a room 6 days, too long Sent", "Send the notes 5 days Sent"]);
        client.has(said("Pat owes you"), ["Two names 38 days Got it"]);
        let is_red = |[red, green, blue]: &[u64; 3]| *red > 2 * green && *red > 2 * blue;
        let too_long = client.waits_for(color_of("6 days, too long"), "red", is_red);
        client.waits_for(color_of("5 days"), "of another colour than what is too long", |color| *color != too_long);
        let sides = "(() => {
            const [mine, theirs] = ['You owe Pat', 'Pat owes you'].map((name) =>
                [...document.querySelectorAll('main *')].findLast((at) => at.textContent === name).getBoundingClientRect());
            return mine.top === theirs.top && mine.right < theirs.left;
        })()";
        client.has(script(sides).called("side by side"), true);
    });
    step(client, "the last three held with them alone, and the groups", |client| {
        client.has(
            said(TALKS),
            [
                "2 December Ostrand waits for The route , and so does the crew Pat is away until 4 January \
             Tides · Time off · Who learns the crane",
                "25 November What Pat Doe saw",
                "18 November No topics or decisions here",
            ],
        );
        in_order(client, &[TALKS, "Every week", "2 December", "18 November", "All 4 held", ALSO, "Crane crew"]);
        never_says(client, "Crane crew", &["Pat and me"]);
        client.has(said(ALSO), ["Crane crew", "Harbour weekly"]);
    });
    step(client, "the band names the group and leads to its meeting", |client| {
        client.has(band(), OF_THE_GROUP);
        client.follow("11 December");
        client.shows("The bell");
        client.has(path_of(), format!("/{}", path_of_meeting(GROUP, "2026-12-11")));
        client.back();
        client.shows("All 4 held");
    });
    step(client, "a day leads to its meeting, and a group to its page", |client| {
        client.follow("25 November");
        client.shows("1:1 with Pat");
        client.has(path_of(), format!("/{}", path_of_meeting(ONE, "2026-11-25")));
        client.back();
        client.shows("All 4 held");
        client.follow("Harbour weekly");
        client.shows("Not theirs");
        client.has(path_of(), format!("/resources/{GROUP}.md"));
        client.back();
        client.shows("All 4 held");
    });
    step(client, "all that were held leads to the page of the 1:1, laid out like it", |client| {
        client.follow("All 4 held");
        client.shows("25 November 2025");
        client.has(path_of(), format!("/{series}"));
        client.has(above(), json!([["The port", format!("/{PORT}")], ["Pat Doe", format!("/{PAT}")]]));
        client.has(names_of_icon("Meeting"), 1);
        client.has(under("Pat and me"), ["Every week", "Next 16 December", "Changed 8 days ago"]);
        client.has(bar(), [SINCE, BETWEEN, HELD, "Purpose", "History"]);
        let all = [SINCE, BETWEEN, HELD, "Purpose", "History", "Mentioned in"];
        client.has(headings().called("the one person it is with stands above it already"), all);
        client.has(said("History"), ["6 December began Pat and me"]);
        client.has(items("Mentioned in"), [["Better talks", "It began in our talks."]]);
        never_says(client, "It began in our talks.", &["Details", "Active", "Owner", "Status", "Cadence"]);
    });
    step(client, "all that was decided, two regular 1:1s each named, and a side with nothing", |client| {
        at(client, &web, ADA, TALKS);
        let decided = [
            "Two ships a week",
            "at most",
            "only from January",
            "ring twice",
            "So said the port.",
            "Go by",
            "sea <!-- x -->",
        ];
        let last = items(TALKS).map(|rows| first(1, rows)).called("all that was decided");
        client.has(last, [[&["25 November"][..], &decided, &["Second"]].concat()]);
        in_order(client, &["Second", "Ada and me", "None held yet", "Walks with Ada", "All 1 held"]);
        never_says(client, "All 1 held", &["Every week", ALSO]);
        client.has(under(BETWEEN), ["You owe Ada", "Nothing", "Ada owes you", "Say which day", "1 day", "Got it"]);
        client.has(band().called("nothing is planned with them"), "");
        client.follow("All 1 held");
        client.shows("Second");
        client.has(path_of(), "/resources/n-abc125.md");
    });
    step(client, "a regular 1:1 with nothing held yet says so", |client| {
        at(client, &web, "resources/bo.md", TALKS);
        client.has(headings(), [TALKS]);
        client.has(under(TALKS).map(|texts| first(2, texts)), ["Every week", "None held yet"]);
        client.follow("None held yet");
        client.shows("Bo and me");
        client.has(path_of(), "/resources/n-abc128.md");
    });
    step(client, "a page set aside says so", |client| {
        for path in [PAT, &series] {
            s.write(path, &s.read(path).replace("status: active", "status: archived"));
            at(client, &web, path, "Set aside");
        }
    });
}

#[test]
fn ac139d_ac139g_a_regular_meeting_s_page_is_drawn_left_and_come_back_to_and_a_session_stands_beside_a_person() {
    let s = Sandbox::new().at(NOW).with_hc();
    s.clean_store();
    s.write(PAT, &(person("Pat Doe", "") + "\n## Context\n\nLikes tea.\n"));
    s.write(SAM, &person("Sam Roe", ""));
    s.write(ROUTE, &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]].\n"));
    let body = "\n## Purpose\n\nTo hear how it goes.\n\n## Agreements\n\nNobody is late.\n\n## Odds\n\nAnd ends.\n";
    let series = series_page("Harbour weekly", &["pat-doe", "sam-roe"], "summary: The crews, together\n");
    s.write(&format!("resources/{GROUP}.md"), &(series.replace("cadence: 1w", "cadence: 2w") + body));
    for n in 1..=9 {
        held(&s, GROUP, &format!("2026-11-0{n}"), &[&format!("Topic {n}")], &[]);
    }
    for n in 10..=13 {
        held(&s, GROUP, &format!("2026-11-{n}"), &[&format!("Topic {n}")], &[&format!("Choice {n}")]);
    }
    held(&s, GROUP, "2025-12-30", &["The oldest"], &[]);
    meeting(&s, GROUP, "2026-11-20", "archived", &["Never held"], &[]);
    meeting(&s, GROUP, "2026-12-16", "planned", &["One", "Two", "Three", "Four", "Five"], &[]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "how often it is, the next one, those held, then its sections", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, &format!("resources/{GROUP}.md"), "Purpose");
        client.has(
            under("Harbour weekly"),
            ["Start a session", "Every two weeks", "Next 16 December", "Changed 8 days ago"],
        );
        in_order(
            client,
            &[
                "Every two weeks",
                "Next meeting, in 7 days",
                "16 December",
                "One",
                "Four",
                "1 more",
                "The crews, together",
                SINCE,
            ],
        );
        client.has(headings().map(|names| first(5, names)), [SINCE, HELD, "Purpose", "Agreements", "Odds"]);
        client.has(bar(), [SINCE, HELD, "Purpose", "Agreements", "Odds"]);
        client.has(under("Purpose"), ["To hear how it goes."]);
        client.has(said("People"), [format!("Pat Doe {SUMMARY}"), format!("Sam Roe {SUMMARY}")]);
    });
    step(client, "twelve of those held, then the rest", |client| {
        client.has(under(HELD).map(|texts| first(1, texts)), ["14"]);
        client.waits_for(said(HELD), "twelve, from 13 November to 2 November", |rows| {
            rows.len() == 12 && rows[0] == "13 November Choice 13 Topic 13" && rows[11] == "2 November Topic 2"
        });
        client.click("Show 2 more");
        client.shows("The oldest");
        let rest = said(HELD).map(|rows| rows.into_iter().skip(12).collect::<Vec<_>>());
        client.has(rest, ["1 November Topic 1", "30 December 2025 The oldest"]);
    });
    step(client, "Back returns to where it was left, with what was opened", |client| {
        client.does("scrollTo(0, 200)");
        client.has(script("scrollY").called("the page is long enough to be left below its top"), 200);
        client.follow("12 November");
        client.shows("1:1 with Pat");
        client.back();
        client.shows("The oldest");
        client.until("scrollY === 200");
        client.has(count_of(said(HELD)), 14);
        client.follow("30 December 2025");
        client.shows("1:1 with Pat");
        client.has(path_of(), format!("/{}", path_of_meeting(GROUP, "2025-12-30")));
    });
    step(client, "a session beside a person moves what is beside the page below it", |client| {
        at(client, &web, PAT, "It is drawn by Pat Doe.");
        client.has(BESIDE, "beside");
        client.choose("button", "Start a session");
        client.shows("ready");
        client.has(BESIDE, "below");
    });
}

const BESIDE: &str = "(() => {
    const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
        .getBoundingClientRect();
    return box('Mentioned in').top > box('Context').bottom ? 'below' : 'beside';
})()";

#[track_caller]
fn has_so_many_blocks<const N: usize>(client: &mut Client, marks: [(&str, usize); N]) {
    for (says, count) in marks {
        client.has(count_of(blocks(says)), count);
    }
}

#[track_caller]
fn seen(client: &mut Client) {
    client.follow("Pinax");
    client.shows(DAY);
    client.back();
    client.shows(TALKS);
    has_so_many_blocks(client, [(CHANGED, 0), (ADDED, 0), (REMOVED, 0)]);
}

#[test]
fn ac139g_a_change_is_marked_where_it_stands_and_a_meeting_that_makes_room_is_not_told_as_removed() {
    let s = store();
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    for (date, topic) in
        [("2026-11-18", "Fourth"), ("2026-11-25", "Third"), ("2026-12-01", "Second"), ("2026-12-02", "First")]
    {
        held(&s, ONE, date, &[topic], &[]);
    }
    meeting(&s, ONE, "2026-12-09", "planned", &["The rota"], &[]);
    s.write("pinax.toml", TAGS);
    let kept = owed(1, "Ask for a room", &MINE, "2026-12-05");
    s.tasks(&json!([kept, owed(2, "Send the notes", &MINE, "2026-12-08")]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let removed = |sid: &str, date: &str| {
        std::fs::remove_file(s.store().join(path_of_meeting(sid, date))).expect("a meeting removed");
    };
    step(client, "a decision written on a meeting that was held", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, TALKS);
        client.does("globalThis.neverReloaded = true");
        held(&s, ONE, "2026-12-02", &["First"], &["Go by sea"]);
        client.shows("Go by sea");
        client.has(blocks(CHANGED), ["2 December Go by sea First"]);
        seen(client);
    });
    step(client, "a topic added to the one planned", |client| {
        meeting(&s, ONE, "2026-12-09", "planned", &["The rota", "The bell"], &[]);
        client.shows("The bell");
        client.has(blocks(CHANGED), ["Next meeting Today 9 December The rota The bell"]);
        seen(client);
    });
    step(client, "the one planned was held", |client| {
        held(&s, ONE, "2026-12-09", &["The rota"], &["Go by land"]);
        client.shows("Go by land");
        client.has(count_of(said(TALKS)), 3);
        client.has(blocks(ADDED), ["9 December Go by land The rota"]);
        client.has_by_then(
            "Go by land",
            blocks(REMOVED).called("a meeting that was held was not removed"),
            Vec::<String>::new(),
        );
        seen(client);
    });
    step(client, "another is planned, then called off", |client| {
        meeting(&s, ONE, "2026-12-16", "planned", &["The bell"], &[]);
        client.shows("The bell");
        client.has(blocks(ADDED), ["Next meeting, in 7 days 16 December The bell"]);
        seen(client);
        removed(ONE, "2026-12-16");
        shows_a_block(client, REMOVED);
        client.has(blocks(REMOVED).called("one that was called off says which"), ["16 December"]);
        seen(client);
    });
    step(client, "one held is removed, and an older one moves up", |client| {
        removed(ONE, "2026-12-02");
        client.shows("Third");
        client.has(count_of(blocks(REMOVED)), 1);
        for says in [CHANGED, ADDED] {
            client.has_by_then("Third", count_of(blocks(says)).called("one that moves up is not new"), 0);
        }
        seen(client);
    });
    step(client, "a promise reworded, another made, and a group they are part of", |client| {
        let reworded = owed(2, "Send both notes", &MINE, "2026-12-08");
        s.tasks(&json!([kept, reworded, owed(3, "Two names", &THEIRS, "2026-12-07")]));
        meets(&s, GROUP, "Harbour weekly", &["pat-doe", "sam-roe"]);
        client.shows("Harbour weekly");
        client.has(blocks(CHANGED).called("a promise"), ["Send both notes 1 day Sent"]);
        client.has(blocks(ADDED).called("and a group they are part of"), ["Two names 2 days Got it", "Harbour weekly"]);
        seen(client);
    });
    step(client, "a group's meeting is planned, then held", |client| {
        meeting(&s, GROUP, "2026-12-09", "planned", &["The ferry"], &[]);
        client.shows("The ferry");
        seen(client);
        held(&s, GROUP, "2026-12-09", &["The ferry"], &[]);
        client.gone("The ferry");
        client.has(band(), "");
        client.has_by_then(
            "Harbour weekly",
            blocks(REMOVED).called("a group's meeting that was held was not removed"),
            Vec::<String>::new(),
        );
    });
    step(client, "two promises kept", |client| {
        s.tasks(&json!([kept]));
        s.write(ROUTE, &project("The route", &[]));
        shows_a_block(client, REMOVED);
        has_so_many_blocks(client, [(REMOVED, 2), (CHANGED, 0), (ADDED, 0)]);
        client.has("globalThis.neverReloaded === true", true);
    });
    step(client, "a decision written, on the page of the 1:1", |client| {
        at(client, &web, &format!("resources/{ONE}.md"), HELD);
        held(&s, ONE, "2026-11-25", &["Third"], &["Not by land"]);
        client.shows("Not by land");
        client.has(blocks(CHANGED), ["25 November Not by land Third"]);
    });
}

fn crowded(s: &Sandbox) {
    s.write("pinax.toml", TAGS);
    let zeros = "0".repeat(400);
    let long = "Unbroken".repeat(20);
    let body = "\n## Context\n\nLikes tea.\n";
    s.write(PAT, &(person("Pat Doe", "parent: \"[[port]]\"\n") + body));
    s.write("resources/port.md", &fm("The port", "resource", "active", &["org"], ""));
    s.write("projects/route.md", &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]].\n"));
    meets(s, ONE, &format!("5{zeros}"), &["pat-doe"]);
    meets(s, "n-abc125", "Walks", &["pat-doe"]);
    meets(s, GROUP, &long, &["pat-doe", "sam-roe"]);
    for n in 1..=14 {
        let (topic, decision) = (format!("1{zeros}"), format!("2{zeros}"));
        held(s, ONE, &format!("2026-11-{:02}", n + 10), &[&topic, "And more"], &[&decision, &long]);
    }
    meeting(s, ONE, "2026-12-08", "planned", &[&format!("3{zeros}"), &long], &[]);
    s.tasks(&json!([
        owed(1, &format!("4{zeros}"), &["they-wait", "pat-doe"], "2026-11-01"),
        owed(2, "Ask for a room", &["they-wait", "pat-doe"], "2026-12-08"),
        owed(3, &long, &["i-wait", "pat-doe"], "2026-11-01"),
    ]));
}

fn reads(shape: (&'static str, u32)) {
    let s = store();
    judged(&s);
    crowded(&s);
    let zeros = "0".repeat(400);
    s.write(SAVED, &evidence(&["- 2026-12-02 — a secret", &format!("- 2026-12-01 — 1{zeros} — [[route]]")]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let settles = "[...document.querySelectorAll('main li button')].filter((at) => ['Sent', 'Got it'].includes(at.textContent.trim())).length";
    let holds_eighty = |client: &mut Client, what: &str| {
        client.waits_for(long_lines().called(what), "some, and none past eighty characters", |lines| {
            lines.iter().map(|(_, characters)| *characters).max().is_some_and(|widest| widest <= 80)
        });
    };
    step(client, "a regular meeting's page", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(DAY);
        at(client, &web, &format!("resources/{ONE}.md"), HELD);
        client.has(settles, 3);
        reads_well(client, "a regular meeting's page", shape);
        holds_eighty(client, "a regular meeting's page");
    });
    step(client, "a person's page, and where what is beside it stands", |client| {
        at(client, &web, PAT, "It is drawn by Pat Doe.");
        client.shows(TALKS);
        client.has(settles, 3);
        reads_well(client, "a person's page", shape);
        holds_eighty(client, "a person's page");
        client.has(BESIDE, if shape.1 == 760 { "below" } else { "beside" });
    });
    step(client, "the evidence shown", |client| {
        client.click(SHOW);
        client.shows("a secret");
        client.does("scrollTo(0, 0)");
        reads_well(client, "the evidence shown", shape);
    });
    if shape == SHAPES[0] {
        step(client, "the evidence shown follows a change", |client| {
            s.write(SAVED, &evidence(&["- 2026-12-08 — one more", "- 2026-12-02 — a secret"]));
            client.lists("Lines of evidence", &[&["8 December", "one more"], &["2 December", "a secret"]]);
            client.shows("last on 8 December");
        });
        step(client, "one side alone has the whole sheet", |client| {
            s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
            client.reload();
            client.shows(BETWEEN);
            client.has(items("Pat owes you"), Vec::<Vec<String>>::new());
            holds_eighty(client, "one side alone");
        });
    }
}

#[test]
fn ac139g_ac145e_ac140g_both_pages_and_the_evidence_shown_read_in_light_wide() {
    reads(SHAPES[0]);
}

#[test]
fn ac139g_ac145e_ac140g_both_pages_and_the_evidence_shown_read_in_dark_narrow() {
    reads(SHAPES[1]);
}

const SAVED: &str = "resources/n-abc131.md";

fn evidence(lines: &[&str]) -> String {
    evidence_page(Some("pat-doe"), lines).replace("created: 2026-12-01", "created: 2025-07-01")
}

fn judged(s: &Sandbox) {
    s.write("resources/n-abc132.md", &review("2026-01-20", "done"));
    s.write("resources/n-abc133.md", &review("2026-07-20", "archived"));
    s.write(REVIEW, &review("2026-12-22", "planned"));
    let lines = [
        "- 2026-11-01 — a secret kept (from [[sam-roe]])",
        "- 2026-12-02 — ran the **secret** drill — [[route]]",
        "- 2026-07-20 — on the day itself",
        "- 2026-03-01 — long before",
    ];
    s.write(SAVED, &evidence(&lines));
    s.write("projects/route.md", &project("The route", &[]));
}

const WORDS: [&str; 7] =
    ["secret", "on the day itself", "long before", "in private", "Leads in", "Performance review", "raise"];

#[track_caller]
fn no_word_is_told(client: &mut Client, when: &str) {
    for heard in client.traffic().into_iter().filter(|heard| !heard.url.contains("/assets/")) {
        for word in WORDS {
            assert!(!heard.body.contains(word), "{word:?} is told by {}, {when}: {}", heard.url, heard.body);
        }
    }
}

#[test]
fn ac140f_performance_has_the_dates_of_the_reviews_and_how_much_was_saved_and_no_word_of_them() {
    let s = store();
    judged(&s);
    s.write(SAM, &person("Sam Roe", "review_cycle: 6m\nreview_anchor: 2027-01-05\n"));
    s.write(ADA, &person("Ada Lind", ""));
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "the dates and the count, and no word", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, PERFORMANCE);
        let told = [
            "Next review",
            "22 December",
            "in 13 days",
            "Earlier reviews",
            "20 July",
            "20 January 2026",
            "Evidence",
            "2 since 20 July",
            "last on 2 December",
            SHOW,
        ];
        client.has(under(PERFORMANCE), told);
        no_word_is_told(client, "with the page");
    });
    step(client, "each date leads to its review", |client| {
        client.follow("20 July");
        client.shows("A secret raise.");
        client.has(path_of(), "/resources/n-abc133.md");
        client.back();
        client.shows(PERFORMANCE);
        client.follow("22 December");
        client.shows("Leads in secret.");
        client.has(path_of(), format!("/{REVIEW}"));
    });
    step(client, "a review to come with no page is no link", |client| {
        at(client, &web, SAM, PERFORMANCE);
        client.has(under(PERFORMANCE), ["Next review", "5 January", "in 27 days, no page yet"]);
        let link = "[...document.querySelectorAll('main a')].some((at) => at.textContent === '5 January')";
        client.has(link, false);
    });
    step(client, "with none known there is no such block", |client| {
        at(client, &web, ADA, SUMMARY);
        never_says(client, SUMMARY, &[PERFORMANCE]);
    });
}

#[test]
fn ac140f_evidence_is_counted_from_the_last_finished_review_and_is_not_there_when_there_is_none() {
    let s = store();
    s.write(SAVED, &evidence(&["- 2026-12-02 — a secret", "- 2026-11-01 — another secret"]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "with no review, every line", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, PERFORMANCE);
        client.has(under(PERFORMANCE), ["Evidence", "2 saved", "last on 2 December", SHOW]);
    });
    step(client, "none since the last review, and none shown", |client| {
        s.write(REVIEW, &review("2026-12-05", "done"));
        client.shows("None since 5 December");
        let told = ["Earlier reviews", "5 December", "Evidence", "None since 5 December", "last on 2 December", SHOW];
        client.has(under(PERFORMANCE), told);
        client.click(SHOW);
        never_says(client, EVER, &["secret"]);
    });
    step(client, "with nothing saved, then with no review", |client| {
        s.write(SAVED, &evidence(&[]));
        client.gone("None since");
        client.has(under(PERFORMANCE), ["Earlier reviews", "5 December"]);
        std::fs::remove_file(s.store().join(REVIEW)).expect("the review removed");
        client.gone("Earlier reviews");
        client.reload();
        never_says(client, SUMMARY, &[PERFORMANCE]);
    });
}

const KEPT_BY_THE_BROWSER: &str = "indexedDB.databases().then(async (databases) => JSON.stringify([
    {...localStorage}, {...sessionStorage}, document.cookie, history.state, document.title, databases,
    await caches.keys(),
]))";

#[track_caller]
fn is_closed(client: &mut Client, when: &str) {
    client.shows(SHOW);
    #[expect(clippy::disallowed_methods, reason = "the button to show it is back, and no word may be left by then")]
    let [held, kept, past] =
        [client.eval("document.documentElement.outerHTML"), client.eval(KEPT_BY_THE_BROWSER), json!(client.history())]
            .map(|read| read.to_string());
    for word in WORDS {
        assert!(!held.contains(word), "{word:?} is still held, {when}");
        assert!(!kept.contains(word) && !past.contains(word), "{word:?} is kept, {when}: {kept} {past}");
    }
}

const LINES: &str = "Lines of evidence";

#[track_caller]
fn show(client: &mut Client) {
    client.click(SHOW);
    client.lists(
        LINES,
        &[&["2 December", "ran the", "secret", "drill", "The route"], &["1 November", "a secret kept", "From Sam Roe"]],
    );
}

#[test]
fn ac140g_ac139g_evidence_shown_is_closed_on_the_next_visit_and_a_lock_takes_all_of_both_pages() {
    let s = Sandbox::new().at(NOW);
    let lines = [
        "- 2026-11-01 — a secret kept (from [[sam-roe]])",
        "- 2026-12-02 — ran the **secret** drill — [[route]]",
        "- 2026-07-20 — long before",
    ];
    let series = series_page("Pat and me", &["pat-doe"], "");
    let met = meeting_with(ONE, "2026-12-02", "done", &["Tides"], &["Go by sea"]);
    let (series_at, met_at) = (format!("resources/{ONE}.md"), path_of_meeting(ONE, "2026-12-02"));
    let key = s.clone_unlocked(&[
        (PAT, &(person("Pat Doe", "") + "\n## Context\n\nKnows [[route]].\n")),
        (SAM, &person("Sam Roe", "")),
        (ROUTE, &project("The route", &[])),
        (REVIEW, &review("2026-07-20", "done")),
        (SAVED, &evidence(&lines)),
        (&series_at, &series),
        (&met_at, &met),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let locks = |client: &mut Client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your brain is locked");
        #[expect(clippy::disallowed_methods, reason = "the locked page is shown, and nothing may be left by then")]
        let [text, whole] =
            ["document.body.textContent", "document.documentElement.outerHTML"].map(|js| client.eval(js).to_string());
        for word in ["Pat", "Tides", "Go by sea", "2 December", "Every week"] {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
        assert!(!whole.contains("a secret kept"), "{whole}");
        client.reload();
        client.shows("Your brain is locked");
        assert!(!client.traffic().iter().any(|answer| answer.body.contains("Go by sea")));
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("Go by sea");
    };
    step(
        client,
        "closed at first, then shown in place, the lines counted alone, in one answer kept nowhere",
        |client| {
            client.open(web.address());
            client.shows(DAY);
            at(client, &web, PAT, SHOW);
            is_closed(client, "at first");
            show(client);
            in_order(client, &["Hide evidence", "2 December", "1 November", EVER]);
            let asked: Vec<_> = client.traffic().into_iter().filter(|heard| heard.body.contains("secret")).collect();
            assert_eq!(asked.len(), 1, "one answer holds them: {asked:?}");
            assert!(!asked[0].body.contains("long before"), "only the lines counted are sent: {}", asked[0].body);
            assert_eq!(asked[0].headers["cache-control"], "no-store");
            let host = [("host".to_owned(), format!("127.0.0.1:{}", web.port()))];
            let said = client.request(&asked[0].method, &asked[0].url, &host).expect("an answer");
            assert_eq!((said.status, said.body.contains("secret")), (403, false), "none without the token");
        },
    );
    step(client, "hidden again", |client| {
        client.click("Hide evidence");
        is_closed(client, "hidden again");
    });
    step(client, "closed after another page and Back", |client| {
        show(client);
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
        client.until("!document.documentElement.outerHTML.includes('a secret kept')");
        client.back();
        is_closed(client, "after Back");
    });
    step(client, "closed after a reload", |client| {
        show(client);
        client.reload();
        is_closed(client, "after a reload");
    });
    step(client, "a lock takes the evidence and the page away, and after it the evidence is closed", |client| {
        show(client);
        locks(client);
        is_closed(client, "after a lock");
    });
    step(client, "all that was ever saved is a page of its own", |client| {
        show(client);
        client.follow(EVER);
        client.shows("long before");
        client.has(path_of(), format!("/{SAVED}"));
    });
    step(client, "a lock takes the page of the 1:1 away", |client| {
        at(client, &web, &series_at, HELD);
        locks(client);
    });
}

fn promised() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(PAT, &person("Pat Doe", ""));
    s.write("pinax.toml", TAGS);
    s
}

#[test]
fn ac145a_ac145b_a_promise_is_settled_on_the_person_s_page_and_back_on_today_it_is_not_there() {
    let s = promised();
    s.keeps_task("Send the notes", &MINE, "2026-12-01");
    s.keeps_task("The plan for both", &["they-wait", "i-wait", "pat-doe"], "2026-12-07");
    s.keeps_task("Two names", &THEIRS, "2026-12-04");
    let web = s.serve(&[]);
    let client = &mut s.client();
    let both = "The plan for both 2 days Sent";
    let before = beside_the_tasks(&s);
    let from_the_day = |client: &mut Client| {
        client.follow("People 1");
        client.click("Pat Doe");
        client.shows(BETWEEN);
    };
    step(client, "each promise has its button, always shown", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Send the notes");
        from_the_day(client);
        client.has(said("You owe Pat"), ["Send the notes 8 days, too long Sent", both]);
        client.has(said("Pat owes you").called("one tagged as both is owed"), ["Two names 5 days Got it", both]);
        client.point_away();
        let seen = "[...document.querySelectorAll('main li button')].every((button) => {
            for (let at = button; at; at = at.parentElement) if (getComputedStyle(at).opacity !== '1') return false;
            return getComputedStyle(button).visibility === 'visible';
        })";
        client.has(script(seen).called("always shown"), true);
    });
    step(client, "one of each side is settled", |client| {
        client.choose("button", "Sent: Send the notes");
        client.shows("Sent: Send the notes");
        client.has(said("You owe Pat"), [both]);
        client.choose("button", "Got it: Two names");
        client.shows("Got it: Two names");
        client.has(said("Pat owes you"), [both]);
    });
    step(client, "the last is undone, and one's own is not marked", |client| {
        client.choose("button", "Undo");
        client.shows("Undone");
        client.has(said("Pat owes you"), ["Two names 5 days Got it", both]);
        for says in [CHANGED, ADDED, REMOVED] {
            client.has_by_then("Undone", count_of(blocks(says)).called("one's own is not marked"), 0);
        }
        assert_eq!(beside_the_tasks(&s), before, "nothing else is written in the store");
    });
    step(client, "back on today it is not there", |client| {
        client.back();
        client.back();
        client.shows(DAY);
        client.until("[...document.querySelectorAll('main')].some((at) => at.checkVisibility() && at.textContent.includes('Two names') && !at.textContent.includes('Send the notes'))");
    });
    step(client, "one settled on today is not there back on the person's page", |client| {
        from_the_day(client);
        client.follow("Pinax");
        client.shows(DAY);
        client.choose("button", "Got it: Two names");
        client.shows("Got it: Two names");
        client.back();
        client.shows(BETWEEN);
        client.lists("Pat owes you", &[&["The plan for both", "2 days", "Sent"]]);
    });
}
