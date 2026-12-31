use std::fs;

use pinax_spec::changing::{LISTS_WHAT_IS_ASKED, SAID, UNDO, answers, commits, done, state, stopped, tint};
use pinax_spec::inbox::ROUTE;
use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{Reading, field, script, texts, the_session};
use pinax_spec::walking::step;
use pinax_spec::work_changed::{
    CHANGE, COMES_NEXT, DUE, FINISH, KEEL, MAST, MINE, OAR, PLACE, ROTA, SAVING, SOON, STEP_DONE, TODAY,
    a_date_is_asked_for, is_clean, moved_two_weeks, promising, puts, settle, settled, starts, status, step_dialog,
    stepping, store_of, that_links, the_work, to, to_page, undone, unsaved, work,
};
use pinax_spec::{Asking, Client, Sandbox, dated, path_of_meeting, series_page};

#[test]
fn ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked() {
    let filler: String = (0..40).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let s = store_of(&[
        (ROUTE, stepping("Route planner", &[DUE])),
        (MAST, that_links(work("The mast", &[]), &["route"])),
        (OAR, work("The oar", &[DUE])),
    ]);
    let key = s.export_key_at(&s.store(), "store").display().to_string();
    let new = "projects/new.md";
    s.write(new, &(that_links(work("The keel", &[]), &["mast"]) + "\n" + &filler));
    s.stage(OAR, &(s.read(OAR) + "\nAbout to be saved.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let never = "“The keel” was never saved";

    step(client, "a page another session staged is not changed", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, OAR, "The oar");
        let before = state(&s);
        moved_two_weeks(client);
        stopped(client, &["“The oar” is staged", SOON]);
        is_clean(client, "a red line", SHAPES[0]);
        assert_eq!(state(&s), before);
    });
    step(client, "nor one nobody ever saved, said where a narrow window shows it below the page's end", |client| {
        let before = state(&s);
        to(client, "/lists/projects", "Projects");
        to_page(client, new, "The keel");
        client.choose("button", "Put in focus");
        stopped(client, &[never, "pinax commit projects/new.md"]);
        assert_eq!(state(&s), before);
        client.resize(760, 900);
        client.until("innerWidth === 760");
    });
    step(client, "another page is, beside them", |client| {
        client.resize(1440, 900);
        to_page(client, MAST, "The mast");
        client.choose("button", "Put in focus");
        done(client, "“The mast” is now in focus");
        s.git(&["add", new]).ok();
        s.commit_past_hooks("projects: 2 files");
    });
    step(client, "a date is moved from the one the screen showed, or not at all", |client| {
        to_page(client, ROUTE, "Route planner");
        client.hold_answers(CHANGE);
        moved_two_weeks(client);
        puts(&s, ROUTE, "due: 2026-01-15", "due: 2026-01-22");
        let before = state(&s);
        client.offers("button", "Due 22 January");
        client.let_answers_come();
        client.until(&format!("/22 January/.test({SAID})"));
        stopped(client, &["22 January"]);
        assert_eq!(state(&s), before);
    });
    step(client, "a status, a focus and a step too", |client| {
        let asks: [(&str, &str, &str, &str); 3] = [
            ("the status", "status: active", "status: done", "“Route planner” is done now"),
            ("the focus", "\nowner: me", "\nattention: focus\nowner: me", "“Route planner” is in focus now"),
            ("the last step", "next: Ask the harbour", "next: Ask Bo instead", "Ask Bo instead"),
        ];
        for (what, was, now, says) in asks {
            let kept = s.read(ROUTE);
            client.offers("button", "Put in focus");
            client.hold_answers(CHANGE);
            match what {
                "the status" => status(client, "Active", "Blocked"),
                "the focus" => client.choose("button", "Put in focus"),
                _ => {
                    step_dialog(client, STEP_DONE);
                    client.choose("button", FINISH);
                }
            }
            puts(&s, ROUTE, was, now);
            let before = state(&s);
            client.let_answers_come();
            client.until(&format!("{SAID}.includes({says:?})"));
            stopped(client, &[says]);
            assert_eq!(state(&s), before, "{what}");
            s.write(ROUTE, &kept);
        }
    });
    step(client, "an undo of what changed since is refused, and is offered no more", |client| {
        client.offers("button", "Due 22 January");
        client.choose("button", "Put in focus");
        answers(client, "“Route planner” is now in focus");
        puts(&s, ROUTE, "attention: focus", "attention: tracking");
        client.offers("button", "Put in focus");
        let before = state(&s);
        client.choose("button", UNDO);
        stopped(client, &["changed since"]);
        assert_eq!(state(&s), before);
    });
    step(client, "one that must wait can be asked again", |client| {
        status(client, "Active", "Blocked");
        answers(client, "“Route planner” is now blocked");
        s.stage(ROUTE, &(s.read(ROUTE) + "\nAbout to be saved.\n"));
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes({SOON:?})"));
        client.has(tint(SOON), "red");
        s.pinax(&["commit", "--checked", ROUTE]).ok();
        undone(client);
        assert!(s.read(ROUTE).contains("\nstatus: active\n") && s.read(ROUTE).contains("About to be saved."));
    });
    step(client, "after a lock took a dialog away, a change on its way says so again", |client| {
        client.choose("button", "Due 22 January");
        a_date_is_asked_for(client);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your brain is locked");
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("Put in focus");
        client.hold_answers(CHANGE);
        client.choose("button", "Put in focus");
        answers(client, SAVING);
        client.let_answers_come();
        answers(client, "is now in focus");
    });
    step(client, "a store locked meanwhile takes no change, names nothing and says how to unlock it", |client| {
        client.hold_answers(CHANGE);
        status(client, "Active", "Blocked");
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your brain is locked");
        let before = state(&s);
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('pinax encrypt --unlock')"));
        stopped(client, &["store is locked"]);
        assert_eq!(state(&s), before);
        #[expect(
            clippy::disallowed_methods,
            reason = "the store is shut and the answer said: a name would stand beside it"
        )]
        let text = client.text();
        assert!(!text.contains("Route"), "{text}");
    });
}

