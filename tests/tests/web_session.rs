use pinax_spec::workload::{page as written, project};
use pinax_spec::{
    Client, Heard, Sandbox, Serving, evidence_page, meeting_with, path_of_meeting, resolved, review_page, series_page,
};
use serde_json::json;

const NOW: &str = "2026-12-09T09:00:00Z";

const START: &str = "Start a session";

const SHOW: &str = "Show the session";

const HIDE: &str = "Hide the session";

const SESSIONS: &str = "Sessions";

const ONE_WAITS: &str = "1 session waits for you";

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

#[track_caller]
fn page(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    opened_in(s.client(), web)
}

#[track_caller]
fn opened_in(mut client: Client, web: &Serving<'_>) -> Client {
    client.open(web.address());
    client.shows("Nothing is late");
    client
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
fn started(client: &mut Client, web: &Serving<'_>) {
    started_from(client, web, "projects/x.md", "Route planner");
}

#[track_caller]
fn started_from(client: &mut Client, web: &Serving<'_>, path: &str, title: &str) {
    page(client, web, path, title);
    start(client);
    client.shows("ready");
}

#[track_caller]
fn typed(client: &mut Client, word: &str) {
    client.keys(word);
    client.press("Enter");
    client.shows(&format!("did {word}"));
}

#[test]
fn ac123a_a_session_started_from_a_page_runs_the_agent_in_the_store_beside_it_and_takes_what_is_typed() {
    let s = store();
    s.write("pinax.toml", "[contexts]\nworkspaces = \"off\"\n");
    s.hc(&[("PINAX_DIR", "/elsewhere"), ("PINAX_PAGE", "projects/other.md")], &["server", "start"]).set_up();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    assert!(!client.text().contains(START), "a session starts from a page, and the day is none");
    started(&mut client, &web);
    client.shows("Route planner");
    let store = resolved(&s.store());
    let saw = s.agent_saw();
    assert_eq!(saw[..4], ["ran claude with 0", &format!("in {store}"), "page projects/x.md", "skip unset"]);
    assert_eq!(saw[4..], [format!("store: {store}"), STARTED_FROM.to_owned()]);
    typed(&mut client, "hello");
    client.follow("Pinax");
    client.shows("Nothing is late");
    client.shows("did hello");
    assert_eq!(client.complaints(), Vec::<String>::new());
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
fn ac123a_the_agent_is_the_one_program_local_toml_names() {
    let s = store();
    machine(&s, "agent = \"raw-agent\"");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", "Route planner");
    start(&mut client);
    client.shows("half caf");
    listed(&mut client, SESSIONS, &[&["Route planner", "Running"]]);
    machine(&s, "agent = \"not-there\"");
    page(&mut client, &web, "projects/y.md", "The harbour");
    start(&mut client);
    client.shows("No session was started: not-there cannot be run. Put it on PATH");
    client.gone("os error");
    client.shows("The harbour");
    for (web, why) in [
        ("agent = \"raw-agent\"\nlabels = [\"x\"]", "local.toml: web.labels: item \"x\" does not match "),
        ("agent = \"raw-agent\"\nother = 1", "local.toml: web.other: "),
        ("labels = []\n[web]\nagent = \"raw-agent\"", "local.toml: "),
    ] {
        machine(&s, web);
        client.reload();
        start(&mut client);
        client.shows(&format!("No session was started: {why}"));
    }
    assert_eq!(s.terminals().len(), 1, "a session started under a setting that does not hold");
    let elsewhere = "[stores.\"/elsewhere\".web]\nother = 1";
    s.write_local(elsewhere);
    client.reload();
    start(&mut client);
    client.shows("ready");
    for wrong in ["claude --resume", "/bin/claude", "-c", ""] {
        machine(&s, &format!("agent = \"{wrong}\""));
        let run = s.pinax(&["config", "--check"]).code(1);
        let why = format!("local.toml: web.agent: \"{wrong}\" does not match ");
        assert!(run.stderr.contains(&why), "{}", run.stderr);
    }
}

#[test]
fn ac123b_bytes_pass_both_ways_unchanged_with_colours_keys_and_the_size() {
    let s = store();
    machine(&s, "agent = \"raw-agent\"");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", "Route planner");
    start(&mut client);
    client.shows("half caf");
    client.keys("x");
    client.shows("half café whole");
    client.keys("x");
    client.until(
        "[...document.querySelectorAll('*')].filter((at) => at.textContent === 'green').map((at) => \
         getComputedStyle(at).color).includes('rgb(10, 120, 30)')",
    );
    let whole = client.until(SIZE);
    client.resize(900, 600);
    let less = client.until(&format!("((size) => size && size[0] < {} && size[1] < {} && size)({SIZE})", whole[0], whole[1]));
    assert!(less[0].as_u64() > Some(5) && less[1].as_u64() > Some(20), "{less} rows and columns");
    for (width, height) in [(800, 700), (880, 640), (900, 600)] {
        client.resize(width, height);
        client.until(&format!("((size) => size && size[1] !== {})({SIZE})", whole[1]));
        client.resize(1280, 800);
        client.until(&format!("JSON.stringify({SIZE}) === '{whole}'"));
    }
    for key in ["Escape", "Control+c", "Control+d", "Tab", "ArrowUp", "Backspace", "Enter"] {
        client.press(key);
    }
    client.keys("é|");
    client.shows("^[^C^D^I^[[A^?^MM-CM-)|");
}

#[test]
fn ac128a_a_marked_paste_reaches_the_program_whole_and_cannot_end_itself() {
    let s = store();
    machine(&s, "agent = \"marking-agent\"");
    let web = s.serve(&[]);
    let mut client = opened_in(s.client_with_a_browser_of_its_own(), &web);
    page(&mut client, &web, "projects/x.md", "Route planner");
    start(&mut client);
    client.shows("marks asked");
    client.paste("one\u{1b}[201~two\n");
    client.keys("|");
    client.shows("^[[200~one[201~two^M^[[201~|");
    client.paste_by("Shift+Insert", CONTROLS);
    client.press("Escape");
    client.keys("|");
    client.shows("|^[[200~a^Ib201~c^Md^Me^M^Mf^[[201~^[|");
    drop(client);

    web.interrupt().ok();
    let web = s.serve(&[]);
    let mut client = opened_in(s.client_with_a_browser_of_its_own(), &web);
    opens(&mut client, SESSIONS, "Route planner");
    client.shows("marks asked");
    client.paste("late\u{1b}[201~r\n");
    client.keys("|");
    client.shows("|^[[200~late[201~r^M^[[201~|");
}

#[test]
fn ac128a_a_paste_made_before_a_reopened_session_s_screen_is_drawn_is_marked_as_its_program_asked() {
    let s = store();
    machine(&s, "agent = \"marking-agent\"");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", "Route planner");
    start(&mut client);
    client.shows("marks asked");
    hide(&mut client);
    client.click_and_paste_at_once(SHOW, "one\u{1b}[201~two\n");
    client.keys("|");
    client.shows("^[[200~one[201~two^M^[[201~|");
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
fn ac128a_a_program_that_asked_for_no_marks_gets_the_same_text_without_them() {
    let s = store();
    machine(&s, "agent = \"raw-agent\"");
    let web = s.serve(&[]);
    let mut client = opened_in(s.client_with_a_browser_of_its_own(), &web);
    page(&mut client, &web, "projects/x.md", "Route planner");
    start(&mut client);
    client.shows("half caf");
    client.keys("x");
    client.shows("half café whole");
    client.keys("x");
    client.until(SIZE);
    client.keys("|");
    client.paste("one\u{1b}[201~\ttwo\u{9b}\r\nthree\n");
    client.keys("|");
    client.shows("|one[201~^Itwo^Mthree^M|");
    client.paste_by("Shift+Insert", CONTROLS);
    client.keys("|");
    client.shows("|a^Ib201~c^Md^Me^M^Mf|");
}

#[test]
fn ac128a_a_program_that_asks_for_marks_no_more_gets_none() {
    let s = store();
    machine(&s, "agent = \"unmarking-agent\"");
    let web = s.serve(&[]);
    let mut client = opened_in(s.client_with_a_browser_of_its_own(), &web);
    page(&mut client, &web, "projects/x.md", "Route planner");
    start(&mut client);
    client.shows("marks asked");
    client.keys("x");
    client.shows("no more marks");
    client.keys("|");
    client.paste("one\u{1b}[201~two\n");
    client.keys("|");
    client.shows("|one[201~two^M|");
}

#[test]
fn ac123a_what_is_said_of_a_change_covers_no_row_of_the_session_s_screen() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started(&mut client, &web);
    s.write("projects/x.md", &(project("Route planner", &[]) + "\n## Why\n\nSo that boats arrive.\n"));
    client.shows("Show me");
    client.until(APART);
    typed(&mut client, "after");
}

const BESIDE: &str = "(() => {
    const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
        ?.getBoundingClientRect();
    const [text, details] = [box('Why'), box('Details')];
    return text && details && (details.left > text.right ? 'beside' : details.top > text.bottom ? 'below' : 'over');
})()";

