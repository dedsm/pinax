use std::io::{BufRead as _, BufReader, ErrorKind, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt as _;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::response::{Html, Response};
use axum::routing::get;
use http_body_util::Channel;
use pinax_spec::{Client, Sandbox, Serving, checkout, left_out_with_late_answers};
use serde_json::{Value, json};
use tokio::sync::watch;

const NOON: &str = "2026-12-09T12:00:00";

fn store() -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    s
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.until("document.querySelector('main') !== null");
    client
}

#[test]
fn ac152b_a_text_that_is_a_functions_name_is_read_and_never_called() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.eval("void Object.assign(globalThis, { calls: 0, counted: () => ++calls })");
    assert_eq!(client.eval("counted"), Value::Null, "a function has no value to read");
    assert_eq!(client.eval("calls"), 0, "the function the text names was called");
    assert_eq!(client.eval("counted()"), 1, "a text that calls it does");
    assert_eq!(client.eval("Promise.resolve([calls, 'one'])"), json!([1, "one"]), "a promise is waited for");
}

const PAGE: &str = "<!doctype html><script>
    fetch('/last').then((answer) => answer.text()).then(() => fetch('/had'))
</script>";

fn asked(stream: &TcpStream) -> String {
    let lines = BufReader::new(stream).lines().map_while(Result::ok);
    let head: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
    head.first().and_then(|line| line.split(' ').nth(1)).unwrap_or_default().to_owned()
}

fn serve_the_last_when_told(listener: TcpListener, tell: Receiver<()>, had: Sender<()>) {
    for stream in listener.incoming().map_while(Result::ok) {
        let path = asked(&stream);
        if path == "/last" && tell.recv().is_err() || path == "/had" && had.send(()).is_err() {
            break;
        }
        let body = if path == "/" { PAGE } else { path.as_str() };
        let head = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close";
        let _ = write!(&stream, "{head}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    }
}

#[test]
fn ac152b_the_last_answer_the_page_had_is_among_what_was_heard() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let origin = format!("http://{}", listener.local_addr().expect("its address"));
    let (tell, told) = channel();
    let (send, had) = channel();
    std::thread::spawn(move || serve_the_last_when_told(listener, told, send));
    let s = Sandbox::new();
    let mut client = s.client();
    client.open(&origin);
    tell.send(()).expect("it still serves");
    had.recv_timeout(Duration::from_secs(60)).expect("the page had the last answer");
    let heard = client.traffic();
    let last = heard.iter().find(|heard| heard.url == format!("{origin}/last"));
    assert_eq!(last.expect("the last answer, which came while nothing was asked of the page").body, "/last");
    client.eval("void console.error('the last complaint')");
    assert_eq!(client.complaints().last().map(String::as_str), Some("the last complaint"));
}

#[test]
fn ac152b_a_clock_let_run_past_a_timer_that_repeats_fires_it_each_time_it_is_due() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.time_stands_still(NOON);
    client.reload();
    let since = format!("Date.now() - new Date('{NOON}').getTime()");
    client.eval(&format!(
        "void (globalThis.fired = [], setInterval(() => fired.push({since}), 300), \
         setTimeout(() => fired.push('once'), 700))"
    ));
    client.time_passes(299);
    assert_eq!(client.eval("fired"), json!([]), "before it is due");
    client.time_passes(1);
    assert_eq!(client.eval("fired"), json!([300]), "when it is due");
    client.time_passes(1000);
    assert_eq!(client.eval("fired"), json!([300, 600, "once", 900, 1200]), "each time, in the order they are due");
    assert_eq!(client.eval(&since), 1300, "where the clock stands");
    client.reload();
    assert_eq!(client.eval(&since), 1300, "where it stands for a page loaded after");
}

