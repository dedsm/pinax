use percent_encoding::percent_decode_str;

use crate::answer::{Answer, App, File, Request, Status};
use crate::changes::{News, Reading};
use crate::door::Door;
use crate::screen::{Followed, Screen, Token};

const APP: &str = "index.html";

pub struct Site<'a> {
    pub door: Door,
    pub file: &'a dyn Fn(&str) -> Option<File>,
    pub day: &'a dyn Fn() -> Screen,
    pub page: &'a dyn Fn(&str) -> Option<Screen>,
    pub read: &'a dyn Fn() -> Reading,
    pub news: Option<News>,
}

enum Asked<'r> {
    Token,
    Day,
    Page(Option<String>),
    Changes(Option<u64>),
    File(&'r str),
}

impl Asked<'_> {
    fn of(request: &Request) -> Asked<'_> {
        match request.path.as_str() {
            "/api/token" => Asked::Token,
            "/api/day" => Asked::Day,
            "/api/page" => Asked::Page(request.query.as_deref().and_then(named)),
            "/api/changes" => Asked::Changes(request.query.as_deref().and_then(heard)),
            "/" => Asked::File(APP),
            path if path.ends_with(".md") => Asked::File(APP),
            path => Asked::File(path.trim_start_matches('/')),
        }
    }

    fn is_asked_by(&self, method: &str) -> bool {
        match self {
            Asked::Token => method == "POST",
            Asked::Day | Asked::Page(_) => ["GET", "POST"].contains(&method),
            Asked::Changes(_) | Asked::File(_) => method == "GET",
        }
    }
}

fn named(query: &str) -> Option<String> {
    let path = percent_decode_str(query.strip_prefix("path=")?).decode_utf8().ok()?;
    Some(path.into_owned())
}

fn heard(query: &str) -> Option<u64> {
    query.strip_prefix("since=")?.parse().ok()
}

fn shown(request: &Request, read: impl FnOnce() -> Option<Screen>) -> Answer {
    let was: Option<Screen> = match request.method.as_str() {
        "POST" => match serde_json::from_slice(&request.body) {
            Ok(was) => Some(was),
            Err(_) => return Answer::no(Status::Unreadable),
        },
        _ => None,
    };
    match (was, read()) {
        (_, None) => Answer::no(Status::NotFound),
        (None, Some(now)) => Answer::json(&now),
        (Some(was), Some(now)) => Answer::json(&Followed::of(&was, now)),
    }
}

impl App for Site<'_> {
    fn takes_a_body(&self, head: &Request) -> bool {
        head.method == "POST"
            && matches!(Asked::of(head), Asked::Day | Asked::Page(_))
            && self.door.is_ours(head)
            && self.door.admits(head)
    }

    fn answer(&mut self, request: &Request) -> Option<Answer> {
        if let Asked::Changes(heard) = Asked::of(request)
            && let Some(news) = &self.news
            && self.door.is_ours(request)
            && request.method == "GET"
            && self.door.admits(request)
        {
            return news.since(heard).map(|changes| Answer::json(&changes));
        }
        Some(self.at_once(request))
    }

    fn changed(&mut self) {
        if let Some(news) = &mut self.news {
            news.hears((self.read)());
        }
    }
}

