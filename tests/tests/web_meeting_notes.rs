use pinax_spec::changing::{
    FOCUSED, LISTS_WHAT_IS_ASKED, SAID, UNDO, commits, committed, done, main_buttons, press_in, state, tab_to, tint,
    touched,
};
use pinax_spec::inbox::is_there;
use pinax_spec::meeting_open::{
    AHEAD, CHANGED_SINCE, CLOSE, CLOSED, COUNTS_ANSWERS, DECIDED, DIALOG, EMPTY, GROUP, HARBOUR, LAST, NOTES,
    NOTES_BOX, NOW, ONE, SERIES, TALKED, THE_DAY, TITLE, TODAY, TOPICS, band, first, is_at, is_saved, marks_nothing,
    meeting, no_dialog, noted, of_series, of_the_harbour, opens, person, read_alone, saved_with, the_dialog,
    the_notes_hold, undone, weekly, with, write,
};
use pinax_spec::page_read::joined as said;
use pinax_spec::reading::{SHAPES, at, headings, reads_well, shows_a_block};
use pinax_spec::waiting::{self, Part, Reading, named, script, text_of, the_page};
use pinax_spec::walking::{NOBODY_ANSWERS, step, step_that_complains};
use pinax_spec::work_changed::PAT;
use pinax_spec::{Client, Sandbox, Serving, fm, path_of_meeting};
use serde_json::{Value, json};
use std::fs;

const CLOSE_IT: &str = "Close it";

const AGAIN_ON: &str = "You meet again on";

#[track_caller]
fn beside_the_notes(client: &mut Client, words: &str) {
    client.until(&format!("{NOTES_BOX}?.closest('section').innerText.includes({words:?})"));
    client.until(&format!("{SAID}.includes({words:?})"));
}

fn is_above(theirs: &str) -> String {
    format!(
        "(() => {{
            const held = [...{NOTES_BOX}.closest('section').querySelectorAll('p')];
            const theirs = held.find((at) => at.textContent === {theirs:?});
            return theirs?.getBoundingClientRect().bottom <= {NOTES_BOX}.getBoundingClientRect().top;
        }})()"
    )
}

fn opening(path: &str) -> String {
    format!(
        "[...document.querySelectorAll('main a')].filter((at) => at.checkVisibility() && decodeURIComponent(at.pathname) === '/{path}')
            .map((at) => at.textContent)"
    )
}

fn asks_before_it_closes() -> Reading<Value> {
    let closes = "(() => {
        const closes = new Event('beforeunload', { cancelable: true });
        return !dispatchEvent(closes);
    })()";
    script(closes).called("whether the window asks before it closes")
}

const ASKED_OF_THE_MEETING: &str = "globalThis.asked.filter((at) => String(at).includes('/api/meeting'))";

fn the_notes() -> Part {
    waiting::at("main textarea[aria-label=\"Notes\"]:visible")
}

#[track_caller]
fn leaves_the_notes_as_they_were(client: &mut Client) {
    client.does(LISTS_WHAT_IS_ASKED);
    client.focuses(&the_notes());
    client.press_on(&the_notes(), "Tab");
    client.until(&format!("document.activeElement !== {NOTES_BOX}"));
    #[expect(clippy::disallowed_methods, reason = "the box was left, and what leaving it saves is asked for at once")]
    let asked = client.eval(ASKED_OF_THE_MEETING);
    assert_eq!(asked, json!([]), "left as it was, it writes nothing");
}

const REPLACE: &str = "Replace what is there with my words";

#[track_caller]
fn asks_to_close(client: &mut Client) -> String {
    client.choose("button", CLOSE);
    let dialog = text_of(&format!("{DIALOG}.innerText.replaceAll(/\\s+/g, ' ')"));
    client.waits_for(dialog, "the dialog that closes it, whole", |text| {
        text.contains("Close this meeting") && text.contains(CLOSE_IT)
    })
}

const OFFERS: &str = "Every week makes it Wednesday 16 December. Choose another day, or leave it empty";

fn next_day() -> Reading<Value> {
    script(&format!("{DIALOG}.querySelector('input[type=date]')?.value ?? null"))
}

