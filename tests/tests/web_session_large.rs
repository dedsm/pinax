use pinax_spec::reading::SHAPES;
use pinax_spec::session_beside::{
    CLAUDE, CLOSE, END, FILLS, FOCUSED, HARBOUR, HIDE, KEEP, NAMES_ITSELF, PLANNER, SENT_WITH_NO_WORD_OF_THE_PAGE,
    SESSIONS, SHOW, SHOWN, START, TITLED, address_of, ends, hc_has, hide, is_as_wide, is_said_to, machine, opened_at,
    opens, page, reads_well, runs_one_that_says, start, store, tabs_to, tells_what_was_said_last, typed, works_on,
};
use pinax_spec::waiting::{Part, at, field, named, script, the_page, the_session};
use pinax_spec::walking::step;
use pinax_spec::workload::project;
use pinax_spec::{Client, evidence_page, fm, review_page, series_page};
use serde_json::{Value, json};

const CONTROLS: &str = "a\tb\u{3}\u{4}\u{8}\u{b}\u{7f}\u{9b}201~c\r\nd\re\n\nf";

const SIZE: &str = r"(() => {
    const lines = document.body.innerText.split('\n').map((line) => line.trim())
    const told = lines.map((line) => /^(\d+) rows (\d+) columns$/.exec(line)).find(Boolean)
    const rule = lines.find((line) => /^=+$/.test(line))
    return told && rule?.length === Number(told[2]) ? [Number(told[1]), Number(told[2])] : null
})()";

const LARGER: &str = "Open it large";

const BACK_BESIDE: &str = "Put it back beside the page";

const LARGE: &str = "(() => {
    const large = document.querySelector('.xterm')?.closest('[role=dialog]')?.getBoundingClientRect();
    return large ? [large.left, large.top, innerWidth - large.right, innerHeight - large.bottom].map(Math.round) : null;
})()";

const DIMMED: &str = "(() => {
    const over = document.elementFromPoint(20, 300);
    const [, , , alpha = 1] = getComputedStyle(over).backgroundColor.match(/[\\d.]+/g).map(Number);
    return over.closest('main') === null && alpha > 0.1 && alpha < 0.9;
})()";

const TYPING: [&str; 3] =
    ["sh", "-c", "printf '\\033]2;Tide tables\\007'; stty raw -echo; printf 'typing\\r\\n'; exec cat -t"];

const BAR_S_NAME: &str = "(says) => {
    const named = [...document.querySelectorAll('[aria-label=\"Agent sessions\"] *')].find((at) => at.children.length === 0 && at.textContent === says);
    if (!named) return null;
    const { textOverflow } = getComputedStyle(named);
    const ends = [...document.querySelectorAll('[aria-label=\"Agent sessions\"] button')].find((at) => at.textContent.trim() === 'End the session').getBoundingClientRect();
    const isWithin = named.getBoundingClientRect().right < ends.left && named.getBoundingClientRect().bottom <= ends.bottom + 8;
    return { isCut: textOverflow === 'ellipsis' && named.scrollWidth > named.clientWidth, isWithin, told: named.closest('[title]')?.title };
}";

const TELLS_ITS_TITLE: &str = "document.documentElement.outerHTML.includes('Tide tables')";

const LEFT_TO_THE_BROWSER: &str = "(presses) => presses.filter((press) => {
    const [held, key, code, keyCode] = press.split(' ');
    const has = (name) => held.split('+').includes(name);
    const keys = { ctrlKey: has('Ctrl'), shiftKey: has('Shift'), altKey: has('Alt'), metaKey: has('Cmd') };
    const how = { key, code, keyCode: Number(keyCode), ...keys, bubbles: true, cancelable: true };
    return document.activeElement.dispatchEvent(new KeyboardEvent('keydown', how));
})";

const OF_THE_BROWSER: [&str; 18] = [
    "Ctrl+Shift V KeyV 86",
    "Shift Insert Insert 45",
    "Ctrl Insert Insert 45",
    "Ctrl = Equal 187",
    "Ctrl+Shift + Equal 187",
    "Ctrl + NumpadAdd 107",
    "Ctrl - Minus 189",
    "Ctrl 0 Digit0 48",
    "Cmd r KeyR 82",
    "Cmd c KeyC 67",
    "Cmd+Shift c KeyC 67",
    "Cmd l KeyL 76",
    "Cmd Enter Enter 13",
    "Cmd Backspace Backspace 8",
    "Cmd F5 F5 116",
    "- Dead BracketLeft 219",
    "- Process KeyA 229",
    "Ctrl+Alt AltGraph AltRight 225",
];

