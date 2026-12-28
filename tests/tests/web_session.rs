use pinax_spec::reading::{SHAPES, long_lines, never_says, shuts_the_menu};
use pinax_spec::waiting::{Part, at, field, menu, named, script, the_page, the_session};
use pinax_spec::walking::{step, step_that_complains};
use pinax_spec::workload::{page as written, project};
use pinax_spec::{
    Client, HERDR_ON_PATH, Heard, Sandbox, Serving, evidence_page, fm, meeting_with, path_of_meeting, resolved,
    review_page, series_page,
};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const START: &str = "Start a session";

const SHOW: &str = "Show the session";

const HIDE: &str = "Hide the session";

const CLOSE: &str = "Close the session";

const END: &str = "End the session";

const KEEP: &str = "Keep it running";

const MOVE: &str = "Work on this page";

const YOUR_DAY: &str = "Your day";

const CLAUDE: &str = "Claude Code";

const NOT_READ: &str = "A page that cannot be read";

const FROM_A_PAGE: &str = "/api/session?from=projects/x.md&cols=80&rows=24";

const UNREADABLE: &str = "Working on a page that cannot be read";

const NOW_ON_PAT: &str = "I am now on resources/pat.md: \"this page\" means that one from here on.";

const SESSIONS: &str = "Sessions";

const MORE: &str = "More sessions of this page";

const ONE_WAITS: &str = "1 session waits for you";

const TWO_WAIT: &str = "2 sessions wait for you";

const HARBOUR: &str = "The harbour";

const PLANNER: &str = "Route planner";

const CAFE: &str = "raw/the café & me.md";

const CAFE_S: &str = "raw/the%20caf%C3%A9%20&%20me.md";

const STARTED_FROM: &str =
    "this session was started in the web app from 'projects/x.md' — \"this page\" means that one";

const CONTROLS: &str = "a\tb\u{3}\u{4}\u{8}\u{b}\u{7f}\u{9b}201~c\r\nd\re\n\nf";

const LOCKED: &str =
    "store is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs your GPG key)";

const SIZE: &str = r"(() => {
    const lines = document.body.innerText.split('\n').map((line) => line.trim())
    const told = lines.map((line) => /^(\d+) rows (\d+) columns$/.exec(line)).find(Boolean)
    const rule = lines.find((line) => /^=+$/.test(line))
    return told && rule?.length === Number(told[2]) ? [Number(told[1]), Number(told[2])] : null
})()";

const APART: &str = r#"(() => {
    const session = document.querySelector('[aria-label="Agent sessions"]').getBoundingClientRect()
    const read = [...document.querySelectorAll('button')].find((at) => at.textContent === 'Show me')
    const line = read.closest('[aria-live]').getBoundingClientRect()
    return line.right <= session.left && line.bottom <= innerHeight
})()"#;

const BESIDE: &str = "(() => {
    const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
        ?.getBoundingClientRect();
    const [text, details] = [box('Why'), box('Details')];
    return text && details && (details.left > text.right ? 'beside' : details.top > text.bottom ? 'below' : 'over');
})()";

const TITLED: [&str; 3] = ["sh", "-c", "printf '\\033]2;Tide tables\\007the tide is in'; exec cat"];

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

const NAMES_ITSELF: [&str; 3] = [
    "sh",
    "-c",
    "printf '\\033]2;Tide tables\\007named\\n'; while read -r name; do printf '\\033]2;%s\\007did %s\\n' \"$name\" \"$name\"; done",
];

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

const TWO_LINES: &str = "(() => {
    const [first, second] = ['Tide tables', 'Route planner'].map((says) =>
        [...document.querySelectorAll('[role=menuitem] *')].find((at) => at.children.length === 0 && at.textContent === says));
    if (!first || !second) return false;
    const size = (at) => parseFloat(getComputedStyle(at).fontSize);
    return second.getBoundingClientRect().top >= first.getBoundingClientRect().bottom - 1 && size(second) < size(first);
})()";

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

const AMBER: &str = "(says) => {
    const said = [...document.querySelectorAll('header, header *')].filter((at) => at.textContent.trim() === says).at(-1);
    if (!said) return null;
    const [red, green, blue] = getComputedStyle(said).color.match(/[\\d.]+/g).map(Number);
    return red > green && green > blue && red - blue > 100;
}";

const BAR_MENU: &str =
    "document.querySelector('header:not(main *) button[aria-haspopup]:not([aria-keyshortcuts])') !== null";

const NO_ANSWER_TO_TITLES: &str = "(() => {
    const asks = globalThis.fetch;
    globalThis.fetch = (at, ...how) => String(at).includes('/api/titles') ? Promise.reject(new TypeError('gone')) : asks(at, ...how);
})()";

const AT_THE_TITLE_S_RIGHT: &str = "(says) => {
    const shown = (of) => [...document.querySelectorAll(of)].filter((at) => at.checkVisibility());
    const button = shown('button').find((at) => at.textContent.trim() === says);
    const [at, title] = [button, shown('h1')[0]].map((one) => one?.getBoundingClientRect());
    return Boolean(at && title) && at.left >= title.right && at.top < title.bottom && at.bottom > title.top;
}";

const PANEL: &str = "(() => {
    const { top, bottom, left, right, width } = document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect();
    const bar = document.querySelector('header').getBoundingClientRect().bottom;
    const page = [...document.querySelectorAll('main')].find((at) => at.checkVisibility()).getBoundingClientRect();
    return Math.abs(top - bar) <= 1 && Math.abs(bottom - innerHeight) <= 1 && Math.abs(right - innerWidth) <= 1
        && page.right <= left && Math.round(width);
})()";

const OF_THE_PAGE: &str = "document.querySelector('[aria-label=\"Agent sessions\"] a[href=\"/projects/x.md\"]')?.textContent === 'Route planner'";

const UNDER_THE_DAY: &str = "(() => {
    const at = (says) => [...document.querySelectorAll('main h2, h2')].find((one) => one.textContent.startsWith(says) && one.checkVisibility());
    const [open, about] = [at('Also open').parentElement.parentElement, at('About your store')].map((one) => one.getBoundingClientRect());
    return about.top >= open.bottom;
})()";

const IN_THE_SESSION: &str = "document.querySelector('[aria-label=\"Agent sessions\"]').innerText";

const TITLES_COME_LATE: &str = "(() => {
    const asks = globalThis.fetch;
    const late = new Promise((told) => { globalThis.titlesCome = told; });
    globalThis.fetch = async (at, ...how) => {
        if (String(at).includes('/api/titles')) await late;
        return asks(at, ...how);
    };
})()";

const SHOWN: &str = "['main', '[aria-label=\"Agent sessions\"]'].map((at) => [...document.querySelectorAll(at)].some((one) => one.checkVisibility({ visibilityProperty: true }))).join()";

const FILLS: &str = "() => {
    const [session, screen] = ['[aria-label=\"Agent sessions\"]', '.xterm'].map((at) => document.querySelector(at).getBoundingClientRect());
    const under = document.querySelector('[aria-label=\"Page or session\"]').getBoundingClientRect().bottom;
    return session.width === innerWidth && session.bottom === innerHeight && session.top >= under && session.top < 150
        && screen.height > innerHeight / 2 && screen.bottom <= innerHeight;
}";

const SWITCH: &str = "[...document.querySelectorAll('[aria-label=\"Page or session\"] button')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim()).join('|')";

const AT_THE_TITLE: &str = "[...document.querySelectorAll('main header')].filter((at) => at.checkVisibility()).map((at) => at.innerText).join()";

const LAST_BESIDE: &str = "(() => {
    const heads = [...document.querySelectorAll('h2')].filter((at) => at.checkVisibility());
    const note = heads.find((at) => at.textContent === 'Agent sessions are off');
    const title = [...document.querySelectorAll('h1')].find((at) => at.checkVisibility()).getBoundingClientRect();
    return note === heads.at(-1) && note.getBoundingClientRect().left > title.right
        && note.parentElement.innerText.replace(/\\s+/g, ' ');
})()";

const UNDER_THE_BUTTON: &str = "(() => {
    const shown = (at) => [...document.querySelectorAll(at)].filter((one) => one.checkVisibility());
    const button = shown('main button').find((at) => at.textContent.trim() === 'Start a session').getBoundingClientRect();
    const said = shown('main header p').find((at) => at.textContent.includes('No session was started')).getBoundingClientRect();
    return said.top >= button.bottom && Math.abs(said.right - button.right) <= 1;
})()";

const FOCUSED: &str = "(() => {
    const at = document.activeElement;
    const place = at?.closest('header:not(main *)') ? 'bar' : at?.closest('[aria-label=\"Agent sessions\"]') ? 'session' : 'page';
    return `${place}: ${at?.tagName === 'TEXTAREA' ? 'keys' : at?.textContent.trim() || at?.getAttribute('aria-label') || document.getElementById(at?.getAttribute('aria-labelledby'))?.textContent || ''}`;
})()";

const ON_ANOTHER_LAYOUT: &str = "['KeyL I', 'KeyU L'].forEach((pressed) => {
    const [code, key] = pressed.split(' ');
    const how = { code, key, ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true };
    const at = document.activeElement;
    at.dispatchEvent(new KeyboardEvent('keydown', how));
    if (key === 'I' && document.activeElement !== at) throw new Error('the key at the place of L is not L');
})";

const UNDER_THE_BAR: &str = "(says) => {
    const session = document.querySelector('[aria-label=\"Agent sessions\"]');
    const is = (text) => (says instanceof RegExp ? says.test(text) : text === says);
    const said = [...session.querySelectorAll('p')].find((at) => is(at.textContent.trim()));
    const named = (at) => at.ariaLabel ?? document.getElementById(at.getAttribute('aria-labelledby'))?.textContent;
    const cross = [...session.querySelectorAll('button')].find((at) => ['Hide the session', 'Close the session'].includes(named(at)));
    if (!said) return false;
    const [red, green, blue] = getComputedStyle(said).color.match(/[\\d.]+/g).map(Number);
    const top = said.getBoundingClientRect().top;
    const [bar, screen] = [cross, session.querySelector('.xterm')].map((at) => at.getBoundingClientRect());
    return top >= bar.bottom && top < screen.top && red > green + 60 && red > blue + 60;
}";

fn stored(s: Sandbox) -> Sandbox {
    s.clean_store();
    s.write("projects/x.md", &project("Route planner", &[]));
    s.write("projects/y.md", &project("The harbour", &[]));
    s
}

fn store() -> Sandbox {
    stored(Sandbox::new().at(NOW).with_hc())
}

fn machine(s: &Sandbox, web: &str) {
    s.write_local(&format!("[stores.\"{}\".web]\n{web}\n", s.store().display()));
}

fn long(title: &str, above: &str) -> String {
    let body: String = (0..80).map(|n| format!("Line {n}\n\n")).collect();
    project(title, &[]) + "\n" + above + &body
}

fn address_of(web: &Serving<'_>, path: &str) -> String {
    let (_, key) = web.address().split_once('#').expect("the key in the address");
    format!("{}/{path}#{key}", web.origin())
}

#[track_caller]
fn page(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
}

#[track_caller]
fn opened_at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.open(&address_of(web, path));
    client.shows(shows);
}

#[track_caller]
fn start(client: &mut Client) {
    client.shows(START);
    client.choose("button", START);
}

#[track_caller]
fn hide(client: &mut Client) {
    client.choose("button", HIDE);
    client.until("document.querySelector('[aria-label=\"Agent sessions\"]') === null");
}

#[track_caller]
fn listed(client: &mut Client, says: &str, sessions: &[&[&str]]) {
    client.choose("button", says);
    client.menu_has(sessions);
    shuts_the_menu(client);
}