#[test]
fn ac149a_ac149b_notes_are_kept_as_the_box_is_left_and_nothing_typed_is_lost() {
    let path = path_of_meeting(ONE, TODAY);
    let body = with(&["The rota"], &[]);
    let other = path_of_meeting(GROUP, TODAY);
    let theirs = of_series(GROUP, TODAY, "planned", &noted(EMPTY, "Of the harbour."));
    let s = saved_with(&[
        (&path, meeting(TODAY, "planned", &noted(&body, "Pat is *tired*.\n\n- One"))),
        (HARBOUR, of_the_harbour("1w")),
        (&other, theirs.clone()),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let holds = |words: &str| meeting(TODAY, "planned", &noted(&body, words));
    let saved = |s: &Sandbox| committed(s, &format!("HEAD:{}", path_of_meeting(ONE, TODAY)));

    step(client, "the day", |client| opens(client, &web, SHAPES[0]));
    step(client, "the notes are a box, saved as it is left, and once", |client| {
        at(client, &web, &path, TOPICS);
        the_notes_hold(client, "Pat is *tired*.\n\n- One");
        let count = commits(&s);
        client.fill(NOTES, "Pat rested.");
        client.has(asks_before_it_closes().called("these words are not saved yet"), true);
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "Saved");
        assert_eq!((saved(&s), commits(&s)), (holds("Pat rested."), count + 1));
        client.has(asks_before_it_closes(), false);
        leaves_the_notes_as_they_were(client);
        client.offers("button", UNDO);
        assert_eq!(commits(&s), count + 1, "left as it was, it writes nothing");
        marks_nothing(client);
    });
    step(client, "Ctrl and Enter saves them and the box keeps the focus, and Undo takes them back", |client| {
        client.focuses(&the_notes());
        client.press_on(&the_notes(), "Control+End");
        client.type_on(&the_notes(), " And ate.");
        client.press_on(&the_notes(), "Control+Enter");
        client.until(&format!("!{NOTES_BOX}.closest('section').innerText.includes('Saving')"));
        beside_the_notes(client, "Saved");
        assert_eq!(saved(&s), holds("Pat rested. And ate."));
        client.has(&format!("document.activeElement === {NOTES_BOX}"), true);
        client.choose("button", UNDO);
        the_notes_hold(client, "Pat rested.");
        assert_eq!(saved(&s), holds("Pat rested."));
    });
    step(client, "left by a tick, the notes and the tick are both saved", |client| {
        let count = commits(&s);
        client.fill(NOTES, "Pat ate.");
        client.choose("checkbox", "The rota");
        done(client, "Talked about: The rota");
        assert_eq!(saved(&s), holds("Pat ate.").replace("- [ ] The rota", "- [x] The rota"));
        assert_eq!(commits(&s), count + 2);
        client.choose("checkbox", "The rota");
        done(client, "Still to talk about: The rota");
    });
    step(client, "left by a link, they are saved on the way", |client| {
        client.fill(NOTES, "Pat left.");
        client.follow("Pinax");
        client.shows(THE_DAY);
        done(client, "Notes saved");
        assert_eq!(saved(&s), holds("Pat left."));
        client.back();
        the_notes_hold(client, "Pat left.");
        marks_nothing(client);
    });
    step(client, "left by the browser's own Back or Forward, they are saved too", |client| {
        client.fill(NOTES, "Pat came back.");
        client.does("history.forward()");
        client.shows(THE_DAY);
        done(client, "Notes saved");
        assert_eq!(saved(&s), holds("Pat came back."));
        client.back();
        the_notes_hold(client, "Pat came back.");
    });
    step(client, "what an agent writes there comes into a box nobody is writing in", |client| {
        s.write(&path, &holds("Pat left early."));
        the_notes_hold(client, "Pat left early.");
        shows_a_block(client, "Changed");
        s.pinax(&["commit", &path]).ok();
    });
    step(client, "changed since, nothing is written: what is there now is above the box, the words in it", |client| {
        client.fill(NOTES, "My words");
        client.hold_answers("/api/*");
        s.write(&path, &holds("An agent wrote this."));
        let before = state(&s);
        client.press_on(&the_notes(), "Control+Enter");
        client.let_answers_come();
        beside_the_notes(client, CHANGED_SINCE);
        client.offers("button", REPLACE);
        client.has(tint("changed since you opened them"), "red");
        client.shows("An agent wrote this.");
        client.has(&is_above("An agent wrote this."), true);
        the_notes_hold(client, "My words");
        assert_eq!(state(&s), before);
        client.shows("Your notes are not saved");
        client.gone("Kept as soon as you leave the box");
        client.gone("Changed since you last looked: Notes");
    });
    step(client, "changed once more, and heard of, it is not written over unread either", |client| {
        s.write(&path, &holds("A third text.").replace("## Decisions\n", "## Decisions\n- Pat leads\n"));
        client.shows("Pat leads");
        client.shows("A third text.");
        client.has(script(&is_above("A third text.")).called("as soon as it is heard of"), true);
        let before = state(&s);
        client.does(COUNTS_ANSWERS);
        client.press_on(&the_notes(), "Control+Enter");
        client.until("globalThis.answered === 1");
        client.shows("A third text.");
        beside_the_notes(client, "changed since you opened them");
        client.has(&is_above("A third text."), true);
        the_notes_hold(client, "My words");
        assert_eq!(state(&s), before);
    });
    step(client, "saved again, they take its place", |client| {
        client.press_on(&the_notes(), "Control+Enter");
        beside_the_notes(client, "Saved");
        client.gone("A third text.");
        assert_eq!(saved(&s), holds("My words"));
        assert_eq!(s.read(&path), holds("My words").replace("## Decisions\n", "## Decisions\n- Pat leads\n"));
    });
    step(client, "a heading is refused by name, and the words are there when they are come back to", |client| {
        let before = state(&s);
        client.fill(NOTES, "One\n## Later\nTwo");
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "“## Later”");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.has(asks_before_it_closes().called("wherever they were typed"), true);
        client.follow("Harbour weekly");
        is_at(client, &other);
        the_notes_hold(client, "Of the harbour.");
        leaves_the_notes_as_they_were(client);
        assert_eq!(s.read(&other), theirs, "one meeting's words are never another's");
        client.back();
        client.shows(THE_DAY);
        client.back();
        the_notes_hold(client, "One\n## Later\nTwo");
        assert_eq!(state(&s), before);
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        the_notes_hold(client, "One\n## Later\nTwo");
        client.fill(NOTES, "One\n### Later\nTwo");
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "Saved");
        assert_eq!(saved(&s), holds("One\n### Later\nTwo"));
    });
    step_that_complains(
        client,
        "held by another meanwhile, the words stay until it is open again",
        &["404"],
        |client| {
            client.fill(NOTES, "Last words");
            let open = s.read(&path);
            s.write(&path, &open.replace("status: planned", "status: done"));
            client.shows("You meet again");
            the_notes_hold(client, "Last words");
            client.focuses(&the_notes());
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "is no meeting that takes this any more");
            the_notes_hold(client, "Last words");
            s.write(&path, &open);
            client.gone("You meet again");
            client.focuses(&the_notes());
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Saved");
            assert_eq!(saved(&s), holds("Last words"));
        },
    );
    step_that_complains(
        client,
        "with Pinax gone, they stay in the box",
        &["404", "ERR_CONNECTION_REFUSED"],
        |client| {
            client.fill(NOTES, "Too late");
            web.interrupt().code(0);
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Pinax did not answer");
            the_notes_hold(client, "Too late");
            client.has(asks_before_it_closes(), true);
        },
    );
}