fn of_the_session() -> Vec<String> {
    let letters = ('A'..='Z').filter(|letter| !"HLV".contains(*letter));
    let letters = letters.map(|letter| format!("Ctrl+Shift {letter} Key{letter} {}", u32::from(letter)));
    let others = [
        "- F1 F1 112",
        "- F3 F3 114",
        "- F5 F5 116",
        "Ctrl F5 F5 116",
        "- F11 F11 122",
        "- F13 F13 124",
        "Ctrl s KeyS 83",
        "Ctrl 1 Digit1 49",
        "Ctrl+Shift Delete Delete 46",
        "Ctrl+Shift ) Digit0 48",
        "Alt Alt AltLeft 18",
        "- ContextMenu ContextMenu 93",
    ];
    letters.chain(others.map(str::to_owned)).collect()
}

const ON_ANOTHER_LAYOUT: &str = "['KeyL I', 'KeyU L'].forEach((pressed) => {
    const [code, key] = pressed.split(' ');
    const how = { code, key, ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true };
    const at = document.activeElement;
    at.dispatchEvent(new KeyboardEvent('keydown', how));
    if (key === 'I' && document.activeElement !== at) throw new Error('the key at the place of L is not L');
})";

#[track_caller]
fn is_large(client: &mut Client) {
    client.has(script(LARGE).called("how far the session's dialog is from each side"), json!([80, 40, 80, 40]));
    client.is_focused(&the_session());
}

#[track_caller]
fn is_beside(client: &mut Client, width: i64) {
    client.has(script(LARGE).called("the session's dialog"), Value::Null);
    is_as_wide(client, width);
    client.is_focused(&the_session());
}

#[track_caller]
fn leaves_the_screen(client: &mut Client) -> Part {
    client.press_on(&the_session(), "Control+Shift+L");
    let cross = named("button", HIDE);
    client.is_focused(&cross);
    cross
}

#[test]
fn ac123a_ac123b_ac128a_ac141c_bytes_pass_both_ways_unchanged_with_colours_keys_the_size_and_a_marked_paste() {
    let s = store();
    s.write("projects/z.md", &project("The quay", &[]));
    machine(&s, "agent = \"raw-agent\"");
    let web = s.serve(&[]);
    let client = &mut s.client_with_a_browser_of_its_own();

    step(client, "the program local.toml names draws in its colours", |client| {
        opened_at(client, &web, "projects/x.md", PLANNER);
        start(client);
        client.shows("half caf");
        is_said_to(client, "raw-agent", "Running");
        client.type_on(&the_session(), "x");
        client.shows("half café whole");
        client.type_on(&the_session(), "x");
        client.until(
            "[...document.querySelectorAll('*')].filter((at) => at.textContent === 'green').map((at) => \
             getComputedStyle(at).color).includes('rgb(10, 120, 30)')",
        );
    });
    step(client, "it is told the size of its screen at each change", |client| {
        let whole = client.until(SIZE);
        client.resize(900, 600);
        let is_less = format!("((size) => size && size[0] < {} && size[1] < {} && size)({SIZE})", whole[0], whole[1]);
        let less = client.until(&is_less);
        assert!(less[0].as_u64() > Some(5) && less[1].as_u64() > Some(20), "{less} rows and columns");
        for (width, height) in [(800, 700), (880, 640), (900, 600)] {
            client.resize(width, height);
            client.until(&format!("((size) => size && size[1] !== {})({SIZE})", whole[1]));
            client.resize(1280, 800);
            client.until(&format!("JSON.stringify({SIZE}) === '{whole}'"));
        }
    });
    step(client, "each key reaches it as it is", |client| {
        for key in ["Escape", "Control+c", "Control+d", "Tab", "ArrowUp", "Backspace", "Enter"] {
            client.press_on(&the_session(), key);
        }
        client.type_on(&the_session(), "é|");
        client.shows("^[^C^D^I^[[A^?^MM-CM-)|");
    });
    step(client, "an output past any window is shown to its end", |client| {
        machine(&s, "agent = \"claude\"");
        page(client, &web, "projects/y.md", HARBOUR);
        start(client);
        client.shows("ready");
        typed(client, "flood");
        typed(client, "after");
    });
    step(client, "a marked paste reaches the program whole and cannot end itself", |client| {
        machine(&s, "agent = \"marking-agent\"");
        page(client, &web, "projects/z.md", "The quay");
        start(client);
        client.shows("marks asked");
        client.paste(&the_session(), "one\u{1b}[201~two\n");
        client.type_on(&the_session(), "|");
        client.shows("^[[200~one[201~two^M^[[201~|");
        client.paste_by(&the_session(), "Shift+Insert", CONTROLS);
        client.press_on(&the_session(), "Escape");
        client.type_on(&the_session(), "|");
        client.shows("|^[[200~a^Ib201~c^Md^Me^M^Mf^[[201~^[|");
    });
    step(client, "a paste made before a reopened session's screen is drawn is marked as its program asked", |client| {
        hide(client);
        client.click_and_paste_at_once(SHOW, "early\u{1b}[201~bird\n");
        client.type_on(&the_session(), "|");
        client.shows("|^[[200~early[201~bird^M^[[201~|");
    });
    web.interrupt().ok();
    let web = s.serve(&[]);
    step(client, "so is one made in a later run", |client| {
        opened_at(client, &web, "", "Nothing is late");
        opens(client, SESSIONS, "The quay");
        client.shows("marks asked");
        client.paste(&the_session(), "late\u{1b}[201~r\n");
        client.type_on(&the_session(), "|");
        client.shows("|^[[200~late[201~r^M^[[201~|");
    });
}

