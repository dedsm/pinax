use std::fs;

use pinax_spec::changing::answers;
use pinax_spec::filmed::{DAY, store};
use pinax_spec::inbox::is_there;
use pinax_spec::site::{SHORTCUTS, Site, address};
use pinax_spec::waiting::{Part, at, field, script, text_of, the_page, the_session};
use pinax_spec::walking::step;
use pinax_spec::{Client, path_of_meeting};
use serde_json::json;

const ANYWHERE: &str = "Anywhere";

const IN_ONE_PLACE: &str = "In one place";

const NOT_WHILE_TYPING: &str = "not while you type in a box or use a session's screen";

const KEYS_SHOWN: &str = "(() => {
    let part = '';
    const rows = [];
    for (const at of document.querySelectorAll('main h2, main table')) {
        if (at.matches('h2')) part = at.innerText.trim();
        else for (const row of at.tBodies[0].rows) {
            const [keys, does, where] = row.cells;
            rows.push([part, [...keys.querySelectorAll('kbd')].map((key) => key.innerText).join(' or '), does.innerText, where.innerText.replaceAll('’', \"'\")]);
        }
    }
    return rows;
})()";

const TOLD: &str =
    "[...document.querySelectorAll('[aria-keyshortcuts]')].map((at) => at.getAttribute('aria-keyshortcuts'))";

const NO_BOX: &str = "document.querySelector('[role=dialog]') === null";

const CHOSEN_ROW: &str =
    "document.querySelector('[role=dialog] [role=option][aria-selected=true]')?.innerText.split('\\n')[0].trim()";

const FOUND_FOR_PLAN: &str = "(() => {
    const rows = [...document.querySelectorAll('[role=dialog] [role=option]')];
    return rows.length > 2 && rows.every((row) => row.innerText.includes('plan'));
})()";

const ITS_AGENT_WAITS: &str =
    "document.querySelector('[aria-label=\"Agent sessions\"] .xterm-rows')?.innerText.includes('>')";

const IN_THE_SESSION: &str = "document.activeElement.matches('[aria-label=\"Agent sessions\"] textarea')";

struct Shortcuts(Vec<[String; 4]>);

impl Shortcuts {
    #[track_caller]
    fn of(&self, part: &str, does: &str, place: &str) -> Vec<String> {
        let is_it = |row: &&[String; 4]| row[0] == part && row[2].contains(does) && row[3].contains(place);
        let found: Vec<_> = self.0.iter().filter(is_it).collect();
        assert_eq!(found.len(), 1, "one row of {part} that does {does:?} where it says {place:?}: {:?}", self.0);
        found[0][1].split(" or ").map(as_pressed).collect()
    }
}

fn as_pressed(key: &str) -> String {
    key.replace("Ctrl", "Control")
        .replace("Cmd", "Meta")
        .replace("Down arrow", "ArrowDown")
        .replace("Up arrow", "ArrowUp")
}

#[track_caller]
fn of_the_page(client: &mut Client) -> Shortcuts {
    Site::built().opened(client, &address(SHORTCUTS), "light", (1440, 900));
    client.offers("heading", "Keyboard shortcuts");
    let part = "document.querySelector('nav[aria-label=Main] a[aria-current=page]').closest('details').querySelector('summary').innerText.trim()";
    client.has(part, "Reference");
    let anywhere = ["/ or Ctrl+K or Cmd+K", "n", "Ctrl+Z or Cmd+Z", "Ctrl+Shift+H"].map(|keys| (ANYWHERE, keys));
    let in_one_place = [
        "Ctrl+Enter or Cmd+Enter",
        "Enter",
        "Down arrow",
        "Up arrow",
        "Enter",
        "Enter or Space",
        "Ctrl+Shift+L",
        "Shift+Enter",
        "Ctrl+Shift+C",
        "Ctrl+Shift+N",
    ]
    .map(|keys| (IN_ONE_PLACE, keys));
    let wanted = [&anywhere[..], &in_one_place].concat();
    let rows = script(KEYS_SHOWN).called("the keys of the page");
    let rows = rows.map(|rows| serde_json::from_value::<Vec<[String; 4]>>(rows).expect("the keys of the page"));
    let rows = client.waits_for(rows, &format!("each key, once in its place, {wanted:?}"), |rows| {
        rows.iter().map(|row| (row[0].as_str(), row[1].as_str())).eq(wanted.iter().copied())
    });
    assert_eq!(client.complaints(), Vec::<String>::new());
    Shortcuts(rows)
}

