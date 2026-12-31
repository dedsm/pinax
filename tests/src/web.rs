use std::collections::HashMap;
use std::convert::Infallible;
use std::ffi::OsStr;
use std::fmt::{Debug, Display};
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Read, Write as _};
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use playwright_rs::protocol::Viewport;
use serde_json::Value;
use tokio::runtime::Runtime;
use tokio::time::error::Elapsed;
use tokio::time::timeout;

use crate::browser::{Browser, Window, hidden};
use crate::colours::nothing_is_cold;
use crate::request::request;
use crate::waiting::{Part, Reads, items, menu};
use crate::{LINE_WAIT, Run, SETUP, Sandbox, SetUp, bin};

pub struct Serving<'s> {
    sandbox: &'s Sandbox,
    child: Child,
    lines: Receiver<String>,
    notes: Receiver<String>,
    noted: Vec<String>,
    address: String,
}

pub(crate) fn lines_of(from: impl Read + Send + 'static) -> Receiver<String> {
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(from).lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    lines
}

impl Sandbox {
    #[track_caller]
    pub fn serve(&self, args: &[&str]) -> Serving<'_> {
        self.serving(&bin(), args, &[])
    }

    #[track_caller]
    pub fn serve_with(&self, env: &[(&str, &str)]) -> Serving<'_> {
        self.serving(&bin(), &[], env)
    }

    #[track_caller]
    pub fn serve_by(&self, program: &Path) -> Serving<'_> {
        self.serving(program, &[], &[])
    }

    #[track_caller]
    fn serving(&self, program: &Path, args: &[&str], env: &[(&str, &str)]) -> Serving<'_> {
        let mut child = self
            .command(program, self.root())
            .arg("web")
            .args(args)
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("pinax runs (is PINAX_BIN built?): {e}"));
        let lines = lines_of(child.stdout.take().expect("its stdout"));
        let notes = lines_of(child.stderr.take().expect("its stderr"));
        let Ok(address) = lines.recv_timeout(LINE_WAIT) else {
            let _ = child.kill();
            let _ = child.wait();
            let said: Vec<String> = notes.iter().collect();
            panic!("expected `pinax web` to print the address it serves; it said:\n{}", said.join("\n"));
        };
        Serving { sandbox: self, child, lines, notes, noted: Vec::new(), address }
    }

    #[track_caller]
    pub fn client(&self) -> Client {
        Client::start(self, Whose::OfTheRun)
    }

    #[track_caller]
    pub fn client_with_a_browser_of_its_own(&self) -> Client {
        Client::start(self, Whose::ItsOwn)
    }
}

impl Serving<'_> {
    pub fn address(&self) -> &str {
        &self.address
    }

    pub fn origin(&self) -> &str {
        self.address.split("/#").next().expect("a first part")
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    #[track_caller]
    pub(crate) fn says_a_line(&mut self) -> String {
        match self.lines.recv_timeout(LINE_WAIT) {
            Ok(line) => line,
            Err(_) => panic!(
                "expected `pinax web` to say a line; it said:\n{}",
                self.notes.try_iter().collect::<Vec<_>>().join("\n")
            ),
        }
    }

    #[track_caller]
    pub fn port(&self) -> u16 {
        let port = self.origin().strip_prefix("http://127.0.0.1:").and_then(|port| port.parse().ok());
        port.unwrap_or_else(|| panic!("expected a loopback address with its port, not {}", self.address))
    }

    #[track_caller]
    pub fn notes(&mut self, text: &str) {
        loop {
            let line = self.notes.recv_timeout(LINE_WAIT);
            let line = line.unwrap_or_else(|_| panic!("expected {text:?} on stderr: {:?}", self.noted));
            let found = line.contains(text);
            self.noted.push(line);
            if found {
                break;
            }
        }
    }

    #[track_caller]
    pub fn interrupt(mut self) -> Run {
        self.sandbox.shell(&format!("kill -INT {}", self.child.id()), &[]).set_up();
        let mut stdout = format!("{}\n", self.address);
        loop {
            match self.lines.recv_timeout(LINE_WAIT) {
                Ok(line) => stdout.push_str(&format!("{line}\n")),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    panic!("expected `pinax web` to end when interrupted")
                }
            }
        }
        let noted = self.noted.drain(..).chain(self.notes.iter());
        let stderr = noted.map(|line| format!("{line}\n")).collect();
        let status = self.child.wait().expect("pinax finishes");
        Run { code: status.code().unwrap_or(-1), stdout, stderr }
    }
}

