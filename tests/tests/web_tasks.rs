use std::fs;

use pinax_spec::changing::{
    FOCUSED, LISTS_WHAT_IS_ASKED, UNDO, answers, done, is_written_in_red, main_buttons, stopped, tab_to, tint,
};
use pinax_spec::reading::{SHAPES, above, bar, breaks_no_rule, headings, in_order, under};
use pinax_spec::tasks_shown::{
    BERTH, CRANE, DOCK, DRILL, GATE, KEYS, LEASE, MINE, NOTES, PAT, ROPE, SERIES, TRAIN, all, at, id, open,
    some_of_each, stocked,
};
use pinax_spec::waiting::{Part, Reading, at as part, field, focus_where, items, text_of, the_box, the_date};
use pinax_spec::walking::{step, step_to_nothing};
use pinax_spec::{Client, Serving, meeting_with, path_of_meeting};
use serde_json::{Value, json};

const DAY: &str = "Wednesday 9 December";

const GIVE: &str = "Give it a date";

const PUT: &str = "Put it under a page";

const NEW: &str = "New task";

const SAYS: &str = "What is to be done?";

const NO_NOTES: &str = "Nothing is noted yet.";

#[track_caller]
fn starts(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
    client.shows(DAY);
}

#[track_caller]
fn is_at(client: &mut Client, path: &str, title: &str) {
    client.until(&format!("location.pathname === {path:?}"));
    client.offers("heading", title);
}

#[track_caller]
fn no_dialog(client: &mut Client) {
    client.until("document.querySelector('[role=dialog], [role=menu]') === null");
}

#[track_caller]
fn focus_is_on(client: &mut Client, says: &str) {
    client.until(&format!("{FOCUSED} === {says:?}"));
}

#[track_caller]
fn focus_is_in_the_row(client: &mut Client, row: &str) {
    client.until(&format!("document.activeElement.closest('main li')?.textContent.includes({row:?}) === true"));
}

#[track_caller]
fn goes_to(client: &mut Client, says: &str) {
    tab_to(client, &format!("{FOCUSED} === {says:?}"));
}

#[track_caller]
fn enters(client: &mut Client, says: &str) {
    client.press_on(&focus_where(&format!("{FOCUSED} === {says:?}")), "Enter");
}

#[track_caller]
fn goes_to_and_enters(client: &mut Client, js: &str) {
    tab_to(client, js);
    client.press_on(&focus_where(js), "Enter");
}

fn the_words() -> Part {
    part("[role=dialog] input:not([type=date])")
}

fn item(list: &str, nth: usize) -> Reading<Vec<String>> {
    items(list).map(move |rows| rows.get(nth).cloned().unwrap_or_default()).called(format!("its item {nth}"))
}

#[track_caller]
fn opens_the_task(client: &mut Client, among: &str, n: u32) {
    client.until(&format!(
        "(() => {{
            const link = [...document.querySelectorAll({among:?})].find((at) => at.checkVisibility() && at.pathname === {:?});
            link?.click();
            return !!link;
        }})()",
        task_path(n)
    ));
}

const MAIN: &str = "[...document.querySelectorAll('main')].find((at) => at.checkVisibility())";

#[track_caller]
fn left(client: &mut Client, text: &str) {
    client.until(&format!("!{MAIN}.innerText.includes({text:?})"));
}

fn on_the_switch_to(side: &str) -> String {
    format!("document.activeElement.matches('[aria-label=\"Which tasks\"] button') && {FOCUSED}.startsWith({side:?})")
}

#[track_caller]
fn switches_to(client: &mut Client, side: &str) {
    goes_to_and_enters(client, &on_the_switch_to(side));
}

fn tick_of(row: &str) -> String {
    format!(
        "document.activeElement.matches('main li button') && document.activeElement.closest('li').textContent.includes({row:?})"
    )
}

const SWITCH: &str = "[...document.querySelectorAll('main [aria-label=\"Which tasks\"] button')].map((at) => {
    const [, words, count] = at.textContent.match(/^([a-z]+)(\\d+)/i);
    return [`${words} ${count}`, at.getAttribute('aria-current') === 'true' || at.getAttribute('aria-pressed') === 'true'];
})";

