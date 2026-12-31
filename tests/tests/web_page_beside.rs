use pinax_spec::page_read::{
    MENTIONED, ONE_HELD, OPEN, PEOPLE, SIX_HELD, WORK, WORKED, count_of, fields, first_headings, heading, holding,
    joined, parent, path_of, rows_of, store, the_day,
};
use pinax_spec::reading::{at, bar, headings, in_order, never_says};
use pinax_spec::waiting::{items, script, the_page};
use pinax_spec::walking::step;
use pinax_spec::workload::{page, project};
use pinax_spec::{fm, meeting_with, series_page};
use serde_json::json;

const LINKED: &str = "Linked from";

const ABOVE: &str = "Above";

const LOG: &str = "Log";

#[test]
fn ac121b_ac138g_beside_a_page_are_those_that_link_to_it_those_above_it_its_people_and_its_other_fields() {
    let s = store();
    let above = |parent| [("parent", parent)];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &[]));
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &above("[[sea]]")));
    s.write("resources/walks.md", &series_page("Walks", &[], "parent: \"[[sail]]\"\n"));
    let boat = fm("The boat", "resource", "active", &["event"], "parent: \"[[walks]]\"\n");
    s.write("resources/p.md", &(boat + "\nItself: [[p]]\n"));
    let first = "\nFirst [[p]], and again [[p|it]].\n\n```\n[[p]] in code\n```\n\n- [ ] then [[resources/p#part]]\n";
    s.write("projects/z.md", &(project("Harbour", &above("[[p]]")) + first));
    let twice = "---\ntitle: Twice\nkind: project\nstatus: active\nlinks:\n  - \"[[q]]\"\n  - \"[[p]]\"\nparent: p\n---\n\
                 `é` one line, [[p]]\nanother\none line, [[p]]\n`é` one line, [[p]]\n";
    s.write("areas/twice.md", twice);
    s.write("projects/q.md", &(project("Elsewhere", &[]) + "\n[[z]] and `[[p]]`\n"));
    s.write("index.md", "[[p]]\n");
    s.write("raw/n.md", "[[p]]\n");
    let log = "# Log\n\n- 2026-12-05 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n";
    s.write("log.md", log);
    let older = "- 2025-03-01 — began [[p]]\n- 2025-02-01 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n";
    s.write("log-archive/2025.md", older);
    s.write("log-archive/2024.md", "- 2025-04-01 — [[p]] again\n");

    let held = [
        ("tags", "[sea, boats]"),
        ("mood", "sunny"),
        ("crew", "[[pat-doe]] and me"),
        ("port", "North"),
        ("flag", "Red"),
        ("progress", ""),
        ("summary", "The way there"),
        ("quiet_days", "9"),
        ("due", "2026-12-20"),
        ("next", "Call the harbour"),
        ("attention", "tracking"),
        ("parent", "[[sail]]"),
    ];
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\", \"port\", \"flag\"]\n");
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], "summary: Harbour master\n"));
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], ""));
    let body = "\nWith [[sam-roe]], [[pat-doe|Pat]] and [[pier]]; itself: [[ship]].\n";
    s.write("projects/ship.md", &(project("The ship", &held) + body));
    let friends: String = (1..=8).map(|n| format!("[[friend-{n}]] ")).collect();
    let wrapped = "\nFirst a word. It needs\n[[ship]] by **spring**, e.g. before [[n-abc124]]. Then more.\n\nAnd [[ship]] again.\n";
    s.write("projects/pier.md", &(project("Pier", &[]) + wrapped + "\nWith " + &friends + "\n"));
    s.write("projects/below.md", &(project("Below", &[("parent", "[[ship]]")]) + "\nAnd [[ship]] in words.\n"));
    s.write("projects/drawn.md", &project("Drawn from it", &[("source", "[[ship]]")]));
    let listed = "\n```\n[[ship]] in code\n```\n\n- [ ] ask [[ship|her]] for the *key*. Soon.\n";
    s.write("projects/listed.md", &(project("Listed", &[]) + listed));
    for (id, tag) in [("n-abc124", "perf-review"), ("n-abc125", "evidence")] {
        let secret = fm("Pat in private", "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
        s.write(&format!("resources/{id}.md"), &(secret + "\nSaid of [[ship]] and of [[pier]].\n"));
    }
    for n in 1..=8 {
        let line = "\nSee [[pier]] and [[pat-doe]].\n";
        s.write(&format!("projects/m{n}.md"), &(project(&format!("Mention {n}"), &[]) + line));
        s.person(&format!("friend-{n}"));
    }
    s.write("projects/alone.md", "---\ntitle: Alone\nkind: project\n---\n\nIts text.\n");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(
        client,
        "a page of a meeting: its fields, and the pages that link to it, those above it and its log",
        |client| {
            at(client, &web, "resources/p.md", "Itself");
            let every = [
                ["kind", "resource"],
                ["status", "active"],
                ["owner", "me"],
                ["created", "2026-12-01"],
                ["updated", "2026-12-01"],
                ["started", "2026-12-01"],
                ["parent", "walks"],
                ["tags", "event"],
            ];
            client.has(fields(), json!(every));
            let doc = s.pinax(&["links", "--to", "p", "--json"]).ok().json();
            let titles: Vec<&str> =
                rows_of(&doc["from"]).iter().map(|from| from["title"].as_str().expect("a title")).collect();
            let linked =
                client.waits_for(items(LINKED), &format!("the pages the command names, {titles:?}"), |linked| {
                    linked.iter().filter_map(|from| from.first()).eq(&titles) && linked.len() == titles.len()
                });
            assert_eq!(
                linked,
                [
                    vec!["Twice", "links", "parent", "`é` one line, [[p]]", "one line, [[p]]", "`é` one line, [[p]]"],
                    vec!["Harbour", "parent", "First [[p]], and again [[p|it]].", "- [ ] then [[resources/p#part]]"],
                ]
            );
            client.has(items(ABOVE), [["Walks"], ["Sail far"], ["The sea"]]);
            let log = s.pinax(&["log", "--for", "p"]).ok().stdout;
            let unlinked = |line: &str| line.trim_start_matches("- ").replace("[[", "").replace("]]", "");
            let logged: Vec<String> = log.lines().map(unlinked).collect();
            let shown = client
                .waits_for(joined(LOG), &format!("the lines of the command, {logged:?}"), |shown| *shown == logged);
            let lines = [
                "2026-12-08 — moved p past q",
                "2026-12-05 — resources/p",
                "2025-04-01 — p again",
                "2025-03-01 — began p",
                "2025-02-01 — resources/p",
            ];
            assert_eq!(shown, lines);
        },
    );
    step(client, "each of them is gone to", |client| {
        client.follow("Harbour");
        client.shows("and again");
        client.has(path_of(), "/projects/z.md");
        client.back();
        client.shows("Itself");
        client.follow("The sea");
        client.shows(OPEN);
        client.has(path_of(), "/areas/sea.md");
    });
    step(
        client,
        "beside a sheet: six of its other fields then the rest, its people, and the pages that mention it",
        |client| {
            at(client, &web, "projects/ship.md", WORKED);
            let held = [
                ["Attention", "Tracking"],
                ["Last checked", "1 December"],
                ["Started", "1 December"],
                ["Quiet days", "9"],
                ["Tags", "sea, boats"],
                ["Crew", "Pat Doe and me"],
                ["Port", "North"],
                ["Flag", "Red"],
            ];
            client.has(fields(), json!(held[..6]));
            client.click("Show 2 more");
            client.gone("Show 2 more");
            client.has(fields(), json!(held));
            client.has(items(PEOPLE), [vec!["Pat Doe", "Harbour master"], vec!["Sam Roe"]]);
            let mentions = [
                vec!["Below", "Sits under this page"],
                vec!["Drawn from it"],
                vec!["Listed", "ask her for the key."],
                vec!["Pier", "It needs The ship by spring, e.g. before n-abc124."],
            ];
            client.has(items(MENTIONED), mentions);
            never_says(client, "Sits under this page", &["private"]);
            let heard = client.traffic();
            assert!(
                heard.iter().any(|answer| answer.body.contains("Sits under")),
                "no answer holds what is beside the page"
            );
            assert!(!heard.iter().any(|answer| answer.body.contains("in private")), "a title was sent");
        },
    );
    step(client, "a person beside it is gone to", |client| {
        client.follow("Sam Roe");
        client.shows("With Sam Roe, Pat");
        client.has(path_of(), "/resources/sam-roe.md");
    });
    step(client, "six people and six mentions, then the rest", |client| {
        at(client, &web, "projects/pier.md", WORKED);
        for (list, more) in [(PEOPLE, "Show 2 more"), (MENTIONED, "Show 3 more")] {
            client.has(count_of(list), 6);
            client.click(more);
            client.gone(more);
        }
        client.has(count_of(PEOPLE), 8);
        client.has(count_of(MENTIONED), 9);
    });
    step(client, "a block with nothing is not there", |client| {
        at(client, &web, "projects/alone.md", "Its text.");
        client.has(headings(), Vec::<String>::new());
    });
}