impl Drop for Serving<'_> {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Whose {
    OfTheRun,
    ItsOwn,
}

const RUN_BROWSER: &str = "PINAX_RUN_BROWSER";
const NO_BROWSER: &str = "PINAX_NO_BROWSER";
const ASKED: &str = "PINAX_SPEC_ASKED";

fn is_noted(what: &str) {
    let Some(kept) = std::env::var_os(ASKED) else { return };
    let mut kept = OpenOptions::new().append(true).open(kept).set_up("what the test asked for is kept");
    writeln!(kept, "{what}").set_up("what the test asked for is kept");
}

#[track_caller]
pub fn stays_though_it_opens_no_browser(why: &str) {
    assert!(!why.trim().is_empty(), "a test that stays in a browser's file and opens none says why");
    is_noted(why);
}

pub struct Client {
    runtime: Runtime,
    env: HashMap<String, String>,
    whose: Whose,
    browser: Option<Browser>,
    window: Option<Window>,
}

#[derive(Clone, Debug)]
pub struct Heard {
    pub method: String,
    pub url: String,
    pub sent: Vec<(String, String)>,
    pub posted: String,
    pub status: u64,
    pub headers: Value,
    pub body: String,
}

const ASKS_FOR_ITS_OWN: &str = "ask for client_with_a_browser_of_its_own";

impl Client {
    #[track_caller]
    fn start(sandbox: &Sandbox, whose: Whose) -> Client {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().set_up("a runtime");
        let command = sandbox.command(Path::new("chromium"), sandbox.root());
        let text = |text: &OsStr| text.to_string_lossy().into_owned();
        let env = command.get_envs().filter_map(|(name, value)| Some((text(name), text(value?)))).collect();
        Client { runtime, env, whose, browser: None, window: None }
    }

    #[track_caller]
    pub(crate) fn of_the_app(sandbox: &Sandbox, at: &str) -> Client {
        let mut client = Client::start(sandbox, Whose::ItsOwn);
        let (browser, window) = client.ask("connect", Browser::of_the_app(at));
        (client.browser, client.window) = (Some(browser), Some(window));
        client
    }

    #[track_caller]
    pub(crate) fn is_shut(&self) {
        let shut = self.ask("shut", self.window().is_shut());
        assert!(shut, "expected the window to be shut");
    }

    #[track_caller]
    fn is_gone(&self, why: &str) -> ! {
        let whose = if self.whose == Whose::ItsOwn { "the test's own browser" } else { "the browser of the run" };
        panic!("{SETUP}{whose} is gone: {why}")
    }

    fn answered<T>(&self, asked: impl Future<Output = T>) -> Result<Result<T, Elapsed>, String> {
        self.runtime.block_on(async {
            let asked = timeout(LINE_WAIT, asked);
            match &self.browser {
                Some(browser) => browser.while_it_runs(asked).await,
                None => Ok(asked.await),
            }
        })
    }

    #[track_caller]
    fn is_no_fault_of_the_browser(&self) {
        if let Some(browser) = &self.browser {
            self.runtime.block_on(browser.still_answers()).unwrap_or_else(|why| self.is_gone(&why));
        }
    }