#[test]
fn ac141f_the_keyboard_alone_goes_into_a_session_and_out_of_it() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the keyboard starts a session, and is in its screen", |client| {
        opened_at(client, &web, "projects/x.md", START);
        tabs_to(client, "Tab", "page: Start a session");
        client.press_on(&named("button", START), "Enter");
        client.shows("ready");
        client.until(&format!("{FOCUSED} === 'session: keys'"));
        typed(client, "hello");
        client.press_on(&the_session(), "Tab");
        client.has(script(FOCUSED).called("Tab is the session's own"), "session: keys");
        client.press_on(&the_session(), "Enter");
    });
    step(client, "the keys its foot names leave the screen, and Tab comes back to it", |client| {
        client.shows("Ctrl+Shift+L");
        client.press_on(&the_session(), "Control+Shift+L");
        client.until(&format!("{FOCUSED} === 'session: {HIDE}'"));
        tabs_to(client, "Shift+Tab", "page: Put in focus");
        tabs_to(client, "Tab", "session: keys");
        typed(client, "again");
        assert!(!s.hc(&[], &["read", "t1"]).ok().stdout.contains("^L"), "the keys that leave are not the session's");
    });
    step(client, "they do on another layout, and the session is hidden and shown", |client| {
        client.does(ON_ANOTHER_LAYOUT);
        client.until(&format!("{FOCUSED} === 'session: {HIDE}'"));
        client.press_on(&named("button", HIDE), "Enter");
        client.until(&format!("{FOCUSED} === 'page: {SHOW}'"));
        client.press_on(&named("button", SHOW), "Enter");
        client.until(&format!("{FOCUSED} === 'session: keys'"));
        client.press_on(&the_session(), "Control+Shift+L");
        client.press_on(&named("button", HIDE), "Enter");
        client.until(&format!("{FOCUSED} === 'page: {SHOW}'"));
    });
    step(client, "the bar's menu opens it, and has the focus once it is hidden", |client| {
        client.follow("Pinax");
        client.shows("Nothing is late");
        tabs_to(client, "Tab", "bar: Sessions");
        client.press_on(&named("button", SESSIONS), "Enter");
        client.menu_has(&[&[CLAUDE, PLANNER, "Running"]]);
        client.until("document.activeElement.matches('[role=\"menuitem\"]')");
        client.press_on(&at("[role=menuitem]"), "Enter");
        client.until(&format!("{FOCUSED} === 'session: keys'"));
        client.press_on(&the_session(), "Control+Shift+L");
        client.press_on(&named("button", HIDE), "Enter");
        client.until(&format!("{FOCUSED} === 'bar: Sessions'"));
    });
}

