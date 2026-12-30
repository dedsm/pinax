use pinax_spec::closed::{
    BY_ITSELF, LOCKED, NOW, PAGE, SECRET, UNLOCK, changes, decrypts, installs, keeps_to_its_origin, locked_with_a_page,
    page, store, unlocked_with_a_page,
};
use pinax_spec::{Asking, Heard, Sandbox};
use serde_json::json;

#[test]
fn ac120a_it_prints_the_address_and_serves_until_interrupted() {
    let s = store();
    let web = s.serve(&[]);
    let origin = web.origin().to_owned();
    assert_eq!(origin, format!("http://127.0.0.1:{}", web.port()));
    assert!(web.address().len() > origin.len() + 20, "expected a key after the #: {}", web.address());
    let mut client = s.client();
    assert_eq!(client.request("GET", &origin, &[]).expect("an answer").status, 200);
    let address = web.address().to_owned();
    let run = web.interrupt().ok();
    assert_eq!(run.stdout, format!("{address}\n"));
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(client.request("GET", &origin, &[]).expect_err("nothing serves it"), "ECONNREFUSED");
}

#[test]
fn ac120a_the_port_is_the_one_given_else_a_free_one_and_a_taken_one_is_refused() {
    let s = store();
    let (first, second) = (s.serve(&[]), s.serve(&[]));
    assert_ne!(first.port(), second.port());
    let port = first.port().to_string();
    let run = s.pinax(&["web", "--port", &port]).code(1);
    let why = format!("pinax: port {port} is taken: give another with --port, or none for a free one");
    assert_eq!((run.said(), run.stdout.as_str()), (vec![why.as_str()], ""));
    first.interrupt().ok();
    let again = s.serve(&["--port", &port]);
    assert_eq!(again.port().to_string(), port);
    for wrong in ["0", "65536", "http"] {
        let run = s.pinax(&["web", "--port", wrong]).code(2);
        assert!(run.stderr.contains(&format!("invalid value '{wrong}' for '--port <N>'")), "{}", run.stderr);
    }
}

#[test]
fn ac120c_it_listens_on_the_loopback_address_alone() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = s.client();
    assert_eq!(client.request("GET", web.origin(), &[]).expect("an answer").status, 200);
    for other in ["127.0.0.2", "[::1]"] {
        let said = client.request("GET", &format!("http://{other}:{}/", web.port()), &[]);
        assert!(said.is_err(), "it answers at {other}: {said:?}");
    }
}

#[test]
fn ac120a_the_default_store_under_a_fixed_clock_is_refused_before_anything_is_served() {
    let s = Sandbox::new().at(NOW);
    let run = s.pinax(&["--store", s.default_store().to_str().expect("UTF-8"), "web"]).code(1);
    assert_eq!(run.stdout, "");
    assert!(run.said().concat().contains("refusing `web` on the default store"), "{}", run.stderr);
}

struct Closed {
    name: &'static str,
    store: fn() -> Sandbox,
    at: &'static str,
    title: &'static str,
    says: &'static str,
    opens: &'static str,
    typed: &'static [&'static str],
}

fn without_its_hook(s: &Sandbox) {
    std::fs::remove_file(s.store().join(".git/hooks/pre-commit")).expect("a hook removed");
}

fn pointed_nowhere() -> Sandbox {
    let s = unlocked_with_a_page();
    s.git(&["config", "--local", "filter.git-crypt.required", "false"]).ok();
    s
}