#[test]
fn ac138f_the_work_under_a_goal_and_an_area_is_drawn_eight_rows_then_the_rest_then_the_finished() {
    let s = store();
    let under_sail = |fields: &[(&'static str, &'static str)]| [&[("parent", "[[sail]]")], fields].concat();
    let sail = page("Sail far", "goal", "active", "2026-12-01", &[("summary", "Out")]);
    s.write(
        "goals/sail.md",
        &(sail + "\n## Why\n\nSo.\n\n## Milestones\n\n- [ ] 2026-12-20 — off\n\n## Then\n\nMore.\n"),
    );
    let own = under_sail(&[("next", "Paint her"), ("due", "2026-12-20")]);
    s.write("projects/fleet.md", &page("The fleet", "initiative", "active", "2026-12-01", &own));
    s.write("projects/boat.md", &project("A boat of the fleet", &[parent("[[fleet]]")]));
    s.write("projects/oars.md", &project("The oars of that boat", &[parent("[[boat]]")]));
    s.write("projects/part.md", &page("A part done", "initiative", "done", "2026-12-01", &[parent("[[fleet]]")]));
    s.write("projects/rope.md", &project("Rope", &[parent("[[part]]")]));
    s.write("projects/late.md", &project("The mast", &under_sail(&[("next", "Buy tar"), ("due", "2026-12-04")])));
    s.write("projects/twin.md", &project("a second mast", &[parent("[[late]]")]));
    let blocked = under_sail(&[("next", "Ask the port"), ("due", "2026-12-20")]);
    s.write("projects/feed.md", &page("Berths", "project", "blocked", "2026-12-01", &blocked));
    let goal = page("Sail near", "goal", "active", "2026-12-01", &under_sail(&[]));
    s.write("goals/near.md", &(goal + "\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-30 — two\n"));
    s.write("projects/old.md", &page("The old one", "initiative", "done", "2026-12-01", &under_sail(&[])));
    s.write("projects/through.md", &project("Zinc", &[parent("[[old]]"), ("next", "Weigh it")]));
    s.write("projects/else.md", &project("Not hers", &[]));
    s.write("areas/coast.md", &page("The coast", "area", "active", "2026-12-01", &under_sail(&[])));

    s.write(
        "goals/bare.md",
        &(page("No steps", "goal", "active", "2026-12-01", &[]) + "\nIts text.\n\n## Why\n\nSo.\n"),
    );
    s.write("projects/bared.md", &project("Below", &[parent("[[bare]]"), ("next", "Go")]));
    for n in 1..=9 {
        s.write(&format!("projects/m{n}.md"), &project(&format!("More {n}"), &[parent("[[bare]]")]));
    }

    let line = "\n## The line\n\nHeld.\n";
    s.write("areas/sea.md", &(page("The sea", "area", "active", "2026-12-01", &[("summary", "Water")]) + line));
    s.write("areas/still.md", &(page("Still", "area", "active", "2026-12-01", &[]) + line));
    s.write("goals/tide.md", &page("Turn the tide", "goal", "active", "2026-12-01", &[parent("[[sea]]")]));
    s.write("projects/held.md", &project("Held by the goal", &[parent("[[tide]]")]));
    for n in 10..=19 {
        s.write(&format!("projects/p{n}.md"), &project(&format!("Errand {n}"), &[parent("[[sea]]"), ("next", "Go")]));
    }
    for (slug, status, over) in [("a", "done", "[[sea]]"), ("b", "archived", "[[sea]]"), ("c", "done", "[[tide]]")] {
        let title = format!("Past {slug}");
        s.write(&format!("projects/{slug}.md"), &page(&title, "project", status, "2026-11-01", &[parent(over)]));
    }
    s.write("resources/chart.md", &page("A chart", "resource", "archived", "2026-11-01", &[parent("[[sea]]")]));
    s.write("areas/shore.md", &page("The shore", "area", "active", "2026-10-01", &[]));
    for (slug, title, status, finished) in [
        ("past", "A past one", "done", Some("2026-10-02")),
        ("later", "B past one", "done", Some("2026-10-05")),
        ("aside", "C past one", "archived", Some("2026-10-04")),
        ("undated", "D past one", "done", None),
    ] {
        let finished = finished.map(|on| ("finished", on));
        let fields: Vec<_> = [parent("[[shore]]")].into_iter().chain(finished).collect();
        s.write(&format!("projects/{slug}.md"), &page(title, "project", status, "2026-10-01", &fields));
    }
    let web = s.serve(&[]);
    let client = &mut s.client();
    let titles = || items(OPEN).map(|rows| rows.iter().map(|row| row[0].clone()).collect::<Vec<_>>());
    let errands = |to: usize| (10..=to).map(|n| format!("Errand {n}")).collect::<Vec<_>>();

    step(client, "the day", |client| the_day(client, &web));
    step(
        client,
        "a goal has the open work under it that no other open goal or initiative holds, after its milestones",
        |client| {
            at(client, &web, "goals/sail.md", WORKED);
            let rows = [
                vec!["The mast", "Next: Buy tar", "5 days late"],
                vec!["Berths", "Blocked", "Next: Ask the port", "Due 20 December"],
                vec!["The fleet", "Next: Paint her", "Due 20 December"],
                vec!["a second mast", "Under The mast"],
                vec!["Sail near", "1 of 2 milestones reached. Next: two"],
                vec!["Zinc", "Next: Weigh it"],
            ];
            client.has(items(WORK), rows);
            client.has(first_headings(4), ["Why", "Milestones", WORK, "Then"]);
            client.has(bar(), ["Why", "Milestones", WORK, "Then"]);
            never_says(client, "Weigh it", &["finished"]);
        },
    );
    step(client, "a row opens its page, and a project has no such list", |client| {
        client
            .does("[...document.querySelectorAll('main a')].find((at) => at.pathname === '/projects/late.md').click()");
        client.shows("Buy tar");
        client.has(path_of(), "/projects/late.md");
        client.has(heading(), json!(["The mast"]));
        client.has(items(WORK), Vec::<Vec<String>>::new());
    });
    step(client, "with no milestones the work stands before the sections, eight rows then the rest", |client| {
        at(client, &web, "goals/bare.md", WORKED);
        client.has(first_headings(2), [WORK, "Why"]);
        in_order(client, &["Its text.", WORK, "Below", "Why"]);
        client.click("Show 2 more");
        client.shows("More 9");
        client.has(count_of(WORK), 10);
    });
    step(client, "an area has its open work first, eight rows then the rest", |client| {
        at(client, &web, "areas/sea.md", "Changed 8 days ago");
        client.has(first_headings(2), [OPEN, "The line"]);
        client.has(bar(), [OPEN, "The line"]);
        in_order(client, &["Water", OPEN, "Errand 10", "Show 3 more", "Show 3 finished", "The line", "Held."]);
        client.has(titles(), errands(17));
        client.click("Show 3 more");
        client.shows("Turn the tide");
        client.has(titles(), [errands(19), vec!["Turn the tide".to_owned()]].concat());
    });
    step(client, "then the finished", |client| {
        client.click("Show 3 finished");
        client.gone("Show 3 finished");
        client.has(
            titles().map(|titles| titles.into_iter().skip(11).collect::<Vec<_>>()),
            ["Past a", "Past b", "Past c"],
        );
    });
    step(client, "to a goal in it", |client| {
        client.follow("Turn the tide");
        client.shows(WORK);
    });
    step(client, "finished work shows alone, and says when it was done", |client| {
        at(client, &web, "areas/shore.md", OPEN);
        client.click("Show 4 finished");
        client.gone("Show 4 finished");
        let finished = [
            ["B past one", "Done 5 October"],
            ["C past one", "Set aside"],
            ["A past one", "Done 2 October"],
            ["D past one", "Done"],
        ];
        client.has(items(OPEN), finished);
    });
    step(client, "an area with none has no such list", |client| {
        at(client, &web, "areas/still.md", "Changed 8 days ago");
        never_says(client, "Changed 8 days ago", &[OPEN, "finished"]);
    });
}

