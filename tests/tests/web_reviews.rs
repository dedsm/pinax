use pinax_spec::reading::{SHAPES, above, at, bar, blocks, headings, in_order, long_lines, reads_well, under};
use pinax_spec::reviews_shown::{
    ASSESSMENT, BEGUN, BLANK, EVIDENCE, JUDGED, KEPT, LAST, LATE, NEXT, NOW, ONE, OUTCOME, PAST_WORK, PAT, SAVED,
    TALKS, TO_WRITE, WORK, YOU_SAVED, gathered, list, many, of_mine, of_pat, owed, person, reviewed, saved, store,
    tells_none, text,
};
use pinax_spec::waiting::{self, Reading, items, leaves, page_text, script};
use pinax_spec::walking::step;
use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Sandbox, review_page};
use serde_json::{Value, json};

const OTHERS: &str = "Other reviews";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const START: &str = "Start a session";

fn said(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.iter().map(|leaves| leaves.join(" ")).collect())
}

fn how_many<T: 'static>(of: Reading<Vec<T>>) -> Reading<usize> {
    of.map(|found| found.len())
}

fn first<T: 'static>(count: usize, of: Reading<Vec<T>>) -> Reading<Vec<T>> {
    of.map(move |found| found.into_iter().take(count).collect())
}

fn how_many_and_first(of: Reading<Vec<String>>) -> Reading<(usize, Option<String>)> {
    of.map(|found| (found.len(), found.first().cloned()))
}

fn how_many_and_last(of: Reading<Vec<String>>) -> Reading<(usize, Option<String>)> {
    of.map(|found| (found.len(), found.last().cloned()))
}

const ENTRIES: &str = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].map((at) =>
    [at.pathname, at.innerText.split(/\\s+/).filter(Boolean).join(' '), at.getAttribute('aria-current') === 'page'])";

fn entries() -> Reading<Vec<Value>> {
    script(ENTRIES).map(|entries| list(&entries).clone())
}

fn marked() -> Reading<Vec<Value>> {
    entries()
        .map(|entries| entries.into_iter().filter(|entry| entry[2] == true).map(|entry| entry[1].clone()).collect())
}

const NARROW: &str = "input[placeholder=\"Narrow down\"]";

#[track_caller]
fn narrow(client: &mut Client, words: &str) {
    let narrow = format!("[...document.querySelectorAll({NARROW:?})].find((at) => at.checkVisibility())");
    client.until(&format!("{narrow} !== undefined"));
    client.does(&format!("{narrow}.select()"));
    client.press_on(&waiting::at(NARROW), "Delete");
    client.type_on(&waiting::at(NARROW), words);
}

#[track_caller]
fn count(client: &mut Client, count: usize) {
    client.until(&format!("({ENTRIES}).some(([, entry]) => entry === 'Reviews {count}')"));
}

const PATH: &str = "location.pathname";

fn opens(row: &str) -> Reading<Value> {
    script(&format!(
        "[...document.querySelectorAll('main li')].filter((at) => at.checkVisibility() && at.textContent.includes({row:?}))
            .map((at) => at.querySelector('a')?.pathname ?? null)"
    ))
}

#[track_caller]
fn nothing_told(client: &mut Client, untold: &[&str]) {
    for heard in client.traffic().into_iter().filter(|heard| !heard.url.contains("/assets/")) {
        for words in untold {
            assert!(!heard.body.contains(words), "{words:?} is told by {}: {}", heard.url, heard.body);
        }
    }
}

const EVERYTHING_KEPT: &str = "(async () => JSON.stringify([
    {...localStorage}, {...sessionStorage}, document.cookie, history.state, document.title, location.href,
    await indexedDB.databases(), await caches.keys(),
]))()";

