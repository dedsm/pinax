use std::io::{BufRead as _, BufReader, ErrorKind, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt as _;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use pinax_spec::waiting::{script, text_of, the_page};
use pinax_spec::walking::{NOBODY_ANSWERS, interrupted, step_that_complains};
use pinax_spec::{Client, Sandbox, checkout, is_as_much_as};
use serde_json::{Value, json};

const NOON: &str = "2026-12-09T12:00:00";

fn store() -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    s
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
    client.does("void console.error('the last complaint')");
    assert_eq!(client.complaints().last().map(String::as_str), Some("the last complaint"));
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
    let pinned = format!("HeadlessChrome/{major}.");
    client.waits_for(text_of("navigator.userAgent"), &format!("with {pinned:?}"), |agent| agent.contains(&pinned));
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

const COMES_IN: &str = "(() => {
    document.title = 'Comes in'
    document.documentElement.lang = 'en'
    document.body.innerHTML = '<main><h1>Comes in</h1><p>Words that come in</p><div>.</div></main>'
    document.body.style = 'background: white; color: black'
    const [words, turns] = document.querySelectorAll('p, div')
    const faint = { opacity: 0.1, transform: 'translateX(100vw)' }
    words.animate([faint, faint], 1000).onfinish = () => words.animate([faint, { opacity: 1, transform: 'none' }], 1000)
    turns.animate([{ transform: 'none' }, { transform: 'rotate(360deg)' }], { duration: 1000, iterations: Infinity })
    return document.documentElement.scrollWidth - document.documentElement.clientWidth
})()";

type Judge = fn(&mut Client) -> Value;

#[test]
fn ac169a_a_screen_is_judged_once_nothing_on_it_moves_but_what_never_ends() {
    const A_WAIT_GIVEN_UP: f64 = 15_000.0;
    let s = Sandbox::new();
    let mut client = s.client();
    let ways: [(&str, Judge); 3] = [
        ("audit", |client| client.audit()["violations"].clone()),
        ("violations", Client::violations),
        ("violations_but_in_a_session", Client::violations_but_in_a_session),
    ];
    for (way, judge) in ways {
        client.open("about:blank");
        #[expect(
            clippy::disallowed_methods,
            reason = "it brings the words and measures them while they are still outside"
        )]
        let outside = client.eval(COMES_IN);
        assert_ne!(outside, 0, "the words come from past the window's side");
        assert_eq!(judge(&mut client), json!([]), "{way}: the words are read once they are there");
        let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
        #[expect(
            clippy::disallowed_methods,
            reason = "the judge did the waiting: the words stand the moment it has judged"
        )]
        let [outside, took] = [overflow, "performance.now()"].map(|js| client.eval(js));
        assert_eq!(outside, 0, "{way}: and so is their fit");
        let took = took.as_f64().expect("how long the page is there");
        assert!(took < A_WAIT_GIVEN_UP, "{way}: what never ends is waited for, {took} ms");
    }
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
    client.has("1 + 1", 2);
    assert_eq!(run.end(), Some(7), "the run ends as its command did");
    is_told_the_browser_is_gone("", || client.shows("anything"));
    assert_eq!(run.recorded().len(), 1, "one line for the one browser: {:?}", run.recorded());
    run.left_no_browser();
    let left =
        std::fs::read_dir(s.real()).expect("a folder").filter_map(|entry| entry.ok()?.file_name().into_string().ok());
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
        client
            .does(&format!("void (document.cookie = 'who={name}', localStorage.who = sessionStorage.who = '{name}')"));
        client.does(&format!("void (document.cookie = 'of_{name}=1', localStorage.of_{name} = 1)"));
        client.time_stands_still(clock);
    }
    one.time_passes(1000);
    one.hold_answers("/held-of-one");
    let dark = "matchMedia('(prefers-color-scheme: dark)').matches";
    for (client, name, stands, wide, is_dark) in [
        (&mut one, "one", "2026-12-09T12:00:01", 1000, true),
        (&mut other, "other", "2026-12-24T18:00:00", 1279, false),
    ] {
        client.has("document.cookie.split('; ').sort()", json!([format!("of_{name}=1"), format!("who={name}")]));
        assert_eq!(client.cookies().as_array().expect("a list").len(), 2, "{name}'s cookies");
        let stored = "[Object.keys(localStorage).filter((key) => /^of_|who/.test(key)).sort(), sessionStorage.who]";
        client.has(stored, json!([[format!("of_{name}"), "who".to_owned()], name]));
        client
            .has(script(&format!("Date.now() - new Date('{stands}').getTime()")).called(format!("{name}'s clock")), 0);
        client.has(script(&format!("[innerWidth, {dark}]")).called(format!("{name}'s window")), json!([wide, is_dark]));
        client.does("void (globalThis.had = null, fetch('/held-of-one').then(() => (had = 'an answer')))");
    }
    other.until("had");
    #[expect(clippy::disallowed_methods, reason = "the other, which asked after it, had its answer")]
    let had = one.eval("had");
    assert_eq!(had, Value::Null, "its answer is held for it alone");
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
        assert_eq!(client.cookies(), 2, "as a test fails");
    });
    its_window_closes(holding.the_window_s(), "though its test failed");

    let this = "browser::ac153b_what_a_test_opened_is_closed_when_it_ends_when_it_fails_and_when_it_is_killed";
    let mut killed = again(this, &holding.origin).env("TMPDIR", s.real()).spawn().expect("a test of its own process");
    let held = holding.the_window_s();
    killed.kill().expect("it is killed");
    killed.wait().expect("it ends");
    its_window_closes(held, "though its test was killed");
    beside.has(script("1 + 1").called("the browser goes on for the others"), 2);
}

