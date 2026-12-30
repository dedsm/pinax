use pinax_spec::changing::{FOCUSED, done, tab_to};
use pinax_spec::hidden::{
    BETWEEN, DECIDED, GROUP, INES, NOOR, NOTES, NOW, ONE, PRIVATE, ROUTE, TODAY, TOPICS, WEEKLY, files, hides,
    holds_nothing_private, owes, store, store_of,
};
use pinax_spec::prepared::{PREPARE, SINCE, finished};
use pinax_spec::reading::{SHAPES, at, headings, never_says, opened, reads_well, shuts_the_menu};
use pinax_spec::waiting::{field, focus_where, script, text_of, the_page, the_session};
use pinax_spec::walking::{step, step_that_complains, step_to_nothing};
use pinax_spec::{Client, Sandbox, Serving, broken, path_of_meeting};
use serde_json::{Value, json};

const THE_DAY: &str = "Wednesday 9 December";

const PRIVACY: &str = "Privacy";

const PRIVACY_ON: &str = "Privacy, on";

const HIDE: &str = "Hide what is private";

const SHOW_ALL: &str = "Show everything";

const ONLY_THIS: &str = "Show only this page";

const THIS_PAGE: &str = "Show this page";

const NOTHING_HERE: &str = "There is no page here";

const MAY_BE_GONE: &str = "It may have been renamed or removed.";

const HIDES: &str = "Control+Shift+H";

const SHOW: &str = "Show";

const CAPTURED: &str = "What is it?";

const NOTES_BOX: &str = "[...document.querySelectorAll('main textarea')].find((at) => at.checkVisibility())";

#[test]
fn ac190f_the_hiding_is_told_to_every_window_and_ends_with_pinax_web() {
    let s = store();
    let web = s.serve(&[]);
    let mut window = opened(&s, &web);
    let mut app = web.asked_beside(&s, &mut window);
    let mut other = web.asked_beside(&s, &mut window);
    let heard = other.get("/api/changes");
    assert_eq!(heard["hidden"], false);
    hides(&mut app, true);
    s.write(NOOR, &(s.read(NOOR) + "\nMore of it.\n"));
    let told = other.get(&format!("/api/changes?since={}", heard["at"]));
    assert_eq!((&told["hidden"], &told["pages"]), (&json!(true), &json!([])), "no private page is named: {told}");
    assert_eq!(other.answer("GET", &format!("/api/page?path={NOOR}"), "").status, 404);
    drop(window);
    drop(web);
    let web = s.serve(&[]);
    assert_eq!(web.asked_by(&s).get("/api/changes")["hidden"], false);
}

const MENU: &str = "document.querySelector('[role=menu]')?.innerText ?? ''";

const ASKED_WHAT_THE_PAGE_IS: &str =
    "performance.getEntriesByType('resource').filter((at) => at.name.includes('/api/privacy?page=')).length === 1";

const PATH: &str = "decodeURIComponent(location.pathname)";

#[track_caller]
fn is_on(client: &mut Client, path: &str) {
    client.has(text_of(PATH), path);
}

#[track_caller]
fn eye_has(client: &mut Client, eye: &str, has: &[&str], hasnt: &[&str]) {
    client.does("performance.clearResourceTimings()");
    client.choose("button", eye);
    client.waits_for(text_of(MENU), &format!("with {has:?}"), |menu| {
        has.iter().all(|words| menu.lines().any(|line| line == *words))
    });
    client.until(ASKED_WHAT_THE_PAGE_IS);
    client.stands_still();
    #[expect(
        clippy::disallowed_methods,
        reason = "the server said what the page is, and the menu stands still after it"
    )]
    let menu = client.eval(MENU).as_str().expect("a menu").to_owned();
    for words in hasnt {
        assert!(!menu.lines().any(|line| line == *words), "{words:?} in {menu:?}");
    }
    shuts_the_menu(client);
}

#[track_caller]
fn from_the_eye(client: &mut Client, eye: &str, words: &str) {
    client.choose("button", eye);
    client.pick(words);
}

#[track_caller]
fn is_told_nothing_since(client: &mut Client, from: usize) {
    let answers: Vec<_> = client.traffic().into_iter().skip(from).map(|heard| (heard.url, heard.body)).collect();
    holds_nothing_private(&answers);
    shows_nothing_private(client);
}

#[track_caller]
fn shows_nothing_private(client: &mut Client) {
    holds_no_private_word(
        client,
        "document.title + '\\n' + location.href + '\\n' + document.documentElement.outerHTML",
    );
}

#[track_caller]
fn holds_no_private_word(client: &mut Client, of: &str) {
    #[expect(clippy::disallowed_methods, reason = "every private word goes at once, with what was waited for")]
    let (held, text) = (client.eval(of), client.text());
    let held = held.as_str().expect("a text");
    for word in PRIVATE {
        assert!(!held.contains(word), "{word:?} is in the window: {text}");
    }
}