const LIST_PATH: &str = "/lists/tasks";

fn task_path(n: u32) -> String {
    format!("/tasks/{}", id(n))
}

fn many_finished() -> Value {
    let of_december = (0..22u32)
        .map(|n| open(50 + n, &format!("Chore {n}"), &[], "2026-11-20").finished(&format!("2026-12-08T08:{n:02}:00Z")));
    all(of_december.chain([open(80, "Older chore", &[], "2026-11-01").finished("2026-11-30T08:00:00Z")]))
}

const TO_SHOW_THE_REST: &str = "document.activeElement.textContent.startsWith('Show ')";

const ON_THE_TITLE: &str = "document.activeElement.matches('h1')";

const ON_THE_MENU_OF_PAGES: &str = "document.activeElement.matches('[role=dialog] button[aria-haspopup]')";

const IN_THE_LIST_OF_PAGES: &str =
    "document.activeElement.matches('input') && document.querySelector('[role=listbox]') !== null";

const OFFERED: &str = "[...document.querySelectorAll('[role=option]')].filter((at) => at.checkVisibility()).map((at) => at.innerText.split('\\n')[0].trim())";

const OPEN_WORK: [&str; 4] = ["A dock that lasts", "Berth data feed", "The bells", "The yard"];

#[track_caller]
fn picks_by_keyboard(client: &mut Client, offered: &[&str], words: &str, title: &str) {
    goes_to_and_enters(client, ON_THE_MENU_OF_PAGES);
    let filter = focus_where(IN_THE_LIST_OF_PAGES);
    client.has_the_focus(&filter);
    client.until(&format!("JSON.stringify(({OFFERED}).toSorted()) === JSON.stringify({offered:?})"));
    client.type_on(&filter, words);
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify([{title:?}])"));
    client.press_on(&filter, "Enter");
    client.until("document.querySelector('[role=listbox]') === null");
    client.until(&format!(
        "document.querySelector('[role=dialog] button[aria-haspopup]').textContent.includes({title:?})"
    ));
}

