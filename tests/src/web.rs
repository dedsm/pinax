use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};

use serde_json::{Value, json};

use crate::{LINE_WAIT, Run, SETUP, Sandbox, SetUp, bin, checkout};

pub struct Serving<'s> {
    sandbox: &'s Sandbox,
    child: Child,
    lines: Receiver<String>,
    notes: Receiver<String>,
    noted: Vec<String>,
    address: String,
}

fn lines_of(from: impl Read + Send + 'static) -> Receiver<String> {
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
        let mut child = self
            .command(&bin(), self.root())
            .arg("web")
            .args(args)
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
        Client::start(self)
    }
}

impl Serving<'_> {
    pub fn address(&self) -> &str {
        &self.address
    }

    pub fn origin(&self) -> &str {
        self.address.split("/#").next().expect("a first part")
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

pub struct Client {
    child: Child,
    asks: Option<ChildStdin>,
    lines: Receiver<String>,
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

const LONG_LINES: &str = "(() => {
    const widest = (text) => {
        const lines = new Map();
        for (let at = 0; at < text.length; at++) {
            const range = document.createRange();
            range.setStart(text, at);
            range.setEnd(text, at + 1);
            const box = range.getBoundingClientRect();
            lines.set(box.top, (lines.get(box.top) ?? 0) + 1);
        }
        return Math.max(...lines.values());
    };
    const walk = document.createTreeWalker(document.querySelector('main'), NodeFilter.SHOW_TEXT);
    const texts = [];
    while (walk.nextNode()) if (walk.currentNode.length > 80) texts.push(walk.currentNode);
    return texts.map((text) => [text.data.replace(/0{9,}.*$/s, ''), widest(text)]);
})()";

impl Client {
    #[track_caller]
    fn start(sandbox: &Sandbox) -> Client {
        let web = checkout().join("web/package.json");
        let browsers = std::env::var_os("PINAX_BROWSERS")
            .map(PathBuf::from)
            .set_up("PINAX_BROWSERS, the dev shell's browsers (run through scripts/dev)");
        let mut child = sandbox
            .command(Path::new("node"), sandbox.root())
            .arg(checkout().join("tests/browser/driver.mjs"))
            .args([web, browsers])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .set_up("the browser's driver runs");
        let lines = lines_of(child.stdout.take().expect("its stdout"));
        let asks = child.stdin.take();
        Client { child, asks, lines }
    }

    #[track_caller]
    fn ask(&mut self, op: &str, mut given: Value) -> Value {
        given["op"] = op.into();
        let asks = self.asks.as_mut().expect("its stdin");
        let one_line = given.to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        writeln!(asks, "{one_line}").set_up("asking the browser's driver");
        let said = self.lines.recv_timeout(LINE_WAIT).set_up(&format!("the browser's driver answers {op}"));
        let said: Value = serde_json::from_str(&said).set_up("the driver's JSON");
        if let Some(error) = said.get("error") {
            panic!("{SETUP}the browser's driver, {op}: {error}");
        }
        said["value"].clone()
    }

    #[track_caller]
    pub fn open(&mut self, url: &str) {
        self.open_as(url, "light", (1279, 800));
    }

    #[track_caller]
    pub fn open_as(&mut self, url: &str, scheme: &str, (width, height): (u32, u32)) {
        self.ask("open", json!({"url": url, "scheme": scheme, "width": width, "height": height}));
    }

    #[track_caller]
    pub fn open_let_in_as(&mut self, other: &mut Client, url: &str) {
        let kept = other.eval("JSON.stringify(sessionStorage)");
        self.open(url);
        self.eval(&format!("void Object.assign(sessionStorage, JSON.parse({kept}))"));
        self.reload();
    }

    #[track_caller]
    pub fn goto(&mut self, url: &str) {
        self.ask("goto", json!({"url": url}));
    }

    #[track_caller]
    pub fn reload(&mut self) {
        self.ask("reload", json!({}));
    }