#[track_caller]
fn keeps_nothing_but_its_id(client: &mut Client, id: &str, untold: &[&str]) {
    client.has("document.title", id);
    #[expect(
        clippy::disallowed_methods,
        reason = "the page is shown under its neutral name, and nothing was ever kept"
    )]
    let (kept, history) = (client.eval(EVERYTHING_KEPT).to_string(), client.history());
    tells_none(&kept, untold);
    tells_none(&json!(history).to_string(), &["Pat Doe"]);
}

const TITLES: &str =
    "[...document.querySelectorAll('h1')].filter((at) => at.checkVisibility()).map((at) => at.textContent)";

#[track_caller]
fn shows_none(client: &mut Client, sign: &str, untold: &[&str]) {
    client.shows(sign);
    #[expect(clippy::disallowed_methods, reason = "what comes with the words that must not is shown")]
    let text = client.text();
    tells_none(&text, untold);
}

#[track_caller]
fn never_marks(client: &mut Client, marks: &[&str]) {
    #[expect(clippy::disallowed_methods, reason = "the change is shown, and a mark would have come with it")]
    let leaves = client.leaves();
    assert!(!leaves.iter().any(|leaf| marks.contains(&leaf.as_str())), "none of {marks:?} is marked: {leaves:?}");
}

#[track_caller]
fn left_and_come_back(client: &mut Client, shows: &str) {
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    client.back();
    client.shows(shows);
    client.waits_for(leaves(), "with nothing marked, once seen", |leaves| {
        !leaves.is_empty() && !leaves.iter().any(|leaf| [CHANGED, ADDED, REMOVED].contains(&leaf.as_str()))
    });
}

const NEVER_RELOADED: &str = "globalThis.neverReloaded === true";

#[test]
fn ac140a_the_side_bar_has_reviews_and_its_list_narrows_keeps_its_place_and_shows_a_change_with_no_reload() {
    let s = many();
    for n in 0..22 {
        let due = format!("2025-{:02}-{:02}", 1 + n / 2, 5 + n % 2 * 9);
        s.write(&format!("resources/old-{n:02}.md"), &review_page(&due, "done", None, "2025-01-01", ""));
    }
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day says the time a review covers", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        client.shows("Covers 1 November to 5 December");
        client.does("globalThis.neverReloaded = true");
        count(client, 4);
    });
    step(client, "the side bar leads to the reviews, those coming, then those past", |client| {
        client.follow("Reviews 4");
        client.shows("Coming");
        client.has(PATH, "/lists/reviews");
        let last = [
            json!(["/lists/meetings", "Meetings 0", false]),
            json!(["/lists/reviews", "Reviews 4", true]),
            json!(["/lists/other", "Other pages 0", false]),
        ];
        client.has(entries().map(|entries| entries.into_iter().rev().take(3).rev().collect::<Vec<_>>()), last);
        client.has(headings(), ["Coming", "Past"]);
        client.lists(
            "Coming",
            &[
                &["Review of Sam Roe", "Covers 1 November to 5 December", "4 days late"],
                &["Your review", "No page yet", "Due in 6 days"],
                &["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"],
                &["Review of Ada Lind", "No page yet", "Due 23 December"],
            ],
        );
        client.has(opens("Review of Ada Lind"), json!(["/resources/ada-lind.md"]));
        client.has(
            opens("Your review").map(|own| [own[0].clone(), own[1].clone()]),
            [Value::Null, json!("/resources/my-spring.md")],
        );
        client.has("document.title", "Reviews");
        nothing_told(client, &["Pat judged", "ecretly", "captain", "a mate", "shipped"]);
        client.shows("Show 5 more");
        client.has(how_many(items("Past")), 20);
    });
    step(client, "narrowed, it has those of the words typed", |client| {
        narrow(client, "doe pát");
        client.lists("Coming", &[&["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"]]);
        client.lists(
            "Past",
            &[
                &["Review of Pat Doe", "Covers 21 January 2026 to 20 July", "20 July"],
                &["Review of Pat Doe", "Covers 1 July 2025 to 20 January 2026", "20 January 2026"],
            ],
        );
    });
    step(client, "a review marks its list, and back finds what was typed", |client| {
        client.click("20 July");
        client.shows("Made a captain.");
        client.has(PATH, format!("/{LAST}").as_str());
        client.has(marked(), ["Reviews 4"]);
        client.back();
        client.shows("Coming");
        client.has(how_many(items("Past")).called("what was typed is still there"), 2);
        narrow(client, "");
        client.shows("Your review");
    });
    step(client, "a review finished meanwhile goes to those past", |client| {
        s.write(NEXT, &of_pat("2026-12-22", "done", "\n## Outcome\n\nWell done.\n"));
        client.lists(
            "Coming",
            &[
                &["Review of Sam Roe", "Covers 1 November to 5 December", "4 days late"],
                &["Your review", "No page yet", "Due in 6 days"],
                &["Review of Ada Lind", "No page yet", "Due 23 December"],
            ],
        );
        client.has(first(1, items("Past")), [["Review of Pat Doe", "Covers 21 July to 22 December", "22 December"]]);
        count(client, 3);
    });
    step(client, "one written meanwhile takes the place of the one to write, and nothing is marked", |client| {
        s.write("resources/n-abc205.md", &review_page("2026-12-23", "planned", Some("ada-lind"), "2026-12-01", ""));
        client.shows("Covers 1 December to 23 December");
        count(client, 3);
        never_marks(client, &["Changed", "Just added", "Removed", "New", "What it said before", "Changed just now"]);
        client.has_by_then(
            "Covers 1 December to 23 December",
            script("document.querySelectorAll('main mark').length").called("nor highlighted"),
            0,
        );
    });
    step(client, "a review with no other has nothing beside it", |client| {
        client.click("Review of Sam Roe");
        client.shows("Secretly judged.");
        client.has(PATH, "/resources/n-abc204.md");
        client.has(marked(), ["Reviews 3"]);
        client.waits_for(page_text(), &format!("the review of Sam, without {OTHERS:?}"), |text| {
            text.contains("Secretly judged.") && !text.contains(OTHERS)
        });
        client.has(NEVER_RELOADED, true);
    });
}