#[test]
fn ac152d_the_browser_and_its_driver_are_the_pinned_ones_and_the_library_built_downloads_none() {
    let built = playwright_rs::Error::ServerNotFound.to_string();
    assert!(built.contains("The driver download was skipped when playwright-rs was compiled"), "{built}");
    let of_the_lock_s = |file: &str| -> Value {
        let text = std::fs::read_to_string(checkout().join("web/node_modules/playwright-core").join(file));
        serde_json::from_str(&text.expect("a file of the driver the lock pins")).expect("its JSON")
    };
    let s = Sandbox::new();
    let driver = checkout().join("tests/driver");
    let cli = driver.join("package/cli.js");
    let said = s.runner(driver.join("node")).run(&[cli.to_str().expect("a path"), "--version"]).ok();
    let release = of_the_lock_s("package.json")["version"].as_str().expect("its release").to_owned();
    assert_eq!(said.stdout.trim(), format!("Version {release}"), "the driver the folder leads to");
    let pinned = of_the_lock_s("browsers.json");
    let shell = |browser: &&Value| browser["name"] == "chromium-headless-shell";
    let shell = pinned["browsers"].as_array().expect("a list").iter().find(shell).expect("the headless browser");
    let major = shell["browserVersion"].as_str().and_then(|version| version.split('.').next()).expect("its version");
    let mut client = s.client();
    client.open("about:blank");
    let agent = client.eval("navigator.userAgent");
    assert!(agent.as_str().is_some_and(|agent| agent.contains(&format!("HeadlessChrome/{major}."))), "{agent}");
}

#[test]
fn ac152d_the_browser_s_driver_is_given_only_the_variables_it_reads_and_no_home() {
    let s = Sandbox::new().with_env("GH_TOKEN", "the person's").with_env("PLAYWRIGHT_BROWSERS_PATH", "/pinned");
    let node = checkout().join("tests/driver/node");
    let said = s.runner(node).run(&["-p", "JSON.stringify(process.env)"]).ok();
    let given: Value = serde_json::from_str(&said.stdout).expect("its variables");
    assert_eq!(given["HOME"], "/nonexistent", "no home of the caller's");
    assert_eq!(given["PLAYWRIGHT_BROWSERS_PATH"], "/pinned");
    let names: Vec<&str> = given.as_object().expect("a map").keys().map(String::as_str).collect();
    let read = [
        "HOME",
        "PATH",
        "PINAX_FONTS",
        "PLAYWRIGHT_BROWSERS_PATH",
        "PW_CLI_DISPLAY_VERSION",
        "PW_LANG_NAME",
        "PW_LANG_NAME_VERSION",
        "TMPDIR",
    ];
    assert_eq!(names, read, "all that reaches the driver");
}

const RUN_BROWSER: &str = "PINAX_RUN_BROWSER";

struct BrowserRun<'s> {
    sandbox: &'s Sandbox,
    child: Child,
    all_ended: Receiver<String>,
    asked_on: String,
    record: PathBuf,
}

impl BrowserRun<'_> {
    fn start<'s>(sandbox: &'s Sandbox, env: &[(&str, &str)]) -> BrowserRun<'s> {
        BrowserRun::start_from(&checkout(), sandbox, env)
    }

    fn start_from<'s>(tree: &Path, sandbox: &'s Sandbox, env: &[(&str, &str)]) -> BrowserRun<'s> {
        let record = sandbox.real().join("tests.tsv");
        let command = format!("echo \"${RUN_BROWSER}\"; read -r _; exit 7");
        let mut child = Command::new(tree.join("scripts/with-browser"))
            .args(["sh", "-c", &command])
            .env("CHECK_TESTS", &record)
            .env("TMPDIR", sandbox.real())
            .envs(env.iter().copied())
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the script that runs a command beside the browser of its run");
        let mut asked_on = String::new();
        BufReader::new(child.stdout.as_mut().expect("its stdout")).read_line(&mut asked_on).expect("a line");
        let mut held_by_each_of_its_processes = child.stderr.take().expect("its stderr");
        let (ends, all_ended) = channel();
        std::thread::spawn(move || {
            let mut said = String::new();
            let _ = held_by_each_of_its_processes.read_to_string(&mut said);
            let _ = ends.send(said);
        });
        BrowserRun { sandbox, child, all_ended, asked_on: asked_on.trim().to_owned(), record }
    }

    fn a_test_of_it(&self) -> Sandbox {
        Sandbox::new().with_env(RUN_BROWSER, &self.asked_on)
    }

    fn recorded(&self) -> Vec<Vec<String>> {
        let text = std::fs::read_to_string(&self.record).unwrap_or_default();
        text.lines().map(|line| line.split('\t').map(str::to_owned).collect()).collect()
    }

    fn end(&mut self) -> Option<i32> {
        drop(self.child.stdin.take());
        self.child.wait().expect("it ends").code()
    }

    #[track_caller]
    fn left_no_browser(&mut self) {
        self.end();
        let said = self.all_ended.recv_timeout(Duration::from_secs(60)).expect("its processes end");
        assert!(!is_running(self.sandbox), "its browser still runs: {said}");
    }

    fn signal(&self, signal: &str, to: &str) {
        self.sandbox.shell(&format!("kill -{signal} -- {to}{}", self.child.id()), &[]).ok();
    }
}