#[test]
fn ac138i_with_a_session_beside_a_page_what_was_beside_it_stands_below_it() {
    let s = store();
    s.write("projects/x.md", &(project("Route planner", &[]) + "\n## Why\n\nSo that boats arrive.\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", "So that boats arrive.");
    assert_eq!(client.eval(BESIDE), "beside");
    client.choose("button", START);
    client.shows("ready");
    assert_eq!(client.eval(BESIDE), "below");
    hide(&mut client);
    client.until(&format!("({BESIDE}) === 'beside'"));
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
    let mut client = s.client();
    client.open_as(web.address(), "light", (2560, 900));
    client.shows("Wednesday 9 December");
    page(&mut client, &web, "goals/g.md", "Milestones");
    client.choose("button", START);
    client.shows("ready");
    let lines = client.long_lines();
    let mut texts: Vec<&str> = lines.iter().map(|(text, _)| text.as_str()).collect();
    texts.sort();
    texts.dedup();
    let all = ["1", "2", "3", "4", "5", "6", "7", "9", "Next: 8", "a", "b", "c", "d"].into_iter();
    assert_eq!(texts, all.chain(["q", "r", "s", "t", "u", "v", "w", "x", "y", "z"]).collect::<Vec<_>>());
    let off: Vec<_> = lines.iter().filter(|(_, widest)| !(40..=80).contains(widest)).collect();
    assert!(off.is_empty(), "{off:?}");
}

#[test]
fn ac123b_an_output_past_any_window_is_shown_to_its_end() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started(&mut client, &web);
    typed(&mut client, "flood");
    typed(&mut client, "after");
}