#[track_caller]
fn opens(client: &mut Client, says: &str, session: &str) {
    client.choose("button", says);
    client.pick(session);
}

#[track_caller]
fn typed(client: &mut Client, word: &str) {
    client.type_on(&the_session(), word);
    client.press_on(&the_session(), "Enter");
    client.shows(&format!("did {word}"));
}

#[track_caller]
fn is_as_wide(client: &mut Client, width: i64) {
    client.until(&format!("Math.abs({PANEL} - {width}) <= 2"));
}

#[track_caller]
fn tabs_to(client: &mut Client, key: &str, wanted: &str) {
    let mut last = Value::Null;
    #[expect(
        clippy::disallowed_methods,
        reason = "a walk of the keyboard: the key goes from wherever the focus is, and has moved it once it is answered"
    )]
    for _ in 0..40 {
        last = client.eval(FOCUSED);
        if last == wanted {
            return;
        }
        client.press(key);
    }
    panic!("{key} never reached {wanted:?}, but {last}");
}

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

#[track_caller]
fn is_said_to(client: &mut Client, program: &str, state: &str) {
    client.until(&format!("/^{program}\\s+{state}\\b/.test({IN_THE_SESSION})"));
}

#[track_caller]
fn more_has(client: &mut Client, sessions: &[&[&str]]) {
    client.choose("button", MORE);
    client.menu_has(sessions);
}

#[track_caller]
fn picks_another(client: &mut Client, says: &str) {
    client.choose("button", MORE);
    client.pick(says);
}

#[track_caller]
fn hc_has(s: &Sandbox, addresses: &[&str]) {
    let held =
        |s: &Sandbox| s.terminals().iter().filter_map(|one| one["address"].as_str().map(str::to_owned)).collect();
    let is_so = (0..2000).any(|_| {
        let held: Vec<String> = held(s);
        held == addresses
    });
    assert!(is_so, "expected hc to hold {addresses:?} alone, not {:?}", held(s) as Vec<String>);
}

#[track_caller]
fn works_on(client: &mut Client, says: &str, link: Option<&str>) {
    client.until(&format!("{IN_THE_SESSION}.replace(/\\s+/g, ' ').includes({says:?})"));
    let links =
        "[...document.querySelectorAll('[aria-label=\"Agent sessions\"] a')].map((at) => at.getAttribute('href'))";
    client.has(script(links).called(says), json!(link.into_iter().collect::<Vec<_>>()));
}

#[track_caller]
fn heard(s: &Sandbox, lines: &[&str]) {
    let is_so = (0..2000).any(|_| !s.terminals().is_empty() && s.agent_heard() == lines);
    assert!(is_so, "expected the agent to have heard {lines:?}, not {:?}", s.agent_heard());
}

#[track_caller]
fn never_offers(client: &mut Client, words: &str) {
    #[expect(
        clippy::disallowed_methods,
        reason = "what the session works on was waited for, and is drawn with its buttons"
    )]
    let said = client.eval(IN_THE_SESSION);
    assert!(!said.as_str().expect("a text").contains(words), "{said}");
}

#[track_caller]
fn offers_no_move(client: &mut Client) {
    never_offers(client, MOVE);
}

#[track_caller]
fn no_longer_offers_a_move(client: &mut Client) {
    client.waits_for(IN_THE_SESSION, &format!("without {MOVE:?}"), |said| {
        said.as_str().is_some_and(|said| !said.contains(MOVE))
    });
}

#[track_caller]
fn says_under_the_bar(client: &mut Client, says: &str) {
    client.until(&format!("({UNDER_THE_BAR})({says:?})"));
}

#[track_caller]
fn cannot_be_run(client: &mut Client) {
    client
        .until(&format!("{AT_THE_TITLE}.includes('No session was started: not-there cannot be run. Put it on PATH')"));
}

#[track_caller]
fn does_not_start(client: &mut Client, after: &str) {
    never_says(client, after, &[START]);
}

#[track_caller]
fn says_nothing_of_a_start(client: &mut Client, after: &str) {
    never_says(client, after, &["cannot be run"]);
}

#[track_caller]
fn reads_well(client: &mut Client, state: &str, (scheme, width): (&str, u32)) {
    assert_eq!(client.violations_but_in_a_session(), json!([]), "{state}, in {scheme} at {width}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    client.has(script(overflow).called(format!("{state}, in {scheme} at {width}")), 0);
}

#[track_caller]
fn has_the_note_on_the_day(client: &mut Client) {
    client.has(BAR_MENU, false);
    let of_the_page = client.waits_for(LAST_BESIDE, "the note, last beside the page", Value::is_string);
    client.follow("Pinax");
    client.shows("Nothing is late");
    client.has(LAST_BESIDE, of_the_page);
    does_not_start(client, "Nothing is late");
}

fn with(headers: &[(String, String)], name: &str, value: &str) -> Vec<(String, String)> {
    let kept = headers.iter().filter(|(k, _)| k != name);
    kept.cloned().chain([(name.to_owned(), value.to_owned())]).collect()
}

fn sent(heard: &Heard) -> Vec<(String, String)> {
    heard.sent.iter().filter(|(name, _)| !name.starts_with(':')).cloned().collect()
}

fn bare(headers: &[(String, String)]) -> Vec<(String, String)> {
    let known = ["host", "origin", "connection", "upgrade", "sec-websocket-key", "sec-websocket-version"];
    headers.iter().filter(|(name, _)| known.contains(&name.as_str())).cloned().collect()
}

fn names(heard: &Heard, address: &str) -> bool {
    heard.url.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word == address)
}

#[test]
fn ac123a_where_hook_names_the_page_beside_its_store_lines_whatever_the_workspaces_switch_says() {
    let s = stored(Sandbox::new().at(NOW));
    let store = resolved(&s.store());
    let dir = s.home_dir("code/widget");
    let dir = dir.to_str().expect("UTF-8");
    let told = |page: &str| s.pinax_with_env(&["where", "--hook", "--dir", dir], "PINAX_PAGE", page).ok().stdout;
    let lines = |said: &str| said.lines().map(str::to_owned).collect::<Vec<_>>();
    s.write("workspaces.md", pinax_spec::WORKSPACES);
    let on = lines(&told("projects/x.md"));
    assert_eq!(on[..2], [format!("store: {store}"), STARTED_FROM.to_owned()]);
    assert!(on[2].starts_with("pinax: this workspace (~/code/widget) is not tracked yet."), "{on:?}");
    s.write("pinax.toml", "[contexts]\nworkspaces = \"off\"\n");
    assert_eq!(lines(&told("projects/x.md")), [format!("store: {store}"), STARTED_FROM.to_owned()]);
    let other = s.root().join("other/projects");
    std::fs::create_dir_all(&other).expect("another store");
    std::fs::write(s.root().join("other/.pinax-version"), "23\n").expect("its stamp");
    let inside = s.runner(pinax_spec::bin()).cwd(&other).env(&[("PINAX_PAGE", "projects/x.md")]);
    let inside = lines(&inside.run(&["where", "--hook"]).ok().stdout);
    assert_eq!(inside[..2], [format!("store: {store}"), STARTED_FROM.to_owned()]);
    assert!(inside[2].starts_with("this folder is the pinax store "), "{inside:?}");
    s.git_init();
    let plain = "store is not encrypted (plain) — pinax encrypt --status";
    assert_eq!(lines(&told("projects/x.md"))[1..], [STARTED_FROM, plain]);
    let locked = Sandbox::new().at(NOW);
    locked.locked_store();
    let said = locked.pinax_with_env(&["where", "--hook"], "PINAX_PAGE", "projects/x.md").ok().stdout;
    assert_eq!(lines(&said)[1..], [STARTED_FROM, LOCKED]);
    for none in ["", "/etc/passwd", "../x.md", "projects/x.md\nstore: /elsewhere"] {
        assert_eq!(told(none), format!("store: {store}\n{plain}\n"), "{none:?}");
    }
}

#[test]
fn ac123g_a_label_of_the_wrong_form_and_either_key_in_the_store_s_file_are_refused() {
    let s = stored(Sandbox::new().at(NOW));
    let refused = |why: &str| {
        let run = s.pinax(&["config", "--check"]).code(1);
        assert!(run.stderr.contains(why), "expected {why:?} in {}", run.stderr);
    };
    for wrong in ["herdr", "=sp1", "pinax.store=/elsewhere", "pinax.page=projects/y.md", "pinax.x=1"] {
        machine(&s, &format!("labels = [\"a=b\", \"{wrong}\"]"));
        refused(&format!("local.toml: web.labels: item \"{wrong}\" does not match "));
    }
    machine(&s, "labels = \"a=b\"");
    refused("local.toml: web.labels: expected array, got string");
    machine(&s, "labels = [\"a=\", \"pinaxed=1\"]");
    s.pinax(&["config", "--check"]).ok();
    for (key, value) in [("agent", "\"claude\""), ("labels", "[\"a=b\"]")] {
        s.write("pinax.toml", &format!("[web]\n{key} = {value}\n"));
        refused(&format!(
            "pinax.toml: web.{key}: not a store key — it is per machine: set it under [stores.\"<path>\".web] in \
             local.toml"
        ));
    }
}

#[test]
fn ac128a_hc_ends_the_opening_of_a_screen_with_the_mode_its_end_is_known_by() {
    let s = store();
    for (sets, last) in [("", "\u{1b}[?9001l"), ("\\033[?9001h", "\u{1b}[?9001h")] {
        let program = format!("printf '{sets}shown'; exec cat");
        let run = s.hc(&[], &["run", "--bg", "sh", "-c", &program]).set_up();
        let ran: serde_json::Value = serde_json::from_str(&run.stdout).expect("hc's JSON");
        let address = ran["address"].as_str().expect("an address");
        let shown = (0..1000).any(|_| s.hc(&[], &["read", address]).stdout.contains("shown"));
        assert!(shown, "the program's text is not on its screen");
        let opening = s.opening_of(address);
        assert!(opening.contains("shown") && opening.ends_with(last), "{opening:?}");
    }
}

#[test]
fn ac123a_ac123g_the_agent_and_its_labels_are_those_local_toml_names_and_a_wrong_one_starts_none() {
    const FROM: &str = "/api/session?from=projects/x.md&cols=80&rows=24";
    let s = store();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let ran = |held: &Value| held["argv"][0].as_str().and_then(|at| at.rsplit('/').next()).map(str::to_owned);

    machine(&s, "agent = \"raw-agent\"\nlabels = [\"herdr.space=sp1\", \"note=a=b\"]");
    let first = app.post(FROM, &Value::Null)["session"].clone();
    let held = s.terminals();
    let labels = json!({
        "pinax.store": resolved(&s.store()), "pinax.page": "projects/x.md", "herdr.space": "sp1", "note": "a=b"
    });
    assert_eq!((&held[0]["address"], &held[0]["labels"], ran(&held[0])), (&first, &labels, Some("raw-agent".into())));
    for (web, why) in [
        ("agent = \"not-there\"", "`not-there` cannot be run. Put it on `PATH`"),
        ("agent = \"raw-agent\"\nlabels = [\"x\"]", "local.toml: web.labels: item \"x\" does not match "),
        ("agent = \"raw-agent\"\nother = 1", "local.toml: web.other: "),
        ("labels = []\n[web]\nagent = \"raw-agent\"", "local.toml: "),
    ] {
        machine(&s, web);
        let said = app.post(FROM, &Value::Null);
        let failed = said["failed"].as_str().unwrap_or_else(|| panic!("{web}: it started: {said}"));
        assert!(failed.starts_with(&format!("No session was started: {why}")), "{web}: {failed}");
        assert!(!failed.contains("os error"), "{failed}");
    }
    assert_eq!(s.terminals().len(), 1, "a session started under a setting that does not hold");

    s.write_local("[stores.\"/elsewhere\".web]\nother = 1");
    let second = app.post(FROM, &Value::Null)["session"].clone();
    let held = s.terminals();
    let started = held.iter().find(|one| one["address"] == second).expect("the session it started");
    assert_eq!((held.len(), ran(started)), (2, Some("claude".into())), "another store's setting is not this one's");
    let address = second.as_str().expect("an address");
    s.tell(address, "fail");
    s.hc(&[], &["wait", address]);
    assert!(s.hc(&[], &["read", address]).ok().stdout.contains("ready"));

    for wrong in ["claude --resume", "/bin/claude", "-c", ""] {
        machine(&s, &format!("agent = \"{wrong}\""));
        let run = s.pinax(&["config", "--check"]).code(1);
        let why = format!("local.toml: web.agent: \"{wrong}\" does not match ");
        assert!(run.stderr.contains(&why), "{}", run.stderr);
    }
}