    #[track_caller]
    fn ask<T, E: Display>(&self, op: &str, asked: impl Future<Output = Result<T, E>>) -> T {
        let said = self.answered(asked).unwrap_or_else(|why| self.is_gone(&why));
        if !matches!(said, Ok(Ok(_))) {
            self.is_no_fault_of_the_browser();
        }
        said.set_up(&format!("the browser answers {op}")).set_up(&format!("the browser, {op}"))
    }

    #[track_caller]
    fn is_done<T, E>(&self, op: &str, asked: impl Future<Output = Result<T, E>>) -> bool {
        let is_done = self.ask(op, async { Ok::<_, Infallible>(asked.await.is_ok()) });
        if !is_done {
            self.is_no_fault_of_the_browser();
        }
        is_done
    }

    #[track_caller]
    fn with_window<T, E: Display>(&mut self, op: &str, asked: impl AsyncFnOnce(&mut Window) -> Result<T, E>) -> T {
        let mut window = self.window.take().set_up("a page the test opened");
        let said = self.ask(op, asked(&mut window));
        self.window = Some(window);
        said
    }

    #[track_caller]
    fn window(&self) -> &Window {
        self.window.as_ref().set_up("a page the test opened")
    }

    fn set_for_the_run(&self, name: &str) -> Option<String> {
        self.env.get(name).cloned().or_else(|| std::env::var(name).ok())
    }

    #[track_caller]
    fn its_browser(&self) -> Browser {
        assert!(
            self.set_for_the_run(NO_BROWSER).is_none(),
            "this test asks for a browser, among the tests that open none: it belongs in tests/tests/web_*.rs, site*.rs or \
             browser*.rs, which the gate leaves to CI"
        );
        is_noted("a browser");
        if self.whose == Whose::ItsOwn {
            return self.ask("launch", Browser::launch(self.env.clone()));
        }
        let asked_on = self.set_for_the_run(RUN_BROWSER).set_up(&format!("{RUN_BROWSER} (run through scripts/dev)"));
        let joined = self
            .answered(Browser::join(Path::new(&asked_on)))
            .and_then(|joined| joined.map_err(|_| "it does not answer")?);
        joined.unwrap_or_else(|why| self.is_gone(&why))
    }

    #[track_caller]
    pub fn end_the_browser(&mut self) {
        let is_shared_with_no_test = self.whose == Whose::ItsOwn || self.env.contains_key(RUN_BROWSER);
        assert!(is_shared_with_no_test, "{SETUP}the browser is every test's: {ASKS_FOR_ITS_OWN}");
        let _ = self.answered(self.window().end_the_browser());
    }

    #[track_caller]
    pub fn open(&mut self, url: &str) {
        self.open_as(url, "light", (1279, 800));
    }

    #[track_caller]
    pub fn open_as(&mut self, url: &str, scheme: &str, (width, height): (u32, u32)) {
        if let Some(window) = self.window.take() {
            self.ask("close", window.end());
        }
        if self.browser.is_none() {
            self.browser = Some(self.its_browser());
        }
        let browser = self.browser.as_ref().set_up("a browser");
        let window = self.ask("window", browser.window(scheme, Viewport { width, height }, &self.env["TZ"]));
        self.ask("open", window.goto(url));
        self.window = Some(window);
    }

    #[track_caller]
    pub fn open_let_in_as(&mut self, other: &mut Client, url: &str) {
        let kept =
            other.waits_for("sessionStorage.length > 0 && JSON.stringify(sessionStorage)", "kept", Value::is_string);
        self.open(url);
        self.does(&format!("void Object.assign(sessionStorage, JSON.parse({kept}))"));
        self.reload();
    }

    #[track_caller]
    pub fn goto(&mut self, url: &str) {
        self.ask("goto", self.window().goto(url));
    }

    #[track_caller]
    pub fn reload(&mut self) {
        self.ask("reload", self.window().reload());
    }