const SAYS_IT_IS_ON: &str = "[...document.querySelectorAll('body *')].filter((at) => {
    const own = [...at.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && /privacy|private|hidden/i.test(node.textContent));
    const { width, height } = at.getBoundingClientRect();
    return own && at.checkVisibility() && width > 1 && height > 1;
}).map((at) => at.textContent)";

const COLOURS: &str = "[...new Set([...document.querySelectorAll('html, body, body *')]
    .filter((at) => at.checkVisibility())
    .flatMap((at) => {
        const { backgroundColor, color, fill, borderTopWidth, borderTopColor, outlineStyle, outlineColor } = getComputedStyle(at);
        const border = borderTopWidth === '0px' ? '' : `border ${borderTopColor}`;
        const outline = outlineStyle === 'none' ? '' : `outline ${outlineColor}`;
        return [backgroundColor, color, fill, border, outline];
    }))]";

const TEXTS_AROUND: &str = "[...document.querySelectorAll('body *')]
    .filter((at) => at.checkVisibility() && !at.closest('main') && at.children.length === 0)
    .filter((at) => at.getBoundingClientRect().width > 1)
    .map((at) => at.textContent.trim())
    .filter((text) => text !== '')";

const BUTTONS: &str = "[...document.querySelectorAll('main button')]
    .filter((at) => at.checkVisibility())
    .map((at) => at.getAttribute('aria-label') ?? at.textContent)";

fn opened_wide(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open_as(web.address(), SHAPES[0].0, (SHAPES[0].1, 900));
    client.shows(THE_DAY);
    client
}

#[track_caller]
fn step_that_adds_none(client: &mut Client, name: &'static str, walks: impl FnOnce(&mut Client)) {
    let before = client.complaints();
    step_that_complains(client, name, &["404"], walks);
    let after = client.complaints();
    let added = after.strip_prefix(&before[..]).unwrap_or(&after);
    assert_eq!(added, Vec::<String>::new(), "{name}: what was asked for is there");
}

const EYE_PATH: &str = "[...document.querySelector('header').querySelectorAll('button[aria-haspopup]')].at(-1)?.querySelector('svg').innerHTML ?? ''";

