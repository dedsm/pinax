use std::fs;

use pinax_spec::changing::{FOCUSED, SAID, UNDO, answers, done, state, stopped, tab_to, tint};
use pinax_spec::inbox::ROUTE;
use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{Reading, focus_where, items, leaves, script, text_of, the_page};
use pinax_spec::walking::step;
use pinax_spec::work_changed::{
    FOOT, KEEL, MAST, MINE, PAT, ROTA, SAVING, SHOWS_ALL, TASK, TODAY, UNDOES, encrypts_nothing, finishes,
    goes_to_and_enters, is_stopped, is_undone, left, promising, puts, settle, settled, starts, task_history, to,
    to_page, unsaved, work,
};
use pinax_spec::{Asking, Client, Heard, Sandbox, TASKS_BRANCH};
use serde_json::{Value, json};

#[test]
fn ac156f_a_task_changed_in_the_app_that_was_not_sent_says_so_where_the_app_runs() {
    let s = promising(&[]);
    let [rota, notes] = [ROTA, NOTES].map(|text| s.keeps_task(text, &MINE, "2025-12-20"));
    let remote = s.bare_remote();
    let away = s.root().join("away.git");
    fs::rename(&remote, &away).expect("the remote gone");
    let mut web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    app.makes(TASK, &json!({"done": rota}));
    web.notes("pinax: the change of the tasks is kept but not sent");
    fs::rename(&away, &remote).expect("the remote back");
    encrypts_nothing(&s);
    app.makes(TASK, &json!({"done": notes}));
    let tip = s.git(&["rev-parse", TASKS_BRANCH]).ok().stdout.trim().to_owned();
    web.notes(&format!("pinax-gate: {tip} done/{notes}.toml: not ciphertext"));
    web.notes(&format!("reset --hard {tip}~1"));
    web.notes("pinax: not pushed — the pre-push check refused it (above)");
    assert_ne!(s.runner("git").cwd(&remote).run(&["rev-parse", "--verify", "-q", TASKS_BRANCH]).code, 0);
}

const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

const NOTES: &str = "Write the notes";

const NAMES: &str = "Two names";

const WAITING: &str = "Waiting and blocked";

const MARKS: [&str; 4] = ["New", "Changed just now", "Changed", "Just added"];

fn short(uuid: &str) -> String {
    format!("task:{}", &uuid[..8])
}

fn takes_out_the_task(s: &Sandbox, file: &str) {
    let folder = s.tasks_folder();
    s.git_in(&folder, &["rm", "-q", file]).ok();
    s.git_in(&folder, &["-c", "core.hooksPath=/dev/null", "commit", "-qm", "tasks: 1 file"]).ok();
}

const NOT_SAVED: &str = "Your tasks could not be saved.";

const AS_GIT_SAYS: &str = "Put right what git says below, then try again.";

const ONCE_GIT_IS_FREE: &str = "Another program is using git: let it finish, then try again.";

const ONCE_THEY_ARE_READ: &str = "They cannot be read: put right what is said below, then try again.";

#[track_caller]
fn is_not_saved(app: &mut Asking, (at, asked): (&str, &Value), to_do: &str, why: &[&str], what: &str) {
    let answer = app.post(at, asked);
    let part = |name: &str| {
        answer["stopped"][name].as_str().unwrap_or_else(|| panic!("{what}: no {name}: {answer}")).to_owned()
    };
    let (said, detail) = (part("said"), part("detail"));
    assert_eq!(said, format!("{NOT_SAVED} {to_do}"), "{what}");
    for why in why {
        assert!(detail.contains(why) && !said.contains(why), "{what}: {why:?} is its detail alone: {answer}");
    }
}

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

