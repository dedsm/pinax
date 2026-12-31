use pinax_spec::changing::{FOCUSED, commits, done, stopped, tab_to};
use pinax_spec::inbox::{ROUTE, SAIL};
use pinax_spec::milestones_shown::{HELD, NONE_YET, planned, with};
use pinax_spec::page_read::joined;
use pinax_spec::reading::{SHAPES, under};
use pinax_spec::waiting::{Reading, field, focus_where, named, script, texts, the_box, the_page};
use pinax_spec::walking::step;
use pinax_spec::work_changed::{FOOT, JIB, KEEL, is_clean, puts, saved, starts, store_of, to, to_page, undone};
use pinax_spec::{Client, Sandbox};
use serde_json::json;

const MILESTONES: &str = "Milestones";

const ADD: &str = "Add a milestone";

const WHAT: &str = "What is reached";

const DAY: &str = "By which day";

const REACHED: &str = "Reached: Two ports live";

const REOPEN: &str = "Reopen: Two ports live";

fn opened(s: &Sandbox, client: &mut Client, web: &pinax_spec::Serving<'_>, shape: (&str, u32)) {
    starts(client, web, shape);
    client.goto(&format!("{}/{ROUTE}", web.origin()));
    client.offers("heading", "Route planner");
    assert!(s.read(ROUTE).contains("Two ports live"));
}

fn no_box(client: &mut Client) {
    client.until("document.querySelector('[role=dialog]') === null");
}

fn in_the_box() -> Reading<Vec<String>> {
    texts(
        "[...document.querySelectorAll('[role=dialog] :is(h1, label, button)')].filter((at) => at.checkVisibility())
            .map((at) => at.textContent.trim()).filter((text) => text !== '')",
    )
}

fn pressable() -> Reading<Vec<String>> {
    texts(
        "(() => {
            const head = [...document.querySelectorAll('main h2')].find((at) => at.textContent === 'Milestones');
            return [...(head?.closest('section').querySelectorAll('button') ?? [])].map((at) => at.textContent.trim());
        })()",
    )
}

const PROGRESS: &str = "document.querySelector('main [role=progressbar]').getAttribute('aria-valuenow')";