impl Site<'_> {
    fn at_once(&mut self, request: &Request) -> Answer {
        if !self.door.is_ours(request) {
            return Answer::no(Status::Refused);
        }
        let asked = Asked::of(request);
        if !asked.is_asked_by(&request.method) {
            return Answer::no(Status::WrongMethod);
        }
        match asked {
            Asked::Token => match self.door.exchange(request) {
                Some(token) => Answer::json(&Token { token }),
                None => Answer::no(Status::Refused),
            },
            Asked::Day if self.door.admits(request) => shown(request, || Some((self.day)())),
            Asked::Page(path) if self.door.admits(request) => {
                shown(request, || path.and_then(|path| (self.page)(&path)))
            }
            Asked::Changes(_) if self.door.admits(request) => Answer::no(Status::NotFound),
            Asked::Day | Asked::Page(_) | Asked::Changes(_) => Answer::no(Status::Refused),
            Asked::File(path) => (self.file)(path).map_or(Answer::no(Status::NotFound), Answer::file),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use pinax_kernel::refusal::{Refusal, RefusalCode};
    use pinax_kernel::relpath::RelPath;

    use super::*;
    use crate::ports::CountedSecrets;

    const HERE: &str = "127.0.0.1:4000";

    fn request(method: &str, path: &str, secret: Option<&str>) -> Request {
        Request {
            method: method.to_owned(),
            path: path.to_owned(),
            query: None,
            host: Some(HERE.to_owned()),
            origin: None,
            authorization: secret.map(|secret| format!("Bearer {secret}")),
            body: Vec::new(),
        }
    }

    struct Asking<'a>(Site<'a>);

    impl Asking<'_> {
        fn answer(&mut self, request: &Request) -> Answer {
            self.0.answer(request).expect("an answer at once")
        }
    }

    fn index(path: &str) -> Option<File> {
        (path == "index.html").then(|| File { kind: "text/html".to_owned(), bytes: b"<html>" })
    }

    fn with_site(check: impl FnOnce(&mut Asking<'_>, &str, &Cell<usize>)) {
        let read = Cell::new(0);
        let day = || {
            read.set(read.get() + 1);
            Screen::locked(&Refusal::new(RefusalCode::StoreLocked, "store is locked"))
        };
        let door = Door::at(4000, &CountedSecrets::default()).expect("a door");
        let address = door.address();
        let key = address.strip_prefix("http://127.0.0.1:4000/#").expect("the served address");
        let page = |path: &str| {
            read.set(read.get() + 1);
            (path == "raw/a & b.md").then(|| Screen::Absent(path.to_owned()))
        };
        let store = || {
            let mut store = Reading::default();
            store.page(RelPath::new("projects/a.md").expect("a path"), &[read.get() as u8]);
            store
        };
        let news = Some(News::from(Reading::default()));
        check(&mut Asking(Site { door, file: &index, day: &day, page: &page, read: &store, news }), key, &read);
    }

    fn token(answer: &Answer) -> String {
        let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
        said["token"].as_str().expect("a token").to_owned()
    }

    #[test]
    fn the_key_works_once_and_its_token_opens_the_day() {
        with_site(|site, key, read| {
            let first = site.answer(&request("POST", "/api/token", Some(key)));
            let token = token(&first);
            assert_ne!(token, key);
            assert_eq!(site.answer(&request("POST", "/api/token", Some(key))).status, Status::Refused);
            assert_eq!(site.answer(&request("GET", "/api/day", Some(&token))).status, Status::Ok);
            assert_eq!(read.get(), 1);
        });
    }

    #[test]
    fn a_wrong_key_spends_nothing_and_neither_secret_stands_for_the_other() {
        with_site(|site, key, read| {
            for wrong in [None, Some(""), Some("x"), Some(&key[1..])] {
                assert_eq!(site.answer(&request("POST", "/api/token", wrong)).status, Status::Refused, "{wrong:?}");
                assert_eq!(site.answer(&request("GET", "/api/day", wrong)).status, Status::Refused, "{wrong:?}");
            }
            assert_eq!(site.answer(&request("GET", "/api/day", Some(key))).status, Status::Refused);
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            assert_eq!(site.answer(&request("POST", "/api/token", Some(&token))).status, Status::Refused);
            assert_eq!(read.get(), 0);
        });
    }

    #[test]
    fn another_host_or_origin_is_refused_everything_and_spends_no_key() {
        with_site(|site, key, read| {
            let elsewhere = |host: Option<&str>, origin: Option<&str>, method: &str, path: &str| Request {
                host: host.map(str::to_owned),
                origin: origin.map(str::to_owned),
                ..request(method, path, Some(key))
            };
            for (method, path) in [("GET", "/"), ("POST", "/api/token"), ("GET", "/api/day")] {
                for host in [None, Some(""), Some("127.0.0.1"), Some("localhost:4000"), Some("127.0.0.1:4000, x")] {
                    let answer = site.answer(&elsewhere(host, None, method, path));
                    assert_eq!(answer.status, Status::Refused, "{host:?} {path}");
                }
                for origin in ["null", "", "https://127.0.0.1:4000", "http://127.0.0.1:4001"] {
                    let answer = site.answer(&elsewhere(Some(HERE), Some(origin), method, path));
                    assert_eq!(answer.status, Status::Refused, "{origin} {path}");
                }
            }
            let own = elsewhere(Some(HERE), Some("http://127.0.0.1:4000"), "POST", "/api/token");
            assert_eq!(site.answer(&own).status, Status::Ok);
            assert_eq!(read.get(), 0);
        });
    }

    #[test]
    fn at_the_port_a_browser_leaves_out_the_host_is_the_one_it_sends() {
        let door = Door::at(80, &CountedSecrets::default()).expect("a door");
        assert!(door.address().starts_with("http://127.0.0.1:80/#"));
        let mut site = Asking(Site {
            door,
            file: &index,
            day: &|| Screen::Absent(String::new()),
            page: &|_| None,
            read: &Reading::default,
            news: None,
        });
        for (host, origin, status) in [
            ("127.0.0.1", Some("http://127.0.0.1"), Status::Ok),
            ("127.0.0.1", None, Status::Ok),
            ("127.0.0.1", Some("http://127.0.0.1:81"), Status::Refused),
            ("localhost", None, Status::Refused),
        ] {
            let asked =
                Request { host: Some(host.to_owned()), origin: origin.map(str::to_owned), ..request("GET", "/", None) };
            assert_eq!(site.answer(&asked).status, status, "{host} {origin:?}");
        }
    }

    #[test]
    fn changes_are_held_until_there_are_some_and_told_to_the_token_alone() {
        with_site(|asking, key, _| {
            let since = |heard: Option<&str>, secret: Option<&str>| Request {
                query: heard.map(str::to_owned),
                ..request("GET", "/api/changes", secret)
            };
            let token = token(&asking.answer(&request("POST", "/api/token", Some(key))));
            let first = asking.answer(&since(None, Some(&token)));
            assert_eq!(first.body.as_ref(), Answer::json(&serde_json::json!({"at": 0, "pages": []})).body.as_ref());
            assert_eq!(asking.0.answer(&since(Some("since=0"), Some(&token))), None);
            for wrong in [None, Some(key)] {
                assert_eq!(asking.answer(&since(Some("since=0"), wrong)).status, Status::Refused);
            }
            let elsewhere = Request { origin: Some("null".to_owned()), ..since(Some("since=0"), Some(&token)) };
            assert_eq!(asking.answer(&elsewhere).status, Status::Refused);
            let posted = Request { method: "POST".to_owned(), ..since(Some("since=0"), Some(&token)) };
            assert_eq!(asking.answer(&posted).status, Status::WrongMethod);
            asking.0.changed();
            let told = asking.answer(&since(Some("since=0"), Some(&token)));
            let said: serde_json::Value = serde_json::from_slice(&told.body).expect("JSON");
            assert_eq!(said, serde_json::json!({"at": 1, "pages": [{"path": "projects/a.md", "gone": false}]}));
            assert_eq!(asking.0.answer(&since(Some("since=1"), Some(&token))), None);
            asking.0.news = None;
            asking.0.changed();
            assert_eq!(asking.answer(&since(None, Some(&token))).status, Status::NotFound, "a store not watched");
        });
    }

    #[test]
    fn a_screen_given_as_it_was_shown_is_answered_with_what_changed_and_one_not_understood_is_refused() {
        with_site(|asking, key, read| {
            let token = token(&asking.answer(&request("POST", "/api/token", Some(key))));
            let given = |body: &str| Request { body: body.into(), ..request("POST", "/api/day", Some(&token)) };
            let answer = asking.answer(&given("{\"absent\": \"none\"}"));
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!(said, serde_json::json!({"now": {"locked": "store is locked"}, "marked": null}));
            assert_eq!(asking.answer(&given("{}")).status, Status::Unreadable);
            assert!(asking.0.takes_a_body(&given("")));
            for refused in [
                request("POST", "/api/day", Some(key)),
                request("POST", "/api/token", Some(&token)),
                request("GET", "/api/day", Some(&token)),
                Request { origin: Some("null".to_owned()), ..given("") },
            ] {
                assert!(!asking.0.takes_a_body(&refused), "{refused:?}");
            }
            assert_eq!(read.get(), 1);
        });
    }

    #[test]
    fn a_page_is_answered_by_its_path_and_only_with_the_token() {
        with_site(|site, key, read| {
            let asking = |query: Option<&str>, secret: Option<&str>| Request {
                query: query.map(str::to_owned),
                ..request("GET", "/api/page", secret)
            };
            let there = Some("path=raw/a%20%26%20b.md");
            for wrong in [None, Some(""), Some(key)] {
                assert_eq!(site.answer(&asking(there, wrong)).status, Status::Refused);
            }
            assert_eq!(read.get(), 0);
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            let answer = site.answer(&asking(there, Some(&token)));
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!((answer.status, &said["absent"]), (Status::Ok, &serde_json::json!("raw/a & b.md")));
            for none in [None, Some(""), Some("path="), Some("raw/a & b.md"), Some("path=%ff.md"), Some("path=x.md")] {
                assert_eq!(site.answer(&asking(none, Some(&token))), Answer::no(Status::NotFound), "{none:?}");
            }
            for address in ["/raw/a%20b.md", "/x.md", "/..%2Fx.md"] {
                let shell = site.answer(&request("GET", address, None));
                assert_eq!((shell.status, shell.body.as_ref()), (Status::Ok, &b"<html>"[..]), "{address}");
            }
        });
    }

    #[test]
    fn the_app_s_files_need_no_token_and_what_is_not_there_is_not_found() {
        with_site(|site, _, _| {
            let page = site.answer(&request("GET", "/", None));
            assert_eq!(
                (page.status, page.kind.as_ref(), page.body.as_ref()),
                (Status::Ok, "text/html", &b"<html>"[..])
            );
            assert_eq!(site.answer(&request("GET", "/x.js", None)).status, Status::NotFound);
            assert_eq!(site.answer(&request("POST", "/", None)).status, Status::WrongMethod);
            assert_eq!(site.answer(&request("GET", "/api/token", None)).status, Status::WrongMethod);
        });
    }
}
