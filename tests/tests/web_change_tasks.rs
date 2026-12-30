use pinax_spec::changing::{FOCUSED, SAID, UNDO, answers, beside_the_tasks, done, stopped, tab_to, tint};
use pinax_spec::inbox::ROUTE;
use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{Reading, focus_where, items, leaves, script, text_of, the_page};
use pinax_spec::walking::step;
use pinax_spec::work_changed::{
    FOOT, KEEL, MAST, MINE, NAMES, NOT_SAVED, NOTES, PAT, ROTA, SAVING, SHOWS_ALL, TASK, TODAY, finishes,
    goes_to_and_enters, left, promising, puts, settle, settled, signs_with_nothing, starts, takes_out_the_task,
    task_history, to, to_page, unsaved, work,
};
use pinax_spec::{Client, Heard};
use serde_json::{Value, json};

const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

const WAITING: &str = "Waiting and blocked";

const MARKS: [&str; 4] = ["New", "Changed just now", "Changed", "Just added"];

#[track_caller]
fn has_its_reason_under_it(client: &mut Client, why: &str) {
    let below = format!(
        "(() => {{
            const at = (says) => [...document.querySelectorAll('[data-line] *')].findLast((one) => one.textContent.includes(says)).getBoundingClientRect();
            return at({why:?}).top >= at({NOT_SAVED:?}).bottom - 1;
        }})()"
    );
    client.has(script(&below).called(format!("{why} stands under what is said")), true);
}

fn after(leaf: &'static str) -> Reading<String> {
    let next = move |leaves: Vec<String>| {
        let at = leaves.iter().rposition(|held| held == leaf);
        at.and_then(|at| leaves.get(at + 1).cloned()).unwrap_or_default()
    };
    leaves().map(next).called(format!("what comes after {leaf:?}"))
}

fn under_today() -> Reading<String> {
    after(TODAY)
}

#[track_caller]
fn has_no_mark(client: &mut Client, when: &str) {
    #[expect(clippy::disallowed_methods, reason = "the row is there, and its mark would have come with it")]
    let leaves = client.leaves();
    assert!(!leaves.iter().any(|leaf| MARKS.contains(&leaf.as_str())), "{when}: {leaves:?}");
}

fn listed(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.concat())
}

#[track_caller]
fn left_the_list(client: &mut Client, list: &str, text: &str) {
    client.waits_for(listed(list), &format!("without {text:?}"), |held| !held.iter().any(|held| held == text));
}

#[track_caller]
fn nothing_is_said(client: &mut Client) {
    #[expect(clippy::disallowed_methods, reason = "the row has left, and a line about it would have come by then")]
    let said = client.eval(SAID);
    assert_eq!(said.as_str().map(str::trim), Some(""));
}

const AT_THE_END: &str = "((row) => {
    const li = [...document.querySelectorAll('main li')]
        .find((at) => at.checkVisibility() && [...at.querySelectorAll('*')].some((one) => one.textContent.trim() === row));
    const button = li.querySelector('button:not([aria-haspopup])');
    if (!button) return null;
    let seen = getComputedStyle(button).visibility === 'visible' ? 1 : 0;
    for (let at = button; at !== li; at = at.parentElement) seen *= Number(getComputedStyle(at).opacity);
    const time = [...li.querySelectorAll('*')].find((at) => /^(Owed for|For|Due)/.test(at.textContent));
    return {
        seen: seen === 1,
        tick: button.querySelector('svg') !== null && button.innerText.trim() === '',
        last: button.getBoundingClientRect().left >= time.getBoundingClientRect().right,
    };
})";

fn at_the_end(row: &str) -> Reading<Value> {
    script(&format!("{AT_THE_END}({row:?})")).called(format!("the end of the row {row:?}"))
}