const HOLDS_THE_ANSWER: &str = "void (() => {
    const real = globalThis.fetch;
    globalThis.answered = globalThis.told = false;
    const held = new Promise((come) => { globalThis.comes = come; });
    globalThis.fetch = async (at, given) => {
        const answer = await real(at, given);
        if (!String(at).includes('/api/meeting')) return answer;
        globalThis.fetch = real;
        const said = await answer.text();
        globalThis.answered = true;
        const comes = await held;
        if (comes === 'lost') {
            setTimeout(() => { globalThis.told = true; });
            throw new TypeError('Failed to fetch');
        }
        const text = async () => {
            setTimeout(() => { globalThis.told = true; });
            return said;
        };
        return Object.assign(answer, { text });
    };
})()";

const COMES: &str = "globalThis.comes()";

const IS_LOST: &str = "globalThis.comes('lost')";

const AT_THE_FOOT: &str = "(document.querySelector('[data-line]')?.innerText ?? '')";

const NOT_SAVED: &str = "Your notes are not saved";

const A_MINUTE: u32 = 60_000;

#[track_caller]
fn is_refused_as(client: &mut Client, s: &Sandbox, path: &str, theirs: &str, answer: &str, goes: impl FnOnce()) {
    client.focuses(&the_notes());
    client.does(HOLDS_THE_ANSWER);
    s.write(path, theirs);
    client.press_on(&the_notes(), "Control+Enter");
    client.until("globalThis.answered");
    goes();
    client.until(&format!("{NOTES_BOX} === undefined"));
    client.does(answer);
}

#[track_caller]
fn is_refused_with_the_box_away(client: &mut Client, s: &Sandbox, path: &str, theirs: &str) {
    is_refused_as(client, s, path, theirs, COMES, || s.write(path, ""));
}

#[track_caller]
fn writes_over_them(client: &mut Client, words: &str) {
    client.focuses(&the_notes());
    client.press_on(&the_notes(), "Control+a");
    client.type_on(&the_notes(), words);
}

#[track_caller]
fn says_at_the_foot(client: &mut Client, said: &[&str]) {
    for words in said {
        client.until(&format!("{AT_THE_FOOT}.includes({words:?})"));
    }
}

#[track_caller]
fn is_told_at_the_foot(client: &mut Client) {
    says_at_the_foot(client, &[NOT_SAVED, CHANGED_SINCE]);
}

#[track_caller]
fn waits_with_its_file_empty(client: &mut Client, s: &Sandbox, path: &str, theirs: &str, answer: &str) {
    is_refused_as(client, s, path, theirs, answer, || s.write(path, ""));
    client.until("globalThis.told");
}

#[track_caller]
fn puts_away_the_line_at_the_foot(client: &mut Client) {
    client.choose("button", "Dismiss banner");
    client.has(script(AT_THE_FOOT).called("the line at the foot"), "");
}

#[test]
fn ac237a_notes_refused_while_their_box_is_away_are_told_of_beside_it_once_it_is_back() {
    let path = path_of_meeting(ONE, TODAY);
    let holds = |words: &str| meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), words));
    let theirs = holds("An agent wrote this.");
    let s = saved_with(&[(&path, holds("Pat is tired."))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, on its day", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, &path, TOPICS);
    });
    step(client, "its file half written for a minute, nothing is said until the box is back", |client| {
        client.fill(NOTES, "My words");
        client.time_stands_still(NOW);
        is_refused_with_the_box_away(client, &s, &path, &theirs);
        client.time_passes(A_MINUTE);
        client.until("globalThis.told");
        #[expect(clippy::disallowed_methods, reason = "the page took the answer a minute ago")]
        let foot = client.eval(AT_THE_FOOT);
        assert_eq!(foot, "", "the box is on its way back");
        client.time_goes_on();
        s.write(&path, &theirs);
        the_notes_hold(client, "My words");
        beside_the_notes(client, CHANGED_SINCE);
        beside_the_notes(client, NOT_SAVED);
        client.has(&is_above("An agent wrote this."), true);
        client.has_by_then(CHANGED_SINCE, script(AT_THE_FOOT), "");
        assert_eq!(s.read(&path), theirs);
    });
    step(client, "told beside the box, it is not told again by going on and back", |client| {
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        beside_the_notes(client, CHANGED_SINCE);
        client.has_by_then(CHANGED_SINCE, script(AT_THE_FOOT), "");
    });
    step(client, "a heading refused so is told of there too", |client| {
        client.fill(NOTES, "One\n## Later\nTwo");
        is_refused_with_the_box_away(client, &s, &path, &theirs);
        client.until("globalThis.told");
        s.write(&path, &theirs);
        the_notes_hold(client, "One\n## Later\nTwo");
        beside_the_notes(client, "“## Later”");
        beside_the_notes(client, NOT_SAVED);
        client.has_by_then("“## Later”", script(AT_THE_FOOT), "");
    });
}