#[test]
fn ac190a_ac190b_ac190d_the_eye_and_its_keys_hide_what_is_private_and_nothing_else_says_so() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened_wide(&s, &web);
    at(client, &web, ROUTE, "Noor will read it, says");
    let lists = ["People", "Meetings", "Reviews", "Tasks", "Inbox"];
    client.waits_for(BUTTONS, "with the step's", |buttons| buttons.to_string().contains("Step done"));
    let around = client.waits_for(TEXTS_AROUND, &format!("with {lists:?} in the side bar"), |around| {
        lists.iter().all(|list| around.to_string().contains(list))
    });
    let is_drawn = |eye: &Value| eye.as_str().is_some_and(|eye| !eye.is_empty());
    let eye = client.waits_for(EYE_PATH, "the eye", is_drawn);
    client.stands_still();
    #[expect(clippy::disallowed_methods, reason = "the page with its side bar was waited for and stands still")]
    let colours = client.eval(COLOURS);
    let mut heard = 0;

    step(client, "its menu hides what is private, and offers a meeting alone on a meeting's page only", |client| {
        eye_has(client, PRIVACY, &[HIDE], &[SHOW_ALL, ONLY_THIS, THIS_PAGE]);
        at(client, &web, NOOR, "A raft of worries.");
        eye_has(client, PRIVACY, &[HIDE], &[SHOW_ALL, ONLY_THIS, THIS_PAGE]);
        at(client, &web, &path_of_meeting(ONE, TODAY), TOPICS);
        eye_has(client, PRIVACY, &[HIDE, ONLY_THIS], &[SHOW_ALL, THIS_PAGE]);
    });
    step_that_complains(client, "turned on over a private page, the app goes to the day", &["404"], |client| {
        heard = client.traffic().len();
        from_the_eye(client, PRIVACY, HIDE);
        client.offers("button", PRIVACY_ON);
        client.shows(THE_DAY);
        client.shows("Next: ask someone to read the draft");
        is_on(client, "/");
        eye_has(client, PRIVACY_ON, &[SHOW_ALL], &[HIDE, ONLY_THIS, THIS_PAGE]);
        is_told_nothing_since(client, heard);
    });
    step_that_adds_none(client, "the menu of a row whose step names someone has no step to press", |client| {
        client.open_menu_of("Route planner");
        let is_whole = |menu: &String| menu.contains("All of it is done");
        let menu = client.waits_for(text_of(MENU), "with \"All of it is done\"", is_whole);
        assert!(!menu.contains("Step") && !menu.contains("step"), "{menu}");
        shuts_the_menu(client);
        client.open_menu_of("The draft for someone");
        client.until(&format!("({MENU}).includes('Step done')"));
        shuts_the_menu(client);
    });
    step_that_adds_none(
        client,
        "nothing else says that it is on, and no step is offered for words that cannot be changed",
        |client| {
            at(client, &web, ROUTE, "Someone will read it, says");
            client.has(SAYS_IT_IS_ON, json!([]));
            client.waits_for(EYE_PATH, "an eye crossed out", |now| is_drawn(now) && *now != eye);
            let is_new = |now: &Value, was: &Value| {
                let was = was.as_array().expect("a list").clone();
                now.as_array().expect("a list").iter().filter(|one| !was.contains(one)).cloned().collect::<Vec<_>>()
            };
            client.waits_for(TEXTS_AROUND, "with \"Sail with someone\" alone for words it has only now", |now| {
                let mut words = is_new(now, &around);
                words.retain(|text| text.as_str().is_some_and(|text| text.parse::<u32>().is_err()));
                words == [json!("Sail with someone")]
            });
            client.stands_still();
            #[expect(clippy::disallowed_methods, reason = "the page and its side bar were waited for, and stand still")]
            let (buttons, now, leaves) = (client.eval(BUTTONS).to_string(), client.eval(COLOURS), client.leaves());
            assert!(!buttons.contains("step") && !buttons.contains("Step"), "{buttons}");
            assert_eq!(is_new(&now, &colours), Vec::<Value>::new(), "a colour it has only now");
            for gone in lists {
                assert!(!leaves.contains(&gone.to_owned()), "{gone}: {leaves:?}");
            }
            client.follow("Pinax");
            client.shows(THE_DAY);
        },
    );
    step_to_nothing(
        client,
        "a private page by its address, and one that is missing, say the same and not the path",
        |client| {
            at(client, &web, NOOR, NOTHING_HERE);
            let main = "document.querySelector('main').innerText";
            let says_so = |said: &Value| said.as_str().is_some_and(|said| said.contains(MAY_BE_GONE));
            let private = client.waits_for(main, &format!("with {MAY_BE_GONE:?}"), says_so);
            assert!(!private.to_string().contains(".md"), "{private}");
            at(client, &web, "resources/none.md", NOTHING_HERE);
            client.has(main, private);
            eye_has(client, PRIVACY_ON, &[SHOW_ALL], &[HIDE, ONLY_THIS, THIS_PAGE]);
        },
    );
    step_to_nothing(
        client,
        "a meeting opened by its address offers itself, and any other private page nothing",
        |client| {
            at(client, &web, WEEKLY, NOTHING_HERE);
            eye_has(client, PRIVACY_ON, &[SHOW_ALL], &[HIDE, ONLY_THIS, THIS_PAGE]);
            at(client, &web, &path_of_meeting(ONE, TODAY), NOTHING_HERE);
            eye_has(client, PRIVACY_ON, &[SHOW_ALL, THIS_PAGE], &[HIDE, ONLY_THIS]);
        },
    );
    step_that_adds_none(
        client,
        "the keys turn it off where it stands, and on again over a page that is shown",
        |client| {
            client.press_on(&the_page(), HIDES);
            client.shows(TOPICS);
            client.offers("button", PRIVACY);
            at(client, &web, ROUTE, "Noor will read it, says");
            client.press_on(&the_page(), HIDES);
            client.shows("Someone will read it, says");
            is_on(client, &format!("/{ROUTE}"));
            never_says(client, "Someone will read it, says", &["History"]);
            shows_nothing_private(client);
        },
    );
    step_that_adds_none(client, "it stays on after a reload", |client| {
        client.reload();
        client.shows("Someone will read it, says");
        client.offers("button", PRIVACY_ON);
        shows_nothing_private(client);
    });
}

const TITLE_OF_THE_TAB: &str = "document.title";

const AROUND: &str = "(() => {
    const labelled = (at) => (at.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join('');
    const named = (at) => at.getAttribute('aria-label') ?? (labelled(at) || at.textContent.trim());
    return [...document.querySelectorAll('button, a, [aria-label=\"Lists\"], [aria-label=\"Your work\"]')]
        .filter((at) => at.checkVisibility())
        .map(named)
        .filter((name) => /^(Side bar|Lists|Your work|Find a page|Capture|Close the meeting|Undo all)/.test(name));
})()";

fn show_buttons() -> String {
    format!(
        "[...document.querySelectorAll('main button')].filter((at) => at.checkVisibility() && at.textContent.trim() === {SHOW:?})"
    )
}

fn asks_since(client: &mut Client, from: usize, words: &str) -> bool {
    client.traffic().into_iter().skip(from).any(|heard| heard.body.contains(words))
}