#[test]
fn ac123c_a_session_outlives_the_browser_and_pinax_web_and_is_shown_again_as_it_stands() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started(&mut client, &web);
    listed(&mut client, SESSIONS, &[&["Route planner", "Running"]]);
    opens(&mut client, SESSIONS, "Route planner");
    typed(&mut client, "work");
    listed(&mut client, SESSIONS, &[&["Route planner", "Working"]]);
    assert_eq!(web.interrupt().ok().said(), Vec::<&str>::new());
    assert_eq!(s.terminals()[0]["state"], "live");
    drop(client);

    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    listed(&mut client, SESSIONS, &[&["Route planner", "Working"]]);
    opens(&mut client, SESSIONS, "Route planner");
    client.shows("did work");
    client.shows("hc attach t1");
    typed(&mut client, "wait");
    listed(&mut client, ONE_WAITS, &[&["Route planner", "Waiting for you"]]);
    assert!(s.hc(&[], &["read", "t1"]).ok().stdout.contains("did wait"), "the line names the session itself");
    drop(client);
    assert_eq!(s.terminals()[0]["state"], "live");
    web.interrupt().ok();

    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    listed(&mut client, ONE_WAITS, &[&["Route planner", "Waiting for you"]]);
    opens(&mut client, ONE_WAITS, "Route planner");
    client.shows("did wait");
    web.interrupt().ok();
    s.hc(&[], &["send", "--force", "t1", "end"]).set_up();
    s.hc(&[], &["wait", "t1"]);

    let web = s.serve(&[]);
    client.open(web.address());
    listed(&mut client, SESSIONS, &[&["Route planner", "Ended"]]);
    opens(&mut client, SESSIONS, "Route planner");
    client.shows("bye now");
    page(&mut client, &web, "projects/y.md", "The harbour");
    listed(&mut client, SESSIONS, &[&["Route planner", "Ended"]]);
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
fn ac142b_once_the_run_ended_the_line_alone_says_what_to_do() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", START);
    web.interrupt().ok();
    client.shows("Pinax has stopped");
    let text = client.text();
    assert!(!text.contains("The sessions are no longer followed") && !text.contains("reload the page"), "{text}");
}