#[test]
fn ac145a_ac145b_a_task_on_today_has_a_tick_that_finishes_it_and_the_counts_and_the_sentence_follow() {
    let mast = unsaved("project", "The mast", "blocked", &[]);
    let s = promising(&[(ROUTE, work("Route planner", &[("due", "2026-01-01")])), (MAST, mast)]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    let both = s.keeps_task("The ledger", &["they-wait", "i-wait", "pat-doe"], "2025-12-24");
    let names = s.keeps_task(NAMES, &THEIRS, "2025-12-30");
    let rope = s.keeps_task_due("Buy the rope", &[], "2025-12-30", Some("2026-01-07"));
    s.keeps_task("Lend the drill", &MINE, "2026-01-03");
    s.keeps_task_due("Sort the paint", &[], "2025-12-30", Some("2026-01-18"));
    let before = beside_the_tasks(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "each task has a tick at its row's end, always shown, and work none", |client| {
        starts(client, &web, SHAPES[0]);
        client.shows(ROTA);
        client.point_away();
        let says = "One thing is late, three have been owed too long and one is due within a week.";
        client.has(under_today(), says);
        client.has(after("Late"), "4");
        client.does(SHOWS_ALL);
        client.shows("Buy the rope");
        let there = json!({"seen": true, "tick": true, "last": true});
        for row in [ROTA, NAMES, "Buy the rope", "Lend the drill", "Sort the paint"] {
            client.has(at_the_end(row), there.clone());
        }
        client.offers("button", "Sent: Lend the drill");
        client.offers("button", "Done: Sort the paint");
        for row in ["Route planner", "The mast"] {
            client.has(at_the_end(row).called("it is no task"), Value::Null);
        }
        #[expect(clippy::disallowed_methods, reason = "the rows it would stand among are there, each looked at above")]
        let text = client.text();
        assert!(!text.contains(NOTES), "it is behind Show more: {text}");
    });
    step(client, "one sent leaves with a green line at the foot, and the next moves up unmarked", |client| {
        settle(client, "Sent", ROTA);
        let green = format!("Sent: {ROTA}");
        done(client, &green);
        client.until(&format!("{FOOT}({green:?})"));
        left_the_list(client, "Late", ROTA);
        client.shows(NOTES);
        client.has(after("Late"), "3");
        let says = "One thing is late, two have been owed too long and one is due within a week.";
        client.has(under_today(), says);
        has_no_mark(client, "a row that moved up");
    });
    step(client, "one waited for leaves its list", |client| {
        settled(client, "Got it", NAMES);
        left_the_list(client, WAITING, NAMES);
        client.has(after(WAITING), "1");
    });
    step(client, "the last of a list takes the list with it", |client| {
        settled(client, "Done", "Buy the rope");
        client.gone("Soon");
        left_the_list(client, "Soon", "Buy the rope");
        client.has(under_today(), "One thing is late and two have been owed too long.");
    });
    step(client, "the last owed too long leaves the sentence", |client| {
        settled(client, "Sent", NOTES);
        client.shows("The ledger");
        settled(client, "Sent", "The ledger");
        client.has(under_today(), "One thing is late.");
    });
    step(client, "an undo puts it back unmarked, and is not undone itself", |client| {
        client.choose("button", UNDO);
        client.gone("Sent: The ledger");
        client.until("document.querySelector('main').textContent.includes('The ledger')");
        answers(client, "Undone");
        client.offers("button", "Sent: The ledger");
        client.waits_for(leaves(), "with no undo", |leaves| !leaves.iter().any(|leaf| leaf == UNDO));
        has_no_mark(client, "a row an undo put back");
        client.has(after("Late"), "2");
        client.has(under_today(), "One thing is late and one has been owed too long.");
        assert_eq!(beside_the_tasks(&s), before, "nothing else is written in the store");
        let open = [&rota, &notes, &both, &names, &rope].map(|uuid| s.task_is_open(uuid));
        assert_eq!(open, [false, false, true, false, false]);
    });
    step(client, "what another changed is marked, and that alone", |client| {
        puts(&s, ROUTE, "due: 2026-01-01", "due: 2026-01-02");
        client.shows(MARKS[1]);
        let marked = leaves().map(|leaves| leaves.iter().filter(|leaf| MARKS.contains(&leaf.as_str())).count());
        client.has(marked.called("how many marks there are"), 1);
    });
}

fn settling(client: &mut Client, uuid: &str) -> Heard {
    let asks =
        |heard: &Heard| heard.method == "POST" && heard.posted.contains(uuid) && !heard.posted.contains("\"was\"");
    client.hears(&format!("what settles {uuid}"), asks)
}

const TWO_READS_OF_THE_DAY_ANSWERED_TOGETHER: &str = "void (() => {
    globalThis.daysAsked = 0;
    let bothAsked;
    const both = new Promise((asked) => { bothAsked = asked });
    const real = globalThis.fetch;
    globalThis.fetch = async (at, given) => {
        const answer = real(at, given);
        if (at !== '/api/day') return answer;
        globalThis.daysAsked += 1;
        if (globalThis.daysAsked === 2) bothAsked();
        await both;
        return answer;
    };
})()";

const FIRST_ROW: &str =
    "[...document.querySelectorAll('main li')].find((at) => at.checkVisibility() && at.querySelector('button'))";