impl Drop for BrowserRun<'_> {
    fn drop(&mut self) {
        self.end();
    }
}

fn commands_of_the_processes() -> String {
    let Ok(processes) = std::fs::read_dir("/proc") else {
        let listed = Command::new("ps").args(["-axo", "command"]).output().expect("ps runs");
        return String::from_utf8_lossy(&listed.stdout).into_owned();
    };
    let commands = processes.filter_map(|process| std::fs::read(process.ok()?.path().join("cmdline")).ok());
    commands.map(|command| String::from_utf8_lossy(&command).replace('\0', " ") + "\n").collect()
}

fn is_running(s: &Sandbox) -> bool {
    let folder = s.real().join("pinax-browser").display().to_string();
    let is_one_s = |command: &str| command.contains("--user-data-dir=") && command.contains(&folder);
    commands_of_the_processes().lines().any(is_one_s)
}

const HOLDS: &str = "<!doctype html><title>Holds</title><script>fetch('/held')</script>";

struct Holding {
    origin: String,
    held: Receiver<TcpStream>,
}

impl Holding {
    fn serve() -> Holding {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let origin = format!("http://{}", listener.local_addr().expect("its address"));
        let (hold, held) = channel();
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                if asked(&stream) == "/held" {
                    let _ = hold.send(stream);
                } else {
                    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close";
                    let _ = write!(&stream, "{head}\r\nContent-Length: {}\r\n\r\n{HOLDS}", HOLDS.len());
                }
            }
        });
        Holding { origin, held }
    }

    #[track_caller]
    fn the_window_s(&self) -> TcpStream {
        self.held.recv_timeout(Duration::from_secs(60)).expect("a window that asks for what is held")
    }
}

#[track_caller]
fn its_window_closes(mut held: TcpStream, how: &str) {
    held.set_read_timeout(Some(Duration::from_secs(60))).expect("a limit");
    let still_open = |why: &std::io::Error| matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut);
    let end = held.read(&mut [0]);
    assert!(!end.as_ref().is_err_and(still_open), "the window is still open, {how}");
}

#[track_caller]
fn fails(asked: impl FnOnce()) -> String {
    let failed = std::panic::catch_unwind(AssertUnwindSafe(asked)).expect_err("a failure");
    failed.downcast_ref::<String>().expect("what it says").clone()
}

#[track_caller]
fn is_told_the_browser_is_gone(why: &str, asked: impl FnOnce()) {
    let said = fails(asked);
    assert!(said.contains("the browser of the run is gone: ") && said.contains(why), "{said}");
    assert!(!said.contains("on the page"), "it blames the screen: {said}");
}

#[test]
fn ac153a_the_browser_of_a_run_starts_when_a_test_first_asks_and_ends_with_the_run() {
    let s = Sandbox::new();
    let mut run = BrowserRun::start(&s, &[]);
    let of_it = run.a_test_of_it();
    let mut client = of_it.client();
    client.open("about:blank");
    assert_eq!(client.eval("1 + 1"), 2);
    assert_eq!(run.end(), Some(7), "the run ends as its command did");
    is_told_the_browser_is_gone("", || client.shows("anything"));
    assert_eq!(run.recorded().len(), 1, "one line for the one browser: {:?}", run.recorded());
    run.left_no_browser();
    let left = std::fs::read_dir(s.real()).expect("a folder").filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    assert_eq!(left.filter(|name| name.contains("browser")).collect::<Vec<_>>(), Vec::<String>::new(), "its files go");
}

#[test]
fn ac153a_a_run_none_of_whose_tests_needs_a_browser_starts_none() {
    let s = Sandbox::new();
    let mut run = BrowserRun::start(&s, &[]);
    assert_eq!(run.end(), Some(7));
    assert_eq!(run.recorded(), Vec::<Vec<String>>::new());
}

#[test]
fn ac153a_the_browser_of_a_run_that_is_interrupted_or_killed_ends_with_it() {
    let holding = Holding::serve();
    for (signal, to, how) in [("INT", "-", "interrupted"), ("TERM", "-", "told to end"), ("KILL", "", "killed")] {
        let s = Sandbox::new();
        let mut run = BrowserRun::start(&s, &[]);
        let of_it = run.a_test_of_it();
        let mut client = of_it.client();
        client.open(&holding.origin);
        let held = holding.the_window_s();
        assert!(is_running(&s), "a browser is found where one runs");
        run.signal(signal, to);
        its_window_closes(held, how);
        run.left_no_browser();
    }
}