const ENTER_COMES_WITH_THE_ANSWER: &str = "(() => {
    const read = Response.prototype.text;
    const next = () => new Promise((come) => {
        const { port1, port2 } = new MessageChannel();
        port1.onmessage = () => { port1.close(); come(); };
        port2.postMessage(null);
    });
    globalThis.enterAfter = null;
    globalThis.isHeld = false;
    globalThis.freed = () => {};
    Response.prototype.text = async function () {
        const said = await read.call(this);
        if (!this.url.endsWith('/api/find') || document.querySelector('[role=combobox]')?.value !== 'Pat Doe') return said;
        if (globalThis.isHeld) await new Promise((free) => { globalThis.freed = free; });
        if (globalThis.enterAfter) (async ([turns, tasks]) => {
            for (let task = 0; task < tasks; task += 1) await next();
            for (let turn = 0; turn < turns; turn += 1) await null;
            const how = { key: 'Enter', bubbles: true, cancelable: true };
            document.querySelector('[role=combobox]')?.dispatchEvent(new KeyboardEvent('keydown', how));
        })(globalThis.enterAfter);
        return said;
    };
})()";

#[test]
fn ac197d_ac197g_beside_a_session_cmd_k_finds_and_enter_opens_the_first_page_whenever_the_answer_comes() {
    let s = store();
    s.write("resources/pat.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    s.write("resources/notes.md", &fm("What Pat Doe said", "resource", "active", &["reference"], ""));
    let web = s.serve(&[]);
    let mut client = s.client();
    let finds = |client: &mut Client, how: &str| {
        client.does(&format!("void ({how})"));
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "Control+k");
        client.until("document.activeElement.matches('[role=dialog] [role=combobox]')");
        client.fill("Title or name", "Pat Doe");
    };
    let is_opened = |client: &mut Client| {
        client.until("location.pathname === '/resources/pat.md' && document.querySelector('[role=dialog]') === null");
        client.offers("heading", "Pat Doe");
        client.back();
        client.until("location.pathname === '/projects/x.md'");
        client.offers("heading", PLANNER);
    };

    step(&mut client, "a session is open beside a page", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        start(client);
        client.shows("ready");
        client.does(ENTER_COMES_WITH_THE_ANSWER);
    });
    step(&mut client, "Enter comes long before the answer", |client| {
        finds(client, "globalThis.isHeld = true");
        client.press_on(&field("Title or name"), "Enter");
        client.stands_still();
        client.has(script("location.pathname").called("nothing is found yet"), "/projects/x.md");
        client.does("(globalThis.isHeld = false, globalThis.freed(), true)");
        is_opened(client);
    });
    step(&mut client, "Enter comes as the answer does, and as soon as it is drawn", |client| {
        for (turns, tasks) in [(0, 0), (4, 0), (12, 0), (50, 0), (0, 1), (0, 2), (0, 8)] {
            finds(client, &format!("globalThis.enterAfter = [{turns}, {tasks}]"));
            is_opened(client);
        }
    });
    step(&mut client, "Enter comes once it is shown", |client| {
        finds(client, "globalThis.enterAfter = null");
        client.until("document.querySelector('[role=option][aria-selected=true]')?.textContent.includes('Pat Doe')");
        client.press_on(&field("Title or name"), "Enter");
        is_opened(client);
    });
    step(&mut client, "Cmd+K opens the box as Ctrl+K does", |client| {
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "Meta+k");
        client.until("document.activeElement.matches('[role=dialog] [role=combobox]')");
    });
}