    #[track_caller]
    pub fn shows(&mut self, text: &str) {
        let shown = self.is_done("shows", self.window().text(text, false).first().wait_for(None));
        assert!(shown, "expected {text:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn gone(&mut self, text: &str) {
        let gone = self.is_done("gone", self.window().text(text, false).first().wait_for(hidden()));
        assert!(gone, "expected no {text:?} left on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    fn shown(&self) -> String {
        self.ask("text", self.window().shown())
    }

    #[track_caller]
    pub fn text(&mut self) -> String {
        self.shown()
    }

    #[track_caller]
    pub fn gives_up_after(&mut self, limit: Duration) {
        self.window.as_mut().set_up("a page the test opened").gives_up_after(limit);
    }

    #[track_caller]
    pub fn waits_for<R: Reads>(&mut self, of: R, wanted: &str, is_it: impl Fn(&R::Of) -> bool) -> R::Of
    where
        R::Of: Debug + 'static,
    {
        let reading = of.reading();
        let look = self.ask("a check", async { Ok::<_, Infallible>(self.window().comes_to(&reading, is_it).await) });
        look.unwrap_or_else(|last| {
            self.is_no_fault_of_the_browser();
            let had = match last {
                Some(Ok(last)) => format!("the page had last {last:?}"),
                Some(Err(why)) => format!("the page was last read with: {why}"),
                None => "the page was not read".to_owned(),
            };
            panic!("expected {}\nto be {wanted},\nand {had}\nThe page shows:\n{}", reading.said(), self.shown())
        })
    }

    #[track_caller]
    pub fn has<R: Reads, W: Debug>(&mut self, of: R, want: W)
    where
        R::Of: PartialEq<W> + Debug + 'static,
    {
        self.waits_for(of, &format!("{want:?}"), |found| *found == want);
    }

    #[track_caller]
    fn holds_that<E: Display>(&self, wanted: &str, asked: impl Future<Output = Result<(), E>>) {
        let said = self.ask(wanted, async { Ok::<_, Infallible>(asked.await.map_err(|why| why.to_string())) });
        if let Err(why) = said {
            self.is_no_fault_of_the_browser();
            panic!("expected {wanted}: {why}\nThe page shows:\n{}", self.shown());
        }
    }

    #[track_caller]
    pub fn is_at(&mut self, url: &str) {
        self.holds_that("the address", self.window().is_at(url));
    }

    #[track_caller]
    pub fn is_titled(&mut self, title: &str) {
        self.holds_that("the title of the tab", self.window().is_titled(title));
    }

    #[track_caller]
    pub fn has_value(&mut self, of: &Part, value: &str) {
        self.holds_that(&format!("the value of {of}"), self.window().has_value(of, value));
    }

    #[track_caller]
    pub fn has_so_many(&mut self, of: &Part, count: usize) {
        self.holds_that(&format!("the count of {of}"), self.window().has_so_many(of, count));
    }

    #[track_caller]
    pub fn says(&mut self, of: &Part, text: &str) {
        self.holds_that(&format!("the text of {of}"), self.window().says(of, text));
    }

    #[track_caller]
    pub fn is_focused(&mut self, of: &Part) {
        self.comes_to_the_focus(of, self.window().is_focused(of));
    }

    #[track_caller]
    pub fn has_the_focus(&mut self, of: &Part) {
        self.comes_to_the_focus(of, self.window().has_the_focus(of));
    }

    #[track_caller]
    fn comes_to_the_focus<E: Display>(&self, of: &Part, asked: impl Future<Output = Result<(), E>>) {
        if !self.is_done("focus", asked) {
            let last = self.ask("focus", self.window().where_the_focus_is());
            panic!("expected the focus in {of}, and it was last on {last}\nThe page shows:\n{}", self.shown());
        }
    }

    #[track_caller]
    pub fn focuses(&mut self, on: &Part) {
        let focused = self.is_done("focuses", self.window().focuses(on));
        assert!(focused, "expected {on} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn press_on(&mut self, on: &Part, key: &str) {
        self.has_the_focus(on);
        self.ask("press", self.window().page().keyboard().press(key, None));
    }

    #[track_caller]
    pub fn type_on(&mut self, on: &Part, text: &str) {
        self.has_the_focus(on);
        self.ask("keys", self.window().page().keyboard().type_text(text, None));
    }

    #[track_caller]
    pub fn has_by_then<R: Reads, W: Debug>(&mut self, after: &str, of: R, want: W)
    where
        R::Of: PartialEq<W> + Debug + 'static,
    {
        self.shows(after);
        let reading = of.reading();
        let found = self.ask("one look", self.window().looks(&reading));
        let said = reading.said();
        assert!(
            found == want,
            "expected {said}\nto be {want:?} by the time the page said {after:?},\nand it was {found:?}\nThe page shows:\n{}",
            self.shown()
        );
    }

    #[track_caller]
    pub fn does(&mut self, js: &str) {
        self.ask("does", self.window().read(js));
    }

    #[track_caller]
    pub fn leaves(&mut self) -> Vec<String> {
        self.ask("leaves", self.window().leaves()).concat()
    }

    #[track_caller]
    pub fn lists(&mut self, list: &str, wanted: &[&[&str]]) {
        self.has(items(list), items_of(wanted));
    }

    #[track_caller]
    pub fn press(&mut self, key: &str) {
        self.ask("press", self.window().page().keyboard().press(key, None));
    }

    #[track_caller]
    pub fn holds(&mut self, key: &str) {
        self.ask("holds", self.window().page().keyboard().down(key));
    }

    #[track_caller]
    pub fn lets_go(&mut self, key: &str) {
        self.ask("lets go", self.window().page().keyboard().up(key));
    }

    #[track_caller]
    pub fn click(&mut self, text: &str) {
        self.ask("click", self.window().text(text, true).click(None));
    }

    #[track_caller]
    pub fn offers(&mut self, role: &str, name: &str) {
        let is_there = self.is_done("offers", self.window().role(role, name).wait_for(None));
        assert!(is_there, "expected a {role} {name:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn choose(&mut self, role: &str, name: &str) {
        let chosen = self.is_done("choose", self.window().role(role, name).click(None));
        assert!(chosen, "expected a {role} {name:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn picks_a_file(&mut self, role: &str, name: &str, file: &Path) {
        self.ask("picksAFile", self.window().picks_a_file(role, name, file));
    }

    #[track_caller]
    pub fn menu_has(&mut self, wanted: &[&[&str]]) {
        self.has(menu(), items_of(wanted));
    }

    #[track_caller]
    pub fn pick(&mut self, text: &str) {
        let picked = self.is_done("pick", self.window().menu_item(text).click(None));
        assert!(picked, "expected {text:?} in an open menu, not {:?}", self.ask("menuItems", self.window().menu()));
    }

    #[track_caller]
    pub fn drag(&mut self, role: &str, by: i32) {
        self.ask("drag", self.window().drag(role, by));
    }

    #[track_caller]
    pub fn drags(&mut self, from: (i32, i32), to: (i32, i32)) {
        self.ask("drags", self.window().drags(from, to));
    }

    #[track_caller]
    pub fn point_at(&mut self, row: &str) {
        let pointed = self.is_done("point", self.window().with_menu(row).hover(None));
        assert!(pointed, "expected a row {row:?} with a menu on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn point_at_branch(&mut self, title: &str) {
        let pointed = self.is_done("point", self.window().branch(title).hover(None));
        assert!(pointed, "expected {title:?} in the tree of the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn point_away(&mut self) {
        self.ask("point", self.window().page().mouse().move_to(0.0, 0.0, None));
    }

    #[track_caller]
    pub fn open_menu_of(&mut self, row: &str) {
        let opened = self.is_done("menu", self.window().menu_of(row).click(None));
        assert!(opened, "expected a row {row:?} with a menu on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn fill(&mut self, label: &str, text: &str) {
        let filled = self.is_done("fill", self.window().page().get_by_label(label, true).fill(text, None));
        assert!(filled, "expected a field {label:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn may_read_the_clipboard(&mut self) {
        assert!(self.whose == Whose::ItsOwn, "{SETUP}the clipboard is one for a whole browser: {ASKS_FOR_ITS_OWN}");
        self.ask("clipboard", self.window().may_read_the_clipboard());
    }

    #[track_caller]
    pub fn paste(&mut self, on: &Part, text: &str) {
        self.paste_by(on, "Control+Shift+V", text);
    }

    #[track_caller]
    pub fn paste_by(&mut self, on: &Part, key: &str, text: &str) {
        assert!(self.whose == Whose::ItsOwn, "{SETUP}the clipboard is one for a whole browser: {ASKS_FOR_ITS_OWN}");
        self.has_the_focus(on);
        let held = self.ask("paste", self.window().paste(key, text));
        assert!(held, "the clipboard did not hold {text:?} as it is");
    }

    #[track_caller]
    pub fn click_and_paste_at_once(&mut self, click: &str, text: &str) {
        self.ask("pasteAtOnce", self.window().click_and_paste_at_once(click, text));
    }

    #[track_caller]
    pub fn clock_says(&mut self, at: &str) {
        self.ask("clock", self.window().clock_says(at));
    }

    #[track_caller]
    pub fn time_stands_still(&mut self, at: &str) {
        self.ask("stand", self.window().time_stands_still(at));
    }

    #[track_caller]
    pub fn time_passes(&mut self, ms: u32) {
        self.ask("pass", self.window().time_passes(ms));
    }

    #[track_caller]
    pub fn time_goes_on(&mut self) {
        self.ask("goOn", self.window().time_goes_on());
    }

    #[track_caller]
    pub fn hold_answers(&mut self, path: &str) {
        self.with_window("hold", async |window| window.hold_answers(path).await);
    }

    #[track_caller]
    pub fn let_answers_come(&mut self) {
        self.with_window("letCome", async |window| window.let_answers_come().await);
    }

    #[track_caller]
    pub fn is_busy_while(&mut self, happens: impl FnOnce(), then: &str) {
        self.with_window("isBusy", async |window| window.is_kept_busy(then).await);
        happens();
        self.with_window("isFree", async |window| window.is_free_again().await);
    }

    #[track_caller]
    pub fn is_answered_from(&mut self, site: &str, base: &str, folder: &Path) {
        self.ask("answers", self.window().is_answered_from(site, base, folder));
    }

    #[track_caller]
    pub fn resize(&mut self, width: u32, height: u32) {
        self.ask("resize", self.window().page().set_viewport_size(Viewport { width, height }));
    }

    #[track_caller]
    pub fn picture(&mut self, path: &Path, scheme: &str, (width, height): (u32, u32)) {
        self.ask("picture", self.window().picture(path, scheme, (width, height)));
    }

    #[track_caller]
    pub fn until(&mut self, js: &str) -> Value {
        let value = self.ask("until", self.window().until(js));
        assert!(!value.is_null(), "expected {js} to hold on the page, which shows:\n{}", self.shown());
        value
    }

    #[track_caller]
    pub fn follow(&mut self, link: &str) {
        let followed = self.is_done("follow", self.window().role("link", link).first().click(None));
        assert!(followed, "expected a link {link:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn sees(&mut self, text: &str) {
        let seen = self.is_done("sees", self.window().text(text, true).first().wait_for(None));
        assert!(seen, "expected {text:?}, and no more, on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn opens(&mut self, link: &str) {
        let opened = self.is_done("opens", self.window().link_with(link).click(None));
        assert!(opened, "expected a link with {link:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn presses(&mut self, role: &str, name: &str) {
        let pressed = self.is_done("presses", self.window().presses(role, name));
        assert!(pressed, "expected a {role} {name:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn picks(&mut self, what: &str) {
        let picked = self.is_done("picks", self.window().choice(what).click(None));
        assert!(picked, "expected {what:?}, and no more, to pick on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn ticks(&mut self, what: &str) {
        let ticked = self.is_done("ticks", self.window().button_beside(what).click(None));
        assert!(ticked, "expected a button beside {what:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn writes(&mut self, label: &str, text: &str, a_letter: Option<Duration>) {
        let written = self.is_done("writes", self.window().writes(label, text, a_letter));
        assert!(written, "expected a field {label:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn fills(&mut self, label: &str, text: &str) {
        let filled = self.is_done("fills", self.window().fills(label, text));
        assert!(filled, "expected a field {label:?} on the page, which shows:\n{}", self.shown());
    }

    #[track_caller]
    pub fn tells(&mut self, on: &Part, words: &str, a_letter: Option<Duration>) {
        self.has_the_focus(on);
        self.ask("tells", self.window().types(words, a_letter));
        self.press_on(on, "Enter");
    }

    #[track_caller]
    pub(crate) fn lingers(&self, time: Duration) {
        self.ask("linger", self.window().lingers(time));
    }

    #[track_caller]
    pub fn screen(&mut self, path: &Path) {
        self.ask("screen", self.window().screen(path));
    }

    #[track_caller]
    pub fn records(&mut self, to: &Path, walks: impl FnOnce(&mut Client)) {
        let begun = self.answered(self.window().starts_recording(to)).unwrap_or_else(|why| self.is_gone(&why));
        assert!(matches!(begun, Ok(Ok(()))), "expected the browser to record what it shows: {begun:?}");
        walks(self);
        self.ask("the recording", self.window().ends_recording());
    }

    #[track_caller]
    pub fn back(&mut self) {
        self.ask("back", self.window().page().go_back(None));
    }

    #[track_caller]
    pub fn history(&mut self) -> Vec<Vec<String>> {
        self.ask("history", self.window().history())
    }

    #[track_caller]
    pub fn eval(&mut self, js: &str) -> Value {
        self.ask("eval", self.window().read(js))
    }

    #[track_caller]
    pub fn cookies(&mut self) -> Value {
        self.ask("cookies", self.window().cookies())
    }

    #[track_caller]
    pub fn complaints(&mut self) -> Vec<String> {
        self.ask("complaints", self.window().complaints())
    }

    #[track_caller]
    pub fn stands_still(&mut self) {
        self.ask("still", self.window().stands_still());
    }

    #[track_caller]
    pub fn audit(&mut self) -> Value {
        nothing_is_cold(self);
        self.ask("audit", self.window().audit(false))
    }

    #[track_caller]
    pub fn violations_but_in_a_session(&mut self) -> Value {
        nothing_is_cold(self);
        broken(&self.ask("audit", self.window().audit(true)))
    }

    #[track_caller]
    pub fn violations(&mut self) -> Value {
        broken(&self.audit())
    }

    #[track_caller]
    pub fn traffic(&mut self) -> Vec<Heard> {
        self.ask("traffic", self.window().traffic())
    }

    #[track_caller]
    pub fn hears(&mut self, wanted: &str, is_it: impl Fn(&Heard) -> bool) -> Heard {
        self.ask("hears", self.window().hears(is_it)).unwrap_or_else(|| {
            let heard: Vec<String> =
                self.traffic().iter().map(|one| format!("{} {} {}", one.method, one.url, one.posted)).collect();
            panic!("expected {wanted} to be asked and answered,\nand the page had asked:\n{}", heard.join("\n"))
        })
    }

    #[track_caller]
    pub fn request(&mut self, method: &str, url: &str, headers: &[(String, String)]) -> Result<Heard, String> {
        self.request_with(method, url, headers, "")
    }

    #[track_caller]
    pub fn request_with(
        &mut self,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        body: &str,
    ) -> Result<Heard, String> {
        self.ask("request", async { Ok::<_, Infallible>(request(method, url, headers, body).await) })
    }

    #[track_caller]
    pub(crate) fn request_within(
        &mut self,
        limit: Duration,
        (method, url): (&str, &str),
        headers: &[(String, String)],
    ) -> Option<Heard> {
        let asked = async { Ok::<_, Infallible>(timeout(limit, request(method, url, headers, "")).await) };
        self.ask("request", asked).ok()?.ok()
    }
}

fn items_of(wanted: &[&[&str]]) -> Vec<Vec<String>> {
    wanted.iter().map(|item| item.iter().map(|text| (*text).to_owned()).collect()).collect()
}

impl Drop for Client {
    fn drop(&mut self) {
        if let Some(window) = self.window.take() {
            let _ = self.answered(window.end());
        }
        if let Some(browser) = self.browser.take() {
            let _ = self.runtime.block_on(async { timeout(LINE_WAIT, browser.end()).await });
        }
    }
}

impl Heard {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers[name].as_str()
    }
}

#[track_caller]
pub fn undecided(audit: &Value) -> Value {
    let is_of_one_character = |at: &Value| {
        let html = at.as_str().unwrap_or_default();
        let held = html.split_once('>').and_then(|(_, rest)| rest.split_once("</span>"));
        html.contains("ActionList.TrailingVisual") && held.is_some_and(|(text, _)| text.trim().chars().count() == 1)
    };
    let is_too_short_to_judge = |rule: &Value| {
        rule["id"] == "color-contrast" && rule["at"].as_array().expect("its places").iter().all(is_of_one_character)
    };
    let is_an_end_of_a_focus_trap =
        |at: &Value| at.as_str().is_some_and(|html| html.starts_with("<span class=\"sentinel\" tabindex=\"0\" "));
    let is_only_the_trap_s_own = |rule: &Value| {
        let places = rule["at"].as_array().expect("its places");
        rule["id"] == "aria-hidden-focus" && places.iter().all(is_an_end_of_a_focus_trap)
    };
    let is_a_dialog_with_no_subtitle = |at: &Value| {
        let html = at.as_str().unwrap_or_default();
        html.starts_with("<div role=\"dialog\"") && html.contains("data-component=\"Dialog\"")
    };
    let is_only_a_subtitle_left_out = |rule: &Value| {
        let places = rule["at"].as_array().expect("its places");
        rule["id"] == "aria-valid-attr-value" && places.iter().all(is_a_dialog_with_no_subtitle)
    };
    let has_no_sound =
        |at: &Value| at.as_str().is_some_and(|html| html.starts_with("<video ") && html.contains(" muted"));
    let is_only_of_films_with_no_sound = |rule: &Value| {
        rule["id"] == "video-caption" && rule["at"].as_array().expect("its places").iter().all(has_no_sound)
    };
    let held = audit["incomplete"].as_array().expect("a list").iter();
    let is_excused = |rule: &Value| {
        is_too_short_to_judge(rule)
            || is_only_the_trap_s_own(rule)
            || is_only_a_subtitle_left_out(rule)
            || is_only_of_films_with_no_sound(rule)
    };
    held.filter(|rule| !is_excused(rule)).cloned().collect()
}

#[track_caller]
pub fn broken(audit: &Value) -> Value {
    let named_by_its_label = |at: &Value| {
        let html = at.as_str().unwrap_or_default();
        html.starts_with("<li") && html.contains("role=\"treeitem\"") && html.contains("aria-expanded=\"true\"")
    };
    let held = audit["violations"].as_array().expect("a list").iter().filter(|rule| {
        rule["id"] != "label-content-name-mismatch"
            || !rule["at"].as_array().expect("a list").iter().all(named_by_its_label)
    });
    held.cloned().collect()
}