const THIS_ONE_AGAIN: &str = "PINAX_SPEC_AGAIN_AT";

fn again(this: &str, at: &str) -> Command {
    let mut again = Command::new(std::env::current_exe().expect("this program"));
    again.args(["--exact", this, "--nocapture"]).env(THIS_ONE_AGAIN, at).stdin(Stdio::piped()).stdout(Stdio::null());
    again
}

#[test]
fn ac153a_a_test_works_in_the_browser_of_its_run_and_never_starts_one_for_itself() {
    let s = Sandbox::new();
    if std::env::var_os(THIS_ONE_AGAIN).is_some() {
        s.client().open("about:blank");
        return;
    }
    let this = "browser::ac153a_a_test_works_in_the_browser_of_its_run_and_never_starts_one_for_itself";
    let none = s.real().join("no-run");
    let told = again(this, "none").env(RUN_BROWSER, &none).stderr(Stdio::piped()).output().expect("it runs");
    let said = String::from_utf8_lossy(&told.stderr);
    assert!(!told.status.success(), "it found a browser where its run has none");
    assert!(said.contains("the browser of the run is gone: ") && said.contains("no-run"), "{said}");
}

const LOOPS_FOR_SECONDS: &str = "(() => {
    let value = 1
    for (let turn = 0; turn < 2e9; turn++) value = (Math.imul(value, 1103515245) + 12345) | 0
    return value
})()";

#[test]
fn ac153f_the_line_of_the_browser_of_a_run_holds_the_cpu_its_pages_spent() {
    let [blank, busy] = ["1", LOOPS_FOR_SECONDS].map(|reads| {
        let s = Sandbox::new();
        let mut run = BrowserRun::start(&s, &[]);
        let of_it = run.a_test_of_it();
        let mut client = of_it.client();
        client.open("about:blank");
        client.eval(reads);
        drop(client);
        run.end();
        let [row] = &run.recorded()[..] else { panic!("one line for the one browser, not {:?}", run.recorded()) };
        assert_eq!(row[..2], ["browser", "the browser of the run"]);
        let [wall, cpu] = [2, 3].map(|at| row[at].parse::<f64>().expect("seconds"));
        assert!(row.len() == 4 && wall > 0.0, "its wall and its CPU: {row:?}");
        cpu
    });
    assert!(busy > blank + 1.0, "{busy} CPU s with a page that spends well over one, {blank} without");
}

#[test]
fn ac153b_no_test_sees_another_s_cookies_storage_windows_clock_or_held_answers() {
    std::env::var(RUN_BROWSER).expect("the browser of this run, which both share");
    let s = store();
    let web = s.serve(&[]);
    let [mut one, mut other] = [s.client(), s.client()];
    one.open_as(web.origin(), "dark", (1000, 700));
    other.open(web.origin());
    let mut each = [(&mut one, "one", NOON), (&mut other, "other", "2026-12-24T18:00:00")];
    for (client, name, clock) in &mut each {
        client.eval(&format!("void (document.cookie = 'who={name}', localStorage.who = sessionStorage.who = '{name}')"));
        client.eval(&format!("void (document.cookie = 'of_{name}=1', localStorage.of_{name} = 1)"));
        client.time_stands_still(clock);
    }
    one.time_passes(1000);
    one.hold_answers("/held-of-one");
    let dark = "matchMedia('(prefers-color-scheme: dark)').matches";
    for (client, name, stands, wide, is_dark) in
        [(&mut one, "one", "2026-12-09T12:00:01", 1000, true), (&mut other, "other", "2026-12-24T18:00:00", 1279, false)]
    {
        let cookies = client.eval("document.cookie.split('; ').sort()");
        assert_eq!(cookies, json!([format!("of_{name}=1"), format!("who={name}")]));
        assert_eq!(client.cookies().as_array().expect("a list").len(), 2, "{name}'s cookies");
        let stored = client.eval("[Object.keys(localStorage).filter((key) => /^of_|who/.test(key)).sort(), sessionStorage.who]");
        assert_eq!(stored, json!([[format!("of_{name}"), "who".to_owned()], name]));
        assert_eq!(client.eval(&format!("Date.now() - new Date('{stands}').getTime()")), 0, "{name}'s clock");
        assert_eq!(client.eval(&format!("[innerWidth, {dark}]")), json!([wide, is_dark]), "{name}'s window");
        client.eval("void (globalThis.had = null, fetch('/held-of-one').then(() => (had = 'an answer')))");
    }
    other.until("had");
    assert_eq!(one.eval("had"), Value::Null, "its answer is held for it alone");
    one.let_answers_come();
    one.until("had");
}