const CLOSED: [Closed; 5] = [
    Closed {
        name: "locked, without its hook",
        store: || {
            let (s, _) = locked_with_a_page();
            without_its_hook(&s);
            s
        },
        at: "/api/day",
        title: LOCKED,
        says: "Run pinax hooks --install, then pinax encrypt --unlock in a terminal.",
        opens: BY_ITSELF,
        typed: &["pinax hooks --install", "pinax encrypt --unlock"],
    },
    Closed {
        name: "unlocked, its filter not required",
        store: pointed_nowhere,
        at: "/api/day",
        title: LOCKED,
        says: "Run pinax encrypt --repoint in a terminal.",
        opens: BY_ITSELF,
        typed: &["pinax encrypt --repoint"],
    },
    Closed {
        name: "unlocked, its filter not required and without its hook",
        store: || {
            let s = pointed_nowhere();
            without_its_hook(&s);
            s
        },
        at: "/api/day",
        title: LOCKED,
        says: "Run pinax hooks --install, then pinax encrypt --repoint in a terminal.",
        opens: BY_ITSELF,
        typed: &["pinax hooks --install", "pinax encrypt --repoint"],
    },
    Closed {
        name: "unlocked, but for one page",
        store: || {
            let s = unlocked_with_a_page();
            std::fs::write(s.store().join(PAGE), b"\0GITCRYPT\0still so").expect("a page still locked");
            s
        },
        at: "/api/page?path=projects/archive-move.md",
        title: "This page is still locked",
        says: UNLOCK,
        opens: BY_ITSELF,
        typed: &["pinax encrypt --unlock"],
    },
    Closed {
        name: "where git does not run",
        store: || locked_with_a_page().0.with_env("PINAX_GIT", "/nonexistent/git"),
        at: "/api/day",
        title: "Pinax cannot tell whether your store is locked",
        says: "Git does not run (/nonexistent/git",
        opens: "",
        typed: &[],
    },
];

#[test]
fn ac142c_what_keeps_a_store_or_a_page_locked_says_what_to_type() {
    for Closed { name, store, at, title, says, opens, typed } in CLOSED {
        let s = store();
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let answer = app.get(at);
        let screen = answer.get("now").unwrap_or(&answer);
        let shown = screen.as_object().expect("a screen").values().next().expect("why it is closed");
        let part = |key: &str| shown[key].as_str().unwrap_or_else(|| panic!("{name}: no {key} in {answer}")).to_owned();
        let said = format!("{} {}", part("says"), part("then"));
        let plain = said.replace('`', "");
        assert_eq!(part("title"), title, "{name}");
        assert!(plain.contains(format!("{says} {opens}").trim_end()), "{name}: {said}");
        let codes: Vec<&str> = said.split('`').skip(1).step_by(2).filter(|code| code.starts_with("pinax ")).collect();
        assert_eq!(codes, typed, "{name}: a command only when it must be typed");
        assert!(!answer.to_string().contains(SECRET), "{name}: {answer}");
        if opens.is_empty() {
            assert!(plain.contains("PINAX_GIT") && !plain.contains("opens by itself"), "{name}: {said}");
        }
    }
}

fn files_named_by(app: &Heard) -> Vec<String> {
    let named = app.body.split('"').filter(|text| text.starts_with("/assets/"));
    named.map(str::to_owned).collect()
}