#[test]
fn ac265a_ac265b_ac265c_ac265d_milestones_are_reached_added_and_dated_on_their_page_each_with_its_line_and_undo() {
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let client = &mut s.client();
    let start = commits(&s);

    step(client, "each row has its day and what is done with it at its end", |client| {
        opened(&s, client, &web, SHAPES[0]);
        client.has(
            joined(MILESTONES),
            [
                "The keel is laid 28 December 2025 Reopen",
                "Two ports live 15 January Reached",
                "Three ports live 29 January Reached",
                "Paint her No day Reached",
            ],
        );
        client.shows("1 of 4 reached");
        let pressed = ["Reopen", "15 January", "Reached", "29 January", "Reached", "No day", "Reached", ADD];
        client.has(pressable(), pressed);
        client.waits_for(under(MILESTONES), "with the button last", |said| said.last().is_some_and(|last| last == ADD));
        is_clean(client, "the milestones", SHAPES[0]);
        let ends = "[...document.querySelectorAll('main ol li')].filter((at) => at.querySelector('button'))
            .map((at) => Math.round([...at.querySelectorAll('button')].at(-1).getBoundingClientRect().right))";
        client.waits_for(script(ends).called("where the rows end"), "one line", |ends| {
            let ends = ends.as_array().expect("a list");
            ends.len() == 4 && ends.iter().all(|end| *end == ends[0])
        });
    });
    step(client, "one is reached, and the count, the bar and the line at the foot say it", |client| {
        client.has(PROGRESS, "25");
        client.choose("button", REACHED);
        done(client, "Two ports live: reached.");
        client.until(&format!("{FOOT}('Two ports live: reached.')"));
        client.shows("2 of 4 reached");
        client.has(PROGRESS, "50");
        client.is_focused(&named("button", REOPEN));
        assert!(saved(&s, ROUTE).contains("- [x] 2026-01-15 — Two ports live"), "{}", saved(&s, ROUTE));
        client.gone("Changed just now");
    });
    step(client, "it is not, once that is undone, and one that was is opened again", |client| {
        undone(client);
        client.shows("1 of 4 reached");
        client.offers("button", REACHED);
        client.choose("button", "Reopen: The keel is laid");
        done(client, "The keel is laid: not reached any more.");
        client.shows("0 of 4 reached");
        client.offers("button", "Reached: The keel is laid");
        assert_eq!(commits(&s), start + 3);
    });
    step(client, "another day is asked for alone, and the milestone stays where it is", |client| {
        client.choose("button", "15 January: Two ports live");
        client.has(in_the_box(), ["Two ports live", DAY, "Cancel", "Save"]);
        client.has_value(&field(DAY), "2026-01-15");
        is_clean(client, "the box of a day", SHAPES[0]);
        client.fill(DAY, "2026-02-05");
        client.choose("button", "Save");
        done(client, "Two ports live: moved to 5 February.");
        no_box(client);
        client.waits_for(joined(MILESTONES), "with the second on its new day", |rows| {
            rows.get(1).is_some_and(|row| row == "Two ports live 5 February Reached")
        });
    });
    step(client, "one with no day is given one, and none is no day", |client| {
        client.choose("button", "No day: Paint her");
        client.has(in_the_box(), ["Paint her", DAY, "Cancel", "Save"]);
        let count = commits(&s);
        client.choose("button", "Save");
        client.shows("Say by which day.");
        assert_eq!(commits(&s), count);
        client.fill(DAY, "2026-03-01");
        client.press_on(&field(DAY), "Enter");
        done(client, "Paint her: moved to 1 March.");
        client.offers("button", "1 March: Paint her");
    });
    step(client, "an empty text and no day are each said beside their field", |client| {
        client.choose("button", ADD);
        client.has(in_the_box(), [ADD, WHAT, DAY, "Cancel", "Add it"]);
        client.is_focused(&field(WHAT));
        let count = commits(&s);
        client.choose("button", "Add it");
        client.shows("Say what is reached.");
        client.shows("Say by which day.");
        is_clean(client, "the box that adds one", SHAPES[0]);
        let described = |label: &str| {
            format!(
                "(() => {{
                    const label = [...document.querySelectorAll('[role=dialog] label')].find((at) => at.textContent.trim() === {label:?});
                    const ids = document.getElementById(label.htmlFor).getAttribute('aria-describedby') ?? '';
                    return ids.split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' ').trim();
                }})()"
            )
        };
        client.has(script(&described(WHAT)), "Say what is reached.");
        client.has(script(&described(DAY)), "Say by which day.");
        client.fill(WHAT, "Half way");
        client.choose("button", "Add it");
        client.has(script(&described(WHAT)), "");
        client.has(script(&described(DAY)), "Say by which day.");
        client.fill(DAY, "2026-01-29");
        client.fill(WHAT, "");
        client.choose("button", "Add it");
        client.has(script(&described(WHAT)), "Say what is reached.");
        client.has(script(&described(DAY)), "");
        assert_eq!(commits(&s), count);
    });
    step(client, "it is added in the order of the days, and taken out again", |client| {
        client.fill(WHAT, "Half way");
        client.choose("button", "Add it");
        done(client, "Half way: added.");
        no_box(client);
        client.shows("0 of 5 reached");
        client.offers("button", "29 January: Half way");
        client.is_focused(&named("button", ADD));
        undone(client);
        client.shows("0 of 4 reached");
        assert!(!s.read(ROUTE).contains("Half way"), "{}", s.read(ROUTE));
    });
    step(client, "a page with none says what one is, and a finished one has nothing to press", |client| {
        to(client, "/lists/projects", "Projects");
        to_page(client, JIB, "The jib");
        client.has(under(MILESTONES), [NONE_YET, ADD]);
        is_clean(client, "a page with no milestones", SHAPES[0]);
        client.goto(&format!("{}/{KEEL}", web.origin()));
        client.shows("1 of 4 reached");
        client.has(pressable(), Vec::<String>::new());
        client.has(
            joined(MILESTONES),
            [
                "The keel is laid 28 December 2025",
                "Two ports live 15 January",
                "Three ports live 29 January",
                "Paint her",
            ],
        );
    });
}