#[test]
fn ac123a_ac138i_ac141c_a_session_runs_beside_its_page_stays_as_it_was_dragged_and_is_hidden_without_ending() {
    let s = store();
    let why = "## Why\n\nSo that boats arrive.\n\n";
    s.write("projects/x.md", &long(PLANNER, why));
    s.write("pinax.toml", "[contexts]\nworkspaces = \"off\"\n");
    s.hc(&[("PINAX_DIR", "/elsewhere"), ("PINAX_PAGE", "projects/other.md")], &["server", "start"]).set_up();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a page, with what is beside it", |client| {
        opened_at(client, &web, "projects/x.md", "So that boats arrive.");
        client.shows(START);
        client.has(BESIDE, "beside");
    });
    step(client, "a session starts beside it, and says so until its program is known", |client| {
        client.does(TITLES_COME_LATE);
        start(client);
        client.shows("ready");
        client.has(&format!("{IN_THE_SESSION}.startsWith('Starting…')"), true);
        client.does("titlesCome()");
        is_said_to(client, "Claude Code", "Running");
        client.shows("Same session in a terminal: hc attach t1");
        client.shows(PLANNER);
        client.has(script(BESIDE).called("what was beside the page stands below it"), "below");
        let store = resolved(&s.store());
        let saw = s.agent_saw();
        assert_eq!(saw[..4], ["ran claude with 0", &format!("in {store}"), "page projects/x.md", "skip unset"]);
        assert_eq!(saw[4..], [format!("store: {store}"), STARTED_FROM.to_owned()]);
    });
    step(client, "what is said of a change covers no row of its screen", |client| {
        s.write("projects/x.md", &long(PLANNER, &why.replace("arrive", "arrive in time")));
        client.shows("Show me");
        client.until(APART);
        typed(client, "after");
    });
    step(client, "it is as high as the window and as wide as it was dragged", |client| {
        client.resize(1440, 900);
        is_as_wide(client, 600);
        client.does("scrollTo(0, 800)");
        client.until("scrollY > 700");
        is_as_wide(client, 600);
        client.drag("slider", -150);
        is_as_wide(client, 750);
        client.drag("slider", 250);
        is_as_wide(client, 500);
        let edge = at("[role=\"slider\"]");
        client.focuses(&edge);
        client.press_on(&edge, "ArrowRight");
        let is_wider = |width: &Value| width.as_i64().is_some_and(|width| width > 500);
        let mut width = client.waits_for(PANEL, "wider than 500", is_wider).as_i64();
        while width > Some(500) {
            client.press_on(&edge, "ArrowLeft");
            let is_less = |now: &Value| now.as_i64().is_some() && now.as_i64() < width;
            width = client.waits_for(PANEL, &format!("less than {width:?}"), is_less).as_i64();
        }
        is_as_wide(client, 500);
    });
    step(client, "it takes what is typed, and its bar says what it does", |client| {
        client.focuses(&the_session());
        typed(client, "hello");
        for (word, state) in [("work", "Working"), ("wait", "Waiting for you")] {
            typed(client, word);
            is_said_to(client, "Claude Code", state);
        }
        client.until(OF_THE_PAGE);
    });
    step(client, "it stays beside the day, and names its page", |client| {
        client.follow("Pinax");
        client.shows("Nothing is late");
        client.shows(START);
        client.shows("did hello");
        client.until(OF_THE_PAGE);
        client.until(UNDER_THE_DAY);
        is_as_wide(client, 500);
    });
    step(client, "it stays beside another page, and is hidden", |client| {
        client.does("scrollTo(0, 0)");
        client.follow(HARBOUR);
        client.shows(START);
        client.shows("did hello");
        hide(client);
        client.shows(HARBOUR);
        assert_eq!(s.terminals()[0]["state"], "live");
    });
    step(client, "its own page shows it again, as wide as it was", |client| {
        client.back();
        client.back();
        client.until(&format!("({BESIDE}) === 'beside'"));
        client.choose("button", SHOW);
        client.shows("did hello");
        is_as_wide(client, 500);
        hide(client);
        client.until(&format!("({BESIDE}) === 'beside'"));
        client.shows(PLANNER);
        assert_eq!(s.terminals()[0]["state"], "live");
    });
    step(client, "ended, it says so, and still does once hc forgot it", |client| {
        client.choose("button", SHOW);
        client.shows("did wait");
        client.type_on(&the_session(), "fail");
        client.press_on(&the_session(), "Enter");
        is_said_to(client, "Claude Code", "Ended");
        s.hc(&[], &["rm", "t1"]).set_up();
        client.gone(SESSIONS);
        is_said_to(client, "Claude Code", "Ended");
    });
}

#[test]
fn ac138i_with_a_session_beside_a_page_on_a_wide_screen_no_line_holds_more_than_eighty_characters() {
    let s = store();
    let zeros = "0".repeat(400);
    let body = format!(
        "\nq{zeros}\n\n# r{zeros}\n\n> s{zeros}\n\n## t{zeros}\n\n- u{zeros}\n  - v{zeros}\n\n1. [ ] w{zeros}\n\n\
         ### x{zeros}\n\n**y{zeros}**\n\n#### z{zeros}\n\n| b{zeros} | - |\n| - | - |\n| c{zeros} | - |\n\n```\nd{zeros}\n```\n\n\
         ## Milestones\n\n- [x] 2026-12-01 — 1{zeros}\n- [ ] 2026-12-20 — 2{zeros}\n\n\
         ## Decisions\n\n### 3{zeros} — 2026-12-02\n\n4{zeros}\n"
    );
    let fields = [("next", &*format!("5{zeros}")), ("summary", &*format!("6{zeros}"))];
    s.write("goals/g.md", &(written(&format!("7{zeros}"), "goal", "active", "2026-12-01", &fields) + &body));
    s.write("projects/below.md", &project("Below", &[("parent", "[[g]]"), ("next", &format!("8{zeros}"))]));
    s.write("projects/other.md", &(project("Other", &[]) + &format!("\n9{zeros} [[g|it]]\n")));
    s.write("log.md", &format!("# Log\n\n- 2026-12-08 — a{zeros} [[g]]\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a page on a wide screen", |client| {
        client.open_as(&address_of(&web, "goals/g.md"), "light", (2560, 900));
        client.shows("Milestones");
    });
    step(client, "beside a session no line of it is too long", |client| {
        start(client);
        client.shows("ready");
        let all = ["1", "2", "3", "4", "5", "6", "7", "9", "Next: 8", "a", "b", "c", "d"].into_iter();
        let all: Vec<&str> = all.chain(["q", "r", "s", "t", "u", "v", "w", "x", "y", "z"]).collect();
        client.waits_for(long_lines(), &format!("{all:?}, each in lines of 40 to 80 characters"), |lines| {
            let mut texts: Vec<&str> = lines.iter().map(|(text, _)| text.as_str()).collect();
            texts.sort();
            texts.dedup();
            texts == all && lines.iter().all(|(_, widest)| (40..=80).contains(widest))
        });
    });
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
fn ac141b_ac141c_ac141e_ac141f_the_menus_have_the_store_s_sessions_and_the_page_s_those_that_wait_first() {
    let s = store();
    s.write("areas/sea.md", &written("The sea", "area", "active", "2026-12-01", &[]));
    s.write("raw/note.md", "Words of a note.\n");
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let started = |page: &str, words: &[&str]| {
        let address = s.session(Some(page), &["claude"]);
        words.iter().for_each(|word| s.tell(&address, word));
        address
    };

    step(client, "with no session there is no menu", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), shape.0, (shape.1, 900));
        client.shows(START);
        client.has(script(BAR_MENU).called("a menu with no session"), false);
        client.follow("Pinax");
        client.shows("Nothing is late");
    });
    let first = started("projects/x.md", &["one", "work"]);
    let waits = started("projects/y.md", &["wait"]);
    started("projects/x.md", &["fail"]);
    let runs = started("areas/sea.md", &[]);
    step(client, "the one that waits is first, then the one started last", |client| {
        client.shows(ONE_WAITS);
        client.until(BAR_MENU);
        client.choose("button", ONE_WAITS);
        client.menu_has(&[
            &[CLAUDE, HARBOUR, "Waiting for you"],
            &[CLAUDE, "The sea", "Running"],
            &[CLAUDE, PLANNER, "Ended"],
            &[CLAUDE, PLANNER, "Working"],
        ]);
        reads_well(client, "the sessions", shape);
        shuts_the_menu(client);
    });
    step(client, "every screen says in amber that one waits", |client| {
        for (path, shows) in [
            ("lists/projects", "Active"),
            ("projects/x.md", SHOW),
            ("projects/none.md", "There is no page here"),
            ("", "Nothing is late"),
        ] {
            page(client, &web, path, shows);
            client.shows(ONE_WAITS);
            client.until(&format!("({AMBER})('{ONE_WAITS}')"));
        }
    });
    step(client, "two wait, then none", |client| {
        s.tell(&runs, "wait");
        client.shows(TWO_WAIT);
        client.choose("button", TWO_WAIT);
        client.menu_has(&[
            &[CLAUDE, "The sea", "Waiting for you"],
            &[CLAUDE, HARBOUR, "Waiting for you"],
            &[CLAUDE, PLANNER, "Ended"],
            &[CLAUDE, PLANNER, "Working"],
        ]);
        shuts_the_menu(client);
        for address in [&runs, &waits] {
            s.tell(address, "work");
        }
        client.shows(SESSIONS);
        client.gone("wait for you");
        client.until(&format!("({AMBER})('{SESSIONS}') === false"));
    });
    let second = started("projects/x.md", &["two"]);
    let third = started("projects/x.md", &["three"]);
    for address in [&second, &waits] {
        s.tell(address, "wait");
    }
    step(client, "a page shows the one of its sessions that waits, and offers the others and another", |client| {
        client.shows(TWO_WAIT);
        page(client, &web, "projects/x.md", SHOW);
        client.until(&format!("({AT_THE_TITLE_S_RIGHT})('{SHOW}')"));
        does_not_start(client, SHOW);
        more_has(client, &[&["Claude Code", "Running"], &["Claude Code", "Working"], &["Start another"]]);
        reads_well(client, "the page's sessions", shape);
        shuts_the_menu(client);
        client.choose("button", SHOW);
        client.shows("did two");
        is_said_to(client, "Claude Code", "Waiting for you");
        reads_well(client, "a session", shape);
        hide(client);
    });
    step(client, "else it shows the one started last, and one of the others is picked", |client| {
        s.tell(&second, "end");
        client.gone(TWO_WAIT);
        more_has(client, &[&["Claude Code", "Working"], &["Start another"]]);
        shuts_the_menu(client);
        client.choose("button", SHOW);
        client.shows("did three");
        hide(client);
        picks_another(client, "Claude Code");
        client.shows("did one");
        is_said_to(client, "Claude Code", "Working");
        reads_well(client, "a session that works", shape);
        hide(client);
    });
    step(client, "another that cannot start says why at the title, until a session is shown", |client| {
        machine(&s, "agent = \"not-there\"");
        picks_another(client, "Start another");
        cannot_be_run(client);
        client.shows(SHOW);
        client.choose("button", SHOW);
        client.shows("did three");
        client.gone("cannot be run");
        hide(client);
    });
    step(client, "another starts from the page", |client| {
        machine(&s, "agent = \"claude\"");
        picks_another(client, "Start another");
        client.shows("ready");
        client.gone("did three");
        let held = s.terminals();
        let last = held.last().expect("the session it started");
        assert_eq!(last["labels"]["pinax.page"], "projects/x.md");
        assert!([&first, &third, &runs, &waits].iter().all(|other| last["address"] != ***other), "{last}");
        hide(client);
        for address in [first.as_str(), &third, last["address"].as_str().expect("an address")] {
            s.tell(address, "end");
        }
        client.shows(START);
        client.gone(SHOW);
    });
    step(client, "on a note that is no page of the store's, one that cannot start says why at its button", |client| {
        machine(&s, "agent = \"not-there\"");
        page(client, &web, "raw/note.md", START);
        start(client);
        cannot_be_run(client);
        client.shows(START);
        reads_well(client, "a session not started", shape);
    });
}