#[test]
fn ac184a_ac184b_ac184c_ac184o_the_list_is_narrowed_switched_and_worked_through_by_keyboard() {
    let s = stocked();
    s.resolved(&many_finished());
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "it opens from the side bar, all its groups on one screen", |client| {
        starts(client, &web, SHAPES[0]);
        client.follow("Tasks 15");
        is_at(client, LIST_PATH, "Tasks");
        in_order(
            client,
            &[
                "Tasks",
                NEW,
                "Late",
                "4",
                "With a date",
                "2",
                "You owe",
                "3",
                "You wait for",
                "1",
                "Everything else",
                "5",
            ],
        );
        client.has(SWITCH, json!([["Open 15", true], ["Finished 23", false]]));
        client.lists(
            "You owe",
            &[
                &[DRILL, "To Sam Roe, for Berth data feed", "Owed for 2 days"],
                &["Both ways", "To Pat Doe", "Owed for 1 day"],
                &["Thank them", "Owed for 1 day"],
            ],
        );
        client.has(item("Late", 0), [LEASE, "4 days late"]);
        client.has(item("Everything else", 1), [ROPE, "Open for 6 days"]);
        for (words, is_red) in [("4 days late", true), ("Owed for 7 days", true), ("Open for 6 days", false)] {
            client.has(is_written_in_red(words), is_red);
        }
        breaks_no_rule(client, "the open tasks", SHAPES[0]);
    });
    step(client, "words typed leave the rows that hold them, and the counts whole", |client| {
        client.fill("Narrow down", "the ro");
        left(client, LEASE);
        client.shows(ROPE);
        client.has(SWITCH, json!([["Open 15", true], ["Finished 23", false]]));
        client.fill("Narrow down", "nowhere");
        client.shows("No title here holds those words.");
        client.fill("Narrow down", "");
        client.shows(LEASE);
    });
    step(client, "the finished are by month, twenty at once, with no button", |client| {
        switches_to(client, "Finished");
        client.shows("December 2026");
        in_order(
            client,
            &[
                "December 2026",
                "22",
                "Chore 21",
                "8 December",
                "Chore 2",
                "Show 2 more",
                "November 2026",
                "Older chore",
            ],
        );
        client.has(&format!("{MAIN}.querySelectorAll('ul[aria-labelledby] button').length"), 0);
        breaks_no_rule(client, "the finished tasks", SHAPES[0]);
        goes_to_and_enters(client, TO_SHOW_THE_REST);
        client.shows("Chore 0");
        client.fill("Narrow down", "older");
        left(client, "Chore 21");
        client.shows("Older chore");
        client.fill("Narrow down", "");
    });
    step(client, "one finished by its tick leaves, and the focus goes to the next, then back", |client| {
        switches_to(client, "Open");
        client.shows(LEASE);
        goes_to_and_enters(client, &tick_of(LEASE));
        done(client, "Done: Renew the lease");
        focus_is_in_the_row(client, KEYS);
        client.until(&format!("{MAIN}.textContent.includes('Finished')"));
        client.has(SWITCH, json!([["Open 14", true], ["Finished 24", false]]));
        goes_to(client, UNDO);
        enters(client, UNDO);
        answers(client, "Undone");
        focus_is_in_the_row(client, LEASE);
    });
    step(client, "from the last of a group it goes to the one before, and from the only one to the title", |client| {
        goes_to_and_enters(client, &tick_of("Thank them"));
        done(client, "Sent: Thank them");
        focus_is_in_the_row(client, "Both ways");
        for (row, says) in [(TRAIN, "Done: Book the train"), ("Pay the pilot", "Sent: Pay the pilot")] {
            goes_to_and_enters(client, &tick_of(row));
            done(client, says);
        }
        client.gone("With a date");
        client.until(ON_THE_TITLE);
    });
    step(client, "a change made elsewhere shows", |client| {
        s.pinax(&["task", "done", &id(9)]).ok();
        left(client, CRANE);
        client.gone("You wait for");
    });
    step(client, "a row opens the task", |client| {
        goes_to_and_enters(
            client,
            "document.activeElement.matches('main li a') && document.activeElement.textContent.includes('Buy the rope')",
        );
        is_at(client, &task_path(11), ROPE);
        client.back();
        is_at(client, LIST_PATH, "Tasks");
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, LIST_PATH, "Tasks");
        client.shows("Everything else");
        breaks_no_rule(client, "the open tasks", SHAPES[1]);
        switches_to(client, "Finished");
        client.shows("December 2026");
        breaks_no_rule(client, "the finished tasks", SHAPES[1]);
        client.press_on(&focus_where(&on_the_switch_to("Finished")), "Shift+Tab");
        client.press_on(&focus_where(&on_the_switch_to("Open")), "Enter");
        client.shows("Everything else");
    });
    step(client, "with the tasks off it says why", |client| {
        s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
        client.reload();
        client.shows("tasks off: local.toml — set tasks.enabled = true in local.toml");
        #[expect(
            clippy::disallowed_methods,
            reason = "the list says why it has no task, and would have had them in its place"
        )]
        let text = client.text();
        assert!(!text.contains(NOTES), "{text}");
    });
}