#[test]
fn ac265a_ac265b_ac265c_ac265e_by_keyboard_in_the_dark_and_narrow_and_with_another_window_beside() {
    let s = store_of(&[
        (ROUTE, with("project", "Route planner", "active", HELD)),
        (SAIL, with("goal", "Sail far", "active", HELD)),
    ]);
    let web = s.serve(&[]);
    let (client, other) = (&mut s.client(), &mut s.client());
    let tabs_to = |client: &mut Client, name: &str| {
        let is_it = format!("document.activeElement?.getAttribute('aria-label') === {name:?}");
        tab_to(client, &is_it);
        focus_where(&is_it)
    };

    step(client, "narrow and dark, it all fits", |client| {
        opened(&s, client, &web, SHAPES[1]);
        client.offers("button", REACHED);
        is_clean(client, "the milestones", SHAPES[1]);
    });
    step(client, "one is reached by keyboard, and the focus stays on it", |client| {
        let button = tabs_to(client, REACHED);
        client.press_on(&button, "Enter");
        done(client, "Two ports live: reached.");
        client.is_focused(&named("button", REOPEN));
    });
    step(client, "one is dated and one is added", |client| {
        let day = tabs_to(client, "29 January: Three ports live");
        client.press_on(&day, "Enter");
        client.fill(DAY, "2026-02-12");
        is_clean(client, "the box of a day", SHAPES[1]);
        client.press_on(&field(DAY), "Enter");
        done(client, "Three ports live: moved to 12 February.");
        client.is_focused(&named("button", "12 February: Three ports live"));
        tab_to(client, &format!("{FOCUSED} === {ADD:?}"));
        client.press_on(&focus_where(&format!("{FOCUSED} === {ADD:?}")), "Enter");
        client.type_on(&field(WHAT), "Four ports live");
        client.fill(DAY, "2026-04-01");
        is_clean(client, "the box that adds one", SHAPES[1]);
        client.press_on(&field(DAY), "Enter");
        done(client, "Four ports live: added.");
        client.offers("button", "Reached: Four ports live");
        client.press_on(&the_page(), "Control+z");
        client.gone("Four ports live: added.");
        client.shows("2 of 4 reached");
    });
    step(other, "another window has the same page", |other| {
        other.open_let_in_as(client, &format!("{}/{SAIL}", web.origin()));
        other.offers("button", REACHED);
    });
    step(client, "what another program changed meanwhile is said, and shown as it is", |client| {
        client.goto(&format!("{}/{SAIL}", web.origin()));
        client.choose("button", "15 January: Two ports live");
        client.fill(DAY, "2026-02-12");
        puts(&s, SAIL, "2026-01-15 — Two ports live", "2026-01-16 — Two ports live");
        let is_there =
            "[...document.querySelectorAll('button')].some((at) => at.ariaLabel === '16 January: Two ports live')";
        client.until(is_there);
        client.choose("button", "Save");
        stopped(client, &["“Two ports live” was changed or taken away since"]);
        client.press_on(&the_box(), "Escape");
        no_box(client);
        client.offers("button", "16 January: Two ports live");
        client.choose("button", REACHED);
        stopped(client, &["is not committed yet"]);
        client.has(script("document.querySelectorAll('main li [aria-label=Reached]').length"), json!(1));
    });
    step(other, "and in a window that shares its screen there is nothing to press", |other| {
        other.offers("button", "16 January: Two ports live");
        other.press_on(&the_page(), "Control+Shift+H");
        other.waits_for(pressable(), "nothing", Vec::is_empty);
        other.shows("1 of 4 reached");
    });
}