fn signs_with_nothing(s: &Sandbox, signs: bool) {
    s.git(&["config", "commit.gpgsign", if signs { "true" } else { "false" }]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
}

#[test]
fn ac145b_undo_makes_the_task_what_it_was_and_keeps_every_other_change() {
    let s = promising(&[]);
    let [rota, notes] = [ROTA, NOTES].map(|text| s.keeps_task(text, &MINE, "2025-12-20"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    s.pinax(&["task", "set", &rota, "--due", "2026-01-20", "--tag", "harbour"]).ok();
    s.pinax(&["task", "start", &rota]).ok();
    let was = s.kept_task(&rota);
    let undo = app.makes(TASK, &json!({"done": rota}));
    assert!(!s.task_is_open(&rota));
    let late = s.keeps_task("Added since", &MINE, "2026-01-02");
    s.pinax(&["task", "set", &notes, "--tag", "later"]).ok();
    is_undone(&mut app, &undo, ROTA);
    let now = s.kept_task(&rota);
    for key in ["state", "tags", "page", "due", "text", "notes", "created", "done", "fields"] {
        assert_eq!(now[key], was[key], "{key}");
    }
    assert!(s.task_is_open(&rota) && s.task_is_open(&late));
    assert!(s.kept_task(&notes)["tags"].as_array().expect("tags").contains(&json!("later")));
}

#[test]
fn ac145b_undo_takes_back_only_the_finishing_this_run_made_after_a_rebase_on_another_machine_s_tasks_too() {
    let s = promising(&[]);
    let reopened: fn(&Sandbox, &str) = |s, uuid| drop(s.pinax(&["task", "reopen", uuid]).ok());
    let finished_again: fn(&Sandbox, &str) = |s, uuid| {
        s.pinax(&["task", "reopen", uuid]).ok();
        finishes(s, uuid);
    };
    let cases =
        [(ROTA, reopened, "is open already", true), (NOTES, finished_again, "changed since it was finished", false)];
    let tasks = cases.map(|(text, ..)| s.keeps_task(text, &MINE, "2025-12-20"));
    let rebased = s.keeps_task("The ledger", &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for ((text, meanwhile, why, is_there), uuid) in cases.into_iter().zip(&tasks) {
        let undo = app.makes(TASK, &json!({"done": uuid}));
        meanwhile(&s, uuid);
        let history = task_history(&s);
        app.is_not_undone(&s, &undo, text, &format!("{} {why}", short(uuid)));
        assert_eq!((task_history(&s), s.task_is_open(uuid)), (history, is_there), "{text}");
    }
    let undo = app.makes(TASK, &json!({"done": rebased}));
    let folder = s.tasks_folder();
    let onto = ["commit-tree", "HEAD~1^{tree}", "-p", "HEAD~1", "-m", "tasks: 1 file"];
    let theirs = s.git_in(&folder, &onto).ok().stdout;
    s.git_in(&folder, &["-c", "core.hooksPath=/dev/null", "rebase", "-q", "--onto", theirs.trim(), "HEAD~1"]).ok();
    assert!(!s.task_is_open(&rebased));
    is_undone(&mut app, &undo, "rebased on another machine's");
    assert!(s.task_is_open(&rebased));

    let undo = app.makes(TASK, &json!({"done": rebased}));
    let file = folder.join(format!("done/{rebased}.toml"));
    let by_hand = format!("{}notes = \"Said by hand\"\n", fs::read_to_string(&file).expect("the task's file"));
    fs::write(&file, &by_hand).expect("a note written by hand");
    let why = format!("{} changed since it was finished", short(&rebased));
    app.is_not_undone(&s, &undo, "a note was written by hand", &why);
    assert_eq!(fs::read_to_string(&file).expect("the task's file"), by_hand);
    assert!(!s.task_is_open(&rebased));
}

#[test]
fn ac145c_ac184m_what_stops_a_finishing_is_said_and_why_under_it_and_leaves_the_task_as_it_was() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let done = json!({ "done": rota });
    let history = task_history(&s);
    signs_with_nothing(&s, true);
    is_not_saved(&mut app, (TASK, &done), AS_GIT_SAYS, &["/nonexistent/gpg"], "a commit that cannot be signed");
    assert_eq!((s.task_is_open(&rota), task_history(&s)), (true, history.clone()));
    signs_with_nothing(&s, false);
    let lock = s.git_in(&s.tasks_folder(), &["rev-parse", "--path-format=absolute", "--git-path", "index.lock"]).ok();
    let lock = lock.stdout.trim();
    fs::write(lock, "").expect("git's lock");
    is_not_saved(&mut app, (TASK, &done), ONCE_GIT_IS_FREE, &[lock], "git's lock, taken");
    fs::remove_file(lock).expect("the lock gone");
    let file = s.tasks_folder().join(format!("open/{rota}.toml"));
    let kept = fs::read(&file).expect("the task's file");
    fs::write(&file, "text = \n").expect("the file, broken");
    let (named, way) = (format!("tasks unavailable: open/{rota}.toml: "), format!("checkout -- open/{rota}.toml"));
    is_not_saved(&mut app, (TASK, &done), ONCE_THEY_ARE_READ, &[&named, &way], "a file that cannot be read");
    fs::write(&file, kept).expect("the file, as it was");
    assert_eq!(task_history(&s), history);

    app.makes(TASK, &done);
    let history = task_history(&s);
    assert_eq!(app.post(TASK, &done), "already");
    assert_eq!(task_history(&s), history, "it is finished already");
    takes_out_the_task(&s, &format!("done/{rota}.toml"));
    let id = short(&rota);
    is_stopped(&mut app, TASK, &done, &[&format!("no task {id}")], "a task that is gone");
    assert!(s.pinax(&["task", "done", &id]).code(1).stderr.contains(&format!("no task {id}")));
}

#[test]
fn ac184m_every_change_of_a_task_that_cannot_be_saved_says_so_and_what_to_do_and_its_undo_too() {
    let s = promising(&[(KEEL, unsaved("project", "The keel", "active", &[]))]);
    let [rota, notes, names] = [ROTA, NOTES, NAMES].map(|text| s.keeps_task(text, &[], "2025-12-20"));
    finishes(&s, &names);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let finished = app.makes(TASK, &json!({ "done": notes }));
    let dated = app.makes(TASK, &json!({"due": {"task": rota, "was": null, "to": "2026-01-20"}}));
    let added = app.makes(TASK, &json!({"added": {"text": "Go", "under": null, "due": null}}));
    let history = task_history(&s);
    signs_with_nothing(&s, true);
    for (at, asked, what) in [
        (TASK, json!({ "done": rota }), "a finishing"),
        (TASK, json!({ "reopened": names }), "one opened again"),
        (TASK, json!({"due": {"task": rota, "was": "2026-01-20", "to": null}}), "a date"),
        (TASK, json!({"under": {"task": rota, "page": KEEL}}), "a page"),
        (TASK, json!({"added": {"text": "Come", "under": null, "due": null}}), "a new one"),
        (UNDOES, json!({ "undo": finished }), "a finishing's undo"),
        (UNDOES, json!({ "undo": dated }), "a date's undo"),
        (UNDOES, json!({ "undo": added }), "a new one's undo"),
    ] {
        is_not_saved(&mut app, (at, &asked), AS_GIT_SAYS, &["/nonexistent/gpg"], what);
    }
    assert_eq!(task_history(&s), history);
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
    let before = state(&s);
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
        assert_eq!(state(&s), before, "nothing is written in the store");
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