#[test]
fn ac213c_the_bar_has_the_session_s_title_cut_when_it_is_long_and_on_a_private_page_the_program_s_name() {
    let s = store();
    let review = review_page("2027-06-08", "planned", None, "2026-12-01", "");
    let evidence = evidence_page(None, &["- 2026-12-05 — ran the drill"]);
    let private = [
        ("n-abc202", "resources/n-abc202.md"),
        ("Crew talk", "resources/n-abc201.md"),
        ("my-half-year", "resources/my-half-year.md"),
        ("my-evidence", "resources/my-evidence.md"),
    ];
    let texts = [&review, &series_page("Crew talk", &[], ""), &review, &evidence];
    for ((_, page), text) in private.iter().zip(texts) {
        s.write(page, text);
        s.session(Some(page), &TITLED);
    }
    let long = "Which of the three ports is planned first in January, and who tells them so ".repeat(2);
    let long = long.trim();
    let address = s.session(Some("projects/x.md"), &NAMES_ITSELF);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "it has the title, and another once the program changed it", |client| {
        opened_at(client, &web, "projects/x.md", PLANNER);
        client.choose("button", SHOW);
        is_said_to(client, "Tide tables", "Running");
        s.tell(&address, "High water");
        is_said_to(client, "High water", "Running");
    });
    step(client, "a long one is cut, and told whole", |client| {
        s.tell(&address, long);
        let wanted = json!({ "isCut": true, "isWithin": true, "told": long });
        client.has(script(&format!("({BAR_S_NAME})({long:?})")).called("the long name in the bar"), wanted);
    });
    step(client, "it is ended by its program's name", |client| {
        client.choose("button", END);
        client.shows("sh stops, and what it was doing is left as it is. What it wrote in the store stays.");
        client.press_on(&named("button", KEEP), "Enter");
        client.gone("End this session?");
    });
    step(client, "on a review, an evidence page or a regular meeting it has the program's, large too", |client| {
        for (of, page) in private {
            opens(client, SESSIONS, of);
            works_on(client, &format!("Working on {of}"), Some(&format!("/{page}")));
            client.shows("the tide is in");
            is_said_to(client, "sh", "Running");
            client.has(script(TELLS_ITS_TITLE).called(format!("the title of {of}'s, told")), false);
            client.choose("button", LARGER);
            is_large(client);
            client.has(script(TELLS_ITS_TITLE).called(format!("the title of {of}'s, told large")), false);
            client.choose("button", BACK_BESIDE);
        }
    });
}

#[test]
fn ac213d_a_session_is_opened_large_and_put_back_as_it_stands() {
    let s = store();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    s.has_agent_write("stty size");
    let size = |client: &mut Client| {
        client.press_on(&the_session(), "Enter");
        client.type_on(&the_session(), "write");
        client.press_on(&the_session(), "Enter");
        client.press_on(&the_session(), "Enter");
    };
    let sizes = "[...document.querySelector('.xterm-rows').innerText.matchAll(/(\\d+) (\\d+)\\s+did write/g)].map(([, rows, cols]) => [Number(rows), Number(cols)])";

    step(client, "beside the page something is half typed", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), shape.0, (shape.1, 900));
        start(client);
        client.shows("ready");
        client.drag("slider", -150);
        is_as_wide(client, 750);
        client.focuses(&the_session());
        size(client);
        client.waits_for(sizes, "its size", |sizes| sizes.as_array().is_some_and(|sizes| sizes.len() == 1));
        client.type_on(&the_session(), "half");
        client.shows("half");
    });
    step(client, "large, it is a dialog over the page, with all it had", |client| {
        client.choose("button", LARGER);
        is_large(client);
        client.has(script(DIMMED).called("the page is dimmed, and out of reach"), true);
        client.shows("ready");
        client.shows("half");
        client.shows(PLANNER);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        client.shows("Same session in a terminal: hc attach t1");
        is_said_to(client, CLAUDE, "Running");
        client.has_so_many(&named("button", LARGER), 0);
        reads_well(client, "a large session", shape);
    });
    step(client, "what was half typed is sent whole, and the program knows its new size", |client| {
        client.type_on(&the_session(), "way");
        size(client);
        client.shows("did halfway");
        client.waits_for(sizes, "a wider one after the first", |sizes| {
            sizes.as_array().is_some_and(|all| all.len() == 2 && all[1][1].as_u64() > all[0][1].as_u64())
        });
    });
    step(client, "its button puts it back as wide as it was", |client| {
        client.type_on(&the_session(), "still");
        client.choose("button", BACK_BESIDE);
        is_beside(client, 750);
        client.offers("button", LARGER);
        client.shows("did halfway");
        client.type_on(&the_session(), "here");
        client.press_on(&the_session(), "Enter");
        client.shows("did stillhere");
        size(client);
        client.waits_for(sizes, "the first again, after the wider one", |sizes| {
            sizes.as_array().is_some_and(|all| all.len() == 3 && all[2] == all[0])
        });
    });
    step(client, "so does a click outside it, but not a drag that began in it", |client| {
        client.choose("button", LARGER);
        is_large(client);
        client.drags((400, 400), (20, 400));
        is_large(client);
        client.drags((20, 400), (20, 400));
        is_beside(client, 750);
    });
    step(client, "Escape is the program's on its screen, and puts it back from elsewhere in the dialog", |client| {
        client.choose("button", LARGER);
        is_large(client);
        client.press_on(&the_session(), "Escape");
        client.shows("^[");
        is_large(client);
        let cross = leaves_the_screen(client);
        client.press_on(&cross, "Escape");
        is_beside(client, 750);
        assert_eq!(s.terminals().len(), 1, "nothing is started again");
        assert_eq!(s.agent_heard(), ["", "write", "", "halfway", "write", "", "stillhere", "", "write", ""]);
    });
}