#[test]
fn ac190e_ac190f_ac190k_ac220i_a_meeting_is_shown_alone_in_the_window_that_asked_for_it_until_it_is_left() {
    let s = store();
    owes(&s, "Send the chart");
    s.resolved(&json!([finished("11111111", "Drew the map", &["i-wait", "ines-carvalho"], "", "2026-12-06")]));
    let web = s.serve(&[]);
    let path = path_of_meeting(ONE, TODAY);
    let (client, other) = (&mut opened_wide(&s, &web), &mut s.client());
    other.open_let_in_as(client, &format!("{}/{NOOR}", web.origin()));
    let mut heard = 0;

    step_that_adds_none(client, "asked for from its page, it is alone", |client| {
        at(client, &web, &path, TOPICS);
        client.shows("Close the meeting");
        let there = ["Side bar", "Lists", "Your work", "Find a page", "Capture", "Close the meeting"];
        client.waits_for(AROUND, &format!("with each of {there:?}, while nothing is hidden"), |around| {
            there.iter().all(|there| around.to_string().contains(there))
        });
        heard = client.traffic().len();
        from_the_eye(client, PRIVACY, ONLY_THIS);
        client.offers("button", PRIVACY_ON);
        client.until(&format!("{}.length === 3", show_buttons()));
        client.has(headings(), [TOPICS, SINCE, BETWEEN, NOTES, DECIDED]);
        client.shows("1:1 with Ines Carvalho");
        client.shows("What someone said about a private page");
        client.has(AROUND, json!([]));
        client.has(TITLE_OF_THE_TAB, "Pinax");
        is_on(client, &format!("/{path}"));
        never_says(client, "1:1 with Ines Carvalho", &["Noor"]);
    });
    step_that_complains(other, "another window goes to the day, and is told nothing of it", &["404"], |other| {
        other.shows("Next: ask someone to read the draft");
        other.offers("button", PRIVACY_ON);
        shows_nothing_private(other);
    });
    step_that_adds_none(client, "no key opens what is not there", |client| {
        client.does("void document.activeElement.blur()");
        for key in ["/", "Control+K", "Meta+K", "n", "Control+Shift+L"] {
            client.press_on(&the_page(), key);
            client.stands_still();
            client.has("document.querySelector('[role=dialog]') === null", true);
        }
        client.has(headings(), [TOPICS, SINCE, BETWEEN, NOTES, DECIDED]);
    });
    step_that_adds_none(client, "what is between them and the notes are asked for when they are shown", |client| {
        assert!(!asks_since(client, heard, "quiet words") && !asks_since(client, heard, "Send the chart"));
        client.does(&format!("{}[2].click()", show_buttons()));
        client.shows("Ines is tired of quiet words. Someone is worse.");
        assert!(!asks_since(client, heard, "Send the chart") && !asks_since(client, heard, "Drew the map"));
        client.does(&format!("{}[1].click()", show_buttons()));
        client.shows("Send the chart");
        assert!(!asks_since(client, heard, "Drew the map"), "nor is what was done, until it is asked for");
        client.does(&format!("{}[0].click()", show_buttons()));
        client.shows("Ines: Drew the map");
        client.until(&format!("document.activeElement.textContent === {SINCE:?}"));
        client.has(script(&format!("{NOTES_BOX} === undefined")).called("they are text and no box"), true);
        client
            .has("[...document.querySelectorAll('main button')].some((at) => at.textContent.trim() === 'Sent')", false);
    });
    step_that_adds_none(client, "a topic that names no one is ticked, and one that does is no box", |client| {
        let boxes = "[...document.querySelectorAll('main input[type=checkbox]')].map((at) => (at.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' '))";
        let boxes = client.waits_for(boxes, "with \"The rota\"", |boxes| boxes.to_string().contains("The rota"));
        assert!(!boxes.to_string().contains("someone"), "{boxes}");
        client.choose("checkbox", "The rota");
        done(client, "Talked about: The rota");
        assert!(s.read(&path).contains("- [x] The rota"));
        assert!(!s.read(&path).contains("someone"));
        client.shows("Ines is tired of quiet words. Someone is worse.");
    });
    step_that_adds_none(client, "what others write there comes by itself", |client| {
        s.write(&path, &s.read(&path).replace("Noor rests", "Noor rows"));
        never_says(client, "Someone rows", &["Noor"]);
    });
    step_that_adds_none(client, "going to another page ends it", |client| {
        client.follow("Route planner");
        client.shows("Someone will read it, says");
        shows_nothing_private(client);
        client.offers("button", "Capture");
    });
    step_to_nothing(client, "back at its address it is not there, and is again when it is asked for", |client| {
        client.back();
        client.shows(NOTHING_HERE);
        from_the_eye(client, PRIVACY_ON, THIS_PAGE);
        client.until(&format!("{}.length === 3", show_buttons()));
    });
    step_to_nothing(client, "a reload ends it too", |client| {
        client.reload();
        client.shows(NOTHING_HERE);
        client.offers("button", PRIVACY_ON);
        shows_nothing_private_but_the_address(client);
    });
}

#[track_caller]
fn shows_nothing_private_but_the_address(client: &mut Client) {
    holds_no_private_word(client, "document.title + '\\n' + document.documentElement.outerHTML");
}