#[test]
fn ac202a_the_count_stands_beside_the_name_and_the_work_not_listed_is_told_between_the_open_rows_and_the_finished() {
    let s = holding();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(client, "an area's count is the one its list gave", |client| {
        at(client, &web, "lists/areas", "16 open");
        client.until(
            "[...document.querySelectorAll('main a')].filter((at) => at.checkVisibility() && at.pathname === '/areas/sea.md').map((at) => at.click()).length === 1",
        );
        client.shows(OPEN);
        in_order(client, &[OPEN, "16", "A raft", "Errand 16", "Show 2 more", SIX_HELD, "Show 2 finished"]);
    });
    step(client, "it stays between the open rows and the finished when these show", |client| {
        client.click("Show 2 finished");
        client.shows("A wreck");
        in_order(client, &[OPEN, "16", "Errand 16", "Show 2 more", SIX_HELD, "A wreck", "The old fleet"]);
        client.click("Show 2 more");
        client.shows("Errand 17");
        in_order(client, &[OPEN, "16", "Errand 17", "The fleet", SIX_HELD, "A wreck", "The old fleet"]);
    });
    step(client, "work written since is counted with no reload", |client| {
        s.write("projects/sea-dinghy.md", &project("A dinghy", &[parent("[[sea-fleet]]")]));
        client.shows("7 more are under the work above.");
        in_order(client, &[OPEN, "17"]);
    });
    step(client, "a goal says it after its rows", |client| {
        at(client, &web, "goals/lone.md", WORK);
        in_order(client, &[WORK, "2", "Near", ONE_HELD]);
    });
    step(client, "and nothing when every one is listed", |client| {
        at(client, &web, "goals/calm.md", WORK);
        in_order(client, &[WORK, "1", "Flat"]);
        never_says(client, "Flat", &["under the work above"]);
    });
}