#[test]
fn ac237b_notes_refused_are_told_of_at_the_foot_of_another_screen_opened_before_their_box_is_back() {
    let (path, other) = (path_of_meeting(ONE, TODAY), path_of_meeting(GROUP, TODAY));
    let holds = |words: &str| meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), words));
    let s = saved_with(&[
        (&path, holds("Pat is tired.")),
        (HARBOUR, of_the_harbour("1w")),
        (&other, of_series(GROUP, TODAY, "planned", &noted(EMPTY, "Of the harbour."))),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "another meeting, the day, and the meeting", |client| {
        opens(client, &web, SHAPES[0]);
        client.follow("Harbour weekly");
        is_at(client, &other);
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.follow("Pat and me");
        is_at(client, &path);
        the_notes_hold(client, "Pat is tired.");
    });
    step(client, "its box still away, the browser goes back to the other meeting", |client| {
        writes_over_them(client, "My words");
        is_refused_with_the_box_away(client, &s, &path, &holds("An agent wrote this."));
        client.until("globalThis.told");
        client.does("history.go(-2)");
        is_at(client, &other);
        the_notes_hold(client, "Of the harbour.");
        is_told_at_the_foot(client);
        s.write(&path, &holds("An agent wrote this."));
        client.does("history.go(2)");
        is_at(client, &path);
        the_notes_hold(client, "My words");
    });
    step(client, "the answer comes once the day is open", |client| {
        client.does(HOLDS_THE_ANSWER);
        writes_over_them(client, "My last words");
        s.write(&path, &holds("A third text."));
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.until("globalThis.answered");
        client.does(COMES);
        is_told_at_the_foot(client);
        client.back();
        the_notes_hold(client, "My last words");
        assert_eq!(s.read(&path), holds("A third text."));
    });
    step_that_complains(client, "its page gone, it is told at the foot at once", &["404"], |client| {
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        the_notes_hold(client, "My last words");
        client.has(script(AT_THE_FOOT).called("what was told before is gone"), "");
        is_refused_as(client, &s, &path, &holds("A fourth text."), COMES, || {
            fs::remove_file(s.store().join(&path)).expect("the page removed");
        });
        client.shows("There is no page here");
        is_told_at_the_foot(client);
    });
}

const MAYBE: &str = "Your notes may not be saved";

const NO_ANSWER: &str = "Pinax did not answer";

const NO_PAGE: &str = "There is no page here";

const UNREADABLE: &str = "This page cannot be read";

const STOPPED: &str = "Pinax has stopped";

fn held(words: &str) -> String {
    meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), words))
}

fn with_the_meeting() -> (Sandbox, String) {
    let path = path_of_meeting(ONE, TODAY);
    (saved_with(&[(&path, held("Pat is tired."))]), path)
}

#[track_caller]
fn opens_the_meeting(client: &mut Client, web: &Serving<'_>, path: &str) {
    step(client, "the meeting, on its day", |client| {
        opens(client, web, SHAPES[0]);
        at(client, web, path, TOPICS);
    });
}

fn remove(s: &Sandbox, path: &str) {
    fs::remove_file(s.store().join(path)).expect("the page removed");
}

fn spoil(s: &Sandbox, path: &str) {
    s.write_bytes(path, b"---\ntitle: \xff\n---\n");
}

#[track_caller]
fn says_at_the_foot_with(client: &mut Client, screen: &str, said: &[&str]) {
    for words in said {
        client.has_by_then(screen, script(&format!("{AT_THE_FOOT}.includes({words:?})")), true);
    }
}

#[test]
fn ac256a_ac256c_a_refusal_that_waits_for_the_box_is_told_at_the_foot_once_the_meeting_is_gone() {
    let (s, path) = with_the_meeting();
    let web = s.serve(&[]);
    let client = &mut s.client();

    opens_the_meeting(client, &web, &path);
    step(client, "its file empty for a moment, it is told beside the box and not at the foot", |client| {
        client.fill(NOTES, "My words");
        waits_with_its_file_empty(client, &s, &path, &held("An agent wrote this."), COMES);
        s.write(&path, &held("An agent wrote this."));
        the_notes_hold(client, "My words");
        beside_the_notes(client, NOT_SAVED);
        beside_the_notes(client, CHANGED_SINCE);
        client.has_by_then(CHANGED_SINCE, script(AT_THE_FOOT), "");
    });
    step_that_complains(client, "its file empty and then removed, it is told at the foot", &["404"], |client| {
        client.fill(NOTES, "My next words");
        waits_with_its_file_empty(client, &s, &path, &held("A third text."), COMES);
        remove(&s, &path);
        says_at_the_foot_with(client, NO_PAGE, &[NOT_SAVED, CHANGED_SINCE]);
    });
    step_that_complains(client, "its file back, the words are in the box and can be saved", &["404"], |client| {
        s.write(&path, &held("A third text."));
        the_notes_hold(client, "My next words");
        puts_away_the_line_at_the_foot(client);
        client.choose("button", REPLACE);
        beside_the_notes(client, "Saved");
        assert_eq!(s.read(&path), held("My next words"));
    });
    step_that_complains(client, "a close refused for the notes is told of there too", &["404"], |client| {
        client.fill(NOTES, "My last words");
        asks_to_close(client);
        client.does(HOLDS_THE_ANSWER);
        s.write(&path, &held("A fourth text."));
        press_in(client, "[role=dialog]", CLOSE_IT);
        client.until("globalThis.answered");
        s.write(&path, "");
        client.until(&format!("{NOTES_BOX} === undefined"));
        client.does(COMES);
        client.until("globalThis.told");
        no_dialog(client);
        remove(&s, &path);
        says_at_the_foot_with(client, NO_PAGE, &["The meeting is not closed", CHANGED_SINCE]);
        s.write(&path, &held("A fourth text."));
        the_notes_hold(client, "My last words");
    });
}

