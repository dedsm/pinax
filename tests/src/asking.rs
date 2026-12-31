use std::time::Duration;

use serde_json::{Value, json};

use crate::changing::state;
use crate::{Client, Heard, Sandbox, Serving, SetUp};

pub struct Asking {
    client: Client,
    origin: String,
    let_in: Vec<(String, String)>,
    heard: u64,
}

fn bearing(secret: &str) -> Vec<(String, String)> {
    vec![("authorization".to_owned(), format!("Bearer {secret}"))]
}

impl Serving<'_> {
    #[track_caller]
    pub fn asked_by(&self, s: &Sandbox) -> Asking {
        self.asked_at(s, self.address())
    }

    #[track_caller]
    pub fn asked_at(&self, s: &Sandbox, address: &str) -> Asking {
        Asking::at(s, address)
    }

    #[track_caller]
    pub fn opens_with(&self, s: &Sandbox, address: &str) -> bool {
        let (_, key) = address.split_once('#').set_up("the key in the address");
        let (client, origin) = (s.client(), self.origin().to_owned());
        let mut asking = Asking { client, origin, let_in: bearing(key), heard: 0 };
        asking.answer("POST", "/api/token", "").status != 403
    }

    #[track_caller]
    pub fn asked_beside(&self, s: &Sandbox, window: &mut Client) -> Asking {
        let token = window.waits_for("sessionStorage.getItem('pinax.token')", "the token", Value::is_string);
        let mut asking = Asking { client: s.client(), origin: self.origin().to_owned(), let_in: Vec::new(), heard: 0 };
        asking.is_let_in(token.as_str().set_up("the token of a window let in"));
        asking
    }
}

impl Asking {
    #[track_caller]
    pub fn at(s: &Sandbox, address: &str) -> Asking {
        let (place, key) = address.split_once('#').set_up("the key in the address");
        let origin = place.split('/').take(3).collect::<Vec<_>>().join("/");
        let mut asking = Asking { client: s.client(), origin, let_in: bearing(key), heard: 0 };
        let token = asking.post("/api/token", &Value::Null);
        asking.is_let_in(token["token"].as_str().set_up("a token"));
        asking
    }

    #[track_caller]
    pub fn beside(&self, s: &Sandbox) -> Asking {
        Asking { client: s.client(), origin: self.origin.clone(), let_in: self.let_in.clone(), heard: self.heard }
    }

    #[track_caller]
    pub fn is_let_in_still(&mut self) -> bool {
        self.answer("GET", "/api/side", "").status != 403
    }

    #[track_caller]
    fn is_let_in(&mut self, token: &str) {
        self.let_in = bearing(token);
        self.heard = self.get("/api/changes")["at"].as_u64().set_up("a count of changes");
    }

    #[track_caller]
    pub fn answer(&mut self, method: &str, at: &str, body: &str) -> Heard {
        let url = format!("{}{at}", self.origin);
        self.client.request_with(method, &url, &self.let_in, body).set_up(at)
    }

    #[track_caller]
    pub fn is_answered_within(&mut self, limit: Duration, method: &str, at: &str) -> Option<Value> {
        let url = format!("{}{at}", self.origin);
        let answer = self.client.request_within(limit, (method, &url), &self.let_in)?;
        (answer.status < 300).then(|| serde_json::from_str(&answer.body).unwrap_or_default())
    }

    #[track_caller]
    pub fn answer_sent_with(&mut self, (name, value): (&str, &str), at: &str, body: &str) -> Heard {
        let mut sent: Vec<_> = self.let_in.iter().filter(|(held, _)| held != name).cloned().collect();
        sent.push((name.to_owned(), value.to_owned()));
        let url = format!("{}{at}", self.origin);
        self.client.request_with("POST", &url, &sent, body).set_up(at)
    }

    #[track_caller]
    fn read(&mut self, method: &str, at: &str, body: &str) -> Value {
        let answer = self.answer(method, at, body);
        assert!(answer.status < 300, "{method} {at}: {} {}", answer.status, answer.body);
        serde_json::from_str(&answer.body).unwrap_or_default()
    }