#[test]
fn ac190f_ac190g_every_open_window_hides_at_once_with_no_reload_and_going_back_brings_nothing_private() {
    let s = store();
    let web = s.serve(&[]);
    let (client, other) = (&mut opened(&s, &web), &mut s.client());
    other.open_let_in_as(client, web.origin());
    let mut heard = 0;

    step(client, "private pages are read one after the other, each by a link", |client| {
        client.follow("Harbour weekly");
        client.shows("The buoys");
        client.follow("All meetings");
        client.shows("Every week");
        client.follow("Noor Haddad");
        client.shows("A raft of worries.");
        client.does("window.isTheSame = true");
        heard = client.traffic().len();
    });
    step(other, "another window turns it on", |other| {
        other.shows(THE_DAY);
        other.press_on(&the_page(), HIDES);
        other.shows("Next: ask someone to read the draft");
        shows_nothing_private(other);
    });
    step_that_complains(client, "this one shows no private word from then on", &["404"], |client| {
        client.shows("Next: ask someone to read the draft");
        is_on(client, "/");
        is_told_nothing_since(client, heard);
    });
    step_to_nothing(client, "nor does going back through each of them", |client| {
        for _ in 0..2 {
            client.back();
            client.shows(NOTHING_HERE);
            shows_nothing_private_but_the_address(client);
        }
        client.back();
        client.shows("Next: ask someone to read the draft");
        client.has(script("window.isTheSame").called("with no reload"), true);
        is_told_nothing_since(client, heard);
    });
    step_that_adds_none(client, "a capture is kept and says Captured alone", |client| {
        client.choose("button", "Capture");
        client.shows(CAPTURED);
        client.type_on(&field(CAPTURED), "A word of the harbour");
        client.press_on(&field(CAPTURED), "Control+Enter");
        done(client, "Captured");
        #[expect(clippy::disallowed_methods, reason = "it says Captured, and an undo or a link would be on that line")]
        let leaves = client.leaves();
        assert!(!leaves.iter().any(|leaf| leaf == "Undo" || leaf == "Show the Inbox"), "{leaves:?}");
        assert_eq!(files(&s).iter().filter(|file| file.starts_with("raw/inbox/") && file.ends_with(".md")).count(), 2);
    });
    step_that_adds_none(client, "turned off here, it is off in the other window too", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        other.shows("Next: ask Noor to read the draft");
        other.offers("button", PRIVACY);
    });
}

const LINES: &str = "document.querySelector('[data-news]') !== null";

#[test]
fn ac190b_ac190f_a_line_that_stands_an_answer_on_its_way_and_every_private_screen_are_gone_once_it_is_on() {
    let s = store();
    let task = owes(&s, "Send Ines the chart");
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);

    step(client, "the lines that name a private page and a task leave with them", |client| {
        at(client, &web, NOOR, "A raft of worries.");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.follow("Route planner");
        client.shows("Noor will read it, says");
        s.write(INES, &(s.read(INES) + "\nMore of it.\n"));
        client.until(LINES);
        client.shows("ines-carvalho");
        client.press_on(&the_page(), HIDES);
        client.shows("Someone will read it, says");
        client.stands_still();
        shows_nothing_private(client);
        client.press_on(&the_page(), HIDES);
        client.shows("Noor will read it, says");
        at(client, &web, INES, "Takes salt in the tea.");
        client.choose("button", "Sent: Send Ines the chart");
        client.shows("Sent: Send Ines the chart");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.shows("Sent: Send Ines the chart");
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask someone to read the draft");
        client.stands_still();
        shows_nothing_private(client);
        never_says(client, "Next: ask someone to read the draft", &["Undo"]);
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
    });
    step_that_complains(client, "an answer asked for before is not drawn when it comes after", &["404"], |client| {
        client.hold_answers("/api/page");
        client.follow("Harbour weekly");
        client.until(&format!("decodeURIComponent(location.pathname) === '/{}'", path_of_meeting(GROUP, TODAY)));
        client.press_on(&the_page(), HIDES);
        client.offers("button", PRIVACY_ON);
        client.let_answers_come();
        client.shows("Next: ask someone to read the draft");
        client.stands_still();
        shows_nothing_private(client);
    });
    let lists = ["lists/people", "lists/meetings", "lists/reviews", "lists/inbox", "lists/tasks"].map(str::to_owned);
    for address in lists.into_iter().chain([format!("tasks/{task}")]) {
        step_that_complains(
            client,
            "turned on over another private screen, the app goes to the day",
            &["404"],
            |client| {
                client.press_on(&the_page(), HIDES);
                client.offers("button", PRIVACY);
                client.goto(&format!("{}/{address}", web.origin()));
                client.until("[...document.querySelectorAll('h1')].some((at) => at.checkVisibility())");
                client.stands_still();
                client.press_on(&the_page(), HIDES);
                client.shows("Next: ask someone to read the draft");
                client.has(text_of(PATH).called(address), "/");
                shows_nothing_private(client);
            },
        );
    }
}