#[test]
fn ac256a_ac256b_what_waits_for_the_box_is_told_at_the_foot_once_the_file_cannot_be_read() {
    let (s, path) = with_the_meeting();
    let web = s.serve(&[]);
    let client = &mut s.client();

    opens_the_meeting(client, &web, &path);
    step(client, "its file empty and then not to be read", |client| {
        client.fill(NOTES, "My words");
        waits_with_its_file_empty(client, &s, &path, &held("An agent wrote this."), COMES);
        spoil(&s, &path);
        says_at_the_foot_with(client, UNREADABLE, &[NOT_SAVED, CHANGED_SINCE]);
        s.write(&path, &held("An agent wrote this."));
        the_notes_hold(client, "My words");
        puts_away_the_line_at_the_foot(client);
    });
    step(client, "not to be read before the answer comes", |client| {
        is_refused_as(client, &s, &path, &held("A third text."), COMES, || spoil(&s, &path));
        client.shows(UNREADABLE);
        is_told_at_the_foot(client);
        s.write(&path, &held("A third text."));
        the_notes_hold(client, "My words");
        puts_away_the_line_at_the_foot(client);
    });
    step(client, "no answer came at all", |client| {
        waits_with_its_file_empty(client, &s, &path, &held("A third text."), IS_LOST);
        spoil(&s, &path);
        says_at_the_foot_with(client, UNREADABLE, &[MAYBE, NO_ANSWER]);
        s.write(&path, &held("A third text."));
        the_notes_hold(client, "My words");
    });
}

#[test]
fn ac256a_a_refusal_is_told_at_the_foot_once_the_file_holds_no_meeting() {
    let (s, path) = with_the_meeting();
    let web = s.serve(&[]);
    let client = &mut s.client();

    opens_the_meeting(client, &web, &path);
    step(client, "words typed", |client| client.fill(NOTES, "My words"));
    let no_meetings = [
        ("a page of another kind", "Someone else", person("Someone else")),
        ("text and no page", "Only a line of text", "Only a line of text\n".to_owned()),
    ];
    for (name, shows, text) in no_meetings {
        step(client, name, |client| {
            waits_with_its_file_empty(client, &s, &path, &held(name), COMES);
            s.write(&path, &text);
            says_at_the_foot_with(client, shows, &[NOT_SAVED, CHANGED_SINCE]);
            s.write(&path, &held(name));
            the_notes_hold(client, "My words");
            puts_away_the_line_at_the_foot(client);
        });
    }
}

#[test]
fn ac256b_no_answer_while_the_box_is_away_is_told_beside_it_once_it_is_back_and_at_the_foot_when_it_is_not() {
    let (s, path) = with_the_meeting();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, from the day", |client| {
        opens(client, &web, SHAPES[0]);
        client.follow("Pat and me");
        is_at(client, &path);
        the_notes_hold(client, "Pat is tired.");
    });
    step(client, "the box back, it is told beside it and not at the foot", |client| {
        client.fill(NOTES, "My words");
        waits_with_its_file_empty(client, &s, &path, &held("An agent wrote this."), IS_LOST);
        s.write(&path, &held("An agent wrote this."));
        the_notes_hold(client, "My words");
        beside_the_notes(client, MAYBE);
        beside_the_notes(client, NO_ANSWER);
        client.has_by_then(NO_ANSWER, script(AT_THE_FOOT), "");
    });
    step(client, "another screen opened, it is told at the foot of that", |client| {
        waits_with_its_file_empty(client, &s, &path, &held("An agent wrote this."), IS_LOST);
        client.back();
        client.shows(THE_DAY);
        says_at_the_foot(client, &[MAYBE, NO_ANSWER]);
        puts_away_the_line_at_the_foot(client);
        s.write(&path, &held("An agent wrote this."));
        client.does("history.forward()");
        is_at(client, &path);
        the_notes_hold(client, "My words");
    });
    step_that_complains(client, "its file removed, it is told at the foot", &["404"], |client| {
        waits_with_its_file_empty(client, &s, &path, &held("An agent wrote this."), IS_LOST);
        remove(&s, &path);
        says_at_the_foot_with(client, NO_PAGE, &[MAYBE, NO_ANSWER]);
        s.write(&path, &held("An agent wrote this."));
        the_notes_hold(client, "My words");
    });
}

#[test]
fn ac256b_no_answer_is_told_at_the_foot_when_pinax_stops_while_the_box_is_away() {
    let (s, path) = with_the_meeting();
    let web = s.serve(&[]);
    let client = &mut s.client();

    opens_the_meeting(client, &web, &path);
    step_that_complains(client, "stopped once the answer was lost", NOBODY_ANSWERS, |client| {
        client.fill(NOTES, "My words");
        waits_with_its_file_empty(client, &s, &path, &held("An agent wrote this."), IS_LOST);
        web.interrupt().code(0);
        says_at_the_foot_with(client, STOPPED, &[MAYBE, NO_ANSWER]);
    });
}