#[test]
fn ac123d_only_the_app_s_sessions_of_this_store_are_listed_or_reached() {
    let s = store();
    let near = format!("pinax.store={}2", resolved(&s.store()));
    for label in [near.as_str(), "other=1"] {
        s.hc(&[], &["run", "--bg", "--label", label, "cat"]).set_up();
    }
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", START);
    assert!(!client.text().contains("cat"), "{}", client.text());
    started(&mut client, &web);
    listed(&mut client, SESSIONS, &[&["Route planner", "Running"]]);
    let asked = client.traffic();
    let mut says = |heard: &Heard, url: &str, headers: &[(String, String)]| {
        let said = client.request(&heard.method, url, headers).expect("an answer");
        assert!(!said.body.contains("ready"), "{}", said.body);
        said.status
    };
    let named: Vec<&Heard> = asked.iter().filter(|heard| names(heard, "t3")).collect();
    assert!(!named.is_empty(), "expected a request that names the session");
    for heard in named {
        assert!([101, 200].contains(&says(heard, &heard.url, &sent(heard))), "{heard:?}, as the page asks it");
        for other in ["t1", "t2", "t9", "elsewhere%2Ft3"] {
            let url = heard.url.replace("t3", other);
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
    assert_eq!(s.terminals().len(), 3, "a refused request started a session");
}

#[test]
fn ac123g_a_session_carries_the_store_s_label_and_the_machine_s_own() {
    let s = store();
    machine(&s, "labels = [\"herdr.space=sp1\", \"note=a=b\"]");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started(&mut client, &web);
    let labels = json!({
        "pinax.store": resolved(&s.store()), "pinax.page": "projects/x.md", "herdr.space": "sp1", "note": "a=b"
    });
    assert_eq!(s.terminals()[0]["labels"], labels);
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
fn ac123e_the_session_gets_the_store_s_own_start_hook_which_names_its_page() {
    let s = store();
    s.write("raw/the café & me.md", "Words of a note.\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started_from(&mut client, &web, "raw/the%20caf%C3%A9%20&%20me.md", "Words of a note.");
    assert_eq!(s.agent_saw()[2..4], ["page raw/the café & me.md", "skip unset"]);
    let told = s.start_hook_said();
    assert!(told.contains(&STARTED_FROM.replace("projects/x.md", "raw/the café & me.md")), "{told}");
}

const TITLED: [&str; 3] = ["sh", "-c", "printf '\\033]2;Tide tables\\007the tide is in'; exec cat"];

const AMBER: &str = "(says) => {
    const said = [...document.querySelectorAll('header, header *')].filter((at) => at.textContent.trim() === says).at(-1);
    if (!said) return null;
    const [red, green, blue] = getComputedStyle(said).color.match(/[\\d.]+/g).map(Number);
    return red > green && green > blue && red - blue > 100;
}";

const BAR_MENU: &str = "document.querySelector('header:not(main *) button[aria-haspopup]') !== null";

#[test]
fn ac141a_a_session_carries_the_page_it_was_started_from_and_a_later_run_knows_it() {
    let s = store();
    s.write("raw/the café & me.md", "Words of a note.\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started_from(&mut client, &web, "raw/the%20caf%C3%A9%20&%20me.md", "Words of a note.");
    let labels = json!({"pinax.store": resolved(&s.store()), "pinax.page": "raw/the café & me.md"});
    assert_eq!(s.terminals()[0]["labels"], labels);
    drop(client);
    web.interrupt().ok();

    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    listed(&mut client, SESSIONS, &[&["the café & me", "Running"]]);
    page(&mut client, &web, "raw/the%20caf%C3%A9%20&%20me.md", SHOW);
}

#[test]
fn ac141b_every_screen_has_the_store_s_sessions_in_a_menu_those_that_wait_first() {
    let s = store();
    s.write("areas/sea.md", &written("The sea", "area", "active", "2026-12-01", &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", START);
    assert_eq!(client.eval(BAR_MENU), false, "a menu with no session");
    client.follow("Pinax");
    client.shows("Nothing is late");

    let works = s.session(Some("projects/x.md"), &["claude"]);
    s.tell(&works, "work");
    let waits = s.session(Some("projects/y.md"), &["claude"]);
    s.tell(&waits, "wait");
    let ends = s.session(Some("projects/x.md"), &["claude"]);
    s.tell(&ends, "end");
    let runs = s.session(Some("areas/sea.md"), &["claude"]);
    client.shows(ONE_WAITS);
    client.until(BAR_MENU);
    client.choose("button", ONE_WAITS);
    client.menu_has(&[
        &["The harbour", "Waiting for you"],
        &["The sea", "Running"],
        &["Route planner", "Ended"],
        &["Route planner", "Working"],
    ]);
    client.press("Escape");
    for (path, shows) in [
        ("lists/projects", "Active"),
        ("projects/x.md", SHOW),
        ("projects/none.md", "There is no page here"),
        ("", "Nothing is late"),
    ] {
        page(&mut client, &web, path, shows);
        client.shows(ONE_WAITS);
        client.until(&format!("({AMBER})('{ONE_WAITS}')"));
    }

    s.tell(&runs, "wait");
    client.shows("2 sessions wait for you");
    client.choose("button", "2 sessions wait for you");
    client.menu_has(&[
        &["The sea", "Waiting for you"],
        &["The harbour", "Waiting for you"],
        &["Route planner", "Ended"],
        &["Route planner", "Working"],
    ]);
    client.press("Escape");
    for address in [&runs, &waits] {
        s.tell(address, "work");
    }
    client.shows(SESSIONS);
    client.gone("wait for you");
    client.until(&format!("({AMBER})('{SESSIONS}') === false"));
}

#[test]
fn ac141b_a_session_with_no_page_there_is_has_its_program_s_title_or_name_and_opens_all_the_same() {
    let s = store();
    s.session(None, &["cat"]);
    s.session(Some("projects/never.md"), &["sh", "-c", "echo aground; exec cat"]);
    s.session(Some("projects/x.md"), &TITLED);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    listed(&mut client, SESSIONS, &[&["Route planner", "Running"], &["sh", "Running"], &["cat", "Running"]]);
    opens(&mut client, SESSIONS, "sh");
    client.shows("aground");
    opens(&mut client, SESSIONS, "cat");
    client.gone("aground");
    client.until(&format!("/^cat\\s+Running\\b/.test({IN_THE_SESSION})"));
    client.keys("adrift");
    client.press("Enter");
    client.shows("adrift");

    s.write("projects/x.md", &project("Route finder", &[]));
    client.choose("button", SESSIONS);
    client.menu_has(&[&["Route finder", "Running"], &["sh", "Running"], &["cat", "Running"]]);
    std::fs::rename(s.store().join("projects/x.md"), s.store().join("projects/z.md")).expect("a page moved");
    client.menu_has(&[&["Tide tables", "Running"], &["sh", "Running"], &["cat", "Running"]]);
    client.pick("Tide tables");
    client.shows("the tide is in");
}

const NO_ANSWER_TO_TITLES: &str = "(() => {
    const asks = globalThis.fetch;
    globalThis.fetch = (at, ...how) => String(at).includes('/api/titles') ? Promise.reject(new TypeError('gone')) : asks(at, ...how);
})()";

#[test]
fn ac141b_a_review_s_or_an_evidence_page_s_session_has_the_page_s_neutral_id_for_a_title() {
    let s = store();
    let (series, review, evidence) = ("n-abc201", "resources/n-abc202.md", "resources/n-abc210.md");
    s.write("resources/pat-doe.md", &written("Pat Doe", "resource", "active", "2026-12-01", &[("tags", "[person]")]));
    s.write(review, &review_page("2027-06-08", "planned", Some("pat-doe"), "2026-12-01", ""));
    s.write(evidence, &evidence_page(Some("pat-doe"), &["- 2026-12-05 — ran the drill"]));
    s.write(&format!("resources/{series}.md"), &series_page("Crew talk", &["pat-doe"], ""));
    let told = ["sh", "-c", "printf '\\033]2;Review of Pat Doe\\007'; exec cat"];
    s.session(Some(review), &told);
    s.session(Some(evidence), &told);
    s.session(Some(&format!("resources/{series}.md")), &["claude"]);
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("One thing is late.");
    listed(&mut client, SESSIONS, &[&["Crew talk", "Running"], &["n-abc210", "Running"], &["n-abc202", "Running"]]);
    page(&mut client, &web, review, "Review of Pat Doe");
    let all: [&[&str]; 3] = [&["Crew talk", "Running"], &["n-abc210", "Running"], &["n-abc202", "Running"]];
    listed(&mut client, SESSIONS, &all);
    std::fs::write(s.store().join(review), [0xff, 0xfe]).expect("a page that cannot be read");
    std::fs::remove_file(s.store().join(evidence)).expect("a page gone");
    page(&mut client, &web, "", "Wednesday 9 December");
    listed(&mut client, SESSIONS, &all);
    client.eval(NO_ANSWER_TO_TITLES);
    s.write("projects/x.md", &project("Route finder", &[]));
    client.shows("Route finder");
    listed(&mut client, SESSIONS, &all);
}

#[test]
fn ac141b_a_locked_store_tells_no_page_s_title_in_the_menu() {
    let s = Sandbox::new().at(NOW).with_hc();
    let review = "resources/n-abc202.md";
    let key = s.clone_unlocked(&[
        ("projects/x.md", &project("Route planner", &[])),
        (review, &review_page("2027-06-08", "planned", None, "2026-12-01", "")),
    ]);
    s.session(Some(review), &["sh", "-c", "printf '\\033]2;My review\\007'; exec cat"]);
    s.session(Some("projects/x.md"), &TITLED);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let unlocked: [&[&str]; 2] = [&["Route planner", "Running"], &["n-abc202", "Running"]];
    let locked: [&[&str]; 2] = [&["Tide tables", "Running"], &["n-abc202", "Running"]];
    listed(&mut client, SESSIONS, &unlocked);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    listed(&mut client, SESSIONS, &locked);
    client.reload();
    client.shows("Your store is locked");
    listed(&mut client, SESSIONS, &locked);
    let traffic = client.traffic();
    assert!(traffic.iter().any(|told| told.url.contains("/api/sessions") && told.body.contains("Tide tables")));
    assert!(!traffic.iter().any(|told| told.body.contains("Route planner")));
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.shows("Nothing is late");
    listed(&mut client, SESSIONS, &unlocked);
}

#[test]
fn ac141c_a_finished_review_shows_its_sessions_and_starts_none() {
    let s = store();
    let review = "resources/n-abc202.md";
    s.write(review, &review_page("2026-12-08", "done", None, "2026-12-01", "\n## Outcome\n\nMade a captain.\n"));
    s.write("projects/y.md", &project("The harbour", &[]));
    let first = s.session(Some(review), &["claude"]);
    s.tell(&first, "one");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, review, "Made a captain.");
    client.shows(SHOW);
    let menu = "document.querySelector('main [aria-label=\"More sessions of this page\"], main [aria-labelledby][aria-haspopup]') !== null";
    assert_eq!(client.eval(menu), false, "a menu of nothing");
    let second = s.session(Some(review), &["claude"]);
    client.choose("button", "More sessions of this page");
    client.menu_has(&[&["Claude Code", "Running"]]);
    client.pick("Claude Code");
    client.shows("did one");
    hide(&mut client);
    for address in [&first, &second] {
        s.tell(address, "end");
    }
    client.gone(SHOW);
    assert!(!client.text().contains(START), "{}", client.text());
}

const AT_THE_TITLE_S_RIGHT: &str = "(says) => {
    const button = [...document.querySelectorAll('main button')].find((at) => at.textContent.trim() === says);
    const [at, title] = [button, document.querySelector('main h1')].map((one) => one?.getBoundingClientRect());
    return Boolean(at && title) && at.left >= title.right && at.top < title.bottom && at.bottom > title.top;
}";

#[test]
fn ac141c_a_session_starts_at_the_right_of_any_page_s_title() {
    let s = store();
    let series = "n-abc201";
    let meeting = path_of_meeting(series, "2026-12-16");
    s.write(&format!("resources/{series}.md"), &series_page("Crew talk", &[], ""));
    s.write(&meeting, &meeting_with(series, "2026-12-16", "planned", &[], &[]));
    s.write("raw/note.md", "Words of a note.\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    assert!(!client.text().contains(START), "a session starts from a page, and the day is none");
    for path in ["projects/x.md", &meeting, "raw/note.md"] {
        for (width, height) in [(1440, 900), (760, 900)] {
            client.resize(width, height);
            page(&mut client, &web, path, START);
            client.until(&format!("({AT_THE_TITLE_S_RIGHT})('{START}')"));
        }
    }
}

#[test]
fn ac141c_a_page_with_sessions_shows_the_one_that_waits_else_the_last_and_offers_the_others_and_another() {
    let s = store();
    let [first, second, third] = [(); 3].map(|()| s.session(Some("projects/x.md"), &["claude"]));
    for (address, word) in [(&first, "one"), (&second, "two"), (&third, "three"), (&first, "work"), (&second, "wait")] {
        s.tell(address, word);
    }
    let elsewhere = s.session(Some("projects/y.md"), &["claude"]);
    s.tell(&elsewhere, "wait");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows("2 sessions wait for you");
    page(&mut client, &web, "projects/x.md", SHOW);
    client.until(&format!("({AT_THE_TITLE_S_RIGHT})('{SHOW}')"));
    assert!(!client.text().contains(START), "{}", client.text());
    client.choose("button", "More sessions of this page");
    client.menu_has(&[&["Claude Code", "Running"], &["Claude Code", "Working"], &["Start another"]]);
    client.press("Escape");
    client.choose("button", SHOW);
    client.shows("did two");
    hide(&mut client);

    s.tell(&second, "end");
    client.gone("2 sessions wait for you");
    client.choose("button", "More sessions of this page");
    client.menu_has(&[&["Claude Code", "Working"], &["Start another"]]);
    client.press("Escape");
    client.choose("button", SHOW);
    client.shows("did three");
    hide(&mut client);
    client.choose("button", "More sessions of this page");
    client.pick("Claude Code");
    client.shows("did one");
    hide(&mut client);

    client.choose("button", "More sessions of this page");
    client.pick("Start another");
    client.shows("ready");
    let held = s.terminals();
    assert_eq!((held.len(), &held[4]["labels"]["pinax.page"]), (5, &json!("projects/x.md")));
    hide(&mut client);
    for address in [first.as_str(), &third, held[4]["address"].as_str().expect("an address")] {
        s.tell(address, "end");
    }
    client.shows(START);
    client.gone(SHOW);
}

const PANEL: &str = "(() => {
    const { top, bottom, left, right, width } = document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect();
    const bar = document.querySelector('header').getBoundingClientRect().bottom;
    const page = [...document.querySelectorAll('main')].find((at) => at.checkVisibility()).getBoundingClientRect();
    return Math.abs(top - bar) <= 1 && Math.abs(bottom - innerHeight) <= 1 && Math.abs(right - innerWidth) <= 1
        && page.right <= left && Math.round(width);
})()";

#[track_caller]
fn is_as_wide(client: &mut Client, width: i64) {
    client.until(&format!("Math.abs({PANEL} - {width}) <= 2"));
}

const OF_THE_PAGE: &str =
    "document.querySelector('[aria-label=\"Agent sessions\"] a[href=\"/projects/x.md\"]')?.textContent === 'Route planner'";

const UNDER_THE_DAY: &str = "(() => {
    const at = (says) => [...document.querySelectorAll('main h2, h2')].find((one) => one.textContent.startsWith(says) && one.checkVisibility());
    const [open, about] = [at('Also open').parentElement.parentElement, at('About your store')].map((one) => one.getBoundingClientRect());
    return about.top >= open.bottom;
})()";