const NOT_ASKED_TO_HIDE: &str = "(() => {
    const asks = globalThis.fetch;
    globalThis.fetch = (to, how) =>
        String(to).endsWith('/api/privacy') && how?.method === 'POST' ? Promise.reject(new TypeError('gone')) : asks(to, how);
    return true;
})()";

#[test]
fn ac190a_ac190f_when_pinax_does_not_hear_that_it_is_to_hide_the_eye_does_not_say_that_it_does() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened_wide(&s, &web);
    step(client, "it says that it has stopped, and the eye is open", |client| {
        client.shows("ask Noor to read the draft");
        client.does(NOT_ASKED_TO_HIDE);
        client.press_on(&the_page(), HIDES);
        client.shows("Pinax has stopped");
        client.offers("button", PRIVACY);
    });
}

const WORDS: &str = "[...document.querySelectorAll('[role=dialog] textarea')].map((at) => at.value)";

#[test]
fn ac190a_ac190g_over_an_open_box_the_keys_put_it_away_with_its_words_which_are_there_when_it_is_off() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);
    step_that_complains(
        client,
        "over a box about a private page, the box goes and its words are drawn nowhere",
        &["404"],
        |client| {
            at(client, &web, NOOR, "A raft of worries.");
            client.choose("button", "Capture");
            client.shows(CAPTURED);
            client.type_on(&field(CAPTURED), "Ask about the raft of worries");
            client.press_on(&field(CAPTURED), HIDES);
            client.shows("Next: ask someone to read the draft");
            client.stands_still();
            client.has(WORDS, json!([]));
            shows_nothing_private(client);
        },
    );
    step_that_adds_none(client, "opened while it is on, it is empty, is about nothing and is kept", |client| {
        client.choose("button", "Capture");
        client.until(&format!("JSON.stringify({WORDS}) === '[\"\"]'"));
        client.shows("Nothing in particular");
        client.type_on(&field(CAPTURED), "The mast");
        client.press_on(&field(CAPTURED), "Control+Enter");
        done(client, "Captured");
    });
    step_that_adds_none(client, "turned off, the words are there to be captured", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        client.until(&format!("JSON.stringify({WORDS}) === '[\"Ask about the raft of worries\"]'"));
        client.press_on(&field(CAPTURED), "Control+Enter");
        client.shows("Captured");
        let kept = files(&s).into_iter().filter(|path| path.starts_with("raw/inbox/")).map(|path| s.read(&path));
        assert!(kept.collect::<String>().contains("Ask about the raft of worries"));
    });
}

#[test]
fn ac190g_notes_not_kept_yet_wait_undrawn_and_are_kept_when_asked() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);
    let path = path_of_meeting(GROUP, TODAY);
    at(client, &web, &path, TOPICS);
    client.fill(NOTES, "Noor is far too slow.");
    step_that_complains(client, "hidden, they are nowhere in the window and nothing is written", &["404"], |client| {
        client.press_on(&field(NOTES), HIDES);
        client.shows("Next: ask someone to read the draft");
        shows_nothing_private(client);
        assert!(!s.read(&path).contains("too slow"));
    });
    step_that_adds_none(client, "turned off, they are in their box and are kept", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        client.follow("Harbour weekly");
        client.until(&format!("{NOTES_BOX}?.value === 'Noor is far too slow.'"));
        client.focuses(&field(NOTES));
        client.press_on(&field(NOTES), "Control+Enter");
        client.until(&format!("!{NOTES_BOX}.closest('section').innerText.includes('Saving')"));
        client.shows("Saved");
        assert!(s.read(&path).contains("Noor is far too slow."));
    });
}

fn heard_on(stream: &str) -> String {
    format!(
        "new Promise((said) => {{
            const heard = [];
            const socket = new WebSocket(`ws://${{location.host}}{stream}`, ['pinax', sessionStorage.getItem('pinax.token')]);
            socket.binaryType = 'arraybuffer';
            const ends = () => said(heard);
            socket.addEventListener('message', (told) => {{
                heard.push(typeof told.data === 'string' ? told.data : new TextDecoder().decode(told.data));
                socket.close();
            }});
            socket.addEventListener('close', ends);
        }})"
    )
}

const SESSION: &str = "document.querySelector('[aria-label=\"Agent sessions\"]')";

