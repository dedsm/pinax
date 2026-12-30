use crate::reading::{never_says, shuts_the_menu};
use crate::waiting::{script, the_session};
use crate::workload::project;
use crate::{Client, Heard, Sandbox, Serving};
use serde_json::{Value, json};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const START: &str = "Start a session";

pub const SHOW: &str = "Show the session";

pub const HIDE: &str = "Hide the session";

pub const CLOSE: &str = "Close the session";

pub const END: &str = "End the session";

pub const KEEP: &str = "Keep it running";

pub const YOUR_DAY: &str = "Your day";

pub const CLAUDE: &str = "Claude Code";

pub const SESSIONS: &str = "Sessions";

const MORE: &str = "More sessions of this page";

pub const HARBOUR: &str = "The harbour";

pub const PLANNER: &str = "Route planner";

pub const STARTED_FROM: &str =
    "this session was started in the web app from 'projects/x.md' — \"this page\" means that one";

pub const TITLED: [&str; 3] = ["sh", "-c", "printf '\\033]2;Tide tables\\007the tide is in'; exec cat"];

pub const NAMES_ITSELF: [&str; 3] = [
    "sh",
    "-c",
    "printf '\\033]2;Tide tables\\007named\\n'; while read -r name; do printf '\\033]2;%s\\007did %s\\n' \"$name\" \"$name\"; done",
];

pub const ENDINGS: [(&str, &str); 2] = [("0", "one that ended well"), ("3", "one that ended badly")];

pub const SENT_WITH_NO_WORD_OF_THE_PAGE: u32 = 6500;

pub const SENT_AS_THE_PAGE_TAKES_IT: u32 = 20000;

const TYPES_A_LETTER: &str = "const screen = document.querySelector('.xterm textarea');
    screen.value = 'x';
    screen.dispatchEvent(new InputEvent('input', { data: 'x', inputType: 'insertText', bubbles: true, composed: true }));";

pub const AT_THE_TITLE_S_RIGHT: &str = "(says) => {
    const shown = (of) => [...document.querySelectorAll(of)].filter((at) => at.checkVisibility());
    const button = shown('button').find((at) => at.textContent.trim() === says);
    const [at, title] = [button, shown('h1')[0]].map((one) => one?.getBoundingClientRect());
    return Boolean(at && title) && at.left >= title.right && at.top < title.bottom && at.bottom > title.top;
}";

pub const PANEL: &str = "(() => {
    const { top, bottom, left, right, width } = document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect();
    const bar = document.querySelector('header').getBoundingClientRect().bottom;
    const page = [...document.querySelectorAll('main')].find((at) => at.checkVisibility()).getBoundingClientRect();
    return Math.abs(top - bar) <= 1 && Math.abs(bottom - innerHeight) <= 1 && Math.abs(right - innerWidth) <= 1
        && page.right <= left && Math.round(width);
})()";

pub const IN_THE_SESSION: &str = "document.querySelector('[aria-label=\"Agent sessions\"]').innerText";

pub const SHOWN: &str = "['main', '[aria-label=\"Agent sessions\"]'].map((at) => [...document.querySelectorAll(at)].some((one) => one.checkVisibility({ visibilityProperty: true }))).join()";

pub const FILLS: &str = "() => {
    const [session, screen] = ['[aria-label=\"Agent sessions\"]', '.xterm'].map((at) => document.querySelector(at).getBoundingClientRect());
    const under = document.querySelector('[aria-label=\"Page or session\"]').getBoundingClientRect().bottom;
    return session.width === innerWidth && session.bottom === innerHeight && session.top >= under && session.top < 150
        && screen.height > innerHeight / 2 && screen.bottom <= innerHeight;
}";

pub const FOCUSED: &str = "(() => {
    const at = document.activeElement;
    const place = at?.closest('header:not(main *)') ? 'bar' : at?.closest('[aria-label=\"Agent sessions\"]') ? 'session' : 'page';
    return `${place}: ${at?.tagName === 'TEXTAREA' ? 'keys' : at?.textContent.trim() || at?.getAttribute('aria-label') || document.getElementById(at?.getAttribute('aria-labelledby'))?.textContent || ''}`;
})()";

pub const UNDER_THE_BAR: &str = "(says) => {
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

pub fn stored(s: Sandbox) -> Sandbox {
    s.clean_store();
    s.write("projects/x.md", &project("Route planner", &[]));
    s.write("projects/y.md", &project("The harbour", &[]));
    s
}

pub fn store() -> Sandbox {
    stored(Sandbox::new().at(NOW).with_hc())
}

pub fn machine(s: &Sandbox, web: &str) {
    s.write_local(&format!("[stores.\"{}\".web]\n{web}\n", s.store().display()));
}

pub fn long(title: &str, above: &str) -> String {
    let body: String = (0..80).map(|n| format!("Line {n}\n\n")).collect();
    project(title, &[]) + "\n" + above + &body
}

pub fn address_of(web: &Serving<'_>, path: &str) -> String {
    let (_, key) = web.address().split_once('#').expect("the key in the address");
    format!("{}/{path}#{key}", web.origin())
}

#[track_caller]
pub fn page(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
}

#[track_caller]
pub fn opened_at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.open(&address_of(web, path));
    client.shows(shows);
}

#[track_caller]
pub fn start(client: &mut Client) {
    client.shows(START);
    client.choose("button", START);
}

#[track_caller]
pub fn hide(client: &mut Client) {
    client.choose("button", HIDE);
    client.until("document.querySelector('[aria-label=\"Agent sessions\"]') === null");
}