#[test]
fn ac141c_an_open_session_is_as_high_as_the_window_and_as_wide_as_it_was_dragged_whatever_page_is_opened() {
    let s = store();
    let body: String = (0..80).map(|n| format!("Line {n}\n\n")).collect();
    s.write("projects/x.md", &(project("Route planner", &[]) + "\n" + &body));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.resize(1440, 900);
    started(&mut client, &web);
    is_as_wide(&mut client, 600);
    client.eval("scrollTo(0, 800)");
    client.until("scrollY > 700");
    is_as_wide(&mut client, 600);
    client.drag("slider", -150);
    is_as_wide(&mut client, 750);
    client.drag("slider", 250);
    is_as_wide(&mut client, 500);
    client.eval("document.querySelector('[role=\"slider\"]').focus()");
    client.press("ArrowRight");
    client.until(&format!("{PANEL} > 500"));
    while client.eval(PANEL).as_i64().expect("a width") > 500 {
        client.press("ArrowLeft");
    }
    is_as_wide(&mut client, 500);
    client.eval("document.querySelector('[aria-label=\"Agent sessions\"] textarea').focus()");
    typed(&mut client, "hello");
    assert_eq!(client.eval(OF_THE_PAGE), false, "the page beside it needs no naming");
    client.follow("Pinax");
    client.shows("Nothing is late");
    client.shows("did hello");
    client.until(OF_THE_PAGE);
    client.until(UNDER_THE_DAY);
    is_as_wide(&mut client, 500);
    client.eval("scrollTo(0, 0)");
    client.follow("The harbour");
    client.shows(START);
    client.shows("did hello");
    hide(&mut client);
    client.back();
    client.back();
    client.choose("button", SHOW);
    client.shows("did hello");
    is_as_wide(&mut client, 500);
}