#[test]
fn ac213e_a_large_session_is_hidden_closed_ended_left_by_its_link_and_narrowed_as_any() {
    let s = store();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let its_page = at("[aria-label=\"Agent sessions\"] a[href=\"/projects/x.md\"]");
    let gone = "document.querySelector('[aria-label=\"Agent sessions\"]') === null && document.querySelector('[role=dialog]') === null";

    step(client, "its cross hides it, and shown again it is beside the page", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), shape.0, (shape.1, 900));
        start(client);
        client.shows("ready");
        client.choose("button", LARGER);
        is_large(client);
        client.choose("button", HIDE);
        client.until(gone);
        client.choose("button", SHOW);
        is_beside(client, 600);
    });
    step(client, "the link of what it works on puts it back, on that page or from another", |client| {
        client.choose("button", LARGER);
        is_large(client);
        client.focuses(&its_page);
        client.press_on(&its_page, "Enter");
        client.has(script(LARGE).called("the session's dialog"), Value::Null);
        client.follow("Pinax");
        client.shows("Nothing is late");
        client.choose("button", LARGER);
        is_large(client);
        client.focuses(&its_page);
        client.press_on(&its_page, "Enter");
        client.until("location.pathname === '/projects/x.md'");
        client.shows("No next step is set");
        client.has(script(LARGE).called("the session's dialog"), Value::Null);
        is_as_wide(client, 600);
        client.shows("ready");
    });
    step(client, "it is asked over the dialog whether to end it, and Escape there leaves it large", |client| {
        client.choose("button", LARGER);
        is_large(client);
        client.choose("button", END);
        client.shows("End this session?");
        client.is_focused(&named("button", KEEP));
        client.has("document.elementFromPoint(innerWidth / 2, innerHeight / 2).closest('[role=dialog]').innerText.includes('End this session?')", true);
        client.press_on(&named("button", KEEP), "Escape");
        client.gone("End this session?");
        client.has(LARGE, json!([80, 40, 80, 40]));
    });
    step(client, "a window made narrow shows it alone, with no such button", |client| {
        client.resize(760, 900);
        client.until(&format!("{SHOWN} === 'false,true' && ({FILLS})()"));
        client.has(LARGE, Value::Null);
        for button in [LARGER, BACK_BESIDE] {
            client.has_so_many(&named("button", button), 0);
        }
        client.shows("ready");
        client.focuses(&the_session());
        typed(client, "hello");
        client.resize(1440, 900);
        client.until(&format!("{SHOWN} === 'true,true'"));
        client.has(LARGE, Value::Null);
        client.offers("button", LARGER);
    });
    step(client, "loaded again, it is beside the page", |client| {
        client.choose("button", LARGER);
        client.has(LARGE, json!([80, 40, 80, 40]));
        client.reload();
        client.choose("button", SHOW);
        client.shows("did hello");
        is_beside(client, 600);
    });
    step(client, "ended, its cross closes it", |client| {
        client.choose("button", LARGER);
        is_large(client);
        client.type_on(&the_session(), "fail");
        client.press_on(&the_session(), "Enter");
        client.shows("bye now");
        client.has(LARGE, json!([80, 40, 80, 40]));
        client.choose("button", CLOSE);
        client.until(gone);
        hc_has(&s, &[]);
        client.shows(START);
    });
    step(client, "and End the session ends it from there", |client| {
        start(client);
        client.shows("ready");
        client.choose("button", LARGER);
        is_large(client);
        client.choose("button", END);
        ends(client);
        is_said_to(client, CLAUDE, "Ended");
        hc_has(&s, &[]);
    });
}

const COMPOSED: &str = "[true, false].forEach((shiftKey) => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', keyCode: 13, shiftKey, isComposing: true, bubbles: true, cancelable: true })))";

const WHERE_IT_SAYS_TYPING: &str = "(() => {
    const row = [...document.querySelectorAll('.xterm-rows > *')].find((at) => at.textContent.startsWith('typing'))?.getBoundingClientRect();
    return row ? [row.left, row.right, (row.top + row.bottom) / 2].map(Math.round) : null;
})()";