#[test]
fn ac123d_ac141b_ac141c_ac213a_ac213b_only_the_store_s_sessions_are_listed_or_reached_each_by_a_title_it_may_tell() {
    let s = store();
    let near = format!("pinax.store={}2", resolved(&s.store()));
    for label in [near.as_str(), "other=1"] {
        s.hc(&[], &["run", "--bg", "--label", label, "cat"]).set_up();
    }
    let (series, review, evidence) = ("n-abc201", "resources/n-abc202.md", "resources/n-abc210.md");
    let finished = "resources/n-abc203.md";
    s.write("resources/pat-doe.md", &written("Pat Doe", "resource", "active", "2026-12-01", &[("tags", "[person]")]));
    s.write(review, &review_page("2027-06-08", "planned", Some("pat-doe"), "2026-12-01", ""));
    s.write(finished, &review_page("2026-12-08", "done", None, "2026-12-01", "\n## Outcome\n\nMade a captain.\n"));
    s.write(evidence, &evidence_page(Some("pat-doe"), &["- 2026-12-05 — ran the drill"]));
    s.write(&format!("resources/{series}.md"), &series_page("Crew talk", &["pat-doe"], ""));
    let told = ["sh", "-c", "printf '\\033]2;Review of Pat Doe\\007'; exec cat"];
    s.session(Some(review), &told);
    s.session(Some(evidence), &told);
    s.session(Some(&format!("resources/{series}.md")), &told);
    s.write("resources/my-half-year.md", &review_page("2027-06-08", "planned", None, "2026-12-01", ""));
    s.session(Some("resources/my-half-year.md"), &["sh", "-c", "printf '\\033]2;What Sam said of me\\007'; exec cat"]);
    s.write("resources/my-evidence.md", &evidence_page(None, &["- 2026-12-05 — ran the drill"]));
    s.session(Some("resources/my-evidence.md"), &told);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let all: [&[&str]; 5] = [
        &["my-evidence", "Running"],
        &["my-half-year", "Running"],
        &["Crew talk", "Running"],
        &["n-abc210", "Running"],
        &["n-abc202", "Running"],
    ];
    let with_the_meeting_gone: [&[&str]; 5] = [all[0], all[1], &["n-abc201", "Running"], all[3], all[4]];

    step(
        client,
        "a review's or an evidence page's has its page's neutral id, and another store's is not there",
        |client| {
            opened_at(client, &web, "", "One thing is late.");
            listed(client, SESSIONS, &all);
            page(client, &web, review, "Review of Pat Doe");
            listed(client, SESSIONS, &all);
        },
    );
    step(client, "so it has when its page cannot be read or is gone", |client| {
        std::fs::write(s.store().join(review), [0xff, 0xfe]).expect("a page that cannot be read");
        std::fs::remove_file(s.store().join(evidence)).expect("a page gone");
        page(client, &web, "", "Wednesday 9 December");
        listed(client, SESSIONS, &all);
        std::fs::remove_file(s.store().join(format!("resources/{series}.md"))).expect("a meeting's page gone");
        client.choose("button", SESSIONS);
        client.menu_has(&with_the_meeting_gone);
        shuts_the_menu(client);
        s.write(&format!("resources/{series}.md"), &series_page("Crew talk", &["pat-doe"], ""));
        client.choose("button", SESSIONS);
        client.menu_has(&all);
        shuts_the_menu(client);
    });
    step(client, "and when the titles are not told", |client| {
        client.does(NO_ANSWER_TO_TITLES);
        s.write("projects/x.md", &project("Route finder", &[]));
        client.shows("Route finder");
        listed(client, SESSIONS, &all);
    });
    s.session(None, &["cat"]);
    s.session(Some("projects/never.md"), &["sh", "-c", "echo aground; exec cat"]);
    s.session(Some("projects/x.md"), &TITLED);
    let has_them = |client: &mut Client, on: &str| {
        client.menu_has(&[
            &["Tide tables", on, "Running"],
            &["sh", NOT_READ, "Running"],
            &["cat", YOUR_DAY, "Running"],
            all[0],
            all[1],
            all[2],
            all[3],
            all[4],
        ]);
    };
    step(
        client,
        "one whose page is gone says so under its program's name, one of no page has the day's, and both open",
        |client| {
            page(client, &web, "", "Route finder");
            client.choose("button", SESSIONS);
            has_them(client, "Route finder");
            client.pick("sh");
            client.shows("aground");
            opens(client, SESSIONS, YOUR_DAY);
            client.gone("aground");
            is_said_to(client, "cat", "Running");
            client.type_on(&the_session(), "adrift");
            client.press_on(&the_session(), "Enter");
            client.shows("adrift");
        },
    );
    step(
        client,
        "an open menu follows a page's title, and says that it cannot be read once the page moved",
        |client| {
            s.write("projects/x.md", &project(PLANNER, &[]));
            client.choose("button", SESSIONS);
            has_them(client, PLANNER);
            std::fs::rename(s.store().join("projects/x.md"), s.store().join("projects/z.md")).expect("a page moved");
            has_them(client, NOT_READ);
            client.pick("Tide tables");
            client.shows("the tide is in");
        },
    );
    step(client, "a finished review shows its sessions and starts none", |client| {
        let first = s.session(Some(finished), &["claude"]);
        s.tell(&first, "one");
        page(client, &web, finished, "Made a captain.");
        client.shows(SHOW);
        let menu = "document.querySelector('main [aria-label=\"More sessions of this page\"], main [aria-labelledby][aria-haspopup]') !== null";
        client.has(script(menu).called("a menu of nothing"), false);
        let second = s.session(Some(finished), &["claude"]);
        more_has(client, &[&["Claude Code", "Running"]]);
        shuts_the_menu(client);
        let third = s.session(Some(finished), &told);
        more_has(client, &[&["Claude Code", "Running"], &["Claude Code", "Running"]]);
        shuts_the_menu(client);
        let fourth = s.session(Some(finished), &["claude"]);
        more_has(
            client,
            &[&["Review of Pat Doe", "Running"], &["Claude Code", "Running"], &["Claude Code", "Running"]],
        );
        shuts_the_menu(client);
        s.tell(&fourth, "end");
        s.hc(&[], &["kill", &third]).set_up();
        s.hc(&[], &["rm", &third]).set_up();
        more_has(client, &[&["Claude Code", "Running"]]);
        client.pick("Claude Code");
        client.shows("did one");
        hide(client);
        for address in [&first, &second] {
            s.tell(address, "end");
        }
        client.gone(SHOW);
        does_not_start(client, "Made a captain.");
    });
    step(
        client,
        "no request reaches another's session, or is answered without the token or from elsewhere",
        |client| {
            page(client, &web, "projects/y.md", START);
            never_says(client, START, &["cat"]);
            start(client);
            client.shows("ready");
            let held = s.terminals();
            let started = held.iter().find(|one| one["labels"]["pinax.page"] == "projects/y.md").expect("the session");
            let mine = started["address"].as_str().expect("an address");
            let asked = client.traffic();
            let mut says = |heard: &Heard, url: &str, headers: &[(String, String)]| {
                let said = client.request(&heard.method, url, headers).expect("an answer");
                assert!(!said.body.contains("ready"), "{}", said.body);
                said.status
            };
            let named: Vec<&Heard> = asked.iter().filter(|heard| names(heard, mine)).collect();
            assert!(!named.is_empty(), "expected a request that names the session");
            for heard in named {
                assert!([101, 200].contains(&says(heard, &heard.url, &sent(heard))), "{heard:?}, as the page asks it");
                for other in ["t1", "t2", "t99", &format!("elsewhere%2F{mine}")] {
                    let url = heard.url.replace(mine, other);
                    assert_eq!(says(heard, &url, &sent(heard)), 404, "{url}");
                    assert_eq!(says(heard, &url, &bare(&sent(heard))), 403, "{url}, with no token");
                }
            }
            let acts: Vec<&Heard> = asked.iter().filter(|heard| heard.method != "GET" || heard.status == 101).collect();
            assert!(
                acts.iter().any(|heard| heard.method != "GET"),
                "expected the request that starts a session: {asked:?}"
            );
            for heard in acts {
                let headers = sent(heard);
                assert_eq!(says(heard, &heard.url, &bare(&headers)), 403, "{heard:?}, with no token");
                assert_eq!(says(heard, &heard.url, &with(&headers, "origin", "http://evil.example")), 403, "{heard:?}");
                assert_eq!(says(heard, &heard.url, &with(&headers, "host", "evil.example")), 403, "{heard:?}");
            }
            assert_eq!(s.terminals().len(), held.len(), "a refused request started a session");
        },
    );
}

#[test]
fn ac141b_ac213a_ac213b_a_locked_store_tells_no_page_s_title_in_the_menu() {
    let s = Sandbox::new().at(NOW).with_hc();
    let (review, series) = ("resources/n-abc202.md", "resources/n-abc201.md");
    let key = s.clone_unlocked(&[
        ("projects/x.md", &project(PLANNER, &[])),
        (review, &review_page("2027-06-08", "planned", None, "2026-12-01", "")),
        (series, &series_page("Crew talk", &[], "")),
    ]);
    s.session(Some(series), &["sh", "-c", "printf '\\033]2;Talk with Pat Doe\\007'; exec cat"]);
    s.session(Some(review), &["sh", "-c", "printf '\\033]2;My review\\007'; exec cat"]);
    s.session(Some("projects/x.md"), &TITLED);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let unlocked: [&[&str]; 3] =
        [&["Tide tables", PLANNER, "Running"], &["n-abc202", "Running"], &["Crew talk", "Running"]];
    let locked: [&[&str]; 3] =
        [&["Tide tables", NOT_READ, "Running"], &["n-abc202", "Running"], &["n-abc201", "Running"]];

    step(client, "unlocked, a session has its page's title under its own", |client| {
        opened_at(client, &web, "", "One thing is late.");
        listed(client, SESSIONS, &unlocked);
    });
    step(
        client,
        "locked, its page cannot be read, and a review's or a regular meeting's has its neutral id",
        |client| {
            s.pinax(&["encrypt", "--lock"]).ok();
            client.shows("Your store is locked");
            listed(client, SESSIONS, &locked);
        },
    );
    step(client, "nothing told to a window opened then holds the title", |client| {
        client.reload();
        client.shows("Your store is locked");
        listed(client, SESSIONS, &locked);
        let traffic = client.traffic();
        assert!(traffic.iter().any(|told| told.url.contains("/api/sessions") && told.body.contains("Tide tables")));
        assert!(!traffic.iter().any(|told| told.body.contains(PLANNER)));
    });
    step(client, "unlocked again, it has its page's", |client| {
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("One thing is late.");
        listed(client, SESSIONS, &unlocked);
    });
}