#[test]
fn ac184c_a_task_opens_from_the_day_a_person_a_meeting_and_a_page_and_an_unknown_one_is_no_page() {
    let s = stocked();
    let today = path_of_meeting(SERIES, "2026-12-16");
    s.write(&today, &meeting_with(SERIES, "2026-12-16", "planned", &["The rota"], &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let opens = |client: &mut Client, from: &str, title: &str, n: u32| {
        at(client, &web, from, title);
        opens_the_task(client, "main a", n);
    };

    step(client, "from the day, its sheet and what is coming up", |client| {
        starts(client, &web, SHAPES[0]);
        opens(client, "/", DAY, 1);
        is_at(client, &task_path(1), LEASE);
        at(client, &web, "/", DAY);
        opens_the_task(client, "ul[aria-label=\"Coming up\"] a", 5);
        is_at(client, &task_path(5), TRAIN);
    });
    step(client, "from what is between a person and me, and the meeting it came from is a link", |client| {
        opens(client, &format!("/{PAT}"), "Pat Doe", 3);
        is_at(client, &task_path(3), NOTES);
        client.follow("Your 1:1 on 2 December");
        client.until(&format!("location.pathname === '/{}'", path_of_meeting(SERIES, "2026-12-02")));
    });
    step(client, "from a meeting", |client| {
        opens(client, &format!("/{today}"), "1:1 with Pat", 3);
        is_at(client, &task_path(3), NOTES);
    });
    step(client, "from a page's own", |client| {
        opens(client, &format!("/{BERTH}"), "Berth data feed", 7);
        is_at(client, &task_path(7), DRILL);
        client.follow("A dock that lasts");
        is_at(client, &format!("/{DOCK}"), "A dock that lasts");
    });
    step_to_nothing(client, "an id no task has is no page", |client| {
        at(client, &web, &task_path(99), "There is no page here");
    });
}

const BUTTONS: &str = "[...document.querySelectorAll('main header button')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())";

#[test]
fn ac184d_ac184e_ac184f_ac184o_a_task_is_read_dated_put_under_a_page_and_finished_on_its_screen() {
    let s = stocked();
    let mut rows = some_of_each();
    rows[2] =
        open(3, NOTES, &MINE, "2026-12-02").with("notes", "Two things:\n\n- the **rota**\n- the route, in [[berth]]\n");
    s.tasks(&all(rows));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a promise says whose it is, how long, and what else is between us", |client| {
        starts(client, &web, SHAPES[0]);
        at(client, &web, &task_path(3), NOTES);
        client.has(above(), json!([["Kestrel Legal", "/resources/kestrel.md"], ["Pat Doe", format!("/{PAT}")]]));
        client.shows("You owe it to");
        client.shows("Owed for 7 days, too long");
        client.has(under("Notes"), ["Two things:", "the", "rota", "the route, in", "Berth data feed"]);
        client.has(headings(), ["Notes", "Details", "Also between you and Pat"]);
        client.has(main_buttons(), ["Sent"]);
        breaks_no_rule(client, "a promise", SHAPES[0]);
        client.has(
            "document.querySelector('[aria-label=\"Lists\"] [aria-current=page]')?.textContent.includes('Tasks')",
            true,
        );
    });
    step(client, "one with nobody and nothing to say", |client| {
        at(client, &web, &task_path(11), ROPE);
        client.shows("Open for 6 days");
        client.shows(NO_NOTES);
        client.has(above(), json!([]));
        client.has(main_buttons(), ["Done"]);
        breaks_no_rule(client, "a task of nobody's", SHAPES[0]);
    });
    step(client, "it is given a date by keyboard, and the focus comes back", |client| {
        goes_to(client, GIVE);
        enters(client, GIVE);
        client.offers("dialog", GIVE);
        client.has_the_focus(&the_date());
        breaks_no_rule(client, "its date's box", SHAPES[0]);
        client.press_on(&the_date(), "Escape");
        no_dialog(client);
        enters(client, GIVE);
        client.shows("Wed 16 December");
        client.click("In a week");
        done(client, "Due on 16 December");
        focus_is_on(client, "Due 16 December");
    });
    step(client, "its date opens the same box, which moves it and takes it away", |client| {
        enters(client, "Due 16 December");
        client.offers("dialog", "Move the date");
        client.shows("Wed 23 December");
        client.click("A week later");
        done(client, "Moved to 23 December");
        enters(client, "Due 23 December");
        client.offers("dialog", "Move the date");
        client.fill("Another day", "");
        client.press_on(&field("Another day"), "Enter");
        done(client, "It has no date any more");
        focus_is_on(client, GIVE);
    });
    step(client, "and is put under a page, one of the open ones", |client| {
        goes_to(client, PUT);
        enters(client, PUT);
        client.offers("dialog", PUT);
        client.offers("button", "Under Pick a page");
        breaks_no_rule(client, "the box of its page", SHAPES[0]);
        client.press_on(&the_box(), "Escape");
        no_dialog(client);
        enters(client, PUT);
        picks_by_keyboard(client, &OPEN_WORK, "berth", "Berth data feed");
        goes_to(client, "Save");
        enters(client, "Save");
        done(client, "“Buy the rope” is now under “Berth data feed”");
        client.gone(PUT);
        focus_is_on(client, GIVE);
        client.until(&format!("[...document.querySelectorAll('main a')].some((at) => at.pathname === '/{BERTH}')"));
        assert_eq!(s.kept_task(&id(11))["page"]["path"], BERTH);
        client.choose("button", UNDO);
        answers(client, "Undone");
        client.offers("button", PUT);
    });
    step(client, "finished, it stays, says so and can be opened again alone", |client| {
        goes_to(client, "Done");
        enters(client, "Done");
        done(client, "Done: Buy the rope");
        is_at(client, &task_path(11), ROPE);
        client.shows("Done 9 December");
        client.has(BUTTONS, json!(["Open it again"]));
        client.stands_still();
        client.has(main_buttons(), Vec::<String>::new());
        client.until("document.activeElement !== document.body");
        breaks_no_rule(client, "a finished task", SHAPES[0]);
        client.choose("button", UNDO);
        answers(client, "Undone");
        client.shows("Open for 6 days");
        client.choose("button", "Done");
        client.shows("Done 9 December");
        goes_to(client, "Open it again");
        enters(client, "Open it again");
        done(client, "“Buy the rope” is open again");
        client.until("document.activeElement !== document.body");
        client.offers("button", "Done");
        assert!(s.task_is_open(&id(11)));
    });
    step(client, "it follows what is changed elsewhere", |client| {
        s.pinax(&[
            "task",
            "set",
            &id(11),
            "--text",
            "Buy the blue rope",
            "--note",
            "nine metres of it",
            "--due",
            "2026-12-24",
        ])
        .ok();
        client.offers("heading", "Buy the blue rope");
        client.shows("nine metres of it");
        client.gone(NO_NOTES);
        client.offers("button", "Due 24 December");
    });
    step(client, "what cannot be saved is said in red, and the screen stays as it was", |client| {
        s.git(&["config", "commit.gpgsign", "true"]).ok();
        s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
        client.choose("button", "Done");
        stopped(client, &["Your tasks could not be saved.", "/nonexistent/gpg"]);
        client.offers("button", "Done");
        s.git(&["config", "commit.gpgsign", "false"]).ok();
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, &task_path(3), NOTES);
        client.shows("Also between you and Pat");
        breaks_no_rule(client, "a promise", SHAPES[1]);
        client.choose("button", GIVE);
        client.offers("dialog", GIVE);
        breaks_no_rule(client, "its date's box", SHAPES[1]);
        at(client, &web, &task_path(11), "Buy the blue rope");
        client.choose("button", PUT);
        client.offers("dialog", PUT);
        breaks_no_rule(client, "the box of its page", SHAPES[1]);
    });
}