#[test]
fn ac153b_what_a_test_opened_is_closed_when_it_ends_when_it_fails_and_when_it_is_killed() {
    std::env::var(RUN_BROWSER).expect("the browser of this run");
    let s = Sandbox::new();
    if let Ok(origin) = std::env::var(THIS_ONE_AGAIN) {
        let mut client = s.client();
        client.open(&origin);
        let _ = std::io::stdin().read(&mut [0]);
        return;
    }
    let holding = Holding::serve();
    let mut beside = s.client();
    beside.open("about:blank");

    let mut ends = s.client();
    ends.open(&holding.origin);
    let held = holding.the_window_s();
    ends.open("about:blank");
    its_window_closes(held, "though the test opened another in its place");
    ends.open(&holding.origin);
    let held = holding.the_window_s();
    drop(ends);
    its_window_closes(held, "though its test ended");

    fails(|| {
        let mut client = s.client();
        client.open(&holding.origin);
        assert_eq!(client.eval("1"), 2, "{}", "as a test fails");
    });
    its_window_closes(holding.the_window_s(), "though its test failed");

    let this = "browser::ac153b_what_a_test_opened_is_closed_when_it_ends_when_it_fails_and_when_it_is_killed";
    let mut killed = again(this, &holding.origin).env("TMPDIR", s.real()).spawn().expect("a test of its own process");
    let held = holding.the_window_s();
    killed.kill().expect("it is killed");
    killed.wait().expect("it ends");
    its_window_closes(held, "though its test was killed");
    assert_eq!(beside.eval("1 + 1"), 2, "the browser goes on for the others");
}

#[test]
fn ac153c_the_clipboard_and_a_browser_s_end_are_for_a_test_that_asks_for_its_own() {
    std::env::var(RUN_BROWSER).expect("the browser of this run");
    let s = Sandbox::new();
    let mut shared = s.client();
    shared.open("about:blank");
    for said in [fails(|| shared.paste("a text")), fails(|| shared.end_the_browser())] {
        assert!(said.contains("client_with_a_browser_of_its_own"), "{said}");
    }
    let mut own = s.client_with_a_browser_of_its_own();
    own.open("about:blank");
    own.end_the_browser();
    let said = fails(|| own.shows("anything"));
    assert!(said.contains("the test's own browser is gone") && !said.contains("on the page"), "{said}");
    assert_eq!(shared.eval("1 + 1"), 2, "the browser of the run is another");
}

#[test]
fn ac153d_a_test_the_shared_browser_fails_says_that_it_is_gone_and_never_that_the_screen_lacked_something() {
    let s = Sandbox::new();
    let run = BrowserRun::start(&s, &[]);
    let of_it = run.a_test_of_it();
    let holding = Holding::serve();
    let [mut ends_it, mut waits, mut shows, mut reads] = [(); 4].map(|()| of_it.client());
    for client in [&mut ends_it, &mut waits, &mut shows, &mut reads] {
        client.open(&holding.origin);
        holding.the_window_s();
    }
    let why = "it ended before the run did";
    std::thread::scope(|scope| {
        let asks_and_waits = "(globalThis.asked ??= fetch('/held'), null)";
        let waiting = scope.spawn(|| is_told_the_browser_is_gone(why, || drop(waits.until(asks_and_waits))));
        holding.the_window_s();
        ends_it.end_the_browser();
        waiting.join().expect("the test that waited when it ended");
    });
    is_told_the_browser_is_gone(why, || shows.shows("anything"));
    is_told_the_browser_is_gone(why, || drop(reads.eval("1")));
    is_told_the_browser_is_gone(why, || of_it.client().open("about:blank"));
}