const IN_THE_SESSION: &str = "document.querySelector('[aria-label=\"Agent sessions\"]').innerText";

const TITLES_COME_LATE: &str = "(() => {
    const asks = globalThis.fetch;
    const late = new Promise((told) => { globalThis.titlesCome = told; });
    globalThis.fetch = async (at, ...how) => {
        if (String(at).includes('/api/titles')) await late;
        return asks(at, ...how);
    };
})()";

#[test]
fn ac141c_a_session_that_starts_says_so_until_its_program_is_known() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", START);
    client.eval(TITLES_COME_LATE);
    start(&mut client);
    client.shows("ready");
    assert_eq!(client.eval(&format!("{IN_THE_SESSION}.startsWith('Starting…')")), true, "{}", client.text());
    client.eval("titlesCome()");
    client.until(&format!("/^Claude Code\\s+Running\\b/.test({IN_THE_SESSION})"));
}

#[test]
fn ac141c_a_session_s_bar_names_its_program_and_state_and_its_cross_hides_it_without_ending_it() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started(&mut client, &web);
    client.until(&format!("/^Claude Code\\s+Running\\b/.test({IN_THE_SESSION})"));
    client.shows("Same session in a terminal: hc attach t1");
    for (word, state) in [("work", "Working"), ("wait", "Waiting for you")] {
        typed(&mut client, word);
        client.until(&format!("/^Claude Code\\s+{state}/.test({IN_THE_SESSION})"));
    }
    hide(&mut client);
    client.shows("Route planner");
    assert_eq!(s.terminals()[0]["state"], "live");
    client.choose("button", SHOW);
    client.shows("did wait");
    client.keys("end");
    client.press("Enter");
    client.until(&format!("/^Claude Code\\s+Ended/.test({IN_THE_SESSION})"));
    s.hc(&[], &["rm", "t1"]).set_up();
    client.gone(SESSIONS);
    client.until(&format!("/^Claude Code\\s+Ended/.test({IN_THE_SESSION})"));

    machine(&s, "agent = \"raw-agent\"");
    page(&mut client, &web, "projects/y.md", "The harbour");
    start(&mut client);
    client.until(&format!("/^raw-agent\\s+Running/.test({IN_THE_SESSION})"));
}

const SHOWN: &str = "['main', '[aria-label=\"Agent sessions\"]'].map((at) => [...document.querySelectorAll(at)].some((one) => one.checkVisibility({ visibilityProperty: true }))).join()";

const FILLS: &str = "() => {
    const [session, screen] = ['[aria-label=\"Agent sessions\"]', '.xterm'].map((at) => document.querySelector(at).getBoundingClientRect());
    const under = document.querySelector('[aria-label=\"Page or session\"]').getBoundingClientRect().bottom;
    return session.width === innerWidth && session.bottom === innerHeight && session.top >= under && session.top < 150
        && screen.height > innerHeight / 2 && screen.bottom <= innerHeight;
}";

const SWITCH: &str = "[...document.querySelectorAll('[aria-label=\"Page or session\"] button')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim()).join('|')";

#[test]
fn ac141d_at_760_pixels_one_of_the_page_and_the_session_shows_and_a_switch_says_when_the_session_waits() {
    let s = store();
    let body: String = (0..80).map(|n| format!("Line {n}\n\n")).collect();
    s.write("projects/x.md", &(project("Route planner", &[]) + "\n" + &body));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.resize(760, 900);
    page(&mut client, &web, "projects/x.md", START);
    assert_eq!(client.eval(SWITCH), "", "a switch with no session open");
    start(&mut client);
    client.shows("ready");
    client.until(&format!("{SHOWN} === 'false,true'"));
    assert_eq!(client.eval(SWITCH), "Page|Session");
    client.until(&format!("({FILLS})()"));
    typed(&mut client, "wait");
    client.until(&format!("{SWITCH} === 'Page|Session, waiting for you'"));

    client.choose("button", "Page");
    client.until(&format!("{SHOWN} === 'true,false'"));
    client.eval("scrollTo(0, 500)");
    client.until("scrollY === 500");
    client.choose("button", "Session, waiting for you");
    client.until(&format!("{SHOWN} === 'false,true'"));
    client.shows("did wait");
    client.choose("button", "Page");
    client.until(&format!("{SHOWN} === 'true,false'"));
    assert_eq!(client.eval("scrollY"), 500, "the page is left where it was");

    client.choose("button", "Session, waiting for you");
    client.follow("Pinax");
    client.until(&format!("{SHOWN} === 'true,false'"));
    client.shows("Nothing is late");
    client.resize(1440, 900);
    client.until(&format!("{SHOWN} === 'true,true'"));
    assert_eq!(client.eval(SWITCH), "");
    client.resize(760, 900);
    opens(&mut client, ONE_WAITS, "Route planner");
    client.until(&format!("{SHOWN} === 'false,true'"));
    hide(&mut client);
    client.until(&format!("{SHOWN} === 'true,false'"));
    assert_eq!(client.eval(SWITCH), "");
}