    #[track_caller]
    pub fn get(&mut self, at: &str) -> Value {
        self.read("GET", at, "")
    }

    #[track_caller]
    pub fn post(&mut self, at: &str, body: &Value) -> Value {
        let body = if body.is_null() { String::new() } else { body.to_string() };
        self.read("POST", at, &body)
    }

    #[track_caller]
    pub fn page(&mut self, path: &str) -> Value {
        let drawn = self.get(&format!("/api/page?path={path}"));
        drawn.get("now").cloned().unwrap_or(drawn)
    }

    #[track_caller]
    pub fn sheet(&mut self, path: &str) -> Value {
        let answer = self.page(path);
        let sheet = &answer["page"]["laid"]["sheet"];
        assert!(sheet.is_object(), "{path} is laid as no sheet: {answer}");
        sheet.clone()
    }

    #[track_caller]
    pub fn sees(&mut self, path: &str) {
        let shown = self.page(path);
        let version = &shown["page"]["version"];
        assert!(version.is_string(), "{path} was shown with no version: {shown}");
        self.post("/api/seen", &json!({"pages": [{"path": path, "version": version}], "all": false}));
    }

    #[track_caller]
    pub fn makes(&mut self, at: &str, asked: &Value) -> String {
        let answer = self.post(at, asked);
        answer["made"]["undo"].as_str().unwrap_or_else(|| panic!("{asked} made nothing to undo: {answer}")).to_owned()
    }

    #[track_caller]
    pub fn is_not_undone(&mut self, s: &Sandbox, undo: &str, since: &str, says: &str) {
        let before = state(s);
        let answer = self.post("/api/undo", &json!({ "undo": undo }));
        let said = answer["stopped"]["said"].as_str().unwrap_or_else(|| panic!("{since}: it was undone: {answer}"));
        assert!(said.contains(says), "{since}: expected {says:?} in {said:?}");
        assert_eq!(state(s), before, "{since}: {said}");
    }

    #[track_caller]
    fn unseen(&mut self, ends: &[&str]) -> Vec<Vec<String>> {
        let list = self.get("/api/list?of=changed");
        let rows = list["changed"]["unseen"]["rows"].as_array().cloned();
        let rows = rows.unwrap_or_else(|| panic!("no list of what changed: {list}"));
        let text = |at: &Value| at.as_str().map(str::to_owned);
        let row = |row: &Value| {
            let words = row["words"].as_array().into_iter().flatten().filter_map(text);
            text(&row["title"]).into_iter().chain(words).chain(ends.iter().filter_map(|end| text(&row[*end]))).collect()
        };
        rows.iter().map(row).collect()
    }

    #[track_caller]
    pub fn news(&mut self) -> Vec<Vec<String>> {
        self.unseen(&["more"])
    }

    #[track_caller]
    pub fn news_and_when(&mut self) -> Vec<Vec<String>> {
        self.unseen(&["more", "when"])
    }

    #[track_caller]
    pub fn is_told(&mut self) {
        let heard = self.heard;
        while self.heard == heard {
            self.heard = self.get(&format!("/api/changes?since={heard}"))["at"].as_u64().unwrap_or(heard);
        }
    }

    #[track_caller]
    pub fn is_told_of(&mut self, path: &str) {
        for _ in 0..100 {
            let told = self.get(&format!("/api/changes?since={}", self.heard));
            self.heard = told["at"].as_u64().unwrap_or(self.heard);
            if told["pages"].as_array().into_iter().flatten().any(|page| page["path"] == path) {
                return;
            }
        }
        panic!("the app never told that {path} changed");
    }
}

pub fn words(of: &Value) -> Vec<String> {
    match of {
        Value::Array(held) => held.iter().flat_map(words).collect(),
        Value::Object(piece) => {
            let why = piece.get("why").and_then(Value::as_str).map(|why| format!("({why})"));
            let own = piece.get("text").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty());
            let day = piece.get("at").and_then(|at| at["said"].as_str());
            own.into_iter()
                .map(str::to_owned)
                .chain(why)
                .chain(piece.get("holds").map(words).unwrap_or_default())
                .chain(day.map(str::to_owned))
                .collect()
        }
        _ => Vec::new(),
    }
}