#[test]
fn ac256b_no_answer_is_told_at_the_foot_when_pinax_had_stopped_before_it_was_lost() {
    let (s, path) = with_the_meeting();
    let web = s.serve(&[]);
    let client = &mut s.client();

    opens_the_meeting(client, &web, &path);
    step_that_complains(client, "stopped, and then the answer is lost", NOBODY_ANSWERS, |client| {
        client.fill(NOTES, "My words");
        client.focuses(&the_notes());
        client.does(HOLDS_THE_ANSWER);
        client.press_on(&the_notes(), "Control+Enter");
        client.until("globalThis.answered");
        s.write(&path, "");
        client.until(&format!("{NOTES_BOX} === undefined"));
        web.interrupt().code(0);
        client.shows(STOPPED);
        client.does(IS_LOST);
        says_at_the_foot(client, &[MAYBE, NO_ANSWER]);
    });
}

#[test]
fn ac149c_ac149d_ac149e_ac197h_closing_saves_the_notes_and_makes_the_next_page_and_is_undone() {
    let (path, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, LAST));
    let ahead = path_of_meeting(ONE, AHEAD);
    let body = with(&["The rota", "The bell", "The ferry"], &["Go by sea"]).replace("- [ ] The rota", "- [x] The rota");
    let s = saved_with(&[
        (&path, meeting(TODAY, "planned", &body)),
        (&last, meeting(LAST, "done", &with(&[], &["Pat leads"]))),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let saved = |s: &Sandbox, path: &str| committed(s, &format!("HEAD:{path}"));

    step(client, "the day, then the person, then the meeting", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, PAT, "Next meeting");
        client.follow("9 December");
        is_at(client, &path);
        client.offers("button", CLOSE);
        client.has(main_buttons().called("it is the one main button"), [CLOSE]);
    });
    step(client, "the dialog says what was talked about, what comes along and when they meet again", |client| {
        client.fill(NOTES, "Pat is tired.");
        let count = commits(&s);
        client.does(LISTS_WHAT_IS_ASKED);
        let text = asks_to_close(client);
        for words in
            ["Close this meeting", TITLE, "You talked about 1 of 3 topics.", "The bell", "The ferry", AGAIN_ON, OFFERS]
        {
            assert!(text.contains(words), "{words:?} in {text}");
        }
        assert!(!text.contains("The rota"), "it was talked about: {text}");
        client.has(next_day(), AHEAD);
        client.until(&format!(
            "{DIALOG}.contains(document.activeElement) && document.activeElement.matches('input[type=date]')"
        ));
        #[expect(clippy::disallowed_methods, reason = "the box was left for the dialog, which is open")]
        let asked = client.eval(ASKED_OF_THE_MEETING);
        assert_eq!((asked, commits(&s)), (json!([]), count), "the words are saved with the closing");
    });
    step(client, "left, nothing is closed and the words are saved", |client| {
        press_in(client, "[role=dialog]", "Cancel");
        no_dialog(client);
        beside_the_notes(client, "Saved");
        assert_eq!(saved(&s, &path), meeting(TODAY, "planned", &noted(&body, "Pat is tired.")));
    });
    step(client, "the date can be any after today, and closing is one commit with the notes", |client| {
        client.fill(NOTES, "Pat is rested.");
        let count = commits(&s);
        asks_to_close(client);
        client.fill(AGAIN_ON, TODAY);
        press_in(client, "[role=dialog]", CLOSE_IT);
        client.until(&format!("{DIALOG}.innerText.includes('after today')"));
        client.fill(AGAIN_ON, "2026-12-18");
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        no_dialog(client);
        assert_eq!(commits(&s), count + 1);
        let text = saved(&s, &path);
        assert!(text.contains("\nPat is rested.\n") && text.contains("status: done"), "{text}");
        assert!(is_saved(&s, &path_of_meeting(ONE, "2026-12-18")));
    });
    step(client, "it reads as held, its notes among the rest", |client| {
        client.shows("You meet again");
        client.has(first(3, headings()), [DECIDED, TALKED, NOTES]);
        client.shows("Pat is rested.");
        client.gone(CLOSE);
        client.has(script(&format!("{NOTES_BOX} === undefined")).called("the notes are read"), true);
        marks_nothing(client);
    });
    step(client, "undone, it is open again with its notes and the next page is gone", |client| {
        undone(client);
        the_notes_hold(client, "Pat is rested.");
        client.offers("button", CLOSE);
        assert_eq!(saved(&s, &path), meeting(TODAY, "planned", &noted(&body, "Pat is rested.")));
        assert!(!is_there(&s, &path_of_meeting(ONE, "2026-12-18")));
    });
    step(client, "with the date taken away it says that no page is made, and none is", |client| {
        asks_to_close(client);
        client.fill(AGAIN_ON, "");
        client.until(&format!("{DIALOG}.innerText.includes('no page is made')"));
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        assert_eq!(touched(&s), [path.as_str()]);
        client.has(band("You meet again", DECIDED), "You meet again 16 December");
        undone(client);
        client.offers("button", CLOSE);
    });
    step(client, "notes changed meanwhile stop it, and are shown above the box", |client| {
        client.fill(NOTES, "My words");
        let text = s.read(&path).replace("Pat is rested.", "An agent wrote this.");
        s.write(&path, &text.replace("- Go by sea\n", "- Go by sea\n- Pat steers\n"));
        client.shows("Pat steers");
        let before = state(&s);
        asks_to_close(client);
        press_in(client, "[role=dialog]", CLOSE_IT);
        no_dialog(client);
        beside_the_notes(client, CHANGED_SINCE);
        client.shows("An agent wrote this.");
        the_notes_hold(client, "My words");
        assert_eq!(state(&s), before);
        client.offers("button", REPLACE);
    });
    step(client, "with one planned already its date is told, and the open topics go on its page", |client| {
        client.choose("button", REPLACE);
        beside_the_notes(client, "Saved");
        let kept = committed(&s, &format!("HEAD:{path}"));
        assert!(kept.contains("My words") && !kept.contains("An agent wrote this."), "{kept}");
        write(&s, AHEAD, "planned", &with(&["The mast"], &[]));
        s.pinax(&["commit", &ahead]).ok();
        at(client, &web, "", THE_DAY);
        client.has(script(&format!("({}).length", opening(&path))).called("it is of today"), 1);
        client.follow("Meetings 2");
        client.until(&format!("({}).length === 1", opening(&path)));
        client.follow("People 2");
        client.click("Pat Doe");
        client.shows("The bell");
        client.follow("9 December");
        is_at(client, &path);
        client.offers("button", CLOSE);
        let text = asks_to_close(client);
        assert!(text.contains("You meet again on 16 December, and these come along:"), "{text}");
        client.has(next_day().called("it has its date"), Value::Null);
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        let text = saved(&s, &ahead);
        for topic in ["— The bell\n", "— The ferry\n", "- [ ] The mast\n"] {
            assert!(text.contains(topic), "{topic:?} in {text}");
        }
    });
    step(client, "the person's page, the list and the day, come back to, say so at once, and once undone", |client| {
        client.back();
        is_at(client, PAT);
        client.shows("Next meeting, in 7 days");
        let told = "Next meeting, in 7 days 16 December The bell The ferry The mast Add";
        client.has(band("Next meeting", "1:1s"), told);
        undone(client);
        client.gone("The mast");
        client.back();
        client.back();
        client.until(&format!("({}).length === 1", opening(&path)));
    });
    step(client, "closed again, they are followed back to the day", |client| {
        client.follow("People 2");
        client.click("Pat Doe");
        client.follow("9 December");
        asks_to_close(client);
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        for _ in 0..3 {
            client.back();
        }
        client.until(&format!("location.pathname === '/lists/meetings' && ({}).length === 0", opening(&path)));
        client.until(&format!("({}).length === 1", opening(&ahead)));
        client.back();
        client.shows(THE_DAY);
        client.until(&format!("({}).length === 0", opening(&path)));
    });
    step(client, "the next one opens from the band of the one held", |client| {
        at(client, &web, &path, "You meet again");
        client.follow("16 December");
        is_at(client, &ahead);
        client.shows("To come");
        let carried = " Carried over from 9 December";
        let told = [format!("The bell{carried}"), format!("The ferry{carried}"), "The mast".to_owned()];
        client.has(said(TOPICS), told);
    });
}