fn finding() -> Part {
    at("[role=dialog] input[role=combobox]")
}

#[test]
fn ac187a_ac197g_ac213h_each_key_of_the_page_of_shortcuts_does_what_the_page_says_where_it_says() {
    let s = store();
    let web = s.serve(&[]);
    let page = of_the_page(&mut s.client());
    let find = page.of(ANYWHERE, "Find a page", NOT_WHILE_TYPING);
    let capture = page.of(ANYWHERE, "Capture", &format!("{NOT_WHILE_TYPING}, nor with a box or a menu open"));
    let undo = page.of(ANYWHERE, "Undo", NOT_WHILE_TYPING);
    let hide = page.of(ANYWHERE, "Hide what is private", "while you type and in a session's screen too");
    let keep = page.of(IN_ONE_PLACE, "Keep what is written", "several lines");
    let keep_the_line = page.of(IN_ONE_PLACE, "Keep what is written", "one line");
    let next = page.of(IN_ONE_PLACE, "next page", "Find a page");
    let previous = page.of(IN_ONE_PLACE, "page before", "Find a page");
    let open = page.of(IN_ONE_PLACE, "Open the page", "Find a page");
    let finish = page.of(IN_ONE_PLACE, "Finish the task", "button");
    let leave = page.of(IN_ONE_PLACE, "Leave", "session's screen");
    let new_line = page.of(IN_ONE_PLACE, "new line", "session's screen");
    page.of(IN_ONE_PLACE, "Copy what is selected", "session's screen");
    let control_n = page.of(IN_ONE_PLACE, "Send the program Ctrl+N", "session's screen in the Pinax app");
    let client = &mut s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows(DAY);

    let hides_and_shows = |client: &mut Client, on: &Part| {
        client.press_on(on, &hide[0]);
        client.shows("Someone runs the January planning");
        client.offers("button", "Privacy, on");
        client.press_on(&the_page(), &hide[0]);
        client.shows("Bo runs the January planning");
        client.offers("button", "Privacy");
    };
    step(client, "a control tells a screen reader the keys the page has", |client| {
        client.has(TOLD, json!([find.join(" "), capture.join(" "), hide.join(" ")]));
    });
    step(client, "a page is found, chosen and opened", |client| {
        for key in &find {
            client.press_on(&the_page(), key);
            client.press_on(&finding(), "Escape");
            client.until(NO_BOX);
        }
        client.press_on(&the_page(), &find[0]);
        client.type_on(&finding(), "plan");
        client.until(FOUND_FOR_PLAN);
        let first = client.until(CHOSEN_ROW);
        client.press_on(&finding(), &next[0]);
        client.until(&format!("{CHOSEN_ROW} !== {first}"));
        client.press_on(&finding(), &previous[0]);
        client.until(&format!("{CHOSEN_ROW} === {first}"));
        client.press_on(&finding(), &open[0]);
        client.until(NO_BOX);
        client.offers("heading", first.as_str().expect("a title"));
    });
    step(client, "what is written in a box of several lines is kept, and undone", |client| {
        for (keeps, undoes) in keep.iter().zip(&undo) {
            let words = field("What is it?");
            client.press_on(&the_page(), &capture[0]);
            client.type_on(&words, "Mend the sail");
            client.press_on(&words, "Enter");
            client.type_on(&words, "and the mast");
            client.has_value(&words, "Mend the sail\nand the mast");
            client.press_on(&words, keeps);
            answers(client, "Captured");
            client.until(NO_BOX);
            let kept = s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/")).map(|path| s.read(&path));
            let is_whole = |text: &String| text.contains("Mend the sail") && text.contains("and the mast");
            assert_eq!(kept.filter(is_whole).count(), 1, "both lines, in one note");
            client.does("void document.activeElement.blur()");
            client.press_on(&the_page(), undoes);
            answers(client, "Undone");
        }
    });
    step(client, "so it is in a meeting's notes and in why something was decided", |client| {
        client.follow("Pinax");
        client.opens("1:1 with Ines");
        client.fill("Notes", "Bo takes the first week.");
        client.press_on(&field("Notes"), &keep[0]);
        client.shows("Saved");
        for (what, key) in [("Bo covers the nights", &keep[0]), ("Ravi covers the days", &keep[1])] {
            client.choose("button", "Add a decision");
            client.fill("What was decided?", what);
            client.fill("Why?", "It is quiet then");
            client.press_on(&field("Why?"), "Enter");
            client.type_on(&field("Why?"), "and the tide is low");
            client.press_on(&field("Why?"), key);
            client.until(NO_BOX);
            client.shows(what);
            let held = s.read(&path_of_meeting("n-2cb487", "2026-12-24"));
            assert!(held.contains(what) && held.contains("and the tide is low"), "{held}");
        }
    });
    step(client, "what is written in a box of one line is kept", |client| {
        client.choose("button", "Add a decision");
        client.fill("What was decided?", "The crane is seen in May");
        client.press_on(&field("What was decided?"), &keep_the_line[0]);
        client.until(NO_BOX);
        client.shows("The crane is seen in May");
        client.choose("button", "Close the meeting");
        client.fill("You meet again on", "2027-01-05");
        client.press_on(&field("You meet again on"), &keep_the_line[0]);
        client.shows("Meeting closed");
        client.until(NO_BOX);
        assert!(is_there(&s, &path_of_meeting("n-2cb487", "2027-01-05")), "the day that was chosen");
        client.goto(&format!("{}/lists/tasks", web.origin()));
        for (text, label) in [("Order the gloves", "What is to be done?"), ("Order the boots", "Due")] {
            client.choose("button", "New task");
            client.fill("What is to be done?", text);
            client.fill("Due", "2027-02-01");
            client.fill(label, if label == "Due" { "2027-02-02" } else { text });
            client.press_on(&field(label), &keep_the_line[0]);
            client.shows(&format!("Task added: {text}"));
            client.until(NO_BOX);
        }
    });
    step(client, "a task is finished once by a key held down on its button", |client| {
        let done = || fs::read_dir(s.tasks_folder().join("done")).map_or(0, Iterator::count);
        for (n, key) in finish.iter().enumerate() {
            assert_eq!(done(), n);
            let first = "[...document.querySelectorAll('main [data-row]')].find((row) => row.innerText.includes('Order the')).querySelector('[data-settles]').dataset.settles";
            let first = client.waits_for(text_of(first), "the first task to finish", |first| !first.is_empty());
            let button = at(&format!("[data-settles={first:?}]"));
            client.focuses(&button);
            client.is_focused(&button);
            #[expect(clippy::disallowed_methods, reason = "a key held down repeats wherever the focus goes")]
            {
                client.holds(key);
                if key == "Enter" {
                    client.until(&format!(
                        "document.activeElement.dataset.settles && document.activeElement.dataset.settles !== {first:?}"
                    ));
                }
                for _ in 0..3 {
                    client.holds(key);
                }
                client.lets_go(key);
            }
            client.has_so_many(&button, 0);
            client.stands_still();
            assert_eq!(done(), n + 1, "{key} finishes one");
        }
    });
    step(client, "a session's screen is left, and has the other keys while it is in front", |client| {
        client.goto(&format!("{}/projects/route.md", web.origin()));
        client.choose("button", "Start a session");
        client.until(ITS_AGENT_WAITS);
        for key in find.iter().chain(&capture).chain(&undo) {
            client.press_on(&the_session(), key);
        }
        client.does("new Promise(requestAnimationFrame)");
        #[expect(
            clippy::disallowed_methods,
            reason = "the keys were sent and a frame was drawn since: a box they open is there"
        )]
        let go_to_the_session = client.eval(&format!("{NO_BOX} && {IN_THE_SESSION}"));
        assert_eq!(go_to_the_session, true, "they go to the session");
        client.press_on(&the_session(), &new_line[0]);
        client.shows("^[");
        client.press_on(&the_session(), &control_n[0]);
        client.shows("^N");
        hides_and_shows(client, &the_session());
        client.choose("button", "Show the session");
        client.press_on(&the_session(), &leave[0]);
        client.until(&format!("!{IN_THE_SESSION}"));
        client.press_on(&the_page(), &find[0]);
        client.is_focused(&finding());
    });
    step(
        client,
        "what is private is hidden and shown while typing, when no other key of the app's is read",
        |client| {
            for key in [&find[0], &capture[0]] {
                client.press_on(&finding(), key);
            }
            client.has_value(&finding(), "/n");
            hides_and_shows(client, &finding());
        },
    );
}