#[test]
fn ac153c_the_clipboard_and_a_browser_s_end_are_for_a_test_that_asks_for_its_own() {
    std::env::var(RUN_BROWSER).expect("the browser of this run");
    let s = Sandbox::new();
    let mut shared = s.client();
    shared.open("about:blank");
    for said in [fails(|| shared.paste(&the_page(), "a text")), fails(|| shared.end_the_browser())] {
        assert!(said.contains("client_with_a_browser_of_its_own"), "{said}");
    }
    let mut own = s.client_with_a_browser_of_its_own();
    own.open("about:blank");
    own.end_the_browser();
    let said = fails(|| own.shows("anything"));
    assert!(said.contains("the test's own browser is gone") && !said.contains("on the page"), "{said}");
    shared.has(script("1 + 1").called("the browser of the run is another"), 2);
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
        client
            .has(script(FONTS_THERE).called("the pinned fonts and no other"), json!(["Noto Sans", "Liberation Mono"]));
        client.has(script(WIDTHS).called("the same text is as wide, to the pixel"), json!([605, 760]));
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
    let read =
        std::fs::read_to_string(checkout().join("tests/driver/browser.json")).expect("what each browser is given");
    let mut given: Value = serde_json::from_str(&read).expect("its JSON");
    let cores = std::thread::available_parallelism().expect("how many cores there are").get();
    given["cores"] = json!(f64::from(u32::try_from(cores).expect("a few")) / f64::from(browsers));
    std::fs::write(tree.join("tests/driver/browser.json"), given.to_string()).expect("written");
    tree
}

#[cfg(target_os = "linux")]
struct Running {
    id: String,
    parent: String,
    group: String,
    own: f64,
    waited_for: f64,
}

#[cfg(target_os = "linux")]
impl Running {
    fn read(id: &str) -> Option<Running> {
        const TICKS_IN_A_SECOND: f64 = 100.0;
        let stat = std::fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
        let fields: Vec<&str> = stat.rsplit_once(") ")?.1.split(' ').collect();
        let seconds = |of: [usize; 2]| {
            of.map(|at| fields[at].parse::<f64>().expect("ticks")).iter().sum::<f64>() / TICKS_IN_A_SECOND
        };
        let [parent, group] = [1, 2].map(|at| fields[at].to_owned());
        let id = stat.split(' ').next()?.to_owned();
        Some(Running { id, parent, group, own: seconds([11, 12]), waited_for: seconds([13, 14]) })
    }

    fn all() -> Vec<Running> {
        let processes = std::fs::read_dir("/proc").expect("the processes").filter_map(Result::ok);
        processes.filter_map(|process| Running::read(process.file_name().to_str()?)).collect()
    }