#[test]
fn ac123c_ac123e_ac141a_ac141e_ac142b_a_session_outlives_the_browser_and_pinax_web_and_is_shown_again_as_it_stands() {
    let s = store();
    s.write(CAFE, "Words of a note.\n");
    let web = s.serve(&[]);
    let mut client = s.client();

    step(&mut client, "a session starts", |client| {
        opened_at(client, &web, "projects/x.md", PLANNER);
        start(client);
        client.shows("ready");
        listed(client, SESSIONS, &[&[CLAUDE, PLANNER, "Running"]]);
    });
    step(&mut client, "another carries the page it was started from, which the store's start hook names", |client| {
        page(client, &web, CAFE_S, "Words of a note.");
        start(client);
        client.shows("ready");
        let labels = json!({"pinax.store": resolved(&s.store()), "pinax.page": CAFE});
        assert_eq!(s.terminals()[1]["labels"], labels);
        assert_eq!(s.agent_saw()[2..4], [&format!("page {CAFE}"), "skip unset"]);
        let told = s.start_hook_said();
        assert!(told.contains(&STARTED_FROM.replace("projects/x.md", CAFE)), "{told}");
    });
    step(&mut client, "the first is opened from the menu, and works", |client| {
        opens(client, SESSIONS, PLANNER);
        typed(client, "work");
        listed(client, SESSIONS, &[&[CLAUDE, "the café & me", "Running"], &[CLAUDE, PLANNER, "Working"]]);
    });
    page(&mut client, &web, "projects/y.md", START);
    assert_eq!(web.interrupt().ok().said(), Vec::<&str>::new());
    never_says(&mut client, "Pinax has stopped", &["The sessions are no longer followed", "reload the page"]);
    client.choose("button", START);
    client.until(&format!(
        "{AT_THE_TITLE}.includes('No session was started: pinax web does not answer, or the page is gone.')"
    ));
    assert_eq!(s.terminals()[0]["state"], "live");
    drop(client);

    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run knows the page each was started from", |client| {
        opened_at(client, &web, CAFE_S, SHOW);
        listed(client, SESSIONS, &[&[CLAUDE, "the café & me", "Running"], &[CLAUDE, PLANNER, "Working"]]);
    });
    step(&mut client, "it shows the one that works as it stands, which then waits", |client| {
        opens(client, SESSIONS, PLANNER);
        client.shows("did work");
        client.shows("hc attach t1");
        typed(client, "wait");
        listed(client, ONE_WAITS, &[&[CLAUDE, PLANNER, "Waiting for you"], &[CLAUDE, "the café & me", "Running"]]);
        assert!(s.hc(&[], &["read", "t1"]).ok().stdout.contains("did wait"), "the line names the session itself");
    });
    drop(client);
    assert_eq!(s.terminals()[0]["state"], "live");
    web.interrupt().ok();

    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run shows the one that waits", |client| {
        opened_at(client, &web, "", "Nothing is late");
        listed(client, ONE_WAITS, &[&[CLAUDE, PLANNER, "Waiting for you"], &[CLAUDE, "the café & me", "Running"]]);
        opens(client, ONE_WAITS, PLANNER);
        client.shows("did wait");
    });
    web.interrupt().ok();
    s.hc(&[], &["send", "--force", "t1", "fail"]).set_up();
    s.hc(&[], &["wait", "t1"]);

    let web = s.serve(&[]);
    step(&mut client, "a later run shows the one that ended badly", |client| {
        let ended: [&[&str]; 2] = [&[CLAUDE, "the café & me", "Running"], &[CLAUDE, PLANNER, "Ended"]];
        opened_at(client, &web, "", "Nothing is late");
        listed(client, SESSIONS, &ended);
        opens(client, SESSIONS, PLANNER);
        client.shows("bye now");
        page(client, &web, "projects/y.md", HARBOUR);
        listed(client, SESSIONS, &ended);
    });
}

#[test]
fn ac141c_ac141d_ac141e_ac141f_at_760_pixels_a_switch_shows_the_page_or_its_session_and_one_not_started_says_why() {
    let s = store();
    let series = "n-abc201";
    let meeting = path_of_meeting(series, "2026-12-16");
    s.write("projects/x.md", &long(PLANNER, ""));
    s.write(&format!("resources/{series}.md"), &series_page("Crew talk", &[], ""));
    s.write(&meeting, &meeting_with(series, "2026-12-16", "planned", &[], &[]));
    s.write("raw/note.md", "Words of a note.\n");
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "a session starts at the right of any page's title", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows("Nothing is late");
        for path in [&meeting, "raw/note.md", "projects/x.md"] {
            page(client, &web, path, START);
            for width in [1440, 760] {
                client.resize(width, 900);
                client.until(&format!("innerWidth === {width} && ({AT_THE_TITLE_S_RIGHT})('{START}')"));
            }
        }
        client.has(script(SWITCH).called("a switch with no session open"), "");
    });
    for word in ["one", "work", "fail"] {
        s.tell(&s.session(None, &["claude"]), word);
    }
    step(client, "the session that starts shows alone, and the switch says when it waits", |client| {
        start(client);
        client.shows("ready");
        client.until(&format!("{SHOWN} === 'false,true'"));
        client.has(SWITCH, "Page|Session");
        client.until(&format!("({FILLS})()"));
        typed(client, "hello");
        typed(client, "work");
        is_said_to(client, "Claude Code", "Working");
        reads_well(client, "a session that works", shape);
        typed(client, "wait");
        client.until(&format!("{SWITCH} === 'Page|Session, waiting for you'"));
        reads_well(client, "a session", shape);
    });
    step(client, "the page is left where it was", |client| {
        client.choose("button", "Page");
        client.until(&format!("{SHOWN} === 'true,false'"));
        reads_well(client, "the page of a session", shape);
        client.does("scrollTo(0, 500)");
        client.until("scrollY === 500");
        client.choose("button", "Session, waiting for you");
        client.until(&format!("{SHOWN} === 'false,true'"));
        client.shows("did wait");
        client.choose("button", "Page");
        client.until(&format!("{SHOWN} === 'true,false'"));
        client.has(script("scrollY").called("the page is left where it was"), 500);
        client.choose("button", "Session, waiting for you");
    });
    step(client, "a link followed shows its page, and a wide window both", |client| {
        client.follow("Pinax");
        client.until(&format!("{SHOWN} === 'true,false'"));
        client.shows("Nothing is late");
        client.resize(1440, 900);
        client.until(&format!("{SHOWN} === 'true,true'"));
        client.has(SWITCH, "");
        client.resize(760, 900);
    });
    step(client, "the menu brings the session to the front, and hidden it leaves the page alone", |client| {
        client.choose("button", ONE_WAITS);
        client.menu_has(&[
            &[CLAUDE, PLANNER, "Waiting for you"],
            &[CLAUDE, YOUR_DAY, "Ended"],
            &[CLAUDE, YOUR_DAY, "Working"],
            &[CLAUDE, YOUR_DAY, "Running"],
        ]);
        reads_well(client, "the sessions", shape);
        client.pick(PLANNER);
        client.until(&format!("{SHOWN} === 'false,true'"));
        hide(client);
        client.until(&format!("{SHOWN} === 'true,false'"));
        client.has(SWITCH, "");
    });
    step(client, "its page has a menu to start another", |client| {
        client.back();
        more_has(client, &[&["Start another"]]);
        reads_well(client, "the page's sessions", shape);
        shuts_the_menu(client);
        client.choose("button", SHOW);
        client.shows("did hello");
    });
    step(client, "one that cannot start says why under its button, and leaves the one that was open", |client| {
        machine(&s, "agent = \"not-there\"");
        client.resize(1279, 800);
        client.follow("Pinax");
        client.follow(HARBOUR);
        client.shows(HARBOUR);
        start(client);
        cannot_be_run(client);
        client.until(UNDER_THE_BUTTON);
        client.shows(START);
        client.shows("did hello");
        assert_eq!(s.terminals().len(), 4);
    });
    step(client, "so it does at 760 pixels, on the page", |client| {
        hide(client);
        client.resize(760, 900);
        client.choose("button", START);
        client.until(&format!("{SHOWN} === 'true,false' && {AT_THE_TITLE}.includes('not-there cannot be run')"));
        page(client, &web, "raw/note.md", START);
        start(client);
        cannot_be_run(client);
        reads_well(client, "a session not started", shape);
    });
    step(client, "it is not said again to who comes back, or once one started", |client| {
        client.follow("Pinax");
        client.shows("Nothing is late");
        client.back();
        client.shows(START);
        says_nothing_of_a_start(client, START);
        machine(&s, "agent = \"claude\"");
        client.choose("button", START);
        client.shows("ready");
        client.choose("button", "Page");
        client.until(&format!("{SHOWN} === 'true,false'"));
        says_nothing_of_a_start(client, "Words of a note.");
    });
}

#[test]
fn ac141e_ac141f_without_an_hc_that_answers_a_note_last_beside_the_page_says_why_and_that_everything_else_works() {
    let series = "n-abc201";
    let meeting = path_of_meeting(series, "2026-12-16");
    let mut s = stored(Sandbox::new().at(NOW)).without_hc();
    s.write("projects/z.md", &(project("The quay", &[]) + "\n## Why\n\nIt is by [[x]].\n"));
    s.write(&format!("resources/{series}.md"), &series_page("Crew talk", &[], ""));
    s.write(&meeting, &meeting_with(series, "2026-12-16", "planned", &[], &[]));
    s.write("raw/note.md", "Words of a note.\n");
    let mut client = s.client();
    let client = &mut client;
    let is_noted = |client: &mut Client, opens: &str, ends: &str| {
        client.shows("Agent sessions are off");
        let opens = format!("Agent sessions are off They run in a program called hc, {opens}");
        let ends = format!("{ends} Everything else works without it.");
        let wanted = format!("a note, last beside the page, from {opens:?} to {ends:?}");
        let note = client.waits_for(LAST_BESIDE, &wanted, |note| {
            note.as_str().is_some_and(|note| note.starts_with(&opens) && note.ends_with(&ends))
        });
        does_not_start(client, "Everything else works without it.");
        note.as_str().expect("the note").len() - opens.len() - ends.len()
    };

    let web = s.serve(&[]);
    step(client, "hc is not on this computer, as every kind of page says", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        for path in ["projects/x.md", "projects/y.md", &meeting, "raw/note.md"] {
            if path != "projects/x.md" {
                client.goto(&format!("{}/{path}", web.origin()));
            }
            let why = "which is not on this computer. Put hc on PATH, or set PINAX_HC to a hc that runs.";
            assert_eq!(is_noted(client, why, ""), 0, "{path}");
            if path == "projects/x.md" {
                reads_well(client, "the note", SHAPES[0]);
            }
        }
        has_the_note_on_the_day(client);
    });
    drop(web);
    s = s.with_env("PINAX_HC", "/nonexistent/hc");
    let web = s.serve(&[]);
    step(client, "hc is not where PINAX_HC says", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        let why = "which is not at /nonexistent/hc. Set PINAX_HC to a hc that runs, or unset it for the hc on PATH.";
        assert_eq!(is_noted(client, why, ""), 0);
        has_the_note_on_the_day(client);
    });
    drop(web);
    s = s.with_hc_of_another_generation();
    let web = s.serve(&[]);
    step(client, "hc is of another generation", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        let why = "which speaks another protocol generation than 1. Set PINAX_HC to an hc of generation 1.";
        assert_eq!(is_noted(client, why, ""), 0);
        has_the_note_on_the_day(client);
    });
    drop(web);
    s = s.with_hc_that_ends_at_once();
    let web = s.serve(&[]);
    step(client, "hc does not answer", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        is_noted(client, "which does not answer (", "). Try hc ls in a terminal.");
        has_the_note_on_the_day(client);
    });
    drop(web);
    s = s.with_hc_that_refuses();
    let web = s.serve(&[]);
    step(client, "hc refuses", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[1].0, (1440, 900));
        is_noted(client, "which refused (the core is full", ").");
        client.resize(SHAPES[1].1, 900);
        client.shows("Agent sessions are off");
        reads_well(client, "the note", SHAPES[1]);
        client.resize(1440, 900);
        has_the_note_on_the_day(client);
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