#[test]
fn ac184g_ac184o_a_new_task_is_asked_for_in_a_box_that_keeps_its_words_when_it_is_stopped() {
    let s = stocked();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let faded = "[...document.querySelectorAll('[role=dialog] button')].find((at) => at.textContent.trim() === 'Add').matches(':disabled, [aria-disabled=true]')";

    step(client, "its box opens from the list, and Add waits for the words", |client| {
        starts(client, &web, SHAPES[0]);
        at(client, &web, LIST_PATH, "Tasks");
        client.shows(LEASE);
        goes_to(client, NEW);
        enters(client, NEW);
        client.offers("dialog", "A new task");
        in_order(client, &["A new task", SAYS, "Under", "Nothing", "Due", "Cancel", "Add"]);
        client.has_the_focus(&the_words());
        client.has(faded, true);
        breaks_no_rule(client, "the box of a new task", SHAPES[0]);
        client.press_on(&the_words(), "Escape");
        no_dialog(client);
        focus_is_on(client, NEW);
    });
    step(client, "stopped, it says why and keeps the words", |client| {
        enters(client, NEW);
        client.type_on(&the_words(), "Mend the net");
        client.has(faded, false);
        s.git(&["config", "commit.gpgsign", "true"]).ok();
        s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
        client.press_on(&the_words(), "Enter");
        client.until("document.querySelector('[role=dialog]')?.textContent.includes('Your tasks could not be saved.')");
        client.has(tint("Your tasks could not be saved."), "red");
        client.has("document.querySelector('[role=dialog] input:not([type=date])').value", "Mend the net");
        s.git(&["config", "commit.gpgsign", "false"]).ok();
    });
    step(client, "added, its line opens it", |client| {
        picks_by_keyboard(
            client,
            &["A dock that lasts", "Berth data feed", "Nothing", "The bells", "The yard"],
            "yard",
            "The yard",
        );
        client.fill("Due", "2026-12-20");
        client.choose("button", "Add");
        no_dialog(client);
        done(client, "Task added: Mend the net");
        client.until(&format!("{MAIN}.textContent.includes('Mend the net')"));
        focus_is_on(client, NEW);
        client.follow("Task added: Mend the net");
        client.until("location.pathname.startsWith('/tasks/')");
        client.offers("heading", "Mend the net");
        client.shows("Due 20 December");
        client.shows("The yard");
    });
    step_to_nothing(client, "and its undo takes it away", |client| {
        client.choose("button", UNDO);
        answers(client, "Undone: “Mend the net” is taken away again");
        client.shows("There is no page here");
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, LIST_PATH, "Tasks");
        client.choose("button", NEW);
        client.offers("dialog", "A new task");
        breaks_no_rule(client, "the box of a new task", SHAPES[1]);
    });
}