#[test]
fn ac140b_ac140c_ac140d_ac140e_ac140h_a_review_is_read_written_and_finished_with_no_reload_and_only_news_is_marked() {
    let s = gathered().with_hc();
    let body = |assessment: &str| {
        format!(
            "\nBefore it all.\n\n## Salary\n\nIn March.\n\n## Evidence\n\nBy hand: *three* thanks.\n\n## Outcome\n\n\
             ## Assessment\n\n{assessment}\n\n## What is judged\n\nThe [[crew|crew's]] ladder.\n\n## Doubts\n\nNone.\n"
        )
    };
    s.write(NEXT, &of_pat("2026-12-22", "planned", &body("<!-- Your own text, written before the review. -->")));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let promises = ["Pat owes you", "You owe Pat"];
    let begun = [JUDGED, ASSESSMENT, EVIDENCE, OUTCOME, "Salary", "Doubts"];

    step(
        client,
        "an open review says when it is due and what is missing, then its parts, the evidence in groups",
        |client| {
            client.open_as(web.address(), "light", (1440, 900));
            client.shows("Wednesday 9 December");
            at(client, &web, NEXT, "Before it all.");
            client.shows(YOU_SAVED);
            client.does("globalThis.neverReloaded = true");
            client.has(TITLES, json!(["Review of Pat Doe"]));
            client.has(above(), json!([["The crew", "/areas/crew.md"], ["Pat Doe", "/resources/pat-doe.md"]]));
            client.has(bar(), [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME, "Salary", "Doubts"]);
            in_order(
                client,
                &[
                    "Review of Pat Doe",
                    "Open",
                    "Covers 21 July to 22 December",
                    "Due 22 December, in 13 days",
                    TO_WRITE,
                    "Before it all.",
                    JUDGED,
                ],
            );
            in_order(
                client,
                &[
                    TO_WRITE,
                    EVIDENCE,
                    YOU_SAVED,
                    "10",
                    TALKS,
                    "16",
                    KEPT,
                    "8",
                    promises[0],
                    "2",
                    promises[1],
                    "2",
                    "By hand:",
                    "three",
                    "thanks.",
                    ASSESSMENT,
                    "Not written yet.",
                    OUTCOME,
                    "It comes after the talk.",
                ],
            );
            client.has(under(JUDGED), ["The", "crew's", "ladder."]);
            client.shows(START);
        },
    );
    step(client, "each group shows its first rows, and the rest when asked", |client| {
        client.has(how_many(said(YOU_SAVED)), 8);
        client.has(
            first(3, said(YOU_SAVED)),
            [
                "sat with Sam until it held From Sam Roe 5 December",
                "shipped the memo The route 2 December",
                "line 8 8 November",
            ],
        );
        client.has(how_many(items(TALKS)), 15);
        client.has(first(1, items(TALKS)), [["26 October"]]);
        client.has(first(2, said(KEPT)), ["Promise 8 18 September", "Promise 7 17 September"]);
        client.has(how_many(items(KEPT)), 5);
        client.has(said(promises[0]), ["The keys back 1 day", "Two names 5 days"]);
        client.has(said(promises[1]), ["Ask for a room 2 days", "Read the chart 8 days"]);
        for (more, name, count, last) in [
            ("Show 1 more", TALKS, 16, "11 October"),
            ("Show 2 more", YOU_SAVED, 10, "line 1 1 November"),
            ("Show 3 more", KEPT, 8, "Promise 1 11 September"),
        ] {
            client.click(more);
            client.gone(more);
            client.has(how_many_and_last(said(name)), (count, Some(last.to_owned())));
        }
    });
    step(client, "a 1:1 and a page a row names are followed, and nothing there tells of the review", |client| {
        client.follow("26 October");
        client.shows("What was said");
        client.has(PATH, format!("/resources/{ONE}/2026-10-26-{ONE}.md").as_str());
        client.back();
        client.shows(YOU_SAVED);
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
        client.offers("heading", "The route");
        client.click("Find a page");
        shows_none(
            client,
            "Worked on lately",
            &["Pat judged", "Leads well", "shipped the memo", "captain", "n-abc20", "n-abc21"],
        );
        client.press_on(&waiting::at("[role=dialog]"), "Escape");
        client.until("document.querySelector('[role=dialog]') === null");
        client.back();
        client.shows(YOU_SAVED);
    });
    step(client, "beside it are the others of the same person", |client| {
        client.has(said(OTHERS), ["20 July Finished", "20 January 2026 Finished"]);
        client.follow("20 July");
        client.shows("Made a captain.");
        client.has(PATH, format!("/{LAST}").as_str());
        client.has(said(OTHERS), ["22 December To come", "20 January 2026 Finished"]);
        client.back();
        client.shows("Before it all.");
    });
    step(
        client,
        "the assessment once begun stands above the evidence, the bar follows, and both are marked",
        |client| {
            s.write(NEXT, &of_pat("2026-12-22", "planned", &body("Leads *well*.")));
            client.shows(BEGUN);
            client.has(bar(), begun);
            client.has(blocks(ADDED).called("the assessment"), ["Leads well ."]);
            client.has(how_many(blocks(CHANGED)).called("what the band says of it"), 1);
        },
    );
    step(client, "once seen nothing is marked, and the browser keeps nothing of it but its id", |client| {
        left_and_come_back(client, "Before it all.");
        client.has(under(ASSESSMENT), ["Leads", "well", "."]);
        client.has(headings(), [&begun[..], &[OTHERS]].concat());
        keeps_nothing_but_its_id(client, "n-abc203", &["Pat Doe", "judged", "Leads", "the memo", "Review of"]);
    });
    step(client, "a line of evidence saved meanwhile is marked, and one removed is told as such", |client| {
        let held = s.read(SAVED);
        let shipped = "- 2026-12-02 — shipped the memo — [[route]]";
        s.write(SAVED, &held.replace(shipped, "- 2026-12-09 — taught the crew — [[route]]"));
        client.shows("taught the crew");
        client.has(blocks(ADDED), ["taught the crew The route 9 December"]);
        client.has(how_many(blocks(REMOVED)).called("the line removed is told as such"), 1);
        in_order(client, &[YOU_SAVED, "10", TALKS]);
        left_and_come_back(client, "taught the crew");
    });
    step(client, "promises that cannot be read any more are not told as removed", |client| {
        s.unreadable_task();
        s.write("projects/hall.md", &project("The hall", &[]));
        let doc = s.pinax(&["perf", NEXT, "--json"]).ok().json();
        client.shows(&format!("Promises could not be read: {}", text(&doc["tasks"]["detail"])));
        client.waits_for(page_text(), "with promises told of once, none of them and none as removed", |text| {
            text.matches("Promises").count() == 1 && !text.contains(REMOVED) && !text.contains(promises[0])
        });
        client.has(how_many(items(YOU_SAVED)).called("the rest is there"), 10);
    });
    step(client, "nor as new once they can", |client| {
        s.readable_again();
        s.write("projects/hall.md", &project("The old hall", &[]));
        client.shows(promises[1]);
        never_marks(client, &[CHANGED, ADDED]);
    });
    step(client, "a promise made meanwhile appears", |client| {
        s.keeps_task("Bring the rope", &["they-wait", "pat-doe"], "2026-12-08");
        client.shows("Bring the rope");
        client.has(NEVER_RELOADED, true);
    });
    step(client, "finished meanwhile, another page names it by its id alone", |client| {
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
        client.offers("heading", "The route");
        s.pinax(&["perf", NEXT, "--write"]).ok();
        let done = s.read(NEXT).replace("status: planned", "status: done");
        s.write(NEXT, &done.replace("## Outcome\n", "## Outcome\n\nA captain at last.\n"));
        s.write("resources/n-abc208.md", &of_pat("2027-06-08", "planned", BLANK));
        client.shows("resources/n-abc203.md changed.");
        shows_none(client, "resources/n-abc208.md changed.", &["captain", "Pat judged"]);
    });
    step(
        client,
        "finished, its outcome is first, its evidence is as the page kept it, and no session starts",
        |client| {
            client.back();
            client.shows("A captain at last.");
            left_and_come_back(client, "A captain at last.");
            in_order(
                client,
                &[
                    "Review of Pat Doe",
                    "Finished",
                    "22 December. It no longer changes",
                    "Covers 21 July to 22 December",
                ],
            );
            let parts = [OUTCOME, ASSESSMENT, JUDGED, EVIDENCE, "Salary", "Doubts"];
            client.has(bar(), parts);
            client.has(headings(), [&parts[..], &[OTHERS]].concat());
            client.has(under(OUTCOME), ["A captain at last."]);
            client.has(said(promises[0]), ["The keys back Since 8 December", "Two names Since 4 December"]);
            in_order(client, &[EVIDENCE, YOU_SAVED, TALKS, KEPT, promises[0], promises[1], "By hand:", "Salary"]);
            let over = [START, "Due", "Open", "still to be", "generated"];
            client.waits_for(page_text(), &format!("finished, with none of {over:?}"), |text| {
                text.contains("It no longer changes") && !over.iter().any(|words| text.contains(words))
            });
            client.has(said(OTHERS), ["8 June To come", "20 July Finished", "20 January 2026 Finished"]);
            client.follow("8 June");
            client.shows(START);
        },
    );
}