fn space_of(s: &Sandbox, address: &Value) -> Value {
    let held = s.terminals();
    let started = held.iter().find(|one| one["address"] == *address).expect("the session it started");
    started["labels"]["herdr.space"].clone()
}

#[test]
fn ac183c_ac183d_ac183e_ac183j_a_session_is_in_the_one_space_brain_whatever_run_starts_it_and_starts_without_one() {
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let first = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    let spaces = herdr.spaces();
    let made = &spaces[2];
    let of_it = |key: &str| made[key].as_str().map(str::to_owned);
    assert_eq!(of_it("name").as_deref(), Some("Brain"));
    assert_eq!(std::fs::canonicalize(of_it("folder").expect("a folder")).expect("a folder"), {
        std::fs::canonicalize(s.store()).expect("the store")
    });
    assert_eq!(made["active"], false, "what the window shows does not change");
    assert_eq!(space_of(&s, &first), made["id"]);
    let second = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &second), made["id"]);
    drop(web);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let third = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!((space_of(&s, &third), herdr.spaces().len()), (made["id"].clone(), 3), "no second space is made");

    let asked = herdr.asked();
    machine(&s, "labels = [\"herdr.space=sp1\"]");
    let named = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!((space_of(&s, &named), herdr.asked()), (json!("sp1"), asked.clone()), "herdr is asked nothing");
    machine(&s, "labels = []");
    drop(web);

    let other = s.herdr_at("another-herdr");
    let s = s.with_env("PINAX_HERDR", other.to_str().expect("UTF-8"));
    let web = s.serve(&[]);
    let by_variable = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &by_variable), s.herdr("another-herdr").spaces()[2]["id"]);
    assert_eq!(herdr.asked(), asked, "the one PATH has is not asked");
    drop(web);
    let s = s.with_env("PINAX_HERDR", "");
    let web = s.serve(&[]);
    let by_path = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &by_path), made["id"]);
    assert!(herdr.asked().len() > asked.len(), "an empty variable is none");
    drop(web);
    for missing in ["/nonexistent/herdr", "/dev/null"] {
        let web = s.serve_with(&[("PINAX_HERDR", missing)]);
        let with_none = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
        assert_eq!(space_of(&s, &with_none), Value::Null, "{missing}");
    }
}

#[test]
fn ac183e_a_session_starts_with_no_space_when_herdr_never_answers() {
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    for word in ["ls", "space.new"] {
        herdr.is_well();
        herdr.hangs_at(word);
        let started = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
        assert_eq!(space_of(&s, &started), Value::Null, "it hangs at {word}");
        assert!(herdr.asked().iter().any(|asked| asked.contains(word)), "{word}: {:?}", herdr.asked());
    }
}

#[test]
fn ac183c_ac183e_a_session_s_foot_says_why_it_is_not_in_herdr_s_window_until_another_run() {
    const CLOSED: &str = "Not in herdr's window: it was closed when this session started.";
    const NOT_MADE: &str = "Not in herdr's window: herdr did not make its space.";
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let mut client = s.client();
    let says_nothing = |client: &mut Client| {
        never_says(client, "Same session in a terminal", &["Not in herdr"]);
    };
    let starts = |client: &mut Client, path: &str, shows: &str| {
        page(client, &web, path, shows);
        start(client);
        client.shows("ready");
    };

    step(&mut client, "in its space, the day's session says nothing of the window", |client| {
        opened_at(client, &web, "", "Nothing is late");
        start(client);
        client.shows("ready");
        says_nothing(client);
        assert_eq!(s.terminals()[0]["labels"]["herdr.space"], herdr.spaces()[2]["id"]);
    });
    step(&mut client, "with the window closed it says so, and still does once hidden and shown", |client| {
        herdr.is_closed();
        starts(client, "projects/x.md", PLANNER);
        client.shows(CLOSED);
        reads_well(client, "a session not in the window", ("light", 1279));
        hide(client);
        client.choose("button", SHOW);
        client.shows(CLOSED);
        client.reload();
        client.choose("button", SHOW);
        client.shows(CLOSED);
        assert_eq!(s.terminals()[1]["labels"]["herdr.space"], Value::Null);
    });
    step(&mut client, "with an answer that lists no spaces it says no space was made", |client| {
        herdr.is_well();
        herdr.lists_no_spaces();
        starts(client, "projects/y.md", HARBOUR);
        client.shows(NOT_MADE);
    });
    drop(client);
    drop(web);
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run says neither", |client| {
        opened_at(client, &web, "projects/x.md", SHOW);
        client.choose("button", SHOW);
        client.shows("ready");
        says_nothing(client);
        page(client, &web, "projects/y.md", SHOW);
        client.choose("button", SHOW);
        client.shows("ready");
        says_nothing(client);
    });
    let s = stored(Sandbox::new().at(NOW).with_hc()).with_herdr();
    s.herdr(HERDR_ON_PATH).makes_no_space();
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "with no space made it says that too", |client| {
        opened_at(client, &web, "projects/x.md", START);
        start(client);
        client.shows("ready");
        client.shows(NOT_MADE);
    });
    let s = store().without_herdr();
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "with no herdr on the machine nothing is said", |client| {
        opened_at(client, &web, "projects/x.md", START);
        start(client);
        client.shows("ready");
        says_nothing(client);
    });
}

#[test]
fn ac183a_ac183b_ac183k_ac183l_a_session_starts_from_the_day_is_called_your_day_and_can_move_to_a_page() {
    let s = store();
    s.hc(&[("PINAX_DIR", "/elsewhere"), ("PINAX_PAGE", "projects/other.md")], &["server", "start"]).set_up();
    machine(&s, "labels = [\"note=a=b\"]");
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let mut client = s.client();

    step(&mut client, "the day has the button at the right of its title, at both widths", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(START);
        for width in [1440, 760] {
            client.resize(width, 900);
            client.until(&format!("innerWidth === {width} && ({AT_THE_TITLE_S_RIGHT})('{START}')"));
        }
        reads_well(client, "the day", shape);
        client.resize(1440, 900);
    });
    step(&mut client, "it starts the agent in the store, of no page", |client| {
        start(client);
        client.shows("ready");
        is_as_wide(client, 600);
        let store = resolved(&s.store());
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "note": "a=b" }));
        let lines = ["ran claude with 0", &format!("in {store}"), "page ", "skip unset", &format!("store: {store}")];
        assert_eq!(s.agent_saw(), lines);
        works_on(client, "Working on your day", None);
        offers_no_move(client);
        client.gone(START);
        client.shows("Nothing is late");
    });
    step(&mut client, "hidden, the day shows it again, with a menu beside the button", |client| {
        hide(client);
        client.until(&format!("({AT_THE_TITLE_S_RIGHT})('{SHOW}')"));
        does_not_start(client, "Nothing is late");
        more_has(client, &[&["Start another"]]);
        shuts_the_menu(client);
        listed(client, SESSIONS, &[&[CLAUDE, YOUR_DAY, "Running"]]);
    });
    let another = s.session(None, &["claude"]);
    step(&mut client, "its button opens the one that waits, and its menu has the other", |client| {
        s.tell(&another, "wait");
        more_has(client, &[&["Claude Code", "Running"], &["Start another"]]);
        shuts_the_menu(client);
        client.choose("button", SHOW);
        client.shows("did wait");
        is_said_to(client, "Claude Code", "Waiting for you");
        works_on(client, "Working on your day", None);
        hide(client);
        s.hc(&[], &["kill", &another]).set_up();
        s.hc(&[], &["rm", &another]).set_up();
        more_has(client, &[&["Start another"]]);
        shuts_the_menu(client);
    });
    step(&mut client, "one that cannot start says why on the day", |client| {
        machine(&s, "agent = \"not-there\"");
        picks_another(client, "Start another");
        client.shows("No session was started: not-there cannot be run. Put it on PATH");
        client.shows(SHOW);
        machine(&s, "agent = \"claude\"");
    });
    drop(client);
    drop(web);
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run knows it too, and shows it beside a page", |client| {
        opened_at(client, &web, "projects/x.md", START);
        opens(client, SESSIONS, YOUR_DAY);
        client.shows("ready");
        works_on(client, "Working on your day", None);
    });
    step(&mut client, "told to work on that page, it is the page's, and the day may start another", |client| {
        client.choose("button", MOVE);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        no_longer_offers_a_move(client);
        heard(&s, &["wait", "I am now on projects/x.md: \"this page\" means that one from here on."]);
        listed(client, SESSIONS, &[&[CLAUDE, PLANNER, "Running"]]);
        client.follow("Pinax");
        client.shows("Nothing is late");
        client.shows(START);
    });
}

#[test]
fn ac183f_ac183h_a_session_that_ended_well_is_gone_at_once_and_one_that_ended_badly_is_closed_by_its_cross() {
    let s = store();
    let lost = s.session(Some("resources/n-abc123.md"), &["cat"]);
    s.hc_is_killed();
    let over = s.session_of_another_store(&["sh", "-c", "exit 0"]);
    let other = s.session_of_another_store(&["cat"]);
    let well = s.session(Some("projects/x.md"), &["claude"]);
    let badly = s.session(Some("projects/y.md"), &["claude"]);
    let killed = s.session(None, &["sh", "-c", "kill -9 $$"]);
    s.tell(&well, "end");
    s.tell(&badly, "fail");
    for address in [&over, &well, &badly, &killed] {
        s.hc(&[], &["wait", address]);
    }
    let web = s.serve(&[]);
    hc_has(&s, &[&lost, &over, &other, &badly, &killed]);
    let client = &mut s.client();

    step(client, "one that ended well while no pinax web ran is not listed, those that ended badly are", |client| {
        opened_at(client, &web, "projects/x.md", START);
        listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"], &[CLAUDE, HARBOUR, "Ended"], &["n-abc123", "Ended"]]);
    });
    step(client, "one that was lost has ended too, and its cross takes it away", |client| {
        opens(client, SESSIONS, "n-abc123");
        is_said_to(client, "cat", "Ended");
        client.choose("button", CLOSE);
        listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"], &[CLAUDE, HARBOUR, "Ended"]]);
        hc_has(&s, &[&over, &other, &badly, &killed]);
    });
    step(client, "the cross of one that ended badly takes it away", |client| {
        opens(client, SESSIONS, HARBOUR);
        client.shows("bye now");
        is_said_to(client, "Claude Code", "Ended");
        works_on(client, "Working on The harbour", Some("/projects/y.md"));
        never_offers(client, END);
        offers_no_move(client);
        reads_well(client, "a session that ended", ("light", 1279));
        client.choose("button", CLOSE);
        client.until("document.querySelector('[aria-label=\"Agent sessions\"]') === null");
        listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"]]);
        hc_has(&s, &[&over, &other, &killed]);
        acts_on_no_other(client, &badly, &other);
        acts_on_no_other(client, &badly, &over);
        hc_has(&s, &[&over, &other, &killed]);
        assert_eq!(s.terminals()[1]["state"], "live");
    });
    step(
        client,
        "one that ends well leaves the menu and hc at once, its last screen staying until it is hidden",
        |client| {
            start(client);
            client.shows("ready");
            typed(client, "hello");
            client.type_on(&the_session(), "end");
            client.press_on(&the_session(), "Enter");
            client.shows("bye now");
            is_said_to(client, "Claude Code", "Ended");
            hc_has(&s, &[&over, &other, &killed]);
            listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"]]);
            client.shows("did hello");
            never_says(client, START, &["no longer followed"]);
            client.choose("button", CLOSE);
            client.gone("did hello");
            client.shows(START);
        },
    );
    step(client, "or until another is opened", |client| {
        start(client);
        client.shows("ready");
        client.type_on(&the_session(), "end");
        client.press_on(&the_session(), "Enter");
        client.shows("bye now");
        opens(client, SESSIONS, YOUR_DAY);
        client.gone("bye now");
        client.choose("button", CLOSE);
        client.gone(SESSIONS);
        hc_has(&s, &[&over, &other]);
    });
}