#[test]
fn ac177a_the_app_s_icon_script_and_stylesheet_are_kept_for_good_and_no_other_answer_is() {
    let s = store();
    s.git_init();
    s.commit_on("2026-12-01", "the store");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let files = files_named_by(&app.answer("GET", "/", ""));
    let kinds: Vec<&str> = files.iter().filter_map(|file| file.rsplit('.').next()).collect();
    assert_eq!(kinds, ["svg", "js", "css"], "the app names its icon, its script and its stylesheet: {files:?}");
    for file in &files {
        let of_its_bytes = file.split_once('-').and_then(|(_, name)| name.split('.').next());
        assert_eq!(of_its_bytes.map(str::len), Some(8), "named by its bytes, so a new build's is another: {file}");
    }
    let client = &mut s.client();
    for file in &files {
        let had = client.request("GET", &format!("{}{file}", web.origin()), &[]).expect("an answer");
        assert_eq!((had.status, had.header("cache-control")), (200, Some("max-age=31536000, immutable")), "{file}");
        keeps_to_its_origin(&had);
    }

    let page = format!("/{PAGE}");
    let of_the_page = format!("/api/page?path={PAGE}");
    let since = json!({"was": app.get("/api/day"), "own": null}).to_string();
    let since_the_page = json!({"was": app.page(PAGE), "own": null}).to_string();
    let change = json!({"path": PAGE, "change": {"standing": {"was": "active", "to": "blocked"}}}).to_string();
    let (script, sheet) = (files[1].as_str(), files[2].as_str());
    let answered = [
        ("GET", "/", "", 200),
        ("GET", "/index.html", "", 200),
        ("GET", page.as_str(), "", 200),
        ("GET", "/lists/changed", "", 200),
        ("GET", "/api/day", "", 200),
        ("POST", "/api/day", since.as_str(), 200),
        ("GET", of_the_page.as_str(), "", 200),
        ("POST", of_the_page.as_str(), since_the_page.as_str(), 200),
        ("GET", "/api/side", "", 200),
        ("GET", "/api/list?of=changed", "", 200),
        ("GET", "/api/list?of=inbox", "", 200),
        ("GET", "/api/changes", "", 200),
        ("POST", "/api/find", r#"{"words":"archive","among":"all"}"#, 200),
        ("POST", "/api/titles", r#"{"pages":["projects/archive-move.md"]}"#, 200),
        ("POST", "/api/seen", r#"{"pages":[],"all":false}"#, 200),
        ("POST", "/api/capture", r#"{"text":"Ask the harbour","about":"projects/archive-move.md"}"#, 200),
        ("POST", "/api/change", change.as_str(), 200),
        ("POST", "/api/undo", r#"{"undo":"none"}"#, 200),
        ("GET", "/api/unlocked", "", 204),
        ("POST", "/api/find", "not JSON", 400),
        ("POST", "/api/token", "", 403),
        ("GET", "/assets/none.js", "", 404),
        ("GET", "/assets/", "", 404),
        ("GET", "/nothing-here", "", 404),
        ("GET", "/api/page?path=projects/none.md", "", 404),
        ("POST", script, "", 405),
        ("DELETE", sheet, "", 405),
        ("POST", "/", "", 405),
    ];
    for (method, at, body, status) in answered {
        let said = app.answer(method, at, body);
        assert_eq!(
            (said.status, said.header("cache-control")),
            (status, Some("no-store")),
            "{method} {at}: {}",
            said.body
        );
    }
    let another = s.serve(&[]);
    let key = another.address().rsplit('#').next().expect("the key");
    let bearing = [("authorization".to_owned(), format!("Bearer {key}"))];
    let token = client.request("POST", &format!("{}/api/token", another.origin()), &bearing).expect("an answer");
    assert_eq!((token.status, token.header("cache-control")), (200, Some("no-store")), "the token");
    let elsewhere = [("host".to_owned(), "evil.example".to_owned())];
    for (at, sent) in [(script, elsewhere.as_slice()), (sheet, &elsewhere), ("/", &elsewhere), ("/api/day", &[])] {
        let refused = client.request("GET", &format!("{}{at}", web.origin()), sent).expect("an answer");
        assert_eq!((refused.status, refused.header("cache-control")), (403, Some("no-store")), "{at} refused");
    }
}

#[test]
fn ac177g_what_changed_while_the_store_is_locked_is_told_with_no_page_named() {
    let (s, key) = locked_with_a_page();
    let unlocks = || s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    unlocks();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    changes(&s, "Call the harbour");
    app.is_told_of(PAGE);
    s.git(&["checkout", "--", PAGE]).ok();
    app.is_told();
    s.pinax(&["encrypt", "--lock"]).ok();
    let is_told_no_name = |app: &mut Asking, since: u64, when: &str| {
        let told = app.get(&format!("/api/changes?since={since}"));
        assert!(told["at"].as_u64().is_some_and(|at| at > since), "{when}, that something changed is told: {told}");
        assert_eq!((&told["pages"], &told["followed"]), (&json!([]), &json!(true)), "{when}");
        told["at"].as_u64().expect("a count")
    };
    is_told_no_name(&mut app, 0, "to a page opened before the lock");

    let opened = app.get("/api/changes");
    assert_eq!(opened["pages"], json!([]), "a page opened after it is told of nothing yet");
    let at = opened["at"].as_u64().expect("a count");
    s.write("projects/while-locked.md", &page(&[]));
    let at = is_told_no_name(&mut app, at, "to a page opened after the lock");

    let lock = s.hold_unlock_lock(&s.store());
    installs(&s, &key);
    s.filter_at(&s.store());
    decrypts(&s, &[PAGE]);
    is_told_no_name(&mut app, at, "while the store is being unlocked");
    decrypts(&s, &["projects/p.md", ".pinax-version"]);
    drop(lock);
    let told = app.get("/api/changes?since=0").to_string();
    assert!(told.contains(PAGE), "unlocked, the pages that changed are named again: {told}");
}