#[test]
fn ac140b_ac140c_ac140e_ac140h_your_own_review_is_read_and_an_evidence_page_has_every_line_the_newest_first() {
    let s = store();
    let mut log = "# Log\n\n".to_owned();
    for n in 1..=7 {
        let started = format!("2026-11-{n:02}");
        let fields = [("parent", "[[crew]]"), ("started", &*started)];
        s.write(
            &format!("projects/work-{n}.md"),
            &page(&format!("Work {n}"), "project", "active", "2026-06-01", &fields),
        );
    }
    for n in 1..=8 {
        log += &format!("- 2026-10-{n:02} — [[work-1]]: step {n}\n");
    }
    s.write("log.md", &log);
    s.write("resources/my-year.md", &of_mine("2026-12-20"));
    let late: Vec<Value> = (1..=9)
        .map(|n| owed(n, &format!("Owed {n}"), &["they-wait", "pat-doe"], &format!("2026-11-{:02}", n + 10)))
        .collect();
    s.tasks(&json!(late));
    s.write("projects/route.md", &project("The route", &[]));
    let mut lines: Vec<String> = (1..=28).map(|n| format!("- 2026-11-{n:02} — line {n}.")).collect();
    lines.push("- 2025-03-01 — sat with **Sam** — [[route]] (from [[sam-roe]])".to_owned());
    lines.push("- a line nobody can read".to_owned());
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    s.write(SAVED, &(saved(&lines) + "\n## Kept apart\n\nMore of it.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "your own review, none of it written, with no other beside it", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        client.follow("Reviews 1");
        client.click("Your review");
        client.shows(EVIDENCE);
        client.has(TITLES, json!(["Your review"]));
        client.has(above(), json!([["The crew", "/areas/crew.md"]]));
        let parts = [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME];
        client.has(bar(), parts);
        client.has(headings().called("with no other review nothing stands beside it"), parts);
        in_order(
            client,
            &[
                "Your review",
                "Open",
                "Covers 1 August to 20 December",
                "Due 20 December, in 11 days",
                TO_WRITE,
                EVIDENCE,
                WORK,
                PAST_WORK,
                LATE,
                ASSESSMENT,
            ],
        );
        client.has(under(JUDGED), ["Not written yet."]);
        client.has(under(ASSESSMENT), ["Not written yet."]);
        client.has(under(OUTCOME), ["It comes after the talk."]);
        shows_none(client, "It comes after the talk.", &["<!--", "TODO", "Planned", "Performance review"]);
    });
    step(client, "each group of it is counted and shows five rows, then the rest", |client| {
        let groups = [
            (WORK, 7, "Work 7 Started 7 November", "Show 2 more", "Work 1 Started 1 November"),
            (PAST_WORK, 8, "step 8 Work 1 8 October", "Show 3 more", "step 1 Work 1 1 October"),
            (LATE, 9, "Owed 9 To Pat Doe 20 days", "Show 4 more", "Owed 1 To Pat Doe 28 days"),
        ];
        for (name, count, first, more, last) in groups {
            in_order(client, &[name, &count.to_string()]);
            client.has(how_many_and_first(said(name)), (5, Some(first.to_owned())));
            client.click(more);
            client.gone(more);
            client.has(how_many_and_last(said(name)), (count, Some(last.to_owned())));
        }
    });
    step(
        client,
        "an evidence page has every line and whom it is about, marks the reviews, and is kept by its id",
        |client| {
            at(client, &web, SAVED, "line 28.");
            client.until(&format!("({ENTRIES}).length > 0"));
            client.has(marked().called("evidence marks the list too"), ["Reviews 1"]);
            client.has(TITLES, json!([EVIDENCE]));
            client.has(above(), json!([["The crew", "/areas/crew.md"], ["Pat Doe", "/resources/pat-doe.md"]]));
            in_order(
                client,
                &[
                    EVIDENCE,
                    "About Pat Doe. The newest first",
                    "line 28.",
                    "line 1.",
                    "a line nobody can read",
                    "Kept apart",
                ],
            );
            let rows = || said("Everything saved").called("none is folded away");
            client.has(how_many_and_first(rows()), (29, Some("line 28. 28 November".to_owned())));
            client.has(
                how_many_and_last(rows()),
                (29, Some("sat with Sam The route From Sam Roe 1 March 2025".to_owned())),
            );
            keeps_nothing_but_its_id(client, "n-abc210", &["Pat Doe", "judged", "Review of", "line 28", "sat with"]);
        },
    );
    step(client, "a page a line names is followed", |client| {
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
    });
}