#[test]
fn ac143g_a_change_on_its_way_says_so_after_300_ms_no_sooner_and_a_second_click_makes_none() {
    let s = the_work();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let before = commits(&s);

    step(client, "the page, its clock stopped", |client| {
        starts(client, &web, SHAPES[0]);
        client.time_stands_still("2026-01-05T09:00:00");
        client.goto(&format!("{}/{ROUTE}", web.origin()));
        client.offers("button", "Put in focus");
    });
    step(client, "nothing is said for 299 ms, and then that it is saving", |client| {
        client.hold_answers(CHANGE);
        client.choose("button", "Put in focus");
        client.time_passes(299);
        #[expect(clippy::disallowed_methods, reason = "the clock stands at 299 ms, before anything may be said")]
        let text = client.text();
        assert!(!text.contains(SAVING), "{text}");
        client.time_passes(2);
        answers(client, SAVING);
    });
    step(client, "a second click meanwhile makes no change", |client| {
        let again = "[...document.querySelectorAll('main header button')]
            .filter((at) => ['Put in focus', 'In focus'].includes(at.textContent.trim())).map((at) => at.click()).length";
        client.has(script(again).called("a second click was made"), 1);
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('is now in focus')"));
        client.gone(SAVING);
        let asked = client.traffic().iter().filter(|heard| heard.url.ends_with(CHANGE)).count();
        assert_eq!(asked, 1, "the second click asked for nothing");
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes('Undone')"));
        assert_eq!(commits(&s), before + 2, "one change and its undo");
        assert!(!s.read(ROUTE).contains("attention"));
    });
}

#[test]
fn ac143e_ctrl_z_belongs_to_the_session_that_has_the_keys() {
    let s = store_of(&[(ROUTE, work("Route planner", &[DUE]))]).with_hc();
    let store = s.store().display().to_string();
    s.write_local(&format!(
        "[stores.\"{store}\".hooks]\nwarm = \"off\"\n[stores.\"{store}\".web]\nagent = \"marking-agent\"\n"
    ));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let before = commits(&s);

    step(client, "a session beside the page", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, ROUTE, "Route planner");
        client.choose("button", "Start a session");
        client.shows("marks asked");
    });
    step(client, "the line of a change covers no row of the session's", |client| {
        client.choose("button", "Put in focus");
        answers(client, "“Route planner” is now in focus");
        let apart = format!(
            "{PLACE}('is now in focus').right <= document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect().left"
        );
        client.has(&apart, true);
    });
    step(client, "with the keys its own, Ctrl and Z is the session's, and undoes nothing", |client| {
        client.focuses(&the_session());
        client.press_on(&the_session(), "Control+z");
        client.type_on(&the_session(), "|");
        client.shows("^Z|");
        undone(client);
        assert_eq!(commits(&s), before + 2);
    });
}

