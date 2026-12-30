use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_exec::run::{Command, Heard};
use pinax_exec::tool::Tool;
use pinax_web::sessions::{Doing, Drawn, Held, Label, Said, Sessions, Size, Start};
use pinax_web::shared::stream::Line;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::frame::{self, Frame, Kind, REQUESTS};

const GENERATION: u32 = 1;
const ANSWERS_WITHIN: Duration = Duration::from_secs(10);
const LISTS_WITHIN: Duration = Duration::from_secs(5);
const READY_WITHIN: Duration = Duration::from_secs(30);

const HELLO: u32 = 0;
const ASKED: u32 = 1;

#[derive(Clone)]
pub struct Hc {
    tool: Tool,
    path: Option<OsString>,
    cwd: PathBuf,
}

#[derive(Debug)]
enum Fault {
    Missing,
    OtherGeneration,
    Finished,
    Asks,
    NoSuch(String),
    NotStarted(String),
    Refused(String),
    Away(String),
}

#[derive(Deserialize)]
struct Reply {
    id: Option<u32>,
    result: Option<Value>,
    error: Option<Error>,
}

#[derive(Deserialize)]
struct Error {
    message: String,
    data: Option<Data>,
}

#[derive(Deserialize)]
struct Data {
    kind: String,
}

#[derive(Deserialize)]
struct Terminals {
    terminals: Vec<Terminal>,
}

#[derive(Deserialize)]
struct Terminal {
    address: String,
    #[serde(default)]
    argv: Vec<String>,
    #[serde(default)]
    title: String,
    state: String,
    exit_code: Option<i32>,
    status: Option<Status>,
    #[serde(default)]
    labels: BTreeMap<String, String>,
    #[serde(default)]
    created_ms: u64,
}

#[derive(Deserialize)]
struct Status {
    state: String,
}

#[derive(Deserialize)]
struct Attached {
    channel: u32,
}

#[derive(Deserialize)]
struct Screen {
    text: String,
}

#[derive(Deserialize)]
struct Waited {
    ended: bool,
    reason: String,
}

impl Waited {
    fn takes_a_line(self) -> Result<bool, Fault> {
        if self.reason == "exit" { Err(Fault::Finished) } else { Ok(self.ended) }
    }
}

#[derive(Deserialize)]
struct Notice {
    method: String,
    params: Option<Event>,
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: Option<String>,
}

impl Notice {
    fn changes_the_list(&self) -> bool {
        let kind = self.params.as_ref().and_then(|event| event.kind.as_deref());
        let told = ["created", "removed", "finished", "lost", "restarted", "status", "title", "labels"];
        self.method == "missed" || self.method == "event" && kind.is_some_and(|kind| told.contains(&kind))
    }
}

impl Reply {
    fn read<T: DeserializeOwned>(self) -> Result<T, Fault> {
        if let Some(Error { message, data }) = self.error {
            return Err(match data.map(|data| data.kind).as_deref() {
                Some("unsupported_generation") => Fault::OtherGeneration,
                Some("finished") => Fault::Finished,
                Some("blocked") => Fault::Asks,
                Some("not_found") => Fault::NoSuch(message),
                Some("spawn_failed") => Fault::NotStarted(message),
                _ => Fault::Refused(message),
            });
        }
        serde_json::from_value(self.result.unwrap_or_default()).map_err(|why| Fault::Away(why.to_string()))
    }
}