#[test]
fn ac153d_a_browser_that_cannot_start_gives_each_test_that_asks_its_reason() {
    let s = Sandbox::new();
    let none = s.real().join("no-browsers");
    let mut run = BrowserRun::start(&s, &[("PLAYWRIGHT_BROWSERS_PATH", none.to_str().expect("a path"))]);
    let of_it = run.a_test_of_it();
    for _ in 0..2 {
        is_told_the_browser_is_gone("it did not start: ", || of_it.client().open("about:blank"));
        is_told_the_browser_is_gone("no-browsers", || of_it.client().open("about:blank"));
    }
    run.end();
    assert_eq!(run.recorded(), Vec::<Vec<String>>::new(), "no line for a browser that never ran");
}

const FONTS: &str = "PINAX_FONTS";

const WIDTHS: &str = "(() => {
    const text = 'Thursday 24 December: 1,284 words, the lease and WAVE (0Il1) “quoted” — done'
    return ['sansSerif', 'monospace'].map((stack) => {
        const span = document.body.appendChild(document.createElement('span'))
        span.style = `font: 400 16px var(--fontStack-${stack}); white-space: pre; position: absolute`
        span.textContent = text
        const { width } = span.getBoundingClientRect()
        span.remove()
        return Math.round(width)
    })
})()";

const FONTS_THERE: &str = "Promise.all(['Noto Sans', 'Liberation Mono', 'DejaVu Sans', 'Liberation Sans', 'Ubuntu', 'Noto Color Emoji']
    .map((name) => new FontFace('asked', `local(\"${name}\"), local(\"${name} Regular\")`).load().then(() => name, () => null)))
    .then((names) => names.filter(Boolean))";

