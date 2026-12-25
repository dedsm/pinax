use serde_json::Value;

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
        let (_, key) = self.address().split_once('#').set_up("the key in the address");
        let (client, origin) = (s.client(), self.origin().to_owned());
        let mut asking = Asking { client, origin, let_in: bearing(key), heard: 0 };
        let token = asking.post("/api/token", &Value::Null);
        asking.let_in = bearing(token["token"].as_str().set_up("a token"));
        asking.heard = asking.get("/api/changes")["at"].as_u64().set_up("a count of changes");
        asking
    }
}

impl Asking {
    #[track_caller]
    pub fn answer(&mut self, method: &str, at: &str, body: &str) -> Heard {
        let url = format!("{}{at}", self.origin);
        self.client.request_with(method, &url, &self.let_in, body).set_up(at)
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
    pub fn sees(&mut self, path: &str) {
        let shown = self.page(path);
        let version = &shown["page"]["version"];
        assert!(version.is_string(), "{path} was shown with no version: {shown}");
        self.post("/api/seen", &serde_json::json!({"pages": [{"path": path, "version": version}], "all": false}));
    }

    #[track_caller]
    pub fn news(&mut self) -> Vec<Vec<String>> {
        let list = self.get("/api/list?of=changed");
        let rows = list["changed"]["unseen"]["rows"].as_array().cloned();
        let rows = rows.unwrap_or_else(|| panic!("no list of what changed: {list}"));
        let text = |at: &Value| at.as_str().map(str::to_owned);
        let row = |row: &Value| {
            let words = row["words"].as_array().into_iter().flatten().filter_map(text);
            text(&row["title"]).into_iter().chain(words).chain(text(&row["more"])).collect()
        };
        rows.iter().map(row).collect()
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
