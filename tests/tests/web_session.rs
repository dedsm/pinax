use pinax_spec::workload::{page as written, project};
use pinax_spec::{Client, Heard, Sandbox, Serving, resolved};
use serde_json::json;

const NOW: &str = "2026-12-09T09:00:00Z";

const START: &str = "Start a session here";

const SESSIONS: &str = "Sessions";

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
    const read = [...document.querySelectorAll('button')].find((at) => at.textContent === 'Mark as read')
    const line = read.parentElement.getBoundingClientRect()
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
    let mut client = s.client();
    client.open(web.address());
    client.shows("Nothing is late");
    client
}

#[track_caller]
fn start(client: &mut Client) {
    client.shows(START);
    client.click(START);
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
    client.lists(SESSIONS, &[&["t1 raw-agent", "Running"]]);
    machine(&s, "agent = \"not-there\"");
    client.reload();
    client.shows("Route planner");
    start(&mut client);
    client.shows("not-there cannot be started");
    client.shows("Route planner");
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
    for (width, height) in [(1000, 700), (1130, 640), (900, 600)] {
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
    let mut client = opened(&s, &web);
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
    let mut client = opened(&s, &web);
    client.click("t1 marking-agent");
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
    client.click("Hide");
    client.gone("marks asked");
    client.click_and_paste_at_once("t1 marking-agent", "one\u{1b}[201~two\n");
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
    let mut client = opened(&s, &web);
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
    let mut client = opened(&s, &web);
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
    s.write("projects/x.md", &project("Route finder", &[]));
    client.shows("Mark as read");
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
    client.click(START);
    client.shows("ready");
    assert_eq!(client.eval(BESIDE), "below");
    client.click("Hide");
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
    client.click(START);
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
    client.lists(SESSIONS, &[&["t1 claude", "Running"]]);
    assert_eq!(s.terminals()[0]["labels"], json!({"pinax.store": resolved(&s.store())}));
    typed(&mut client, "work");
    client.lists(SESSIONS, &[&["t1 claude", "Working"]]);
    assert_eq!(web.interrupt().ok().said(), Vec::<&str>::new());
    assert_eq!(s.terminals()[0]["state"], "live");
    drop(client);

    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.lists(SESSIONS, &[&["t1 claude", "Working"]]);
    client.click("t1 claude");
    client.shows("did work");
    client.shows("hc attach t1");
    typed(&mut client, "wait");
    client.lists(SESSIONS, &[&["t1 claude", "Waiting for you"]]);
    assert!(s.hc(&[], &["read", "t1"]).ok().stdout.contains("did wait"), "the line names the session itself");
    drop(client);
    assert_eq!(s.terminals()[0]["state"], "live");
    web.interrupt().ok();

    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.lists(SESSIONS, &[&["t1 claude", "Waiting for you"]]);
    client.click("t1 claude");
    client.shows("did wait");
    web.interrupt().ok();
    s.hc(&[], &["send", "--force", "t1", "end"]).set_up();
    s.hc(&[], &["wait", "t1"]);

    let web = s.serve(&[]);
    client.open(web.address());
    client.lists(SESSIONS, &[&["t1 claude", "Ended"]]);
    client.click("t1 claude");
    client.shows("bye now");
    page(&mut client, &web, "projects/y.md", "The harbour");
    client.lists(SESSIONS, &[&["t1 claude", "Ended"]]);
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
    page(&mut client, &web, "projects/x.md", "Start a session here");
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
    client.lists(SESSIONS, &[&["t3 claude", "Running"]]);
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
    let labels = json!({"pinax.store": resolved(&s.store()), "herdr.space": "sp1", "note": "a=b"});
    assert_eq!(s.terminals()[0]["labels"], labels);
}

#[test]
fn ac123g_a_label_of_the_wrong_form_and_either_key_in_the_store_s_file_are_refused() {
    let s = stored(Sandbox::new().at(NOW));
    let refused = |why: &str| {
        let run = s.pinax(&["config", "--check"]).code(1);
        assert!(run.stderr.contains(why), "expected {why:?} in {}", run.stderr);
    };
    for wrong in ["herdr", "=sp1", "pinax.store=/elsewhere", "pinax.x=1"] {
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
fn ac123e_with_no_hc_or_another_generation_the_app_works_and_says_what_is_missing() {
    let sandbox = || Sandbox::new().at(NOW);
    let absent = sandbox().with_env("PINAX_HC", "/nonexistent/hc");
    let on_path = "put hc on PATH, or set PINAX_HC to a hc that runs";
    let by_variable = "set PINAX_HC to a hc that runs, or unset it for the hc on PATH";
    for (s, why, remedy) in [
        (sandbox().without_hc(), "hc not found (hc)", on_path),
        (absent, "hc not found (/nonexistent/hc)", by_variable),
        (sandbox().with_hc_of_another_generation(), "hc speaks another protocol generation than 1", "PINAX_HC"),
    ] {
        let s = stored(s);
        let web = s.serve(&[]);
        let mut client = opened(&s, &web);
        assert!(!client.text().contains("hc "), "the day has no session's place: {}", client.text());
        page(&mut client, &web, "projects/x.md", "Route planner");
        client.shows(why);
        assert!(client.text().contains(remedy), "{}", client.text());
        assert!(!client.text().contains(START), "{}", client.text());
        client.follow("Pinax");
        client.shows("Nothing is late");
        assert_eq!(client.complaints(), Vec::<String>::new());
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