    fn leads_a_browser_of(&self, s: &Sandbox) -> bool {
        let command = std::fs::read_to_string(format!("/proc/{}/cmdline", self.id)).unwrap_or_default();
        let folder = s.real().join("pinax-browser").display().to_string();
        self.id == self.group && command.contains("--user-data-dir=") && command.contains(&folder)
    }
}

#[cfg(target_os = "linux")]
#[test]
fn ac169d_the_cpu_of_a_run_s_browsers_is_that_of_every_process_of_theirs_one_killed_at_the_end_too() {
    const SPENDS: &str = "for (const end = performance.now() + 1000; performance.now() < end;);";
    const ENDING_TAKES: f64 = 1.5;
    if let Ok(origin) = std::env::var(THIS_ONE_AGAIN) {
        let s = Sandbox::new().with_env(RUN_BROWSER, &std::env::var(RUN_BROWSER).expect("the run's"));
        let mut client = s.client();
        client.open(&origin);
        client.does(SPENDS);
        client.does("void fetch('/held', { cache: 'no-store' })");
        let _ = std::io::stdin().read(&mut [0]);
        return;
    }
    let this =
        "browser::ac169d_the_cpu_of_a_run_s_browsers_is_that_of_every_process_of_theirs_one_killed_at_the_end_too";
    let holding = Holding::serve();
    let waited_for = || Running::read("self").expect("this process").waited_for;
    let mut told = Vec::new();
    for is_one_killed in [false, true] {
        let s = Sandbox::new();
        let mut run = BrowserRun::start_from(&a_tree_whose_runs_have(2, &s), &s, &[]);
        let of_it = run.a_test_of_it();
        let mut client = of_it.client();
        client.open("about:blank");
        let mut other = again(this, &holding.origin).env(RUN_BROWSER, &run.asked_on).spawn().expect("a test beside it");
        client.does(SPENDS);
        let _held = [holding.the_window_s(), holding.the_window_s()];

        let all = Running::all();
        let leaders: Vec<&Running> = all.iter().filter(|one| one.leads_a_browser_of(&s)).collect();
        assert_eq!(leaders.len(), 2, "each test is in a browser of its own");
        let of_them = all.iter().filter(|one| leaders.iter().any(|leader| one.group == leader.id));
        let server = all.iter().find(|one| one.id == leaders[0].parent).expect("the server that started them");
        let spent: f64 = of_them.chain([server]).map(|one| one.own + one.waited_for).sum();
        let before = waited_for();
        if is_one_killed {
            s.shell(&format!("kill -KILL {}", leaders[0].id), &[]).ok();
        }
        run.end();
        let of_the_run = waited_for() - before;
        let counted: f64 = run.recorded()[0][3].parse().expect("its seconds");
        let is_whole = (spent..spent + ENDING_TAKES).contains(&counted) && is_as_much_as(of_the_run, counted);
        told.push((
            is_whole,
            format!(
                "one killed: {is_one_killed}, spent {spent}, counted {counted}, by who waits for the run {of_the_run}"
            ),
        ));
        other.kill().expect("it is killed");
        other.wait().expect("it ends");
        run.left_no_browser();
    }
    assert!(told.iter().all(|(is_whole, _)| *is_whole), "{told:#?}");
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
    let goes_on = std::panic::catch_unwind(AssertUnwindSafe(|| beside.has("1 + 1", 2)));
    assert!(goes_on.is_ok(), "a test in the other browser goes on");
    assert!(other("opens") && other("opens"), "and a test that asks later is given the one still there");
    drop(beside);
    run.end();
    assert_eq!(run.recorded().len(), 1, "one line for the browsers of a run: {:?}", run.recorded());
    run.left_no_browser();
}

#[test]
fn ac177e_what_the_kernel_counts_in_hundredths_is_as_much_as_the_same_in_thousandths() {
    assert!(is_as_much_as(3.09, 3.091), "one counted in hundredths leaves out the thousandths");
    assert!(is_as_much_as(3.09, 3.09) && is_as_much_as(3.2, 3.091));
    assert!(
        is_as_much_as(3.08, 3.091),
        "and it adds two figures, the user's time and the system's, each cut to its hundredth"
    );
    assert!(!is_as_much_as(3.07, 3.091), "which lose less than two hundredths between them");
}