struct Watched {
    app: Asking,
    news: usize,
}

impl Watched {
    #[track_caller]
    fn has_heard_all(&mut self, client: &mut Client) {
        let at = &self.app.get("/api/changes")["at"];
        client.until(&format!("asked.includes('/api/changes?since={at}')"));
    }

    #[track_caller]
    fn is_told_news(&mut self, s: &Sandbox, client: &mut Client) {
        self.news += 1;
        let (news, beside) = (format!("resources/news-{}.md", self.news), s.root().join("news.md"));
        fs::write(&beside, unsaved("resource", &format!("News {}", self.news), "active", &[])).expect("a file");
        fs::rename(&beside, s.store().join(&news)).expect("a page, whole at once");
        self.app.is_told_of(&news);
        self.has_heard_all(client);
    }

    #[track_caller]
    fn asks_once(&mut self, s: &Sandbox, client: &mut Client, words: &str, change: impl FnOnce(&mut Client)) {
        client.does("void (asked.length = 0)");
        change(client);
        answers(client, words);
        self.has_heard_all(client);
        client.has(screens_asked(&format!("{words}: the screen and the side bar, once for the change")), [1, 1]);
        self.is_told_news(s, client);
        client.has(screens_asked(&format!("{words}: once more when the store changes again")), [2, 2]);
    }
}

fn screens_asked(why: &str) -> Reading<[usize; 2]> {
    let counted = |asked: Vec<String>| {
        let of = |paths: &[&str]| asked.iter().filter(|at| paths.iter().any(|path| at.starts_with(path))).count();
        [of(&["/api/page", "/api/day", "/api/list"]), of(&["/api/side"])]
    };
    texts("asked").map(counted).called(why)
}