#[test]
fn ac149b_ac149c_notes_changed_over_a_close_with_nothing_typed_are_read_and_then_closed_with() {
    let path = path_of_meeting(ONE, TODAY);
    let of = |notes: &str| meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), notes));
    let s = saved_with(&[(&path, of("Pat is tired."))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "words typed and taken away again are none", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, TOPICS);
        client.focuses(&the_notes());
        client.press_on(&the_notes(), "Control+End");
        client.type_on(&the_notes(), "!");
        client.press_on(&the_notes(), "Backspace");
        asks_to_close(client);
        client.hold_answers("/api/*");
        s.write(&path, &of("An agent wrote this."));
        press_in(client, "[role=dialog]", CLOSE_IT);
        client.let_answers_come();
        beside_the_notes(client, "Read what is there now, then close the meeting again.");
        client.shows("The meeting is not closed");
        the_notes_hold(client, "An agent wrote this.");
    });
    step(client, "closed again, it keeps what was read", |client| {
        asks_to_close(client);
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        let text = s.read(&path);
        assert!(text.contains("\nAn agent wrote this.\n") && text.contains("status: done"), "{text}");
    });
}

#[test]
fn ac149c_with_no_date_to_offer_the_dialog_says_that_no_page_is_made() {
    let s = read_alone();
    s.write(HARBOUR, &of_the_harbour("1w").replace("cadence: 1w\n", ""));
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    let ended = write(&s, TODAY, "planned", &with(&["The rota"], &[]));
    let seldom = path_of_meeting(GROUP, TODAY);
    s.write(&seldom, &of_series(GROUP, TODAY, "planned", &with(&["The bell"], &[])));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "with no cadence a day can be given, and none is", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &seldom, TOPICS);
        let text = asks_to_close(client);
        assert!(text.contains("no page is made") && text.contains("The bell"), "{text}");
        client.has(next_day(), "");
        client.until(&format!(
            "{DIALOG}.contains(document.activeElement) && document.activeElement.matches('input[type=date]')"
        ));
        client.fill(AGAIN_ON, AHEAD);
        client.until(&format!("!{DIALOG}.innerText.includes('no page is made')"));
        client.press_on(&the_dialog(), "Escape");
        no_dialog(client);
    });
    step(client, "of a series that ended there is none to give", |client| {
        at(client, &web, &ended, TOPICS);
        let text = asks_to_close(client);
        assert!(text.contains("no page is made") && text.contains("The rota"), "{text}");
        client.has(next_day(), Value::Null);
    });
}