const BAND_AND_SHEET: &str = "((says) => {
    const all = [...document.querySelectorAll('main *')].filter((at) => at.checkVisibility());
    let at = all.findLast((at) => at.textContent.trim() === says);
    const grounds = [];
    for (; grounds.length < 2; at = at.parentElement)
        if (getComputedStyle(at).backgroundColor !== 'rgba(0, 0, 0, 0)') grounds.push(at.getBoundingClientRect());
    const [band, sheet] = grounds;
    return [band.top - sheet.top, sheet.bottom - band.bottom].map(Math.round);
})";

#[test]
fn ac180d_a_sheet_with_nothing_but_its_band_ends_where_the_band_does() {
    let s = store();
    s.write("projects/bare.md", &project("Bare", &[]));
    s.write("projects/empty.md", &(project("Empty", &[("next", "Call the bank")]) + "\n## Why this exists\n"));
    s.write("resources/weekly.md", &series_page("Harbour weekly", &[], ""));
    s.write("resources/weekly/2026-12-20-weekly.md", &meeting_with("weekly", "2026-12-20", "planned", &[], &[]));
    s.write("projects/full.md", &(project("Full", &[("next", "Call the port")]) + "\nIts text.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day, with nothing to press on a page's milestones while what is private is hidden", |client| {
        the_day(client, &web);
        client.press_on(&the_page(), "Control+Shift+H");
        client.offers("button", "Privacy, on");
    });
    step(client, "nothing but that it has no next step", |client| {
        at(client, &web, "projects/bare.md", "No next step is set");
        client
            .has(script(&format!("{BAND_AND_SHEET}('No next step is set')")).called("its border alone"), json!([1, 1]));
    });
    step(client, "nothing but its next step, over a section with nothing in it", |client| {
        at(client, &web, "projects/empty.md", "Call the bank");
        client.has(script(&format!("{BAND_AND_SHEET}('Call the bank')")).called("its border alone"), json!([1, 1]));
    });
    step(client, "nothing but the next one of a regular meeting", |client| {
        client.press_on(&the_page(), "Control+Shift+H");
        at(client, &web, "resources/weekly.md", "Next meeting, in 11 days");
        client.has(
            script(&format!("{BAND_AND_SHEET}('Next meeting, in 11 days')")).called("its border alone"),
            json!([1, 1]),
        );
    });
    step(client, "with a text the sheet goes on under the band", |client| {
        at(client, &web, "projects/full.md", "Its text.");
        client.waits_for(
            &format!("{BAND_AND_SHEET}('Call the port')"),
            "the sheet's border above, and its text below",
            |lies| lies[0] == 1 && lies[1].as_i64() > Some(48),
        );
    });
}