#[track_caller]
fn presses_the_first_row(client: &mut Client, row: &str, times: &str) {
    let first = text_of(&format!("{FIRST_ROW}.textContent")).called("the first row");
    client.waits_for(first, &format!("the one of {row:?}"), |first| first.contains(row));
    client.does(&format!(
        "(() => {{
            const button = {FIRST_ROW}.querySelector('button');
            for (const detail of {times}) button.dispatchEvent(new MouseEvent('click', {{ bubbles: true, cancelable: true, detail }}));
        }})()"
    ));
}

#[test]
fn ac145c_ac184m_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    let [first, names, second, third] =
        [("First", "2025-12-21"), (NAMES, "2025-12-22"), ("Second", "2025-12-23"), ("Third", "2025-12-24")]
            .map(|(text, created)| s.keeps_task(text, &THEIRS, created));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let is_asked = |heard: &Heard| heard.method == "POST" && heard.url == format!("{}{TASK}", web.origin());
    let count = |client: &mut Client| client.traffic().iter().filter(|heard| is_asked(heard)).count();
    let mut asked = 0;

    step(client, "one finished elsewhere, or gone, leaves with no line", |client| {
        starts(client, &web, SHAPES[0]);
        client.shows(ROTA);
        finishes(&s, &rota);
        let history = task_history(&s);
        left(client, ROTA);
        nothing_is_said(client);
        assert_eq!(task_history(&s), history);
        takes_out_the_task(&s, &format!("open/{notes}.toml"));
        left(client, NOTES);
        nothing_is_said(client);
    });
    step(client, "a task is asked for once however often it is clicked while it is on its way", |client| {
        settled(client, "Got it", "First");
        assert!(settling(client, &first).url.ends_with(TASK));
        asked = count(client);
        client.hold_answers(TASK);
        presses_the_first_row(client, NAMES, "[1, 1]");
        answers(client, SAVING);
        client.let_answers_come();
        answers(client, &format!("Got it: {NAMES}"));
        assert!(!s.task_is_open(&names));
    });
    step(client, "the second press of a double click does nothing to the row that moved up", |client| {
        presses_the_first_row(client, "Second", "[2]");
        settled(client, "Got it", "Third");
        assert!(s.task_is_open(&second), "the second press of a double click settles nothing");
        let now = count(client);
        assert_eq!(now, asked + 2, "one request for the two clicks, none for the second press, one for the last");
    });
    step(client, "an undo that could not be kept says why, and can be asked again", |client| {
        signs_with_nothing(&s, true);
        client.choose("button", UNDO);
        answers(client, NOT_SAVED);
        client.has(tint("/nonexistent/gpg"), "red");
        has_its_reason_under_it(client, "/nonexistent/gpg");
        assert!(!s.task_is_open(&third));
        signs_with_nothing(&s, false);
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "Control+z");
        answers(client, "Undone");
        client.offers("button", "Got it: Third");
        assert!(s.task_is_open(&third));
    });
    step(client, "a finishing that could not be kept says why, and its row stays", |client| {
        signs_with_nothing(&s, true);
        settle(client, "Got it", "Third");
        stopped(client, &[NOT_SAVED, "/nonexistent/gpg", "Nothing was changed"]);
        has_its_reason_under_it(client, "/nonexistent/gpg");
        client.waits_for(listed(WAITING), "with the third", |held| held.iter().any(|held| held == "Third"));
        assert!(s.task_is_open(&third));
        signs_with_nothing(&s, false);
    });
    step(client, "with tasks off the red line says so, and no task is shown", |client| {
        let local = |text: &str| s.write_local(&format!("[stores.\"{}\".{text}\n", s.store().display()));
        local("tasks]\nenabled = false");
        settle(client, "Got it", "Third");
        stopped(client, &["tasks off: local.toml — set tasks.enabled = true in local.toml", "Nothing was changed"]);
        left(client, "Third");
        assert!(s.task_is_open(&third));
        local("hooks]\nwarm = \"off\"");
    });
    step(client, "a store locked meanwhile finishes none, names none and says how to unlock it", |client| {
        client.reload();
        client.offers("button", "Got it: Third");
        client.hold_answers(TASK);
        settle(client, "Got it", "Third");
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        client.does(TWO_READS_OF_THE_DAY_ANSWERED_TOGETHER);
        s.write(KEEL, &work("The keel", &[]));
        client.until("daysAsked === 1");
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('pinax encrypt --unlock')"));
        stopped(client, &["store is locked", "Nothing was changed"]);
        #[expect(
            clippy::disallowed_methods,
            reason = "the store is shut and the answer said: a name would stand beside it"
        )]
        let text = client.text();
        assert!(!text.contains("Third") && !text.contains("Second"), "a locked store's screen names no task: {text}");
        assert!(s.task_is_open(&third));
    });
}