    #[track_caller]
    pub fn shows(&mut self, text: &str) {
        let shown = self.ask("shows", json!({"text": text})) == true;
        assert!(shown, "expected {text:?} on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn gone(&mut self, text: &str) {
        let gone = self.ask("gone", json!({"text": text})) == true;
        assert!(gone, "expected no {text:?} left on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn text(&mut self) -> String {
        self.ask("text", json!({})).as_str().expect("the page's text").to_owned()
    }

    #[track_caller]
    pub fn leaves(&mut self) -> Vec<String> {
        nested(&self.ask("leaves", json!({}))).concat()
    }

    #[track_caller]
    pub fn items(&mut self, list: &str) -> Vec<Vec<String>> {
        nested(&self.ask("items", json!({"list": list})))
    }

    #[track_caller]
    pub fn lists(&mut self, list: &str, items: &[&[&str]]) {
        let held = self.ask("lists", json!({"list": list, "items": items}));
        assert!(held == true, "expected {list:?} to hold {items:?}, not {:?}", self.items(list));
    }

    #[track_caller]
    pub fn press(&mut self, key: &str) {
        self.ask("press", json!({"key": key}));
    }

    #[track_caller]
    pub fn click(&mut self, text: &str) {
        self.ask("click", json!({"text": text}));
    }

    #[track_caller]
    pub fn offers(&mut self, role: &str, name: &str) {
        let is_there = self.ask("offers", json!({"role": role, "name": name})) == true;
        assert!(is_there, "expected a {role} {name:?} on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn choose(&mut self, role: &str, name: &str) {
        let chosen = self.ask("choose", json!({"role": role, "name": name})) == true;
        assert!(chosen, "expected a {role} {name:?} on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn menu_has(&mut self, items: &[&[&str]]) {
        let held = self.ask("menuHas", json!({"items": items}));
        assert!(
            held == true,
            "expected an open menu of {items:?}, not {:?}",
            nested(&self.ask("menuItems", json!({})))
        );
    }

    #[track_caller]
    pub fn pick(&mut self, text: &str) {
        let picked = self.ask("pick", json!({"text": text})) == true;
        assert!(picked, "expected {text:?} in an open menu, not {:?}", nested(&self.ask("menuItems", json!({}))));
    }

    #[track_caller]
    pub fn drag(&mut self, role: &str, by: i32) {
        self.ask("drag", json!({"role": role, "by": by}));
    }

    #[track_caller]
    pub fn point_at(&mut self, row: &str) {
        let pointed = self.ask("point", json!({"row": row})) == true;
        assert!(pointed, "expected a row {row:?} with a menu on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn point_away(&mut self) {
        self.ask("point", json!({"row": null}));
    }

    #[track_caller]
    pub fn open_menu_of(&mut self, row: &str) {
        let opened = self.ask("menu", json!({"row": row})) == true;
        assert!(opened, "expected a row {row:?} with a menu on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn fill(&mut self, label: &str, text: &str) {
        let filled = self.ask("fill", json!({"label": label, "text": text})) == true;
        assert!(filled, "expected a field {label:?} on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn keys(&mut self, text: &str) {
        self.ask("keys", json!({"text": text}));
    }

    #[track_caller]
    pub fn paste(&mut self, text: &str) {
        self.paste_by("Control+Shift+V", text);
    }

    #[track_caller]
    pub fn paste_by(&mut self, key: &str, text: &str) {
        let held = self.ask("paste", json!({"text": text, "key": key}));
        assert!(held == true, "the clipboard did not hold {text:?} as it is");
    }

    #[track_caller]
    pub fn click_and_paste_at_once(&mut self, click: &str, text: &str) {
        self.ask("pasteAtOnce", json!({"click": click, "text": text}));
    }

    #[track_caller]
    pub fn clock_says(&mut self, at: &str) {
        self.ask("clock", json!({"at": at}));
    }

    #[track_caller]
    pub fn time_stands_still(&mut self, at: &str) {
        self.ask("stand", json!({"at": at}));
    }

    #[track_caller]
    pub fn time_passes(&mut self, ms: u32) {
        self.ask("pass", json!({"ms": ms}));
    }

    #[track_caller]
    pub fn hold_answers(&mut self, path: &str) {
        self.ask("hold", json!({"path": path}));
    }

    #[track_caller]
    pub fn let_answers_come(&mut self) {
        self.ask("letCome", json!({}));
    }

    #[track_caller]
    pub fn resize(&mut self, width: u32, height: u32) {
        self.ask("resize", json!({"width": width, "height": height}));
    }

    #[track_caller]
    pub fn picture(&mut self, path: &Path, scheme: &str, (width, height): (u32, u32)) {
        self.ask("picture", json!({"path": path, "scheme": scheme, "width": width, "height": height}));
    }

    #[track_caller]
    pub fn until(&mut self, js: &str) -> Value {
        let value = self.ask("until", json!({"js": js}));
        assert!(!value.is_null(), "expected {js} to hold on the page, which shows:\n{}", self.text());
        value
    }

    #[track_caller]
    pub fn follow(&mut self, link: &str) {
        let followed = self.ask("follow", json!({"link": link})) == true;
        assert!(followed, "expected a link {link:?} on the page, which shows:\n{}", self.text());
    }

    #[track_caller]
    pub fn back(&mut self) {
        self.ask("back", json!({}));
    }

    #[track_caller]
    pub fn history(&mut self) -> Vec<Vec<String>> {
        nested(&self.ask("history", json!({})))
    }

    #[track_caller]
    pub fn eval(&mut self, js: &str) -> Value {
        self.ask("eval", json!({"js": js}))
    }

    #[track_caller]
    pub fn cookies(&mut self) -> Value {
        self.ask("cookies", json!({}))
    }

    #[track_caller]
    pub fn complaints(&mut self) -> Vec<String> {
        strings(&self.ask("complaints", json!({})))
    }

    #[track_caller]
    pub fn audit(&mut self) -> Value {
        self.ask("audit", json!({"but_a_session": false}))
    }

    #[track_caller]
    pub fn violations_but_in_a_session(&mut self) -> Value {
        broken(&self.ask("audit", json!({"but_a_session": true})))
    }

    #[track_caller]
    pub fn undecided(&mut self) -> Value {
        let is_of_one_character = |at: &Value| {
            let html = at.as_str().unwrap_or_default();
            let held = html.split_once('>').and_then(|(_, rest)| rest.split_once("</span>"));
            html.contains("ActionList.TrailingVisual") && held.is_some_and(|(text, _)| text.trim().chars().count() == 1)
        };
        let is_too_short_to_judge = |rule: &Value| {
            rule["id"] == "color-contrast" && rule["at"].as_array().expect("its places").iter().all(is_of_one_character)
        };
        let audit = self.audit();
        let held = audit["incomplete"].as_array().expect("a list").iter();
        held.filter(|rule| !is_too_short_to_judge(rule)).cloned().collect()
    }

    #[track_caller]
    pub fn violations(&mut self) -> Value {
        broken(&self.audit())
    }

    #[track_caller]
    pub fn long_lines(&mut self) -> Vec<(String, u64)> {
        serde_json::from_value(self.eval(LONG_LINES)).expect("texts and their widths")
    }

    #[track_caller]
    pub fn traffic(&mut self) -> Vec<Heard> {
        let heard = self.ask("traffic", json!({}));
        heard.as_array().expect("a list").iter().map(Heard::of).collect()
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
        let sent: Value = headers.iter().map(|(k, v)| (k.clone(), Value::from(v.as_str()))).collect();
        let mut said = self.ask("request", json!({"method": method, "url": url, "headers": sent, "body": body}));
        if let Some(why) = said["refused"].as_str() {
            return Err(why.to_owned());
        }
        said["method"] = method.into();
        said["url"] = url.into();
        said["sent"] = sent;
        said["posted"] = body.into();
        Ok(Heard::of(&said))
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        drop(self.asks.take());
        if !matches!(self.lines.recv_timeout(LINE_WAIT), Err(RecvTimeoutError::Disconnected)) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

impl Heard {
    #[track_caller]
    fn of(said: &Value) -> Heard {
        let text = |key: &str| said[key].as_str().unwrap_or_else(|| panic!("a {key} in {said}")).to_owned();
        let sent = said["sent"].as_object().expect("the headers sent");
        Heard {
            method: text("method"),
            url: text("url"),
            sent: sent.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_owned())).collect(),
            posted: text("posted"),
            status: said["status"].as_u64().expect("a status"),
            headers: said["headers"].clone(),
            body: text("body"),
        }
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers[name].as_str()
    }
}

#[track_caller]
fn broken(audit: &Value) -> Value {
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

#[track_caller]
fn strings(list: &Value) -> Vec<String> {
    let list = list.as_array().unwrap_or_else(|| panic!("a list, not {list}"));
    list.iter().map(|text| text.as_str().expect("a text").to_owned()).collect()
}

#[track_caller]
fn nested(lists: &Value) -> Vec<Vec<String>> {
    lists.as_array().unwrap_or_else(|| panic!("a list, not {lists}")).iter().map(strings).collect()
}