#[test]
fn ac141e_a_core_that_does_not_answer_or_refuses_is_said_in_the_note() {
    let sandbox = || Sandbox::new().at(NOW);
    for (s, why, remedy) in [
        (sandbox().with_hc_that_ends_at_once(), "which does not answer (", "). Try hc ls in a terminal."),
        (sandbox().with_hc_that_refuses(), "which refused (the core is full", ")."),
    ] {
        let s = stored(s);
        let web = s.serve(&[]);
        let mut client = opened(&s, &web);
        page(&mut client, &web, "projects/x.md", "Agent sessions are off");
        let note = client.eval(LAST_BESIDE);
        let note = note.as_str().expect("the note, last beside the page");
        let opens = format!("Agent sessions are off They run in a program called hc, {why}");
        assert!(note.starts_with(&opens), "{note}");
        assert!(note.ends_with(&format!("{remedy} Everything else works without it.")), "{note}");
        assert!(!client.text().contains(START), "{}", client.text());
    }
}

const AT_THE_TITLE: &str =
    "[...document.querySelectorAll('main header')].filter((at) => at.checkVisibility()).map((at) => at.innerText).join()";

#[test]
fn ac141e_another_session_that_cannot_start_says_why_where_it_was_asked_for() {
    let s = store();
    let shown = s.session(Some("projects/x.md"), &["claude"]);
    s.tell(&shown, "hello");
    machine(&s, "agent = \"not-there\"");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", SHOW);
    client.choose("button", "More sessions of this page");
    client.pick("Start another");
    let said = AT_THE_TITLE;
    client.until(&format!("{said}.includes('not-there cannot be run. Put it on PATH')"));
    client.shows(SHOW);
    client.choose("button", SHOW);
    client.shows("did hello");
    client.gone("cannot be run");

    page(&mut client, &web, "projects/y.md", START);
    web.interrupt().ok();
    client.shows("Pinax has stopped");
    client.choose("button", START);
    client.until(&format!("{said}.includes('pinax web does not answer, or the page is gone.')"));
}

const LAST_BESIDE: &str = "(() => {
    const heads = [...document.querySelectorAll('main h2')].filter((at) => at.checkVisibility());
    const note = heads.find((at) => at.textContent === 'Agent sessions are off');
    const title = document.querySelector('main h1').getBoundingClientRect();
    return note === heads.at(-1) && note.getBoundingClientRect().left > title.right
        && note.parentElement.innerText.replace(/\\s+/g, ' ');
})()";

#[test]
fn ac141e_without_hc_a_note_last_beside_the_page_says_why_and_that_everything_else_works() {
    let sandbox = || Sandbox::new().at(NOW);
    let absent = sandbox().with_env("PINAX_HC", "/nonexistent/hc");
    let not_here = "They run in a program called hc, which is not on this computer. Put hc on PATH, or set PINAX_HC to \
                    a hc that runs.";
    let not_there = "They run in a program called hc, which is not at /nonexistent/hc. Set PINAX_HC to a hc that runs, or \
                     unset it for the hc on PATH.";
    let another = "They run in a program called hc, which speaks another protocol generation than 1. Set \
                   PINAX_HC to an hc of generation 1.";
    let series = "n-abc201";
    let meeting = path_of_meeting(series, "2026-12-16");
    for (s, why) in [
        (sandbox().without_hc(), not_here),
        (absent, not_there),
        (sandbox().with_hc_of_another_generation(), another),
    ] {
        let s = stored(s);
        s.write("projects/z.md", &(project("The quay", &[]) + "\n## Why\n\nIt is by [[x]].\n"));
        s.write(&format!("resources/{series}.md"), &series_page("Crew talk", &[], ""));
        s.write(&meeting, &meeting_with(series, "2026-12-16", "planned", &[], &[]));
        s.write("raw/note.md", "Words of a note.\n");
        let web = s.serve(&[]);
        let mut client = s.client();
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Nothing is late");
        for told in ["hc", "essions"] {
            assert!(!client.text().contains(told), "the day has no session's place: {}", client.text());
        }
        let paths = ["projects/x.md", "projects/y.md", &meeting, "raw/note.md"];
        for path in &paths[..if why == not_here { paths.len() } else { 1 }] {
            page(&mut client, &web, path, "Agent sessions are off");
            let note = format!("Agent sessions are off {why} Everything else works without it.");
            assert_eq!(client.eval(LAST_BESIDE), note, "{path}");
            assert!(!client.text().contains(START), "{}", client.text());
        }
        assert_eq!(client.eval(BAR_MENU), false);
        client.follow("Pinax");
        client.shows("Nothing is late");
        assert_eq!(client.complaints(), Vec::<String>::new());
    }
}

const UNDER_THE_BUTTON: &str = "(() => {
    const shown = (at) => [...document.querySelectorAll(at)].filter((one) => one.checkVisibility());
    const button = shown('main button').find((at) => at.textContent.trim() === 'Start a session').getBoundingClientRect();
    const said = shown('main header p').find((at) => at.textContent.includes('No session was started')).getBoundingClientRect();
    return said.top >= button.bottom && Math.abs(said.right - button.right) <= 1;
})()";