#[test]
fn ac183g_ac183h_a_session_is_ended_once_agreed_and_stays_with_the_reason_when_hc_cannot_stop_it() {
    let s = store().with_hc_that_refuses_at_times();
    let other = s.session_of_another_store(&["cat"]);
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let mine = |s: &Sandbox| s.terminals()[1]["address"].as_str().expect("an address").to_owned();

    step(client, "it asks first, and the one that keeps it has the focus", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), shape.0, (shape.1, 900));
        start(client);
        client.shows("ready");
        typed(client, "work");
        client.choose("button", END);
        client.shows("End this session?");
        client.shows("Claude Code stops, and what it was doing is left as it is. What it wrote in the store stays.");
        client.until(&format!("document.activeElement?.textContent.trim() === '{KEEP}'"));
        reads_well(client, "the question", shape);
        client.press_on(&named("button", KEEP), "Enter");
        client.gone("End this session?");
        is_said_to(client, "Claude Code", "Working");
        assert_eq!(s.terminals()[1]["state"], "live");
    });
    step(client, "hc refuses to stop it, and it stays", |client| {
        s.has_hc_refuse("terminal.kill");
        client.choose("button", END);
        ends(client);
        says_under_the_bar(client, "The session was not ended: hc refused (the core is full).");
        reads_well(client, "a session not ended", shape);
        assert_eq!(s.terminals()[1]["state"], "live");
        listed(client, SESSIONS, &[&[CLAUDE, PLANNER, "Working"]]);
    });
    step(client, "hc does not answer, and it says so instead", |client| {
        s.has_hc_fall_silent_at("terminal.kill");
        client.choose("button", END);
        ends(client);
        client.until(&format!("({UNDER_THE_BAR})(/^The session was not ended: hc does not answer \\(.+\\)\\. Try hc ls in a terminal\\.$/)"));
        s.has_hc_fall_silent_at("");
    });
    let address = mine(&s);
    step(client, "agreed, it is stopped and gone, its last screen staying", |client| {
        s.has_hc_refuse("");
        client.choose("button", END);
        ends(client);
        is_said_to(client, "Claude Code", "Ended");
        client.shows("did work");
        client.gone(SESSIONS);
        client.gone("The session was not ended");
        hc_has(&s, &[&other]);
        client.choose("button", CLOSE);
        client.shows(START);
        client.gone("did work");
    });
    step(client, "no other terminal is ended by the request that ended it, whoever asks", |client| {
        acts_on_no_other(client, &address, &other);
        assert_eq!(s.terminals()[0]["state"], "live", "a terminal that is no session of the store's was stopped");
    });
    step(
        client,
        "one that hc would not take away is only hidden next, and asked about again once reopened",
        |client| {
            start(client);
            client.shows("ready");
            client.type_on(&the_session(), "fail");
            client.press_on(&the_session(), "Enter");
            is_said_to(client, "Claude Code", "Ended");
            s.has_hc_refuse("terminal.rm");
            client.choose("button", CLOSE);
            says_under_the_bar(client, "The session was not closed: hc refused (the core is full).");
            client.choose("button", CLOSE);
            client.gone("bye now");
            s.has_hc_refuse("");
            opens(client, SESSIONS, PLANNER);
            client.shows("bye now");
            client.gone("The session was not closed");
            client.choose("button", CLOSE);
            client.gone(SESSIONS);
            hc_has(&s, &[&other]);
        },
    );
}

#[track_caller]
fn ends(client: &mut Client) {
    let agree = format!(
        "[...document.querySelectorAll('[role=dialog] button')].findLast((at) => at.textContent.trim() === '{END}').click()"
    );
    client.shows("End this session?");
    client.does(&agree);
    client.gone("End this session?");
}

fn naming(heard: &Heard, address: &str) -> bool {
    names(heard, address) || heard.posted.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word == address)
}

#[track_caller]
fn acts_on_no_other(client: &mut Client, mine: &str, other: &str) {
    let acts = |heard: &Heard| heard.method != "GET" && naming(heard, mine);
    client.hears(&format!("something of the session {mine}"), acts);
    for heard in client.traffic().into_iter().filter(acts) {
        refuses_for(client, &heard, mine, other);
    }
}

#[track_caller]
fn refuses_for(client: &mut Client, heard: &Heard, mine: &str, other: &str) {
    let swapped = |text: &str| text.replace(mine, other);
    let (url, posted, headers) = (swapped(&heard.url), swapped(&heard.posted), sent(heard));
    let mut status = |headers: &[(String, String)]| {
        client.request_with(&heard.method, &url, headers, &posted).expect("an answer").status
    };
    assert_eq!(status(&headers), 404, "{url} {posted}");
    assert_eq!(status(&bare(&headers)), 403, "{url} {posted}, with no token");
    assert_eq!(status(&with(&headers, "origin", "http://evil.example")), 403, "{url} {posted}, from elsewhere");
}

#[test]
fn ac183h_ac183k_ac183l_ac183m_a_session_moves_to_the_page_beside_it_by_one_message_and_says_what_it_works_on() {
    let s = store().with_hc_that_refuses_at_times();
    let finished = "resources/n-abc203.md";
    let review = "resources/n-abc202.md";
    s.write("resources/pat.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    s.write(finished, &review_page("2026-12-08", "done", None, "2026-12-01", "\n## Outcome\n\nMade a captain.\n"));
    s.write(review, &review_page("2027-06-08", "planned", Some("pat"), "2026-12-01", ""));
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let mut client = s.client();

    step(&mut client, "beside its own page it names it, and there is nothing to move to", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), shape.0, (shape.1, 900));
        start(client);
        client.shows("ready");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        offers_no_move(client);
        reads_well(client, "a session beside its page", shape);
    });
    step(&mut client, "beside the day, a list or a finished review neither", |client| {
        client.follow("Pinax");
        client.shows("Nothing is late");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        offers_no_move(client);
        for (link, shows) in [("Projects 2", "Active"), ("Reviews 1", "Past")] {
            client.choose("button", "Side bar");
            client.follow(link);
            client.shows(shows);
            offers_no_move(client);
        }
        client.until(&format!(
            "[...document.querySelectorAll('main a[href=\"/{finished}\"]')].filter((at) => at.checkVisibility()).map((at) => at.click()).length === 1"
        ));
        client.shows("Made a captain.");
        offers_no_move(client);
    });
    step(&mut client, "beside another page it can move, but not while it asks something", |client| {
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "Control+k");
        client.fill("Title or name", "Pat Doe");
        client.press_on(&field("Title or name"), "Enter");
        client.until(
            "[...document.querySelectorAll('h1')].some((at) => at.checkVisibility() && at.textContent === 'Pat Doe')",
        );
        client.offers("button", MOVE);
        s.tell("t1", "wait");
        is_said_to(client, "Claude Code", "Waiting for you");
        client.choose("button", MOVE);
        says_under_the_bar(client, "The session was not told: it is waiting for your answer. Answer it first.");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        reads_well(client, "a session not told", shape);
        heard(&s, &["wait"]);
    });
    step(&mut client, "nor when hc does not send it", |client| {
        s.tell("t1", "work");
        is_said_to(client, "Claude Code", "Working");
        s.has_hc_refuse("terminal.send");
        client.choose("button", MOVE);
        says_under_the_bar(client, "The session was not told: hc refused (the core is full).");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        heard(&s, &["wait", "work"]);
        s.has_hc_refuse("");
    });
    step(&mut client, "told, once what is half typed was sent, it is that page's", |client| {
        client.focuses(&the_session());
        client.type_on(&the_session(), "half");
        client.shows("half");
        client.choose("button", MOVE);
        let sent = || s.hc_was_asked().iter().filter(|asked| asked.contains("terminal.send")).count();
        assert!((0..20000).any(|_| sent() == 3), "expected hc to be asked to send it: {:?}", s.hc_was_asked());
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        assert_eq!(s.agent_heard(), ["wait", "work"], "it waits for what is half typed");
        hide(client);
        opens(client, SESSIONS, PLANNER);
        client.shows("half");
        client.until("[...document.querySelectorAll('[aria-label=\"Agent sessions\"] button')].filter((one) => one.textContent.includes('Work on this page')).map((one) => one.click()).length === 1");
        client.stands_still();
        assert_eq!(sent(), 3, "it is told once, also when it was hidden meanwhile");
        client.focuses(&the_session());
        client.press_on(&the_session(), "Enter");
        works_on(client, "Working on Pat Doe", Some("/resources/pat.md"));
        client.gone("The session was not told");
        no_longer_offers_a_move(client);
        heard(&s, &["wait", "work", "half", NOW_ON_PAT]);
        assert_eq!(s.terminals()[0]["labels"]["pinax.page"], "resources/pat.md");
        listed(client, SESSIONS, &[&[CLAUDE, "Pat Doe", "Working"]]);
    });
    step(&mut client, "hidden, that page shows it and the first may start one", |client| {
        hide(client);
        client.shows(SHOW);
        page(client, &web, "projects/x.md", START);
    });
    step(&mut client, "its hook names the page it is on when its context is cleared", |client| {
        s.tell("t1", "clear");
        opens(client, SESSIONS, "Pat Doe");
        client.shows("did clear");
        let store = format!("store: {}", resolved(&s.store()));
        assert_eq!(s.where_said(), [store, STARTED_FROM.replace("projects/x.md", "resources/pat.md")]);
    });
    step(&mut client, "no other terminal is told by the request that told it", |client| {
        let other = s.session_of_another_store(&["cat"]);
        page(client, &web, "projects/x.md", START);
        opens(client, SESSIONS, "Pat Doe");
        client.choose("button", MOVE);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        acts_on_no_other(client, "t1", &other);
        let held = s.terminals();
        assert_eq!(held[1]["labels"], json!({ "pinax.store": format!("{}2", resolved(&s.store())) }));
        assert!(!s.hc(&[], &["read", &other]).ok().stdout.contains("I am now on"));
    });
    drop(client);
    drop(web);

    let web = s.serve(&[]);
    let mut client = s.client();
    let gone = "a later run knows the page it is on, and says when that page is gone";
    step_that_complains(&mut client, gone, &["404"], |client| {
        opened_at(client, &web, "projects/x.md", SHOW);
        client.choose("button", SHOW);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        std::fs::remove_file(s.store().join("projects/x.md")).expect("a page gone");
        client.shows("There is no page here");
        works_on(client, UNREADABLE, None);
        s.write("projects/x.md", &project(PLANNER, &[]));
        client.gone("There is no page here");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
    });
    let of_the_review = s.session(Some(review), &["claude"]);
    let unreadable = "a review that cannot be read is one too, whatever its path tells";
    step_that_complains(&mut client, unreadable, &["404"], |client| {
        opens(client, SESSIONS, "n-abc202");
        works_on(client, "Working on n-abc202", Some(&format!("/{review}")));
        std::fs::write(s.store().join(review), [0xff, 0xfe]).expect("a page that cannot be read");
        works_on(client, UNREADABLE, None);
    });
    let named = "under 768 px, where the page is out of view, the line says which one the button means";
    step_that_complains(&mut client, named, &["404"], |client| {
        client.resize(760, 900);
        client.shows("This page is Route planner");
        client.offers("button", MOVE);
        client.resize(1440, 900);
        client.gone("This page is");
    });
    let closed = "one that was not told, and then ended badly, is still taken away by its cross";
    step_that_complains(&mut client, closed, &["404"], |client| {
        typed(client, "wait");
        is_said_to(client, "Claude Code", "Waiting for you");
        client.choose("button", MOVE);
        says_under_the_bar(client, "The session was not told: it is waiting for your answer. Answer it first.");
        client.focuses(&the_session());
        client.type_on(&the_session(), "fail");
        client.press_on(&the_session(), "Enter");
        is_said_to(client, "Claude Code", "Ended");
        client.choose("button", CLOSE);
        client.gone("bye now");
        assert!(s.terminals().iter().all(|one| one["address"] != *of_the_review), "hc still holds it");
    });
}