#[test]
fn ac184h_ac184o_a_page_s_tasks_stand_after_the_work_under_it_and_are_finished_there() {
    let s = stocked();
    let mut rows = some_of_each();
    rows.push(open(20, "Paint the crane", &[], "2026-12-01").with("project", "dock"));
    s.tasks(&all(rows));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "in its sheet, with their count, and in the bar of its sections", |client| {
        starts(client, &web, SHAPES[0]);
        at(client, &web, &format!("/{DOCK}"), "A dock that lasts");
        client.shows("Paint the crane");
        in_order(
            client,
            &["The work under it", "Berth data feed", "Tasks", "2", "Paint the crane", "Open for 8 days", GATE],
        );
        client.has(bar(), ["The work under it", "Tasks", "Milestones"]);
        breaks_no_rule(client, "a goal with tasks", SHAPES[0]);
    });
    step(client, "one finished by keyboard leaves, and the last takes the part with it", |client| {
        goes_to_and_enters(client, &tick_of("Paint the crane"));
        done(client, "Done: Paint the crane");
        client.press_on(&focus_where(&tick_of(GATE)), "Enter");
        done(client, "Done: Oil the gate");
        left(client, GATE);
        client.until(ON_THE_TITLE);
        client.waits_for(headings(), "without the tasks", |headings| !headings.iter().any(|held| held == "Tasks"));
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, &format!("/{BERTH}"), "Berth data feed");
        client.shows(DRILL);
        breaks_no_rule(client, "a project with tasks", SHAPES[1]);
    });
}

#[test]
fn ac184k_the_words_of_a_task_are_in_no_address_that_is_asked() {
    let s = stocked();
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "opened, dated and finished, the addresses hold its id alone", |client| {
        starts(client, &web, SHAPES[0]);
        client.does(LISTS_WHAT_IS_ASKED);
        client.follow("Tasks 15");
        client.shows(ROPE);
        opens_the_task(client, "main a", 11);
        client.offers("button", "Done");
        client.choose("button", "Done");
        done(client, "Done: Buy the rope");
        let asked = client.waits_for(text_of("asked.join(' ')"), "with its id", |asked| asked.contains(&id(11)));
        assert!(!asked.to_lowercase().contains("rope"), "{asked}");
    });
    assert!(fs::exists(s.tasks_folder().join(format!("done/{}.toml", id(11)))).expect("a look"));
}