#[track_caller]
fn has_the_last_words_when_large(code: &str) {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut s.client();
    opened_at(client, &web, "projects/x.md", START);
    let address = runs_one_that_says(&s, SENT_WITH_NO_WORD_OF_THE_PAGE);
    client.choose("button", SHOW);
    client.choose("button", LARGER);
    is_large(client);
    tells_what_was_said_last(client, &s, &address, code);
    client.has(LARGE, json!([80, 40, 80, 40]));
}

#[test]
fn ac249a_what_a_program_that_ended_well_said_last_is_in_its_large_session() {
    has_the_last_words_when_large("0");
}

#[test]
fn ac249a_what_a_program_that_ended_badly_said_last_is_in_its_large_session() {
    has_the_last_words_when_large("3");
}

#[test]
fn ac213f_ac213g_a_session_s_screen_has_every_key_the_browser_lets_go_but_those_that_paste_and_zoom() {
    let s = store();
    s.session(Some("projects/x.md"), &TYPING);
    let web = s.serve(&[]);
    let client = &mut s.client_with_a_browser_of_its_own();
    let left = |client: &mut Client, presses: &[String], wanted: &[&str]| {
        let presses = json!(presses);
        client.has(
            script(&format!("({LEFT_TO_THE_BROWSER})({presses})")).called("the keys the browser acts on"),
            json!(wanted),
        );
    };
    let every: Vec<String> = of_the_session().into_iter().chain(OF_THE_BROWSER.map(str::to_owned)).collect();

    step(client, "Shift+Enter is what Alt+Enter is, once for each press", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        client.choose("button", SHOW);
        client.shows("typing");
        let screen = the_session();
        for (key, then) in [("Shift+Enter", "a"), ("Alt+Enter", "b"), ("Enter", "c"), ("Shift+Enter", "d")] {
            client.press_on(&screen, key);
            client.type_on(&screen, then);
        }
        client.shows("^[^Ma^[^Mb^Mc^[^Md");
        client.has_the_focus(&screen);
        #[expect(clippy::disallowed_methods, reason = "a key held down repeats, and the screen has the focus")]
        {
            client.holds("Shift");
            for _ in 0..3 {
                client.holds("Enter");
            }
            client.lets_go("Enter");
            client.lets_go("Shift");
        }
        client.type_on(&screen, "e");
        client.shows("^Md^[^Me");
    });
    step(client, "while a word is composed it is Enter", |client| {
        client.does(COMPOSED);
        client.type_on(&the_session(), "f");
        client.shows("^[^Me^M^Mf");
    });
    step(client, "the program gets each key as before, and what is typed", |client| {
        client.does("globalThis.isTheSamePage = true");
        for key in ["Control+Shift+E", "F5", "Control+Shift+K", "Control+f", "Control+Shift+C"] {
            client.press_on(&the_session(), key);
        }
        client.type_on(&the_session(), " A é@|");
        client.shows("^Mf^[[15~^F A M-CM-)@|");
        client.has("globalThis.isTheSamePage", true);
    });
    step(client, "what is selected on the screen is copied, and nothing is when nothing is", |client| {
        client.paste(&the_session(), "kept");
        client.press_on(&the_session(), "Control+Shift+C");
        client.press_on(&the_session(), "Control+Shift+V");
        client.type_on(&the_session(), "|");
        client.shows("keptkept|");
        let at = client.until(WHERE_IT_SAYS_TYPING);
        let at = |n: usize| i32::try_from(at[n].as_i64().expect("a place")).expect("on the screen");
        client.drags((at(0) + 1, at(2)), (at(1) - 20, at(2)));
        client.press_on(&the_session(), "Control+Shift+C");
        client.has(script("navigator.clipboard.readText()").called("the clipboard"), "typing");
        client.press_on(&the_session(), "Control+Shift+V");
        client.type_on(&the_session(), "|");
        client.shows("keptkept|typing|");
    });
    step(client, "the browser acts on none but those left to it", |client| {
        client.focuses(&the_session());
        client.has_the_focus(&the_session());
        left(client, &every, &OF_THE_BROWSER);
    });
    step(client, "out of the screen every key is the browser's", |client| {
        leaves_the_screen(client);
        let all: Vec<&str> = every.iter().map(String::as_str).collect();
        left(client, &every, &all);
    });
}