#[test]
fn ac190b_ac213e_an_open_session_is_hidden_and_goes_on_and_none_is_started_or_shown_until_it_is_off() {
    let s = store_of(Sandbox::new().at(NOW).with_hc());
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);
    let mut heard = 0;
    step(client, "a session runs beside a page that is private, and one beside a page that is shown", |client| {
        for (path, says) in [(NOOR, "A raft of worries."), (ROUTE, "Noor will read it, says")] {
            at(client, &web, path, says);
            client.choose("button", "Start a session");
            client.shows("ready");
        }
        client.waits_for(&heard_on("/api/sessions"), "with both, while nothing is hidden", |said| {
            let said = said.to_string();
            said.contains("t1") && said.contains("t2")
        });
        heard = client.traffic().len();
    });
    step_that_complains(
        client,
        "it is hidden with what is private, and nothing says there is one",
        &["404"],
        |client| {
            client.press_on(&the_session(), HIDES);
            client.shows("Someone will read it, says");
            client.until(&format!("{SESSION} === null"));
            never_says(client, "Someone will read it, says", &["session", "Session"]);
            client.follow("Pinax");
            never_says(client, THE_DAY, &["Start a session"]);
            for stream in ["/api/sessions", "/api/session?at=t1&cols=80&rows=24", "/api/session?at=t2&cols=80&rows=24"]
            {
                client.has_by_then(
                    THE_DAY,
                    script(&heard_on(stream)).called(format!("{stream} says nothing")),
                    json!([]),
                );
            }
            is_told_nothing_since(client, heard);
            let told = client.traffic().into_iter().skip(heard).filter(|heard| heard.body.contains("hc attach"));
            assert_eq!(told.count(), 0, "no session is told");
        },
    );
    let mut app = web.asked_beside(&s, client);
    for at in [
        "/api/session?from=projects/route.md&cols=80&rows=24",
        "/api/session/end?at=t1",
        "/api/session/page?at=t1&to=projects/route.md",
        "/api/session/prepare?at=t1&for=resources/n-abc123.md",
    ] {
        assert_eq!(app.answer("POST", at, "").status, 404, "{at}");
    }
    assert_eq!(s.terminals().len(), 2, "both go on, and are the only ones");
    step_that_adds_none(client, "turned off, it can be shown again as it stands", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        client.follow("Route planner");
        client.choose("button", "Show the session");
        client.shows("ready");
    });
    step_that_adds_none(
        client,
        "a large one goes with its dialog, and is beside the page when shown again",
        |client| {
            let large = "document.querySelector('[role=dialog] .xterm') !== null";
            client.choose("button", "Open it large");
            client.until(large);
            client.press_on(&the_session(), HIDES);
            client.shows("Someone will read it, says");
            client.until(&format!("{SESSION} === null && document.querySelector('[role=dialog]') === null"));
            client.press_on(&the_page(), HIDES);
            client.choose("button", "Show the session");
            client.shows("ready");
            client.has(large, false);
        },
    );
}

#[test]
fn ac221a_no_meeting_is_prepared_with_an_agent_while_what_is_private_is_hidden_or_one_is_shown_alone() {
    let s = store_of(Sandbox::new().at(NOW).with_hc());
    let web = s.serve(&[]);
    let client = &mut opened_wide(&s, &web);
    let path = path_of_meeting(ONE, TODAY);
    step_that_adds_none(client, "shown alone it has what moved, and no button", |client| {
        at(client, &web, &path, SINCE);
        client.offers("button", PREPARE);
        from_the_eye(client, PRIVACY, ONLY_THIS);
        client.offers("button", PRIVACY_ON);
        client.until(&format!("{}.length === 3", show_buttons()));
        never_says(client, SINCE, &[PREPARE, "session"]);
        client.does(&format!("{}[0].click()", show_buttons()));
        never_says(client, "Nothing new on the work of this meeting.", &[PREPARE]);
    });
    step_to_nothing(client, "hidden, the page is not there and nothing offers it", |client| {
        client.reload();
        client.shows(NOTHING_HERE);
        never_says(client, NOTHING_HERE, &[PREPARE]);
    });
}

const HOLDS_THE_MEETING: &str = "void (() => {
    const asks = globalThis.fetch;
    globalThis.held = [];
    globalThis.fetch = async (...of) => {
        if (!String(of[0]?.url ?? of[0]).includes('/api/alone')) return asks(...of);
        const letCome = new Promise((comes) => globalThis.held.push(comes));
        const answer = await asks(...of);
        await letCome;
        return answer;
    };
})()";