fn in_the_row(row: &str) -> String {
    format!(
        "document.activeElement !== document.body && !document.activeElement.matches('h1, h2, h3')
            && document.activeElement.closest('main li')?.textContent.includes({row:?})"
    )
}

#[track_caller]
fn focus_is_on(client: &mut Client, row: &str) {
    client.until(&in_the_row(row));
}

#[track_caller]
fn enters_on(client: &mut Client, row: &str) {
    client.press_on(&focus_where(&in_the_row(row)), "Enter");
}

#[track_caller]
fn heading_has_the_focus(client: &mut Client, heading: &str) {
    client.until(&format!("document.activeElement.matches('h1, h2, h3') && {FOCUSED} === {heading:?}"));
}

#[track_caller]
fn settle_by_key(client: &mut Client, row: &str) {
    let its_tick = format!(
        "document.activeElement.matches('main li button') && document.activeElement.closest('li').textContent.includes({row:?})"
    );
    tab_to(client, &its_tick);
    client.press_on(&focus_where(&its_tick), "Enter");
}

#[test]
fn ac145e_by_keyboard_alone_the_focus_goes_to_the_next_row_the_one_before_or_the_heading() {
    let s = promising(&[(MAST, unsaved("project", "The mast", "blocked", &[]))]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let tasks = [("First", "2025-12-20"), ("Second", "2025-12-21"), ("Third", "2025-12-22")]
        .map(|(text, created)| s.keeps_task(text, &THEIRS, created));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "to the next row, and undone, to its own", |client| {
        starts(client, &web, SHAPES[0]);
        client.shows("Third");
        client.has(after(WAITING), "4");
        settle_by_key(client, "First");
        answers(client, "Got it: First");
        focus_is_on(client, "Second");
        goes_to_and_enters(client, UNDO);
        answers(client, "Undone");
        focus_is_on(client, "First");
    });
    step(client, "from the last task to the one before, and then to the work after it", |client| {
        enters_on(client, "First");
        answers(client, "Got it: First");
        focus_is_on(client, "Second");
        settle_by_key(client, "Third");
        answers(client, "Got it: Third");
        focus_is_on(client, "Second");
        enters_on(client, "Second");
        answers(client, "Got it: Second");
        focus_is_on(client, "The mast");
        assert_eq!(tasks.each_ref().map(|uuid| s.task_is_open(uuid)), [false; 3]);
    });
    step(client, "to the day's heading once its list is gone", |client| {
        settle_by_key(client, ROTA);
        answers(client, &format!("Sent: {ROTA}"));
        heading_has_the_focus(client, TODAY);
    });
    step(client, "on a person's page the same, and to the heading of the list", |client| {
        for (text, created) in [("One", "2025-12-20"), (NOTES, "2025-12-21"), ("Three", "2025-12-22")] {
            s.keeps_task(text, &MINE, created);
        }
        s.keeps_task(NAMES, &THEIRS, "2025-12-22");
        to(client, "/lists/people", "People");
        to_page(client, PAT, "Pat Doe");
        settle_by_key(client, "One");
        answers(client, "Sent: One");
        focus_is_on(client, NOTES);
        settle_by_key(client, "Three");
        answers(client, "Sent: Three");
        focus_is_on(client, NOTES);
        enters_on(client, NOTES);
        answers(client, &format!("Sent: {NOTES}"));
        heading_has_the_focus(client, "You owe Pat");
    });
    step(client, "a row with no button is no next row", |client| {
        let [_, fifth, _] = [("Fourth", "2025-12-20"), ("Fifth", "2025-12-21"), ("Sixth", "2025-12-22")]
            .map(|(text, created)| s.keeps_task(text, &MINE, created));
        client.follow("Pinax");
        client.shows(TODAY);
        to(client, "/lists/people", "People");
        to_page(client, PAT, "Pat Doe");
        client.shows("Sixth");
        finishes(&s, &fifth);
        s.write(KEEL, &(work("The keel", &[]) + "\nWith [[pat-doe]].\n"));
        client.shows("Removed");
        settle_by_key(client, "Fourth");
        answers(client, "Sent: Fourth");
        focus_is_on(client, "Sixth");
    });
}