fn crowded(s: &Sandbox) {
    reviewed(s);
    let zeros = "0".repeat(400);
    s.write(PAT, &person(&format!("Pat 3{zeros}"), "parent: \"[[crew]]\"\n"));
    s.write("projects/route.md", &project(&format!("5{zeros}"), &[]));
    let line = format!("- 2026-12-02 — 1{zeros} — [[route]] (from [[pat-doe]])");
    s.write(SAVED, &saved(&[&line, "- 2026-12-01 — ran the drill"]));
    let body = format!("\n## What is judged\n\n2{zeros}\n\n## Assessment\n\nLeads well.\n\n## Outcome\n");
    s.write(NEXT, &of_pat("2026-12-22", "planned", &body));
    s.tasks(&json!([owed(1, &format!("4{zeros}"), &["they-wait", "pat-doe"], "2026-11-01")]));
}

#[track_caller]
fn no_line_is_too_long(client: &mut Client) {
    client.waits_for(long_lines(), "some, none past 80 characters", |lines| {
        !lines.is_empty() && lines.iter().all(|(_, characters)| *characters <= 80)
    });
}

#[track_caller]
fn read_in(shape: (&str, u32), stands: &str) {
    let s = store();
    crowded(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let beside = format!(
        "(() => {{
            const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
                .getBoundingClientRect();
            return box('{OTHERS}').top > box('{JUDGED}').bottom ? 'below' : 'beside';
        }})()"
    );

    step(client, "the list", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows("Wednesday 9 December");
        at(client, &web, "lists/reviews", "Past");
        reads_well(client, "the list", shape);
    });
    step(client, "an open review", |client| {
        at(client, &web, NEXT, "Leads well.");
        reads_well(client, "an open review", shape);
        no_line_is_too_long(client);
        client.has(&beside, stands);
    });
    step(client, "a finished one", |client| {
        at(client, &web, LAST, "captain");
        reads_well(client, "a finished review", shape);
        no_line_is_too_long(client);
    });
    step(client, "an evidence page", |client| {
        at(client, &web, SAVED, "ran the drill");
        reads_well(client, "an evidence page", shape);
        no_line_is_too_long(client);
    });
}