#[test]
fn ac149a_ac149e_a_lock_takes_the_notes_and_what_was_not_saved_with_them() {
    let s = Sandbox::new().at(NOW);
    let path = path_of_meeting(ONE, TODAY);
    let key = s.clone_unlocked(&[
        ("now.md", &fm("Now", "now", "active", &[], "")),
        (PAT, &person("Pat Doe")),
        (SERIES, &weekly()),
        (&path, &meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), "Pat is tired."))),
    ]);
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "words are typed and not saved", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, TOPICS);
        client.fill(NOTES, "Between us alone");
    });
    step(client, "a lock takes them off the screen, and nothing is asked of who closes it", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your brain is locked");
        let held =
            "document.documentElement.outerHTML + [...document.querySelectorAll('textarea')].map((at) => at.value)";
        #[expect(clippy::disallowed_methods, reason = "the store is said to be locked, and no word may outlast that")]
        let text = client.eval(held).to_string();
        assert!(!text.contains("Between us alone") && !text.contains("Pat is tired"), "{text}");
        client.has(asks_before_it_closes(), false);
    });
    step(client, "unlocked, the box has what the page holds", |client| {
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("The rota");
        the_notes_hold(client, "Pat is tired.");
        client.has(asks_before_it_closes(), false);
    });
    step(client, "locked over the open dialog and unlocked, the box is saved as it is left", |client| {
        asks_to_close(client);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your brain is locked");
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("The rota");
        no_dialog(client);
        client.fill(NOTES, "Pat is rested.");
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "Saved");
        assert!(s.read(&path).contains("Pat is rested."));
    });
}

#[test]
fn ac149e_by_keyboard_alone_notes_are_written_and_the_meeting_is_closed_and_opened_again() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &with(&["The rota"], &[])))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, on its day", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, "The rota");
    });
    step(client, "the notes are come to by Tab, written and saved", |client| {
        tab_to(client, &format!("document.activeElement === {NOTES_BOX}"));
        client.type_on(&the_notes(), "Pat is tired.");
        client.press_on(&the_notes(), "Enter");
        client.type_on(&the_notes(), "Very.");
        client.press_on(&the_notes(), "Control+Enter");
        beside_the_notes(client, "Saved");
        assert_eq!(s.read(&path), meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), "Pat is tired.\nVery.")));
    });
    step(client, "the meeting is closed from its button, on the day chosen by Enter", |client| {
        client.does(&format!("{NOTES_BOX}.blur()"));
        tab_to(client, &format!("{FOCUSED} === {CLOSE:?}"));
        client.press_on(&named("button", CLOSE), "Enter");
        client.until(&format!("{DIALOG}?.contains(document.activeElement)"));
        tab_to(client, &format!("{FOCUSED} === {CLOSE_IT:?}"));
        client.press_on(&named("button", CLOSE_IT), "Enter");
        done(client, CLOSED);
        no_dialog(client);
        client.until("document.activeElement !== document.body");
    });
    step(client, "and opened again by Ctrl and z", |client| {
        client.press_on(&the_page(), "Control+z");
        done(client, "Undone");
        client.offers("button", CLOSE);
        assert!(s.read(&path).contains("status: planned"));
    });
    step(client, "the dialog left by Escape gives the focus back to its button", |client| {
        tab_to(client, &format!("{FOCUSED} === {CLOSE:?}"));
        client.press_on(&named("button", CLOSE), "Enter");
        client.until(&format!("{DIALOG}?.contains(document.activeElement)"));
        client.press_on(&the_dialog(), "Escape");
        no_dialog(client);
        client.until(&format!("{FOCUSED} === {CLOSE:?}"));
    });
}

#[test]
fn ac149e_the_box_and_the_dialogs_read_in_light_wide_and_in_dark_narrow() {
    let long = format!("Who learns the crane next, {}", "Unbroken".repeat(20));
    let body = with(&[&long, "The rota", "~~Dropped~~"], &["Go by sea"]);
    let of = |date: &str, status: &str, body: &str| (path_of_meeting(ONE, date), meeting(date, status, body));
    let (today, late) = (of(TODAY, "planned", &body), of("2026-12-08", "planned", &body));
    let s = saved_with(&[(&today.0, today.1.clone()), (&late.0, late.1.clone())]);
    let client = &mut s.client();
    for shape in SHAPES {
        let web = s.serve(&[]);
        step(client, "on its day, the notes saved", |client| {
            opens(client, &web, shape);
            at(client, &web, &today.0, TOPICS);
            client.fill(NOTES, &format!("Said in {}: {long}", shape.0));
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Saved");
            reads_well(client, "the notes saved", shape);
        });
        step(client, "the dialog, its date to choose and taken away", |client| {
            asks_to_close(client);
            reads_well(client, "the dialog", shape);
            client.fill(AGAIN_ON, "");
            client.until(&format!("{DIALOG}.innerText.includes('no page is made')"));
            reads_well(client, "the dialog with no date", shape);
            client.press_on(&the_dialog(), "Escape");
            no_dialog(client);
        });
        step(client, "the dialog, one planned already", |client| {
            at(client, &web, &late.0, TOPICS);
            let text = asks_to_close(client);
            assert!(text.contains("You meet again today"), "{text}");
            reads_well(client, "the dialog of one planned", shape);
            client.press_on(&the_dialog(), "Escape");
            no_dialog(client);
        });
        step(client, "notes changed since, theirs above the box", |client| {
            at(client, &web, &today.0, TOPICS);
            client.fill(NOTES, "Mine");
            s.write(&today.0, &meeting(TODAY, "planned", &noted(&body, &format!("Theirs, in {}. {long}", shape.0))));
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "changed since you opened them");
            reads_well(client, "notes changed since", shape);
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Saved");
            client.follow("Pinax");
            client.shows(THE_DAY);
        });
    }
}