#[cfg(target_os = "linux")]
#[test]
fn ac154a_the_app_s_text_and_code_are_drawn_with_the_pinned_fonts_as_wide_on_every_machine() {
    let s = store();
    let web = s.serve(&[]);
    for mut client in [s.client(), s.client_with_a_browser_of_its_own()] {
        client.open(web.address());
        client.until("document.querySelector('main') !== null");
        assert_eq!(client.eval(FONTS_THERE), json!(["Noto Sans", "Liberation Mono"]), "the pinned fonts and no other");
        assert_eq!(client.eval(WIDTHS), json!([605, 760]), "the same text is as wide, to the pixel");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn ac154a_without_the_pinned_fonts_a_test_says_so_and_never_draws_with_the_machine_s() {
    let s = Sandbox::new();
    if std::env::var_os(THIS_ONE_AGAIN).is_some() {
        s.client_with_a_browser_of_its_own().open("about:blank");
        return;
    }
    let gone = s.real().join("no-fonts.conf");
    let gone = gone.to_str().expect("a path");
    let this = "browser::ac154a_without_the_pinned_fonts_a_test_says_so_and_never_draws_with_the_machine_s";
    for fonts in [gone, ""] {
        let run = BrowserRun::start(&s, &[(FONTS, fonts)]);
        let of_it = run.a_test_of_it();
        let drawn = std::panic::catch_unwind(AssertUnwindSafe(|| of_it.client().open("about:blank")));
        let told = drawn.err().and_then(|why| why.downcast_ref::<String>().cloned()).unwrap_or_default();
        assert!(told.contains(fonts) && told.contains(FONTS), "the browser of a run, its fonts {fonts:?}: {told:?}");
    }

    for fonts in [Some(gone), Some(""), None] {
        let mut own = again(this, "none");
        match fonts {
            Some(at) => own.env(FONTS, at),
            None => own.env_remove(FONTS),
        };
        let own = own.stderr(Stdio::piped()).output().expect("it runs");
        let said = String::from_utf8_lossy(&own.stderr);
        assert!(!own.status.success(), "a browser of a test's own drew, its fonts {fonts:?}");
        assert!(said.contains(fonts.unwrap_or_default()) && said.contains(FONTS), "{said}");
    }
}

fn a_tree_whose_runs_have(browsers: u32, s: &Sandbox) -> PathBuf {
    let tree = s.real().join("tree");
    for folder in ["scripts", "tests/driver"] {
        std::fs::create_dir_all(tree.join(folder)).expect("a folder");
    }
    for file in ["scripts/with-browser", "scripts/run-browser.mjs", "tests/driver/node"] {
        std::fs::copy(checkout().join(file), tree.join(file)).expect("a script of the run's");
    }
    std::os::unix::fs::symlink(checkout().join("web"), tree.join("web")).expect("the driver the lock pins");
    let read = std::fs::read_to_string(checkout().join("tests/driver/browser.json")).expect("what each browser is given");
    let mut given: Value = serde_json::from_str(&read).expect("its JSON");
    let cores = std::thread::available_parallelism().expect("how many cores there are").get();
    given["cores"] = json!(f64::from(u32::try_from(cores).expect("a few")) / f64::from(browsers));
    std::fs::write(tree.join("tests/driver/browser.json"), given.to_string()).expect("written");
    tree
}

#[test]
fn ac154l_a_browser_that_ends_early_fails_its_own_tests_alone_each_told_so() {
    let this = "browser::ac154l_a_browser_that_ends_early_fails_its_own_tests_alone_each_told_so";
    if let Ok(what) = std::env::var(THIS_ONE_AGAIN) {
        let s = Sandbox::new().with_env(RUN_BROWSER, &std::env::var(RUN_BROWSER).expect("the run's"));
        let mut client = s.client();
        client.open("about:blank");
        if what == "ends it" {
            client.end_the_browser();
            for _ in ["told", "told the same again"] {
                is_told_the_browser_is_gone("it ended before the run did", || client.shows("anything"));
            }
        }
        return;
    }
    let s = Sandbox::new();
    let mut run = BrowserRun::start_from(&a_tree_whose_runs_have(2, &s), &s, &[]);
    let of_it = run.a_test_of_it();
    let mut beside = of_it.client();
    beside.open("about:blank");
    let other = |what: &str| again(this, what).env(RUN_BROWSER, &run.asked_on).status().expect("it runs").success();
    assert!(other("ends it"), "the test whose browser ended is told that it did");
    let goes_on = std::panic::catch_unwind(AssertUnwindSafe(|| beside.eval("1 + 1")));
    assert_eq!(goes_on.ok(), Some(json!(2)), "a test in the other browser goes on");
    assert!(other("opens") && other("opens"), "and a test that asks later is given the one still there");
    drop(beside);
    run.end();
    assert_eq!(run.recorded().len(), 1, "one line for the browsers of a run: {:?}", run.recorded());
    run.left_no_browser();
}

fn programs_this_test_started() -> Vec<String> {
    let listed = Command::new("ps").args(["-axo", "ppid=,command="]).output();
    let mine = std::process::id().to_string();
    if let Ok(processes) = std::fs::read_dir("/proc") {
        let is_mine = |stat: &str| {
            stat.rsplit_once(") ").and_then(|(_, rest)| rest.split(' ').nth(1)) == Some(mine.as_str())
        };
        let folders = processes.filter_map(|process| Some(process.ok()?.path()));
        let started = folders.filter(|at| std::fs::read_to_string(at.join("stat")).is_ok_and(|stat| is_mine(&stat)));
        return started.map(|at| std::fs::read_to_string(at.join("cmdline")).unwrap_or_default().replace('\0', " ")).collect();
    }
    let listed = String::from_utf8(listed.expect("ps runs").stdout).expect("text");
    let of_it = |line: &&str| line.split_whitespace().next() == Some(mine.as_str()) && !line.contains("ps -axo");
    listed.lines().filter(of_it).map(str::to_owned).collect()
}

#[test]
fn ac154n_a_test_in_the_browser_of_its_run_starts_no_program_to_reach_it() {
    let s = Sandbox::new();
    let mut client = s.client();
    client.open("about:blank");
    assert_eq!(client.eval("1 + 1"), 2);
    assert_eq!(programs_this_test_started(), Vec::<String>::new());
    let mut own = s.client_with_a_browser_of_its_own();
    own.open("about:blank");
    assert!(!programs_this_test_started().is_empty(), "one with a browser of its own starts it");
}

const HEARS_WHAT_COMES: &str = "void (async () => {
    const came = (globalThis.came = [])
    const note = (kind, text) => {
        for (const part of text.split('\\n').filter(Boolean)) came.push([kind, part, performance.now()])
    }
    const stream = await fetch('/stream')
    const socket = new WebSocket(`ws://${location.host}/socket`)
    socket.onmessage = ({ data }) => note('socket', data)
    await new Promise((open) => (socket.onopen = open))
    void fetch('/answer').then(async (answer) => note('answer', await answer.text()))
    globalThis.listens = true
    const [reader, text] = [stream.body.getReader(), new TextDecoder()]
    for (let had = await reader.read(); !had.done; had = await reader.read()) note('stream', text.decode(had.value))
})()";

const PARTS: usize = 10;

