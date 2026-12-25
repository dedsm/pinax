use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use pinax_spec::{Client, Sandbox, Serving, checkout};
use serde_json::{Value, json};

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
        "PLAYWRIGHT_BROWSERS_PATH",
        "PW_CLI_DISPLAY_VERSION",
        "PW_LANG_NAME",
        "PW_LANG_NAME_VERSION",
        "TMPDIR",
    ];
    assert_eq!(names, read, "all that reaches the driver");
}