#[track_caller]
pub fn listed(client: &mut Client, says: &str, sessions: &[&[&str]]) {
    client.choose("button", says);
    client.menu_has(sessions);
    shuts_the_menu(client);
}

#[track_caller]
pub fn opens(client: &mut Client, says: &str, session: &str) {
    client.choose("button", says);
    client.pick(session);
}

#[track_caller]
pub fn typed(client: &mut Client, word: &str) {
    client.type_on(&the_session(), word);
    client.press_on(&the_session(), "Enter");
    client.shows(&format!("did {word}"));
}

#[track_caller]
pub fn is_as_wide(client: &mut Client, width: i64) {
    client.until(&format!("Math.abs({PANEL} - {width}) <= 2"));
}

#[track_caller]
pub fn tabs_to(client: &mut Client, key: &str, wanted: &str) {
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
pub fn is_said_to(client: &mut Client, program: &str, state: &str) {
    client.until(&format!("/^{program}\\s+{state}\\b/.test({IN_THE_SESSION})"));
}

#[track_caller]
pub fn runs_one_that_says(s: &Sandbox, lines: u32) -> String {
    let says = format!(
        "echo ready; read -r code; yes 'one more line of what an agent prints' | head -n {lines}; echo bye now; exit $code"
    );
    s.session(Some("projects/x.md"), &["sh", "-c", &says])
}

#[track_caller]
pub fn tells_what_was_said_last(client: &mut Client, s: &Sandbox, address: &str, code: &str) {
    client.shows("ready");
    let ends = || {
        s.tell(address, code);
        s.hc(&[], &["wait", address]);
        hc_has(s, if code == "0" { &[] } else { std::slice::from_ref(&address) });
    };
    client.is_busy_while(ends, TYPES_A_LETTER);
    is_said_to(client, "sh", "Ended");
    client.shows("bye now");
}

#[track_caller]
pub fn more_has(client: &mut Client, sessions: &[&[&str]]) {
    client.choose("button", MORE);
    client.menu_has(sessions);
}

#[track_caller]
pub fn picks_another(client: &mut Client, says: &str) {
    client.choose("button", MORE);
    client.pick(says);
}

#[track_caller]
pub fn hc_has(s: &Sandbox, addresses: &[&str]) {
    let held =
        |s: &Sandbox| s.terminals().iter().filter_map(|one| one["address"].as_str().map(str::to_owned)).collect();
    let is_so = (0..2000).any(|_| {
        let held: Vec<String> = held(s);
        held == addresses
    });
    assert!(is_so, "expected hc to hold {addresses:?} alone, not {:?}", held(s) as Vec<String>);
}

#[track_caller]
pub fn works_on(client: &mut Client, says: &str, link: Option<&str>) {
    client.until(&format!("{IN_THE_SESSION}.replace(/\\s+/g, ' ').includes({says:?})"));
    let links =
        "[...document.querySelectorAll('[aria-label=\"Agent sessions\"] a')].map((at) => at.getAttribute('href'))";
    client.has(script(links).called(says), json!(link.into_iter().collect::<Vec<_>>()));
}

#[track_caller]
pub fn heard(s: &Sandbox, lines: &[&str]) {
    let is_so = (0..2000).any(|_| !s.terminals().is_empty() && s.agent_heard() == lines);
    assert!(is_so, "expected the agent to have heard {lines:?}, not {:?}", s.agent_heard());
}

#[track_caller]
pub fn does_not_start(client: &mut Client, after: &str) {
    never_says(client, after, &[START]);
}

#[track_caller]
pub fn reads_well(client: &mut Client, state: &str, (scheme, width): (&str, u32)) {
    assert_eq!(client.violations_but_in_a_session(), json!([]), "{state}, in {scheme} at {width}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    client.has(script(overflow).called(format!("{state}, in {scheme} at {width}")), 0);
}

pub fn with(headers: &[(String, String)], name: &str, value: &str) -> Vec<(String, String)> {
    let kept = headers.iter().filter(|(k, _)| k != name);
    kept.cloned().chain([(name.to_owned(), value.to_owned())]).collect()
}

pub fn sent(heard: &Heard) -> Vec<(String, String)> {
    heard.sent.iter().filter(|(name, _)| !name.starts_with(':')).cloned().collect()
}

pub fn bare(headers: &[(String, String)]) -> Vec<(String, String)> {
    let known = ["host", "origin", "connection", "upgrade", "sec-websocket-key", "sec-websocket-version"];
    headers.iter().filter(|(name, _)| known.contains(&name.as_str())).cloned().collect()
}

pub fn names(heard: &Heard, address: &str) -> bool {
    heard.url.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word == address)
}

#[track_caller]
pub fn ends(client: &mut Client) {
    let agree = format!(
        "[...document.querySelectorAll('[role=dialog] button')].findLast((at) => at.textContent.trim() === '{END}').click()"
    );
    client.shows("End this session?");
    client.does(&agree);
    client.gone("End this session?");
}

pub fn roped(text: &str) -> Value {
    let mut task = crate::task(ROPE, 1, &[], "");
    task["summary"] = json!(text);
    json!([task])
}

pub const ROPE: &str = "0000000b-1111-4111-8111-111111111111";

pub const BUY: &str = "Buy the rope";

#[track_caller]
pub fn says_under_the_bar(client: &mut Client, says: &str) {
    client.until(&format!("({UNDER_THE_BAR})({says:?})"));
}