#[test]
fn ac141e_a_session_that_cannot_start_says_why_at_its_button_and_leaves_the_one_that_was_open() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    started(&mut client, &web);
    typed(&mut client, "hello");
    machine(&s, "agent = \"not-there\"");
    client.follow("Pinax");
    client.follow("The harbour");
    client.shows("The harbour");
    start(&mut client);
    let said = AT_THE_TITLE;
    client.until(&format!("{said}.includes('not-there cannot be run. Put it on PATH')"));
    client.until(UNDER_THE_BUTTON);
    client.shows(START);
    client.shows("did hello");
    assert_eq!(s.terminals().len(), 1);

    hide(&mut client);
    client.resize(760, 900);
    client.choose("button", START);
    client.until(&format!("{SHOWN} === 'true,false' && {said}.includes('not-there cannot be run')"));
    client.follow("Pinax");
    client.shows("Nothing is late");
    client.back();
    client.shows(START);
    assert!(!client.text().contains("cannot be run"), "{}", client.text());
    machine(&s, "agent = \"claude\"");
    client.choose("button", START);
    client.shows("ready");
    client.choose("button", "Page");
    assert!(!client.text().contains("cannot be run"), "{}", client.text());
}

const STILL: &str = "document.getAnimations().every((at) => at.playState !== 'running' || at.effect.getComputedTiming().endTime === Infinity)";

#[track_caller]
fn reads_well(client: &mut Client, state: &str) {
    client.until(STILL);
    assert_eq!(client.violations_but_in_a_session(), json!([]), "{state}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    assert_eq!(client.eval(overflow), 0, "{state}");
}

#[test]
fn ac141f_a_session_its_menus_and_its_notes_read_in_light_and_dark_wide_and_at_760_pixels() {
    let s = store();
    for (path, word) in [(None, "one"), (Some("projects/y.md"), "work"), (Some("projects/x.md"), "wait")] {
        s.tell(&s.session(path, &["claude"]), word);
    }
    s.tell(&s.session(Some("projects/y.md"), &["claude"]), "end");
    s.write("raw/note.md", "Words of a note.\n");
    machine(&s, "agent = \"not-there\"");
    let sessions: [&[&str]; 4] =
        [&["Route planner", "Waiting for you"], &["The harbour", "Ended"], &["The harbour", "Working"], &["Claude Code", "Running"]];
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows("Nothing is late");
        for width in [1440, 760] {
            let state = |of: &str| format!("{of}, in {scheme} at {width}");
            client.resize(width, 900);
            page(&mut client, &web, "projects/x.md", SHOW);
            client.choose("button", ONE_WAITS);
            client.menu_has(&sessions);
            reads_well(&mut client, &state("the sessions"));
            client.press("Escape");
            client.choose("button", "More sessions of this page");
            client.menu_has(&[&["Start another"]]);
            reads_well(&mut client, &state("the page's sessions"));
            client.press("Escape");
            client.choose("button", SHOW);
            client.shows("did wait");
            reads_well(&mut client, &state("a session"));
            if width == 760 {
                client.choose("button", "Page");
                client.until(&format!("{SHOWN} === 'true,false'"));
                reads_well(&mut client, &state("the page of a session"));
            }
            page(&mut client, &web, "projects/y.md", SHOW);
            client.choose("button", SHOW);
            client.shows("did work");
            reads_well(&mut client, &state("a session that works"));
            page(&mut client, &web, "raw/note.md", START);
            client.choose("button", START);
            client.shows("cannot be run");
            reads_well(&mut client, &state("a session not started"));
        }
    }
    let none = stored(Sandbox::new().at(NOW));
    for scheme in ["light", "dark"] {
        let web = none.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows("Nothing is late");
        page(&mut client, &web, "projects/x.md", "Agent sessions are off");
        for width in [1440, 760] {
            client.resize(width, 900);
            reads_well(&mut client, &format!("the note, in {scheme} at {width}"));
        }
    }
}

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

#[test]
fn ac141f_the_keyboard_alone_goes_into_a_session_and_out_of_it() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    page(&mut client, &web, "projects/x.md", START);
    tabs_to(&mut client, "Tab", "page: Start a session");
    client.press("Enter");
    client.shows("ready");
    client.until(&format!("{FOCUSED} === 'session: keys'"));
    typed(&mut client, "hello");
    client.press("Tab");
    assert_eq!(client.eval(FOCUSED), "session: keys", "Tab is the session's own");
    client.press("Enter");
    client.shows("Ctrl+Shift+L");
    client.press("Control+Shift+L");
    client.until(&format!("{FOCUSED} === 'session: {HIDE}'"));
    tabs_to(&mut client, "Shift+Tab", "page: Put in focus");
    tabs_to(&mut client, "Tab", "session: keys");
    typed(&mut client, "again");
    assert!(!s.hc(&[], &["read", "t1"]).ok().stdout.contains("^L"), "the keys that leave are not the session's");
    client.eval(ON_ANOTHER_LAYOUT);
    client.until(&format!("{FOCUSED} === 'session: {HIDE}'"));
    client.press("Enter");
    client.until(&format!("{FOCUSED} === 'page: {SHOW}'"));
    client.press("Enter");
    client.until(&format!("{FOCUSED} === 'session: keys'"));
    client.press("Control+Shift+L");
    client.press("Enter");
    client.until(&format!("{FOCUSED} === 'page: {SHOW}'"));

    client.follow("Pinax");
    client.shows("Nothing is late");
    tabs_to(&mut client, "Tab", "bar: Sessions");
    client.press("Enter");
    client.menu_has(&[&["Route planner", "Running"]]);
    client.until("document.activeElement.matches('[role=\"menuitem\"]')");
    client.press("Enter");
    client.until(&format!("{FOCUSED} === 'session: keys'"));
    client.press("Control+Shift+L");
    client.press("Enter");
    client.until(&format!("{FOCUSED} === 'bar: Sessions'"));
}