#[test]
fn ac234d_the_keyboard_is_on_the_heading_of_the_part_it_showed_and_stays_there_once_it_is_drawn() {
    let s = store();
    owes(&s, "Send the chart");
    s.resolved(&json!([finished("11111111", "Drew the map", &["i-wait", "ines-carvalho"], "", "2026-12-06")]));
    let web = s.serve(&[]);
    let path = path_of_meeting(ONE, TODAY);
    let client = &mut opened_wide(&s, &web);
    step_that_adds_none(client, "it is shown alone", |client| {
        at(client, &web, &path, TOPICS);
        from_the_eye(client, PRIVACY, ONLY_THIS);
        client.until(&format!("{}.length === 3", show_buttons()));
        client.does(HOLDS_THE_MEETING);
    });
    let parts = [
        ("what moved, while another writes", SINCE, "Ines: Drew the map", "The buoys"),
        ("what is between them, while another writes", BETWEEN, "Send the chart", "The ropes"),
        ("the notes, while another writes", NOTES, "Ines is tired of quiet words.", "The lamps"),
    ];
    for (name, part, holds, written) in parts {
        step_that_adds_none(client, name, |client| {
            let is_show = format!("{FOCUSED} === {SHOW:?}");
            tab_to(client, &is_show);
            client.does("void (globalThis.held = [])");
            client.press_on(&focus_where(&is_show), "Enter");
            client.until("globalThis.held.length === 1");
            client.has(script(FOCUSED).called("the focus, before the part is drawn"), part);
            s.write(&path, &s.read(&path).replace("## Topics\n", &format!("## Topics\n- [ ] {written}\n")));
            client.until("globalThis.held.length === 2");
            client.does("globalThis.held[0]()");
            client.stands_still();
            client.does("void (globalThis.held.push = (comes) => comes())");
            client.does("globalThis.held[1]()");
            client.shows(written);
            client.has_by_then(holds, script(FOCUSED).called("the focus"), part);
            let again = format!("{written}, again");
            s.write(&path, &s.read(&path).replace(&format!("- [ ] {written}\n"), &format!("- [ ] {again}\n")));
            client.has_by_then(&again, script(FOCUSED).called("the focus, once it is drawn again"), part);
        });
    }
}

const OVERFLOWS: &str = "document.documentElement.scrollWidth - document.documentElement.clientWidth";

const IN_THE_MENU: &str = "document.activeElement?.closest('[role=menu]') !== null";

fn presses_until(client: &mut Client, key: &str, words: &str) {
    client.until(IN_THE_MENU);
    let is_there = format!("{IN_THE_MENU} && {FOCUSED}.includes({words:?})");
    #[expect(
        clippy::disallowed_methods,
        reason = "a walk of the menu: the key goes from wherever the focus is, and has moved it once it is answered"
    )]
    for _ in 0..5 {
        if client.eval(&is_there) == true {
            return client.press_on(&focus_where(&is_there), "Enter");
        }
        client.press(key);
    }
    panic!("the keyboard does not come to {words:?}");
}

const NAME_OF_THE_FOCUSED: &str = "(() => {
    const at = document.activeElement;
    const named = (at.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' ');
    return at.getAttribute('aria-label') ?? (named.trim() || at.textContent.trim());
})()";

#[test]
fn ac190h_it_is_done_with_the_keyboard_alone_and_reads_well_in_both_shapes() {
    let s = store();
    owes(&s, "Send the chart");
    let web = s.serve(&[]);
    let path = path_of_meeting(ONE, TODAY);
    let is_eye = |name: &str| format!("({NAME_OF_THE_FOCUSED}) === {name:?}");
    let client = &mut s.client();
    for (n, shape) in SHAPES.into_iter().enumerate() {
        if n == 0 {
            client.open_as(web.address(), shape.0, (shape.1, 900));
        } else {
            let kept = "sessionStorage.length > 0 && JSON.stringify(sessionStorage)";
            let kept = client.waits_for(kept, "kept", Value::is_string);
            client.open_as(web.origin(), shape.0, (shape.1, 900));
            client.does(&format!("void Object.assign(sessionStorage, JSON.parse({kept}))"));
            client.reload();
        }
        client.shows(THE_DAY);
        at(client, &web, &path, TOPICS);
        tab_to(client, &is_eye(PRIVACY));
        client.press_on(&focus_where(&is_eye(PRIVACY)), "Enter");
        client.until(IN_THE_MENU);
        let audit = client.audit();
        assert_eq!(broken(&audit), json!([]), "the menu of the eye, in {} at {}", shape.0, shape.1);
        client.has(script(OVERFLOWS).called(format!("the menu of the eye, in {} at {}", shape.0, shape.1)), 0);
        presses_until(client, "ArrowDown", ONLY_THIS);
        client.until(&format!("{}.length === 3", show_buttons()));
        client.until(&is_eye(PRIVACY_ON));
        reads_well(client, "a meeting alone", shape);
        for left in [2, 1, 0] {
            let is_show = format!("{FOCUSED} === {SHOW:?}");
            tab_to(client, &is_show);
            client.press_on(&focus_where(&is_show), "Enter");
            client.until(&format!("{}.length === {left}", show_buttons()));
        }
        client.shows("Send the chart");
        reads_well(client, "a meeting alone with all it holds", shape);
        client.does("void document.activeElement.blur()");
        tab_to(client, &is_eye(PRIVACY_ON));
        client.press_on(&focus_where(&is_eye(PRIVACY_ON)), "Enter");
        presses_until(client, "ArrowDown", SHOW_ALL);
        client.shows("Close the meeting");
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask someone to read the draft");
        reads_well(client, "the day with what is private hidden", shape);
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
    }
}
