use pinax_spec::reading::SHAPES;
use pinax_spec::walking::step;
use pinax_spec::workload::{page as written, project};
use pinax_spec::{
    Client, Heard, Sandbox, Serving, evidence_page, meeting_with, path_of_meeting, resolved, review_page, series_page,
};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const START: &str = "Start a session";

const SHOW: &str = "Show the session";

const HIDE: &str = "Hide the session";

const SESSIONS: &str = "Sessions";

const MORE: &str = "More sessions of this page";

const ONE_WAITS: &str = "1 session waits for you";

const TWO_WAIT: &str = "2 sessions wait for you";

const HARBOUR: &str = "The harbour";

const PLANNER: &str = "Route planner";

const CAFE: &str = "raw/the café & me.md";

const CAFE_S: &str = "raw/the%20caf%C3%A9%20&%20me.md";

const STARTED_FROM: &str = "this session was started in the web app from 'projects/x.md' — \"this page\" means that one";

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

const AMBER: &str = "(says) => {
    const said = [...document.querySelectorAll('header, header *')].filter((at) => at.textContent.trim() === says).at(-1);
    if (!said) return null;
    const [red, green, blue] = getComputedStyle(said).color.match(/[\\d.]+/g).map(Number);
    return red > green && green > blue && red - blue > 100;
}";

const BAR_MENU: &str = "document.querySelector('header:not(main *) button[aria-haspopup]') !== null";

const NO_ANSWER_TO_TITLES: &str = "(() => {
    const asks = globalThis.fetch;
    globalThis.fetch = (at, ...how) => String(at).includes('/api/titles') ? Promise.reject(new TypeError('gone')) : asks(at, ...how);
})()";

const AT_THE_TITLE_S_RIGHT: &str = "(says) => {
    const button = [...document.querySelectorAll('main button')].find((at) => at.textContent.trim() === says);
    const [at, title] = [button, document.querySelector('main h1')].map((one) => one?.getBoundingClientRect());
    return Boolean(at && title) && at.left >= title.right && at.top < title.bottom && at.bottom > title.top;
}";

const PANEL: &str = "(() => {
    const { top, bottom, left, right, width } = document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect();
    const bar = document.querySelector('header').getBoundingClientRect().bottom;
    const page = [...document.querySelectorAll('main')].find((at) => at.checkVisibility()).getBoundingClientRect();
    return Math.abs(top - bar) <= 1 && Math.abs(bottom - innerHeight) <= 1 && Math.abs(right - innerWidth) <= 1
        && page.right <= left && Math.round(width);
})()";

const OF_THE_PAGE: &str =
    "document.querySelector('[aria-label=\"Agent sessions\"] a[href=\"/projects/x.md\"]')?.textContent === 'Route planner'";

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

const AT_THE_TITLE: &str =
    "[...document.querySelectorAll('main header')].filter((at) => at.checkVisibility()).map((at) => at.innerText).join()";

const LAST_BESIDE: &str = "(() => {
    const heads = [...document.querySelectorAll('main h2')].filter((at) => at.checkVisibility());
    const note = heads.find((at) => at.textContent === 'Agent sessions are off');
    const title = document.querySelector('main h1').getBoundingClientRect();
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
    client.press("Escape");
    client.until("document.querySelector('[role=\"menu\"]') === null");
}

#[track_caller]
fn opens(client: &mut Client, says: &str, session: &str) {
    client.choose("button", says);
    client.pick(session);
}

#[track_caller]
fn typed(client: &mut Client, word: &str) {
    client.keys(word);
    client.press("Enter");
    client.shows(&format!("did {word}"));
}

#[track_caller]
fn is_as_wide(client: &mut Client, width: i64) {
    client.until(&format!("Math.abs({PANEL} - {width}) <= 2"));
}