async fn parts_once(mut told: watch::Receiver<bool>, how_many: usize) -> impl Iterator<Item = String> {
    told.wait_for(|is_told| *is_told).await.expect("told to send");
    (0..how_many).map(|n| format!("part-{n}\n"))
}

async fn answer(State(told): State<watch::Receiver<bool>>) -> String {
    parts_once(told, 1).await.collect()
}

async fn stream(State(told): State<watch::Receiver<bool>>) -> Body {
    let (mut send, goes_on) = Channel::<Bytes>::new(1);
    tokio::spawn(async move {
        for part in parts_once(told, PARTS).await {
            send.send_data(part.into()).await.expect("the page reads on");
        }
    });
    Body::new(goes_on)
}

async fn socket(State(told): State<watch::Receiver<bool>>, asked: WebSocketUpgrade) -> Response {
    asked.on_upgrade(async |mut socket| {
        for part in parts_once(told, PARTS).await {
            socket.send(Message::text(part)).await.expect("the page listens");
        }
    })
}

fn serve_what_goes_on_when_told() -> (String, watch::Sender<bool>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    listener.set_nonblocking(true).expect("as the runtime takes it");
    let origin = format!("http://{}", listener.local_addr().expect("its address"));
    let (tell, told) = watch::channel(false);
    let app = Router::new()
        .route("/", get(async || Html("<!doctype html><title>Goes</title>")))
        .route("/answer", get(answer))
        .route("/stream", get(stream))
        .route("/socket", get(socket))
        .with_state(told);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
    std::thread::spawn(move || {
        runtime.block_on(async {
            let listener = tokio::net::TcpListener::from_std(listener).expect("the port it listens on");
            axum::serve(listener, app).await
        })
    });
    (origin, tell)
}

#[test]
fn ac154f_each_answer_and_all_that_is_sent_as_it_goes_comes_that_much_later_whole_and_in_order() {
    for (late, own) in [(300, false), (1400, false), (300, true)] {
        let (origin, tell) = serve_what_goes_on_when_told();
        let s = Sandbox::new().with_env("PINAX_SPEC_LATE", &late.to_string());
        let mut client = if own { s.client_with_a_browser_of_its_own() } else { s.client() };
        client.open(&origin);
        client.eval(HEARS_WHAT_COMES);
        client.until("globalThis.listens");
        let sent = client.eval("performance.now()").as_f64().expect("the page's clock");
        tell.send(true).expect("it listens");
        client.until(&format!("came.length === {}", 2 * PARTS + 1));
        let came = client.eval("came");
        let came = came.as_array().expect("each part that came");
        for (kind, parts) in [("answer", 1), ("stream", PARTS), ("socket", PARTS)] {
            let of_it: Vec<_> = came.iter().filter(|part| part[0] == kind).collect();
            let named: Vec<_> = of_it.iter().map(|part| part[1].clone()).collect();
            assert_eq!(named, (0..parts).map(|n| json!(format!("part-{n}"))).collect::<Vec<_>>(), "{kind}, in order");
            for part in of_it {
                let how_late = part[2].as_f64().expect("when it came") - sent;
                let is_so = (f64::from(late)..f64::from(late) + 1000.0).contains(&how_late);
                assert!(is_so, "{kind}: each part {late} ms after it was sent, however many were: {part} came {how_late} ms after");
            }
        }
    }
}

#[test]
fn ac154f_a_test_that_says_it_is_left_out_passes_without_late_answers_and_fails_with_them_saying_why() {
    if std::env::var_os(THIS_ONE_AGAIN).is_some() {
        left_out_with_late_answers("it asserts how long an answer takes");
        return;
    }
    let this = "browser::ac154f_a_test_that_says_it_is_left_out_passes_without_late_answers_and_fails_with_them_saying_why";
    let run = |late: Option<&str>| {
        let mut own = again(this, "once");
        match late {
            Some(by) => own.env("PINAX_SPEC_LATE", by),
            None => own.env_remove("PINAX_SPEC_LATE"),
        };
        let own = own.stderr(Stdio::piped()).output().expect("it runs");
        (own.status.success(), String::from_utf8_lossy(&own.stderr).into_owned())
    };
    let (passes, said) = run(None);
    assert!(passes, "{said}");
    let (passes, said) = run(Some("1500"));
    assert!(!passes, "a test about how long an answer takes ran with late answers");
    assert!(said.contains("left out with late answers, since it asserts how long an answer takes"), "{said}");
}