const SCRIPT: &str = "/assets/app.js";

const STYLESHEET: &str = "/assets/app.css";

const ANOTHER_SCRIPT: &str = "/another.js";

const ANOTHER_STYLESHEET: &str = "/another.css";

const SILENT: &str = "/silent";

fn long_file() -> String {
    format!("/* {} */", "a word of it, ".repeat(20_000))
}

fn serve_a_file(listener: TcpListener) {
    for stream in listener.incoming().map_while(Result::ok) {
        let path = asked(&stream);
        let (kind, body) = match path.as_str() {
            SILENT => continue,
            SCRIPT | ANOTHER_SCRIPT => ("text/javascript", long_file()),
            STYLESHEET | ANOTHER_STYLESHEET => ("text/css", long_file()),
            path => {
                let file = path.strip_prefix("/?").unwrap_or_default();
                let named = match file.rsplit('.').next() {
                    Some("js") => format!("<script src=\"{file}\"></script>"),
                    Some("css") => format!("<link rel=\"stylesheet\" href=\"{file}\">"),
                    _ => String::new(),
                };
                ("text/html", format!("<!doctype html>{named}<p>{path}</p>"))
            }
        };
        let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nConnection: close");
        let _ = write!(&stream, "{head}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    }
}

fn an_origin_with_a_file() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let origin = format!("http://{}", listener.local_addr().expect("its address"));
    std::thread::spawn(move || serve_a_file(listener));
    origin
}

#[test]
fn ac177c_a_file_of_the_app_is_read_when_a_test_asks_for_it_and_every_other_answer_as_it_comes() {
    const TURNS_TO_READ_AN_ANSWER: usize = 10;
    let origin = an_origin_with_a_file();
    let s = Sandbox::new();
    let client = &mut s.client();
    let is_had_whole = |client: &mut Client, file: &str| {
        let heard = client.traffic();
        let had = heard.iter().find(|heard| heard.url == format!("{origin}{file}")).expect("its answer");
        assert_eq!(had.status, 200, "{file}");
        assert!(had.body == long_file(), "{file} is had whole: {} bytes", had.body.len());
    };
    let opens_and_leaves = |client: &mut Client, file: &str| {
        client.open(&format!("{origin}/?{file}"));
        for _ in 0..TURNS_TO_READ_AN_ANSWER {
            client.does("null");
        }
        client.does("void (location.href = '/left')");
        client.shows("/left");
    };

    for file in [ANOTHER_SCRIPT, ANOTHER_STYLESHEET] {
        opens_and_leaves(client, file);
        is_had_whole(client, file);
    }
    for file in [SCRIPT, STYLESHEET] {
        client.open(&format!("{origin}/?{file}"));
        is_had_whole(client, file);
        opens_and_leaves(client, file);
        let said = fails(|| drop(client.traffic()));
        assert!(said.contains(&format!("GET {origin}{file}: ")), "nobody had asked for it while it was held: {said}");
    }
}

const ASKS_WHO_IS_SILENT: &str = "fetch('/silent').then(() => 'an answer', () => 'none')";

#[test]
fn ac177h_a_server_that_answers_nothing_is_one_that_ended_only_once_the_test_interrupted_it() {
    let origin = an_origin_with_a_file();
    let s = store();
    let client = &mut s.client();
    let web = s.serve(&[]);
    client.open(&format!("{origin}/one"));
    step_that_complains(client, "nobody answers once it was interrupted", NOBODY_ANSWERS, |client| {
        interrupted(client, web);
        client.has(ASKS_WHO_IS_SILENT, "none");
        assert!(client.complaints().concat().contains("ERR_EMPTY_RESPONSE"), "{:?}", client.complaints());
    });

    let web = s.serve(&[]);
    client.goto(&format!("{origin}/two"));
    let said = fails(|| {
        step_that_complains(client, "nobody answers before it is", NOBODY_ANSWERS, |client| {
            client.has(ASKS_WHO_IS_SILENT, "none");
            interrupted(client, web);
        });
    });
    assert!(said.contains("ERR_EMPTY_RESPONSE"), "{said}");
}