#[track_caller]
fn tabs_to(client: &mut Client, key: &str, wanted: &str) {
    for _ in 0..40 {
        if client.eval(FOCUSED) == wanted {
            return;
        }
        client.press(key);
    }
    panic!("{key} never reached {wanted:?}, but {}", client.eval(FOCUSED));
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
fn cannot_be_run(client: &mut Client) {
    client.until(&format!("{AT_THE_TITLE}.includes('No session was started: not-there cannot be run. Put it on PATH')"));
}

#[track_caller]
fn does_not_start(client: &mut Client) {
    let text = client.text();
    assert!(!text.contains(START), "{text}");
}

#[track_caller]
fn says_nothing_of_a_start(client: &mut Client) {
    let text = client.text();
    assert!(!text.contains("cannot be run"), "{text}");
}

#[track_caller]
fn reads_well(client: &mut Client, state: &str, (scheme, width): (&str, u32)) {
    assert_eq!(client.violations_but_in_a_session(), json!([]), "{state}, in {scheme} at {width}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    assert_eq!(client.eval(overflow), 0, "{state}, in {scheme} at {width}");
}

#[track_caller]
fn says_nothing_elsewhere(client: &mut Client) {
    assert_eq!(client.eval(BAR_MENU), false);
    client.follow("Pinax");
    client.shows("Nothing is late");
    let text = client.text();
    assert!(!text.contains("hc") && !text.contains("essions"), "the day has no session's place: {text}");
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
    s.tell(address, "end");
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
        assert_eq!(client.eval(BESIDE), "beside");
    });
    step(client, "a session starts beside it, and says so until its program is known", |client| {
        client.eval(TITLES_COME_LATE);
        start(client);
        client.shows("ready");
        assert_eq!(client.eval(&format!("{IN_THE_SESSION}.startsWith('Starting…')")), true, "{}", client.text());
        client.eval("titlesCome()");
        is_said_to(client, "Claude Code", "Running");
        client.shows("Same session in a terminal: hc attach t1");
        client.shows(PLANNER);
        assert_eq!(client.eval(BESIDE), "below", "what was beside the page stands below it");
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
        client.eval("scrollTo(0, 800)");
        client.until("scrollY > 700");
        is_as_wide(client, 600);
        client.drag("slider", -150);
        is_as_wide(client, 750);
        client.drag("slider", 250);
        is_as_wide(client, 500);
        client.eval("document.querySelector('[role=\"slider\"]').focus()");
        client.press("ArrowRight");
        client.until(&format!("{PANEL} > 500"));
        while client.eval(PANEL).as_i64().expect("a width") > 500 {
            client.press("ArrowLeft");
        }
        is_as_wide(client, 500);
    });
    step(client, "it takes what is typed, and its bar says what it does", |client| {
        client.eval("document.querySelector('[aria-label=\"Agent sessions\"] textarea').focus()");
        typed(client, "hello");
        for (word, state) in [("work", "Working"), ("wait", "Waiting for you")] {
            typed(client, word);
            is_said_to(client, "Claude Code", state);
        }
        assert_eq!(client.eval(OF_THE_PAGE), false, "the page beside it needs no naming");
    });
    step(client, "it stays beside the day, and names its page", |client| {
        client.follow("Pinax");
        client.shows("Nothing is late");
        does_not_start(client);
        client.shows("did hello");
        client.until(OF_THE_PAGE);
        client.until(UNDER_THE_DAY);
        is_as_wide(client, 500);
    });
    step(client, "it stays beside another page, and is hidden", |client| {
        client.eval("scrollTo(0, 0)");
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
        client.keys("end");
        client.press("Enter");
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
        let lines = client.long_lines();
        let mut texts: Vec<&str> = lines.iter().map(|(text, _)| text.as_str()).collect();
        texts.sort();
        texts.dedup();
        let all = ["1", "2", "3", "4", "5", "6", "7", "9", "Next: 8", "a", "b", "c", "d"].into_iter();
        assert_eq!(texts, all.chain(["q", "r", "s", "t", "u", "v", "w", "x", "y", "z"]).collect::<Vec<_>>());
        let off: Vec<_> = lines.iter().filter(|(_, widest)| !(40..=80).contains(widest)).collect();
        assert!(off.is_empty(), "{off:?}");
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
        client.keys("x");
        client.shows("half café whole");
        client.keys("x");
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
            client.press(key);
        }
        client.keys("é|");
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
        client.paste("one\u{1b}[201~two\n");
        client.keys("|");
        client.shows("^[[200~one[201~two^M^[[201~|");
        client.paste_by("Shift+Insert", CONTROLS);
        client.press("Escape");
        client.keys("|");
        client.shows("|^[[200~a^Ib201~c^Md^Me^M^Mf^[[201~^[|");
    });
    step(client, "a paste made before a reopened session's screen is drawn is marked as its program asked", |client| {
        hide(client);
        client.click_and_paste_at_once(SHOW, "early\u{1b}[201~bird\n");
        client.keys("|");
        client.shows("|^[[200~early[201~bird^M^[[201~|");
    });
    web.interrupt().ok();
    let web = s.serve(&[]);
    step(client, "so is one made in a later run", |client| {
        opened_at(client, &web, "", "Nothing is late");
        opens(client, SESSIONS, "The quay");
        client.shows("marks asked");
        client.paste("late\u{1b}[201~r\n");
        client.keys("|");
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
        assert_eq!(client.eval(BAR_MENU), false, "a menu with no session");
        client.follow("Pinax");
        client.shows("Nothing is late");
    });
    let first = started("projects/x.md", &["one", "work"]);
    let waits = started("projects/y.md", &["wait"]);
    started("projects/x.md", &["end"]);
    let runs = started("areas/sea.md", &[]);
    step(client, "the one that waits is first, then the one started last", |client| {
        client.shows(ONE_WAITS);
        client.until(BAR_MENU);
        client.choose("button", ONE_WAITS);
        client.menu_has(&[
            &[HARBOUR, "Waiting for you"],
            &["The sea", "Running"],
            &[PLANNER, "Ended"],
            &[PLANNER, "Working"],
        ]);
        reads_well(client, "the sessions", shape);
        client.press("Escape");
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
            &["The sea", "Waiting for you"],
            &[HARBOUR, "Waiting for you"],
            &[PLANNER, "Ended"],
            &[PLANNER, "Working"],
        ]);
        client.press("Escape");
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
        does_not_start(client);
        more_has(client, &[&["Claude Code", "Running"], &["Claude Code", "Working"], &["Start another"]]);
        reads_well(client, "the page's sessions", shape);
        client.press("Escape");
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
        client.press("Escape");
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
        assert_eq!((held.len(), &held[6]["labels"]["pinax.page"]), (7, &json!("projects/x.md")));
        hide(client);
        for address in [first.as_str(), &third, held[6]["address"].as_str().expect("an address")] {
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
fn ac123d_ac141b_ac141c_only_the_store_s_sessions_are_listed_or_reached_each_by_the_title_its_page_may_tell() {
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
    s.session(Some(&format!("resources/{series}.md")), &["claude"]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let all: [&[&str]; 3] = [&["Crew talk", "Running"], &["n-abc210", "Running"], &["n-abc202", "Running"]];

    step(client, "a review's or an evidence page's has its page's neutral id, and another store's is not there", |client| {
        opened_at(client, &web, "", "One thing is late.");
        listed(client, SESSIONS, &all);
        page(client, &web, review, "Review of Pat Doe");
        listed(client, SESSIONS, &all);
    });
    step(client, "so it has when its page cannot be read or is gone", |client| {
        std::fs::write(s.store().join(review), [0xff, 0xfe]).expect("a page that cannot be read");
        std::fs::remove_file(s.store().join(evidence)).expect("a page gone");
        page(client, &web, "", "Wednesday 9 December");
        listed(client, SESSIONS, &all);
    });
    step(client, "and when the titles are not told", |client| {
        client.eval(NO_ANSWER_TO_TITLES);
        s.write("projects/x.md", &project("Route finder", &[]));
        client.shows("Route finder");
        listed(client, SESSIONS, &all);
    });
    s.session(None, &["cat"]);
    s.session(Some("projects/never.md"), &["sh", "-c", "echo aground; exec cat"]);
    s.session(Some("projects/x.md"), &TITLED);
    let has_them = |client: &mut Client, first: &str| {
        client.menu_has(&[&[first, "Running"], &["sh", "Running"], &["cat", "Running"], all[0], all[1], all[2]]);
    };
    step(client, "one with no page there is has its program's name, and opens all the same", |client| {
        page(client, &web, "", "Route finder");
        client.choose("button", SESSIONS);
        has_them(client, "Route finder");
        client.pick("sh");
        client.shows("aground");
        opens(client, SESSIONS, "cat");
        client.gone("aground");
        is_said_to(client, "cat", "Running");
        client.keys("adrift");
        client.press("Enter");
        client.shows("adrift");
    });
    step(client, "an open menu follows a page's title, and has the program's once the page moved", |client| {
        s.write("projects/x.md", &project(PLANNER, &[]));
        client.choose("button", SESSIONS);
        has_them(client, PLANNER);
        std::fs::rename(s.store().join("projects/x.md"), s.store().join("projects/z.md")).expect("a page moved");
        has_them(client, "Tide tables");
        client.pick("Tide tables");
        client.shows("the tide is in");
    });
    step(client, "a finished review shows its sessions and starts none", |client| {
        let first = s.session(Some(finished), &["claude"]);
        s.tell(&first, "one");
        page(client, &web, finished, "Made a captain.");
        client.shows(SHOW);
        let menu = "document.querySelector('main [aria-label=\"More sessions of this page\"], main [aria-labelledby][aria-haspopup]') !== null";
        assert_eq!(client.eval(menu), false, "a menu of nothing");
        let second = s.session(Some(finished), &["claude"]);
        more_has(client, &[&["Claude Code", "Running"]]);
        client.pick("Claude Code");
        client.shows("did one");
        hide(client);
        for address in [&first, &second] {
            s.tell(address, "end");
        }
        client.gone(SHOW);
        does_not_start(client);
    });
    step(client, "no request reaches another's session, or is answered without the token or from elsewhere", |client| {
        page(client, &web, "projects/y.md", START);
        assert!(!client.text().contains("cat"), "{}", client.text());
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
        assert!(acts.iter().any(|heard| heard.method != "GET"), "expected the request that starts a session: {asked:?}");
        for heard in acts {
            let headers = sent(heard);
            assert_eq!(says(heard, &heard.url, &bare(&headers)), 403, "{heard:?}, with no token");
            assert_eq!(says(heard, &heard.url, &with(&headers, "origin", "http://evil.example")), 403, "{heard:?}");
            assert_eq!(says(heard, &heard.url, &with(&headers, "host", "evil.example")), 403, "{heard:?}");
        }
        assert_eq!(s.terminals().len(), held.len(), "a refused request started a session");
    });
}

#[test]
fn ac141b_a_locked_store_tells_no_page_s_title_in_the_menu() {
    let s = Sandbox::new().at(NOW).with_hc();
    let review = "resources/n-abc202.md";
    let key = s.clone_unlocked(&[
        ("projects/x.md", &project(PLANNER, &[])),
        (review, &review_page("2027-06-08", "planned", None, "2026-12-01", "")),
    ]);
    s.session(Some(review), &["sh", "-c", "printf '\\033]2;My review\\007'; exec cat"]);
    s.session(Some("projects/x.md"), &TITLED);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let unlocked: [&[&str]; 2] = [&[PLANNER, "Running"], &["n-abc202", "Running"]];
    let locked: [&[&str]; 2] = [&["Tide tables", "Running"], &["n-abc202", "Running"]];

    step(client, "unlocked, a session has its page's title", |client| {
        opened_at(client, &web, "", "Nothing is late");
        listed(client, SESSIONS, &unlocked);
    });
    step(client, "locked, it has its program's, and a review's its neutral id", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        listed(client, SESSIONS, &locked);
    });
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
        client.shows("Nothing is late");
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
        listed(client, SESSIONS, &[&[PLANNER, "Running"]]);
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
        listed(client, SESSIONS, &[&["the café & me", "Running"], &[PLANNER, "Working"]]);
    });
    page(&mut client, &web, "projects/y.md", START);
    assert_eq!(web.interrupt().ok().said(), Vec::<&str>::new());
    client.shows("Pinax has stopped");
    let text = client.text();
    assert!(!text.contains("The sessions are no longer followed") && !text.contains("reload the page"), "{text}");
    client.choose("button", START);
    client.until(&format!("{AT_THE_TITLE}.includes('No session was started: pinax web does not answer, or the page is gone.')"));
    assert_eq!(s.terminals()[0]["state"], "live");
    drop(client);

    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run knows the page each was started from", |client| {
        opened_at(client, &web, CAFE_S, SHOW);
        listed(client, SESSIONS, &[&["the café & me", "Running"], &[PLANNER, "Working"]]);
    });
    step(&mut client, "it shows the one that works as it stands, which then waits", |client| {
        opens(client, SESSIONS, PLANNER);
        client.shows("did work");
        client.shows("hc attach t1");
        typed(client, "wait");
        listed(client, ONE_WAITS, &[&[PLANNER, "Waiting for you"], &["the café & me", "Running"]]);
        assert!(s.hc(&[], &["read", "t1"]).ok().stdout.contains("did wait"), "the line names the session itself");
    });
    drop(client);
    assert_eq!(s.terminals()[0]["state"], "live");
    web.interrupt().ok();

    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run shows the one that waits", |client| {
        opened_at(client, &web, "", "Nothing is late");
        listed(client, ONE_WAITS, &[&[PLANNER, "Waiting for you"], &["the café & me", "Running"]]);
        opens(client, ONE_WAITS, PLANNER);
        client.shows("did wait");
    });
    web.interrupt().ok();
    s.hc(&[], &["send", "--force", "t1", "end"]).set_up();
    s.hc(&[], &["wait", "t1"]);

    let web = s.serve(&[]);
    step(&mut client, "a later run shows the one that ended", |client| {
        let ended: [&[&str]; 2] = [&["the café & me", "Running"], &[PLANNER, "Ended"]];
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

    step(client, "a session starts at the right of any page's title, and from no day", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows("Nothing is late");
        does_not_start(client);
        for path in [&meeting, "raw/note.md", "projects/x.md"] {
            page(client, &web, path, START);
            for width in [1440, 760] {
                client.resize(width, 900);
                client.until(&format!("innerWidth === {width} && ({AT_THE_TITLE_S_RIGHT})('{START}')"));
            }
        }
        assert_eq!(client.eval(SWITCH), "", "a switch with no session open");
    });
    for word in ["one", "work", "end"] {
        s.tell(&s.session(None, &["claude"]), word);
    }
    step(client, "the session that starts shows alone, and the switch says when it waits", |client| {
        start(client);
        client.shows("ready");
        client.until(&format!("{SHOWN} === 'false,true'"));
        assert_eq!(client.eval(SWITCH), "Page|Session");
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
        client.eval("scrollTo(0, 500)");
        client.until("scrollY === 500");
        client.choose("button", "Session, waiting for you");
        client.until(&format!("{SHOWN} === 'false,true'"));
        client.shows("did wait");
        client.choose("button", "Page");
        client.until(&format!("{SHOWN} === 'true,false'"));
        assert_eq!(client.eval("scrollY"), 500, "the page is left where it was");
        client.choose("button", "Session, waiting for you");
    });
    step(client, "a link followed shows its page, and a wide window both", |client| {
        client.follow("Pinax");
        client.until(&format!("{SHOWN} === 'true,false'"));
        client.shows("Nothing is late");
        client.resize(1440, 900);
        client.until(&format!("{SHOWN} === 'true,true'"));
        assert_eq!(client.eval(SWITCH), "");
        client.resize(760, 900);
    });
    step(client, "the menu brings the session to the front, and hidden it leaves the page alone", |client| {
        client.choose("button", ONE_WAITS);
        client.menu_has(&[
            &[PLANNER, "Waiting for you"],
            &["Claude Code", "Ended"],
            &["Claude Code", "Working"],
            &["Claude Code", "Running"],
        ]);
        reads_well(client, "the sessions", shape);
        client.pick(PLANNER);
        client.until(&format!("{SHOWN} === 'false,true'"));
        hide(client);
        client.until(&format!("{SHOWN} === 'true,false'"));
        assert_eq!(client.eval(SWITCH), "");
    });
    step(client, "its page has a menu to start another", |client| {
        client.back();
        more_has(client, &[&["Start another"]]);
        reads_well(client, "the page's sessions", shape);
        client.press("Escape");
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
        says_nothing_of_a_start(client);
        machine(&s, "agent = \"claude\"");
        client.choose("button", START);
        client.shows("ready");
        client.choose("button", "Page");
        says_nothing_of_a_start(client);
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
        let note = client.eval(LAST_BESIDE);
        let note = note.as_str().expect("the note, last beside the page");
        let opens = format!("Agent sessions are off They run in a program called hc, {opens}");
        assert!(note.starts_with(&opens), "{note}");
        let ends = format!("{ends} Everything else works without it.");
        assert!(note.ends_with(&ends), "{note}");
        does_not_start(client);
        note.len() - opens.len() - ends.len()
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
        says_nothing_elsewhere(client);
    });
    drop(web);
    s = s.with_env("PINAX_HC", "/nonexistent/hc");
    let web = s.serve(&[]);
    step(client, "hc is not where PINAX_HC says", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        let why = "which is not at /nonexistent/hc. Set PINAX_HC to a hc that runs, or unset it for the hc on PATH.";
        assert_eq!(is_noted(client, why, ""), 0);
        says_nothing_elsewhere(client);
    });
    drop(web);
    s = s.with_hc_of_another_generation();
    let web = s.serve(&[]);
    step(client, "hc is of another generation", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        let why = "which speaks another protocol generation than 1. Set PINAX_HC to an hc of generation 1.";
        assert_eq!(is_noted(client, why, ""), 0);
        says_nothing_elsewhere(client);
    });
    drop(web);
    s = s.with_hc_that_ends_at_once();
    let web = s.serve(&[]);
    step(client, "hc does not answer", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), SHAPES[0].0, (SHAPES[0].1, 900));
        is_noted(client, "which does not answer (", "). Try hc ls in a terminal.");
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
        client.press("Enter");
        client.shows("ready");
        client.until(&format!("{FOCUSED} === 'session: keys'"));
        typed(client, "hello");
        client.press("Tab");
        assert_eq!(client.eval(FOCUSED), "session: keys", "Tab is the session's own");
        client.press("Enter");
    });
    step(client, "the keys its foot names leave the screen, and Tab comes back to it", |client| {
        client.shows("Ctrl+Shift+L");
        client.press("Control+Shift+L");
        client.until(&format!("{FOCUSED} === 'session: {HIDE}'"));
        tabs_to(client, "Shift+Tab", "page: Put in focus");
        tabs_to(client, "Tab", "session: keys");
        typed(client, "again");
        assert!(!s.hc(&[], &["read", "t1"]).ok().stdout.contains("^L"), "the keys that leave are not the session's");
    });
    step(client, "they do on another layout, and the session is hidden and shown", |client| {
        client.eval(ON_ANOTHER_LAYOUT);
        client.until(&format!("{FOCUSED} === 'session: {HIDE}'"));
        client.press("Enter");
        client.until(&format!("{FOCUSED} === 'page: {SHOW}'"));
        client.press("Enter");
        client.until(&format!("{FOCUSED} === 'session: keys'"));
        client.press("Control+Shift+L");
        client.press("Enter");
        client.until(&format!("{FOCUSED} === 'page: {SHOW}'"));
    });
    step(client, "the bar's menu opens it, and has the focus once it is hidden", |client| {
        client.follow("Pinax");
        client.shows("Nothing is late");
        tabs_to(client, "Tab", "bar: Sessions");
        client.press("Enter");
        client.menu_has(&[&[PLANNER, "Running"]]);
        client.until("document.activeElement.matches('[role=\"menuitem\"]')");
        client.press("Enter");
        client.until(&format!("{FOCUSED} === 'session: keys'"));
        client.press("Control+Shift+L");
        client.press("Enter");
        client.until(&format!("{FOCUSED} === 'bar: Sessions'"));
    });
}