#[test]
fn ac140b_the_screens_of_reviews_read_in_light_wide() {
    read_in(SHAPES[0], "beside");
}

#[test]
fn ac140b_the_screens_of_reviews_read_in_dark_narrow() {
    read_in(SHAPES[1], "below");
}

#[test]
fn ac140h_a_locked_store_replaces_a_review_and_tells_nothing_of_it() {
    let s = Sandbox::new().at(NOW);
    let review = of_pat("2026-12-22", "planned", "\n## Assessment\n\nLeads well.\n");
    let key = s.clone_unlocked(&[
        (PAT, &person("Pat Doe", "")),
        (NEXT, &review),
        (SAVED, &saved(&["- 2026-12-02 — shipped the memo"])),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let locked_and_unlocked = |client: &mut Client, shows: &str| {
        client.shows(shows);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your brain is locked");
        #[expect(clippy::disallowed_methods, reason = "the store is said to be locked, and no word may outlast that")]
        let text = client.eval("document.body.textContent").to_string();
        tells_none(&text, &["Pat", "Leads", "memo", "22 December"]);
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows(shows);
    };

    step(client, "the list of reviews", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        client.follow("Reviews 1");
        locked_and_unlocked(client, "Review of Pat Doe");
    });
    step(client, "a review", |client| {
        client.click("Review of Pat Doe");
        locked_and_unlocked(client, "Leads well.");
    });
    step(client, "an evidence page", |client| {
        at(client, &web, SAVED, "shipped the memo");
        locked_and_unlocked(client, "shipped the memo");
    });
}