#[test]
fn ac161a_after_a_change_its_window_asks_once_for_the_page_and_once_for_the_side_bar() {
    let meeting = path_of_meeting("n-abc123", "2026-01-12");
    let with = "parent: \"[[n-abc123]]\"\n";
    let planned =
        dated("Pat and me — 2026-01-12", "planned", "2026-01-12", &["event"], with) + "\n## Topics\n\n## Decisions\n";
    let s = promising(&[
        (ROUTE, stepping("Route planner", &[DUE])),
        ("resources/n-abc123.md", series_page("Pat and me", &["pat-doe"], "")),
        (&meeting, planned),
    ]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let client = &mut s.client();
    let undo = |client: &mut Client| client.choose("button", UNDO);
    starts(client, &web, SHAPES[0]);
    client.shows(ROTA);
    client.does(LISTS_WHAT_IS_ASKED);
    let mut on = Watched { app: web.asked_beside(&s, client), news: 0 };

    step(client, "of a task", |client| {
        on.is_told_news(&s, client);
        on.asks_once(&s, client, &format!("Sent: {ROTA}"), |client| settle(client, "Sent", ROTA));
        on.asks_once(&s, client, "Undone", undo);
    });
    step(client, "of a page's status", |client| {
        client.follow("Route planner");
        client.offers("button", STEP_DONE);
        on.is_told_news(&s, client);
        on.asks_once(&s, client, "is now blocked", |client| status(client, "Active", "Blocked"));
        on.asks_once(&s, client, "Undone", undo);
    });
    step(client, "of a page's step", |client| {
        on.asks_once(&s, client, "Step done, the next one is set", |client| {
            client.choose("button", STEP_DONE);
            client.fill(COMES_NEXT, "Rest");
            client.press_on(&field(COMES_NEXT), "Enter");
        });
    });
    step(client, "of a meeting's topics", |client| {
        client.goto(&format!("{}/{meeting}", web.origin()));
        client.until("document.querySelector('h1') !== null");
        client.does(LISTS_WHAT_IS_ASKED);
        on.is_told_news(&s, client);
        on.asks_once(&s, client, "Topic added for 12 January", |client| {
            client.fill("Add a topic", "The rota");
            client.press_on(&field("Add a topic"), "Enter");
        });
        on.asks_once(&s, client, "Undone", undo);
    });
    step(client, "of the Inbox", |client| {
        to(client, "/lists/inbox", "Inbox");
        on.is_told_news(&s, client);
        on.asks_once(&s, client, "Captured", |client| {
            client.choose("button", "Capture");
            client.fill("What is it?", "Mend the sail");
            client.press_on(&field("What is it?"), "Control+Enter");
        });
    });
}

const IS_MARKED: &str = "(words) => [...document.querySelectorAll('mark')].some((at) => at.checkVisibility() && at.textContent.includes(words))";

#[track_caller]
fn is_marked(client: &mut Client, words: &str) {
    client.shows(words);
    client.until(&format!("({IS_MARKED})({words:?})"));
}

#[test]
fn ac145b_ac161b_what_another_writes_while_the_app_saves_is_marked_in_every_window_and_a_task_follows_in_each() {
    let harbour = "projects/harbour.md";
    let s = promising(&[
        (ROUTE, work("Route planner", &[DUE])),
        (harbour, work("The harbour", &[])),
        (MAST, work("The mast", &[])),
    ]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let s = s.with_git_that_lets_others_write();
    let web = s.serve(&[]);
    let (client, other) = (&mut s.client(), &mut s.client());
    let agents = |from: &str, to: &str| format!("sed -i 's/{from} agents/{to} agents/' {ROUTE}");

    step(client, "a page open in two windows", |client| {
        starts(client, &web, SHAPES[0]);
        client.follow("Route planner");
        client.shows("Drawn by hand.");
        other.open_let_in_as(client, &format!("{}/{ROUTE}", web.origin()));
        other.shows("Drawn by hand.");
    });
    step(client, "while a change is committed", |client| {
        s.others_write_during_the_next_commit(&format!(
            "sed -i 's/Drawn by hand/Drawn by an agent/' {ROUTE}; sed -i 's/The harbour/The old harbour/' {harbour}"
        ));
        status(client, "Active", "Blocked");
        answers(client, "“Route planner” is now blocked");
        for client in [client, &mut *other] {
            is_marked(client, "an agent");
            client.shows(harbour);
            client.shows("What it said before");
            client.shows("Blocked");
        }
    });
    step(client, "while its page is asked for again", |client| {
        client.hold_answers("/api/page*");
        client.does(LISTS_WHAT_IS_ASKED);
        status(client, "Blocked", "Active");
        client.until("asked.some((at) => at.startsWith('/api/page'))");
        puts(&s, ROUTE, "Drawn by an agent", "Drawn by two agents");
        s.write(MAST, &work("The old mast", &[]));
        client.let_answers_come();
        for client in [client, &mut *other] {
            is_marked(client, "two agents");
            client.shows(MAST);
        }
    });
    step(client, "while an undo is committed", |client| {
        s.others_write_during_the_next_commit(&agents("two", "three"));
        undone(client);
        is_marked(client, "three agents");
        is_marked(other, "three agents");
    });
    step(client, "while a capture is", |client| {
        s.others_write_during_the_next_commit(&agents("three", "four"));
        client.choose("button", "Capture");
        client.fill("What is it?", "Mend the sail");
        client.press_on(&field("What is it?"), "Control+Enter");
        answers(client, "Captured");
        is_marked(client, "four agents");
        is_marked(other, "four agents");
    });
    step(client, "while a task is", |client| {
        client.follow("Pinax");
        client.shows(ROTA);
        s.others_write_during_the_next_commit(&agents("four", "five"));
        settled(client, "Sent", ROTA);
        client.shows(ROUTE);
        is_marked(other, "five agents");
    });
    step(client, "another window has the task gone with its next load, and back once it is undone", |client| {
        other.follow("Pinax");
        other.shows(TODAY);
        #[expect(clippy::disallowed_methods, reason = "the day is there, and comes with every task it has")]
        let text = other.text();
        assert!(!text.contains(ROTA), "{text}");
        undone(client);
        client.offers("button", &format!("Sent: {ROTA}"));
        s.write(KEEL, &work("The keel", &[("due", "2026-01-08")]));
        other.shows("The keel");
        other.shows(ROTA);
    });
}