fn request(id: u32, method: &str, params: &Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

fn hello(framed: bool) -> String {
    request(HELLO, "hello", &json!({"generation": GENERATION, "framed": framed}))
}

fn labels((name, value): Label<'_>) -> Value {
    json!({ name: value })
}

fn ended() -> Fault {
    Fault::Away("it ended".to_owned())
}

fn answer(heard: &mut impl BufRead) -> Result<Reply, Fault> {
    let mut line = String::new();
    match heard.read_line(&mut line) {
        Ok(0) => Err(ended()),
        Ok(_) => serde_json::from_str(&line).map_err(|why| Fault::Away(why.to_string())),
        Err(why) => Err(Fault::Away(why.to_string())),
    }
}

fn in_code(name: &str) -> String {
    format!("`{name}`")
}

fn sentence(text: &str) -> String {
    text.get(..1).map(str::to_uppercase).unwrap_or_default() + text.get(1..).unwrap_or_default()
}

impl Hc {
    pub fn new(tool: Tool, path: Option<OsString>, cwd: PathBuf) -> Hc {
        Hc { tool, path, cwd }
    }

    fn found(&self) -> Result<Command, Fault> {
        let located = self.tool.locate(self.path.as_deref(), &self.cwd);
        located.map(|program| Command::new(program).args(["connect"])).ok_or(Fault::Missing)
    }

    fn so(&self, fault: Fault) -> String {
        let (so, remedy) = match fault {
            Fault::Missing => {
                let program = Path::new(self.tool.program());
                let place = if program == Path::new(self.tool.name()) {
                    "on this computer".to_owned()
                } else {
                    format!("at `{}`", program.display())
                };
                (format!("is not {place}"), Some(sentence(&self.tool.remedy_marking(in_code))))
            }
            Fault::OtherGeneration => (
                format!("speaks another protocol generation than {GENERATION}"),
                Some(format!(
                    "Set {} to an {} of generation {GENERATION}",
                    in_code(self.tool.variable()),
                    in_code(self.tool.name())
                )),
            ),
            Fault::Finished => ("refused (the session has ended)".to_owned(), None),
            Fault::Asks => ("refused (the session waits for an answer)".to_owned(), None),
            Fault::NoSuch(message) | Fault::NotStarted(message) | Fault::Refused(message) => {
                (format!("refused ({message})"), None)
            }
            Fault::Away(why) => (format!("does not answer ({why})"), Some("Try `hc ls` in a terminal".to_owned())),
        };
        let remedy = remedy.map(|remedy| format!(" {remedy}."));
        format!("{so}.{}", remedy.unwrap_or_default())
    }

    fn off(&self, fault: Fault) -> String {
        format!("They run in a program called `{}`, which {}", self.tool.name(), self.so(fault))
    }

    fn not_started(&self, program: &str, fault: Fault) -> String {
        match fault {
            Fault::NotStarted(_) => format!(
                "`{program}` cannot be run. Put it on `PATH`, or name another program as `web.agent` in `local.toml`."
            ),
            fault => self.named(fault),
        }
    }

    fn named(&self, fault: Fault) -> String {
        format!("`{}` {}", self.tool.name(), self.so(fault))
    }

    fn not_told(&self, fault: Fault) -> String {
        match fault {
            Fault::Asks => "it is waiting for your answer. Answer it first.".to_owned(),
            fault => self.named(fault),
        }
    }

    fn not_shown(&self, fault: Fault) -> String {
        format!("This session cannot be shown: {}", self.named(fault))
    }

    fn ask<T: DeserializeOwned>(&self, method: &str, params: &Value) -> Result<T, Fault> {
        self.ask_by(self.found()?.timeout(ANSWERS_WITHIN), method, params)
    }

    fn ask_by<T: DeserializeOwned>(&self, hc: Command, method: &str, params: &Value) -> Result<T, Fault> {
        let said = format!("{}\n{}\n", hello(false), request(ASKED, method, params));
        let run = hc.stdin(said).run();
        let why = run.detail().map(str::to_owned);
        let heard = run.ok().ok_or_else(|| Fault::Away(why.unwrap_or_default()))?;
        let mut heard = heard.as_slice();
        answer(&mut heard)?.read::<Value>()?;
        answer(&mut heard)?.read()
    }

    fn listed(&self, label: Label<'_>) -> Result<Vec<Held>, Fault> {
        let asked = json!({"all": true, "labels": labels(label)});
        let Terminals { terminals } = self.ask_by(self.found()?.timeout(LISTS_WITHIN), "terminal.list", &asked)?;
        Ok(self.sessions(terminals))
    }

    // D-042
    fn sessions(&self, terminals: Vec<Terminal>) -> Vec<Held> {
        terminals.into_iter().filter(|held| !held.address.contains('/')).map(|held| self.session(held)).collect()
    }

    fn session(&self, held: Terminal) -> Held {
        let program = held.argv.first().map(|program| program.rsplit('/').next().unwrap_or(program));
        let (program, title) = (program.unwrap_or_default().to_owned(), held.title.trim().to_owned());
        let doing = match held.status.as_ref().map(|status| status.state.as_str()) {
            _ if held.state == "finished" => Doing::Ended { well: held.exit_code == Some(0) },
            None => Doing::Running,
            Some("working") => Doing::Working,
            Some(_) => Doing::Waiting,
        };
        let hc = self.tool.program().to_string_lossy();
        let hc = shlex::try_quote(&hc).map_or_else(|_| hc.to_string(), |quoted| quoted.into_owned());
        let attach = format!("{hc} attach {}", held.address);
        let (address, labels, started) = (held.address, held.labels, held.created_ms);
        Held { program, title, doing, attach, address, labels, started }
    }

    // D-042
    fn last_screen(&self, address: &str) -> Result<Line<Drawn, Said>, Fault> {
        let Screen { text } = self.ask("terminal.read", &json!({"terminal": address}))?;
        let drawn = text.lines().collect::<Vec<_>>().join("\r\n").into_bytes();
        Ok(Line { gives: Box::new(std::iter::once(Drawn::Bytes(drawn))), takes: Box::new(|_| {}) })
    }

    fn attached(&self, address: &str, size: Size) -> Result<Line<Drawn, Said>, Fault> {
        let (mut says, heard) = self.found()?.converse().map_err(Fault::Away)?;
        let mut heard = BufReader::new(heard);
        let gone = |_| ended();
        writeln!(says, "{}", hello(true)).map_err(gone)?;
        answer(&mut heard)?.read::<Value>()?;
        let asked = json!({"terminal": address, "cols": size.cols, "rows": size.rows, "history": HISTORY});
        frame::write(&mut says, REQUESTS, Kind::Data, request(ASKED, "terminal.attach", &asked).as_bytes())
            .map_err(gone)?;
        let reply = loop {
            let Frame { channel, payload, .. } = frame::read(&mut heard).map_err(gone)?;
            let reply = (channel == REQUESTS).then(|| serde_json::from_slice::<Reply>(&payload));
            if let Some(Ok(reply)) = reply.filter(|reply| reply.as_ref().is_ok_and(|reply| reply.id == Some(ASKED))) {
                break reply;
            }
        };
        let Attached { channel } = match reply.read() {
            Err(Fault::Finished) => return self.last_screen(address),
            attached => attached?,
        };
        Ok(Line {
            gives: Box::new(Screens { heard, channel, opening: Opening::Drawing }),
            takes: Box::new(move |said| tell(&mut says, channel, said)),
        })
    }
}

const HISTORY: u32 = 1000;

fn tell(says: &mut impl Write, channel: u32, said: Said) {
    let (kind, payload) = match said {
        Said::Typed(bytes) => (Kind::Data, bytes),
        Said::Size(size) => (Kind::Resize, frame::sized(size)),
        Said::Took(bytes) => (Kind::Credit, bytes.to_le_bytes().to_vec()),
    };
    let _ = frame::write(says, channel, kind, &payload);
}

// D-042
const FULL_FRAME: usize = 16384;

const LAST_MODE: [&[u8; 8]; 2] = [b"\x1b[?9001l", b"\x1b[?9001h"];

fn ends_the_opening(payload: &[u8]) -> bool {
    payload.len() < FULL_FRAME || payload.windows(8).any(|part| LAST_MODE.iter().any(|mode| part == *mode))
}

enum Opening {
    Drawing,
    Whole,
    Told,
}

struct Screens<R> {
    heard: R,
    channel: u32,
    opening: Opening,
}

impl<R: Read> Iterator for Screens<R> {
    type Item = Drawn;

    fn next(&mut self) -> Option<Drawn> {
        if matches!(self.opening, Opening::Whole) {
            self.opening = Opening::Told;
            return Some(Drawn::OpeningWhole);
        }
        loop {
            let Frame { channel, kind, payload } = frame::read(&mut self.heard).ok()?;
            match kind {
                Some(Kind::Data) if channel == self.channel => {
                    if matches!(self.opening, Opening::Drawing) && ends_the_opening(&payload) {
                        self.opening = Opening::Whole;
                    }
                    return Some(Drawn::Bytes(payload));
                }
                Some(Kind::Close) if channel == self.channel => return None,
                _ => {}
            }
        }
    }
}

struct Changes {
    heard: BufReader<Heard>,
    hc: Hc,
    label: (String, String),
    begun: bool,
}

impl Changes {
    fn changed(&mut self) -> Option<bool> {
        let mut line = String::new();
        if self.heard.read_line(&mut line).ok()? == 0 {
            return None;
        }
        Some(serde_json::from_str::<Notice>(&line).is_ok_and(|notice| notice.changes_the_list()))
    }
}

// D-042
impl Iterator for Changes {
    type Item = Vec<Held>;

    fn next(&mut self) -> Option<Vec<Held>> {
        while std::mem::replace(&mut self.begun, true) {
            let mut changed = self.changed()?;
            while self.heard.buffer().contains(&b'\n') {
                changed |= self.changed()?;
            }
            if changed {
                break;
            }
        }
        self.hc.listed((&self.label.0, &self.label.1)).ok()
    }
}

fn unless_gone(asked: Result<Value, Fault>) -> Result<(), Fault> {
    match asked {
        Err(Fault::NoSuch(_)) => Ok(()),
        asked => asked.map(drop),
    }
}

impl Sessions for Hc {
    fn labelled(&self, label: Label<'_>) -> Result<Vec<Held>, String> {
        self.listed(label).map_err(|fault| self.named(fault))
    }

    fn start(&self, start: &Start) -> Result<String, String> {
        #[derive(Deserialize)]
        struct Ran {
            address: String,
        }
        let Start { program, folder, environment, labels, size } = start;
        let asked = json!({
            "argv": [program], "cwd": folder, "env": environment, "labels": labels, "no_parent": true,
            "size": {"cols": size.cols, "rows": size.rows},
        });
        let ran = self.ask("terminal.run", &asked);
        ran.map(|Ran { address }| address).map_err(|fault| self.not_started(program, fault))
    }

    fn follow(&self, label: Label<'_>) -> Result<Line<Vec<Held>, Said>, String> {
        let begin = || {
            let (mut says, heard) = self.found()?.converse().map_err(Fault::Away)?;
            let mut heard = BufReader::new(heard);
            let subscribe = request(ASKED, "events.subscribe", &json!({"labels": labels(label)}));
            writeln!(says, "{}\n{subscribe}", hello(false)).map_err(|_| ended())?;
            answer(&mut heard)?.read::<Value>()?;
            answer(&mut heard)?.read::<Value>()?;
            Ok((says, heard))
        };
        let (says, heard) = begin().map_err(|fault| self.off(fault))?;
        let label = (label.0.to_owned(), label.1.to_owned());
        let changes = Changes { heard, hc: self.clone(), label, begun: false };
        let takes = move |_| {
            let _open = &says;
        };
        Ok(Line { gives: Box::new(changes), takes: Box::new(takes) })
    }

    fn open(&self, address: &str, size: Size) -> Result<Line<Drawn, Said>, String> {
        self.attached(address, size).map_err(|fault| self.not_shown(fault))
    }

    fn end(&self, address: &str) -> Result<(), String> {
        unless_gone(self.ask("terminal.kill", &json!({"terminal": address}))).map_err(|fault| self.named(fault))
    }

    fn remove(&self, address: &str) -> Result<(), String> {
        unless_gone(self.ask("terminal.rm", &json!({"terminal": address}))).map_err(|fault| self.named(fault))
    }

    // D-042
    fn is_ready(&self, address: &str) -> Result<bool, String> {
        let asked = json!({"terminal": address, "timeout": READY_WITHIN.as_secs()});
        let waited = self
            .found()
            .and_then(|hc| self.ask_by::<Waited>(hc.timeout(READY_WITHIN + ANSWERS_WITHIN), "terminal.wait", &asked));
        waited.and_then(Waited::takes_a_line).map_err(|fault| self.not_told(fault))
    }

    // D-071
    fn tell(&self, address: &str, text: &str) -> Result<(), String> {
        let asked = json!({"terminal": address, "text": text});
        let sent = self.found().and_then(|hc| self.ask_by::<Value>(hc, "terminal.send", &asked));
        sent.map(drop).map_err(|fault| self.not_told(fault))
    }

    fn label(&self, address: &str, label: Label<'_>) -> Result<(), String> {
        let asked = json!({"terminal": address, "labels": labels(label)});
        self.ask::<Value>("terminal.label", &asked).map(drop).map_err(|fault| self.named(fault))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hc(program: &str) -> Hc {
        let set = Some(std::ffi::OsStr::new(program));
        Hc::new(Tool::find("hc", "PINAX_HC", set, None), None, PathBuf::from("/"))
    }

    fn shown(record: Value) -> (String, Doing) {
        let Held { program, title, doing, .. } = hc("hc").session(serde_json::from_value(record).expect("a record"));
        (format!("{program}: {title}"), doing)
    }

    #[test]
    fn a_session_has_its_program_and_the_title_it_set_and_does_what_it_last_said() {
        let record = |title: &str, state: &str, status: Value| json!({"address": "t1", "argv": ["/bin/claude", "x"], "title": title, "state": state, "status": status});
        let said = |word: &str| json!({ "state": word });
        assert_eq!(shown(record("", "live", Value::Null)), ("claude: ".to_owned(), Doing::Running));
        assert_eq!(shown(record(" A plan ", "live", said("working"))), ("claude: A plan".to_owned(), Doing::Working));
        for waits in ["idle", "done", "blocked", "error"] {
            assert_eq!(shown(record("", "live", said(waits))).1, Doing::Waiting, "{waits}");
        }
        assert_eq!(shown(record("", "finished", Value::Null)).1, Doing::Ended { well: false });
    }

    #[test]
    fn the_opening_is_told_whole_once_after_a_short_frame_or_a_full_one_that_holds_its_last_mode() {
        let full = vec![b'a'; FULL_FRAME];
        let last = [&full[8..], LAST_MODE[0]].concat();
        let with_output = [&full[10..], LAST_MODE[1], b"ok"].concat();
        for end in [b"b".to_vec(), last, with_output] {
            let mut wire = Vec::new();
            for part in [&full, &end, &b"c".to_vec()] {
                frame::write(&mut wire, 7, Kind::Data, part).expect("written");
            }
            let screens = Screens { heard: wire.as_slice(), channel: 7, opening: Opening::Drawing };
            let given =
                [Drawn::Bytes(full.clone()), Drawn::Bytes(end), Drawn::OpeningWhole, Drawn::Bytes(b"c".to_vec())];
            assert_eq!(screens.collect::<Vec<_>>(), given);
        }
    }

    #[test]
    fn the_line_for_a_terminal_names_the_hc_that_was_found_quoted_for_a_shell() {
        let attach = |program: &str| {
            let record = json!({"address": "t7", "state": "live", "status": null});
            hc(program).session(serde_json::from_value(record).expect("a record")).attach
        };
        assert_eq!(attach("hc"), "hc attach t7");
        assert_eq!(attach("/my tools/hc"), "'/my tools/hc' attach t7");
    }

    #[test]
    fn a_terminal_of_another_machine_is_no_session_of_this_store() {
        let held = json!([{"address": "far/t3", "state": "live"}, {"address": "t3", "state": "live"}]);
        let sessions = hc("hc").sessions(serde_json::from_value(held).expect("records"));
        assert_eq!(sessions.iter().map(|session| session.address.as_str()).collect::<Vec<_>>(), ["t3"]);
    }

    #[test]
    fn a_session_says_when_it_was_started_and_its_labels() {
        let held = json!([
            {"address": "t2", "state": "live", "created_ms": 9, "labels": {"a": "b"}},
            {"address": "t7", "state": "live", "created_ms": 3},
        ]);
        let sessions = hc("hc").sessions(serde_json::from_value(held).expect("records"));
        let told: Vec<_> =
            sessions.iter().map(|held| (held.address.as_str(), held.started, held.labels.len())).collect();
        assert_eq!(told, [("t2", 9, 1), ("t7", 3, 0)]);
    }

    #[test]
    fn a_fault_of_hc_is_worded_once_for_the_note_for_a_start_and_for_a_screen() {
        let away = || Fault::Away("it ended".to_owned());
        let so = "does not answer (it ended). Try `hc ls` in a terminal.";
        assert_eq!(hc("hc").off(away()), format!("They run in a program called `hc`, which {so}"));
        assert_eq!(hc("hc").not_started("claude", away()), format!("`hc` {so}"));
        assert_eq!(hc("hc").not_shown(away()), format!("This session cannot be shown: `hc` {so}"));
        assert_eq!(
            hc("/my/hc").so(Fault::Missing),
            "is not at `/my/hc`. Set `PINAX_HC` to a `hc` that runs, or unset it for the `hc` on `PATH`."
        );
        for fault in [Fault::Refused, Fault::NotStarted] {
            assert_eq!(hc("hc").so(fault("no such label".to_owned())), "refused (no such label).");
        }
        assert_eq!(
            hc("hc").not_started("claude", Fault::NotStarted("no such file".to_owned())),
            "`claude` cannot be run. Put it on `PATH`, or name another program as `web.agent` in `local.toml`."
        );
    }

    #[test]
    fn what_was_said_goes_in_the_frame_of_its_kind() {
        let framed = |said| {
            let mut wire = Vec::new();
            tell(&mut wire, 5, said);
            wire
        };
        assert_eq!(framed(Said::Took(70_000)), [5, 0, 0, 0, 1, 4, 0, 0, 0, 112, 17, 1, 0]);
        assert_eq!(framed(Said::Typed(b"\x1b".to_vec())), [5, 0, 0, 0, 0, 1, 0, 0, 0, 27]);
        assert_eq!(framed(Said::Size(Size { cols: 80, rows: 24 })), [5, 0, 0, 0, 3, 4, 0, 0, 0, 80, 0, 24, 0]);
    }

    #[test]
    fn only_a_notice_that_can_change_the_list_does() {
        let changes = |line: &str| serde_json::from_str::<Notice>(line).expect("a notice").changes_the_list();
        for kind in ["created", "removed", "finished", "status", "title", "labels"] {
            assert!(changes(&format!(r#"{{"method":"event","params":{{"seq":1,"type":"{kind}"}}}}"#)), "{kind}");
        }
        assert!(changes(r#"{"method":"missed","params":{"seq":1,"terminals":[]}}"#));
        assert!(!changes(r#"{"method":"heartbeat","params":{"seq":1}}"#));
        assert!(!changes(r#"{"method":"event","params":{"seq":1,"type":"foreground"}}"#));
    }

    #[test]
    fn what_hc_refuses_is_said_with_its_reason() {
        let reply = |text: &str| serde_json::from_str::<Reply>(text).expect("a reply").read::<Value>();
        let refused =
            reply(r#"{"id":1,"error":{"code":-32000,"message":"no terminal t9","data":{"kind":"not_found"}}}"#);
        assert_eq!(hc("hc").so(refused.expect_err("a fault")), "refused (no terminal t9).");
        let missing = reply(r#"{"id":1,"error":{"code":-32000,"message":"no x","data":{"kind":"missing"}}}"#);
        assert_eq!(hc("hc").so(missing.expect_err("a fault")), "refused (no x).");
        assert_eq!(reply(r#"{"id":1,"result":{"a":1}}"#).expect("a result"), json!({"a": 1}));
        let missing = hc("/nonexistent/hc").labelled(("a", "b")).expect_err("none");
        assert!(missing.starts_with("`hc` is not at `/nonexistent/hc`. "), "{missing}");
    }

    #[test]
    fn a_session_told_while_it_asks_something_says_so_and_one_gone_already_needs_no_ending() {
        let fault = |kind: &str| {
            let error = json!({"id": 1, "error": {"code": -32000, "message": "t5: no", "data": {"kind": kind}}});
            serde_json::from_value::<Reply>(error).expect("a reply").read::<Value>()
        };
        let told = |kind: &str| hc("hc").not_told(fault(kind).expect_err("a fault"));
        assert_eq!(told("blocked"), "it is waiting for your answer. Answer it first.");
        assert_eq!(told("finished"), "`hc` refused (the session has ended).");
        assert_eq!(told("other"), "`hc` refused (t5: no).");
        assert!(unless_gone(fault("not_found")).is_ok() && unless_gone(fault("live")).is_err());
    }

    #[test]
    fn one_waited_for_takes_a_line_once_it_said_what_it_does_and_not_when_it_ended_or_never_said() {
        let waited = |ended: bool, reason: &str| {
            let waited: Waited = serde_json::from_value(json!({"ended": ended, "reason": reason})).expect("an answer");
            waited.takes_a_line().map_err(|fault| hc("hc").not_told(fault))
        };
        assert_eq!((waited(true, "status"), waited(false, "timeout")), (Ok(true), Ok(false)));
        assert_eq!(waited(true, "exit"), Err("`hc` refused (the session has ended).".to_owned()));
    }

    #[test]
    fn only_a_program_that_ended_with_0_ended_well() {
        let well = |state: &str, exit: Value| {
            let record = json!({"address": "t1", "state": state, "exit_code": exit, "status": null});
            hc("hc").session(serde_json::from_value(record).expect("a record")).doing == (Doing::Ended { well: true })
        };
        assert!(well("finished", json!(0)));
        assert!(
            ![well("finished", json!(3)), well("finished", Value::Null), well("live", Value::Null)].contains(&true)
        );
    }
}