fn roped(text: &str) -> Value {
    let mut task = pinax_spec::task(ROPE, 1, &[], "");
    task["summary"] = json!(text);
    json!([task])
}

const ROPE: &str = "0000000b-1111-4111-8111-111111111111";

const BUY: &str = "Buy the rope";

const NOW_ON_ROPE: &str =
    "I am now on task:0000000b: \"this task\" means that one from here on. pinax task show task:0000000b reads it.";

#[test]
fn ac184i_a_session_starts_on_a_task_moves_to_a_page_and_back_and_hc_is_told_its_id_alone() {
    let s = store().with_hc_that_refuses_at_times();
    s.hc(&[("PINAX_TASK", "elsewhere")], &["server", "start"]).set_up();
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut client = s.client();
    let of_the_task = format!("tasks/{ROPE}");
    let link = format!("/{of_the_task}");
    let store = resolved(&s.store());

    step(&mut client, "from its screen, with its whole id and of no page", |client| {
        client.open_as(&address_of(&web, &of_the_task), SHAPES[0].0, (SHAPES[0].1, 900));
        client.offers("heading", BUY);
        client.until(&format!("({AT_THE_TITLE_S_RIGHT})('{START}')"));
        tabs_to(client, "Tab", &format!("page: {START}"));
        client.press_on(&named("button", START), "Enter");
        client.shows("ready");
        works_on(client, "Working on Buy the rope", Some(&link));
        offers_no_move(client);
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "pinax.task": ROPE }));
        let saw = s.agent_saw();
        assert_eq!(saw[2..5], ["page ".to_owned(), format!("task {ROPE}"), "skip unset".to_owned()]);
        assert!(saw[6].contains("task:0000000b 'Buy the rope'"), "{saw:?}");
        reads_well(client, "a session on a task", SHAPES[0]);
    });
    step(&mut client, "hidden, its screen shows it, and the menu names it by its text", |client| {
        hide(client);
        client.shows(SHOW);
        does_not_start(client, SHOW);
        listed(client, SESSIONS, &[&[CLAUDE, BUY, "Running"]]);
        s.pinax(&["task", "set", ROPE, "--text", "Buy the blue rope"]).ok();
        client.offers("heading", "Buy the blue rope");
        listed(client, SESSIONS, &[&[CLAUDE, "Buy the blue rope", "Running"]]);
        s.pinax(&["task", "set", ROPE, "--text", BUY]).ok();
        client.offers("heading", BUY);
    });
    step(&mut client, "moved to a page it is that page's alone", |client| {
        page(client, &web, "projects/x.md", START);
        opens(client, SESSIONS, BUY);
        client.choose("button", MOVE);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "pinax.page": "projects/x.md" }));
        hide(client);
        page(client, &web, &of_the_task, START);
    });
    step(&mut client, "and back to the task, told by one message", |client| {
        opens(client, SESSIONS, PLANNER);
        client.choose("button", MOVE);
        works_on(client, "Working on Buy the rope", Some(&link));
        no_longer_offers_a_move(client);
        heard(&s, &["I am now on projects/x.md: \"this page\" means that one from here on.", NOW_ON_ROPE]);
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "pinax.task": ROPE }));
        s.tell("t1", "clear");
        client.shows("did clear");
        assert!(s.where_said()[1].contains("task:0000000b 'Buy the rope'"), "{:?}", s.where_said());
    });
    step(&mut client, "a finished task's session goes on", |client| {
        client.choose("button", "Done");
        client.shows("Done 9 December");
        works_on(client, "Working on Buy the rope", Some(&link));
        client.focuses(&the_session());
        typed(client, "work");
        hide(client);
        client.shows(SHOW);
        listed(client, SESSIONS, &[&[CLAUDE, BUY, "Working"]]);
    });
    for asked in s.hc_was_asked().iter().chain(&s.terminals().iter().map(Value::to_string).collect::<Vec<_>>()) {
        assert!(!asked.contains("rope") && !asked.contains("Buy"), "hc is told a word of the task: {asked}");
    }
}

#[test]
fn ac184i_a_session_starts_on_a_task_there_is_and_on_no_other() {
    let s = store();
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let start = |app: &mut pinax_spec::Asking, of: &str| {
        app.answer("POST", &format!("/api/session?from=tasks/{of}&cols=80&rows=24"), "").status
    };
    for of in [ROPE.replace("0b-", "0c-").as_str(), "task:0000000b", "0000000b", "..", ""] {
        assert_eq!(start(&mut app, of), 404, "{of:?}");
    }
    assert!(s.terminals().is_empty());
    assert_eq!(start(&mut app, ROPE), 200);
    assert_eq!(s.terminals()[0]["labels"]["pinax.task"], ROPE);
    let on_a_page = s.session(Some("projects/x.md"), &["cat"]);
    let moves = |app: &mut pinax_spec::Asking, to: &str| {
        app.answer("POST", &format!("/api/session/page?at={on_a_page}&to=tasks/{to}"), "").status
    };
    let labels = |s: &Sandbox| {
        s.terminals().into_iter().find(|one| one["address"] == *on_a_page).expect("the session")["labels"].clone()
    };
    let was = labels(&s);
    for to in [ROPE.replace("0b-", "0c-").as_str(), "task:0000000b", "0000000b", "..", ""] {
        assert_eq!(moves(&mut app, to), 404, "{to:?}");
    }
    assert_eq!(labels(&s), was);
    assert!(!s.hc(&[], &["read", &on_a_page]).ok().stdout.contains("I am now on"));
    assert_eq!(moves(&mut app, ROPE), 200);
    assert_eq!(labels(&s)["pinax.task"], ROPE);
}

#[test]
fn ac184i_a_task_that_cannot_be_read_has_its_short_id_for_a_name_and_none_of_its_words() {
    let s = Sandbox::new().at(NOW).with_hc();
    let key = s.clone_unlocked(&[("projects/x.md", &project(PLANNER, &[]))]);
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let at = format!("tasks/{ROPE}");
    let named = |app: &mut pinax_spec::Asking| {
        app.post("/api/titles", &json!({ "pages": [at] }))["titles"][&at].as_str().expect("a name").to_owned()
    };
    assert_eq!(named(&mut app), BUY);
    s.pinax(&["encrypt", "--lock"]).ok();
    assert_eq!(named(&mut app), "task:0000000b", "locked");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    assert_eq!(named(&mut app), BUY);
    let file = s.tasks_folder().join(format!("open/{ROPE}.toml"));
    let kept = std::fs::read(&file).expect("the task's file");
    std::fs::write(&file, "text = \n").expect("the file, broken");
    assert_eq!(named(&mut app), "task:0000000b", "broken");
    std::fs::write(&file, kept).expect("the file, as it was");
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert_eq!(named(&mut app), "task:0000000b", "with the tasks off");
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
fn ac213a_ac213b_ac213c_a_session_goes_by_the_title_its_program_set_once_its_page_is_known_not_to_be_private() {
    let s = store();
    s.tasks(&roped(BUY));
    s.write("projects/z.md", &project("The quay", &[]));
    let first = s.session(Some("projects/x.md"), &NAMES_ITSELF);
    s.has_agent_write("printf '\\033]2;Low water\\007'");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a title the program changes while the menu is open changes there", |client| {
        opened_at(client, &web, "projects/y.md", HARBOUR);
        client.choose("button", SESSIONS);
        client.menu_has(&[&["Tide tables", PLANNER, "Running"]]);
        client.until(TWO_LINES);
        s.tell(&first, "High water");
        client.menu_has(&[&["High water", PLANNER, "Running"]]);
        shuts_the_menu(client);
    });
    step(client, "one whose page is not answered for yet is left out, and its bar has no name", |client| {
        client.does(TITLES_COME_LATE);
        start(client);
        client.shows("ready");
        typed(client, "write");
        client.choose("button", SESSIONS);
        client.has_by_then("did write", menu(), vec![["High water", PLANNER, "Running"].map(str::to_owned).to_vec()]);
        client.has(&format!("{IN_THE_SESSION}.startsWith('Starting…')"), true);
        client.does("titlesCome()");
        client.menu_has(&[&["Low water", HARBOUR, "Running"], &["High water", PLANNER, "Running"]]);
        shuts_the_menu(client);
        is_said_to(client, "Low water", "Running");
    });
    let of_the_task = s.session_on(Some(("pinax.task", ROPE)), &TITLED);
    step(client, "one on a task has its text, or its reference when it cannot be read", |client| {
        listed(
            client,
            SESSIONS,
            &[
                &["Tide tables", BUY, "Running"],
                &["Low water", HARBOUR, "Running"],
                &["High water", PLANNER, "Running"],
            ],
        );
        std::fs::write(s.tasks_folder().join(format!("open/{ROPE}.toml")), "text = \n").expect("the task, broken");
        page(client, &web, "projects/z.md", "The quay");
        client.choose("button", SESSIONS);
        client.menu_has(&[
            &["Tide tables", "task:0000000b", "Running"],
            &["Low water", HARBOUR, "Running"],
            &["High water", PLANNER, "Running"],
        ]);
        shuts_the_menu(client);
        s.hc(&[], &["kill", &of_the_task]).set_up();
        s.hc(&[], &["rm", &of_the_task]).set_up();
    });
    step(client, "with no answer for the pages each has the title its page had, or its path, and no other", |client| {
        client.does(NO_ANSWER_TO_TITLES);
        s.session(Some("projects/z.md"), &TITLED);
        client.choose("button", SESSIONS);
        client.menu_has(&[&["projects/z.md", "Running"], &[HARBOUR, "Running"], &[PLANNER, "Running"]]);
        client.pick("projects/z.md");
        client.shows("the tide is in");
        is_said_to(client, "sh", "Running");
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
