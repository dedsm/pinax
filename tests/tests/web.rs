use pinax_spec::workload::project;
use pinax_spec::{Client, Heard, Sandbox, Serving};
use serde_json::json;

const NOW: &str = "2026-12-09T09:00:00Z";

const SECRET: &str = "Move the archive to Lisbon";

const WAITING: &str = "another command is unlocking the store: waiting for it to finish";

const UNLOCKING: &str = "Another command is unlocking the store. This page opens when it is done.";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write("projects/archive-move.md", &project(SECRET, &[("due", "2026-12-05")]));
    s
}

fn with(headers: &[(String, String)], name: &str, value: &str) -> Vec<(String, String)> {
    let kept = headers.iter().filter(|(k, _)| k != name);
    kept.cloned().chain([(name.to_owned(), value.to_owned())]).collect()
}

fn sent(heard: &Heard) -> Vec<(String, String)> {
    heard.sent.iter().filter(|(name, _)| !name.starts_with(':')).cloned().collect()
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.shows(SECRET);
    client
}

#[track_caller]
fn of_the_store(client: &mut Client) -> Vec<Heard> {
    let heard: Vec<Heard> = client.traffic().into_iter().filter(|h| h.body.contains(SECRET)).collect();
    assert!(!heard.is_empty(), "expected an answer that holds the store's text");
    heard
}

#[track_caller]
fn refused(client: &mut Client, asked: &Heard, headers: &[(String, String)]) {
    let said = client.request(&asked.method, &asked.url, headers).expect("an answer");
    assert_eq!(said.status, 403, "{} {} with {headers:?}: {}", asked.method, asked.url, said.body);
    assert!(!said.body.contains(SECRET), "{}", said.body);
    keeps_to_its_origin(&said);
}

#[track_caller]
fn keeps_to_its_origin(answer: &Heard) {
    let policy = answer.header("content-security-policy");
    let policy = policy.unwrap_or_else(|| panic!("no policy on {} {}", answer.method, answer.url));
    let directives: Vec<Vec<&str>> =
        policy.split(';').map(|d| d.split_whitespace().collect()).filter(|d: &Vec<&str>| !d.is_empty()).collect();
    for name in ["default-src", "base-uri", "form-action", "frame-ancestors"] {
        assert!(directives.iter().any(|d| d[0] == name), "no {name} in {policy}");
    }
    for directive in &directives {
        for source in &directive[1..] {
            let embedded = *source == "data:" && ["img-src", "font-src"].contains(&directive[0]);
            assert!(["'none'", "'self'"].contains(source) || embedded, "{source} in {policy}");
        }
    }
}

#[track_caller]
fn says_how_to_get_back_in(client: &mut Client) {
    client.shows("run it again");
    let text = client.text();
    for words in ["Stop", "pinax web"] {
        assert!(text.contains(words), "expected {words:?} in:\n{text}");
    }
    let held: Vec<Heard> = client.traffic().into_iter().filter(|h| h.body.contains(SECRET)).collect();
    assert!(held.is_empty() && !text.contains(SECRET), "{text}\n{held:?}");
}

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
fn ac120c_a_request_without_the_token_or_from_elsewhere_is_refused_with_none_of_the_store() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let host = format!("127.0.0.1:{}", web.port());
    let key = web.address().rsplit('#').next().expect("the key");
    for asked in client.traffic() {
        assert!(!asked.url.contains(key), "{}", asked.url);
    }
    for asked in of_the_store(&mut client) {
        let headers = sent(&asked);
        let said = client.request(&asked.method, &asked.url, &headers).expect("an answer");
        assert_eq!(said.status, 200, "as the page asks it: {}", said.body);
        assert!(said.body.contains(SECRET), "{}", said.body);
        refused(&mut client, &asked, &with(&[], "host", &host));
        let named = format!("localhost:{}", web.port());
        for elsewhere in ["evil.example", "localhost", &named, "127.0.0.1", "127.0.0.1:1", &format!("{host}1")] {
            refused(&mut client, &asked, &with(&headers, "host", elsewhere));
        }
        let (secure, longer) = (format!("https://{host}"), format!("http://{host}1"));
        for site in ["http://evil.example", "null", &secure, "http://127.0.0.1:1", &longer] {
            refused(&mut client, &asked, &with(&headers, "origin", site));
        }
    }
}

#[test]
fn ac120c_every_answer_is_checked_and_carries_the_policy_and_none_sets_a_cookie() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let mut answers = client.traffic();
    for asked in answers.clone() {
        for (name, value) in [("host", "evil.example"), ("origin", "http://evil.example")] {
            refused(&mut client, &asked, &with(&sent(&asked), name, value));
        }
    }
    for (method, path) in [("GET", "/nothing-here"), ("POST", "/"), ("DELETE", "/")] {
        let said = client.request(method, &format!("{}{path}", web.origin()), &[]).expect("an answer");
        assert!((400..500).contains(&said.status), "{method} {path}: {}", said.status);
        answers.push(said);
    }
    for answer in &answers {
        keeps_to_its_origin(answer);
        assert_eq!(answer.headers.get("set-cookie"), None, "{} {}", answer.method, answer.url);
    }
    assert_eq!(client.cookies(), json!([]));
    assert_eq!(client.eval("document.cookie"), "");
    client.resize(1440, 900);
    client.until("document.querySelector('header button[aria-expanded=true]') !== null || document.querySelector('[aria-label=\"Lists\"]') !== null");
    client.eval("document.querySelector('header button').click()");
    client.until("document.cookie !== ''");
    let token = client.eval("sessionStorage.getItem('pinax.token')").as_str().expect("the token").to_owned();
    let kept = client.eval("document.cookie").as_str().expect("text").to_owned();
    assert!(kept.starts_with("pinax.side=") && !kept.contains(';') && !kept.contains(&token), "{kept}");
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac120c_the_token_ends_with_the_run() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let asked = of_the_store(&mut client);
    let port = web.port().to_string();
    web.interrupt().ok();
    let again = s.serve(&["--port", &port]);
    for asked in &asked {
        refused(&mut client, asked, &sent(asked));
    }
    client.reload();
    says_how_to_get_back_in(&mut client);
    client.goto(again.address());
    client.shows(SECRET);
}

#[test]
fn ac120h_reloading_keeps_the_page_open_and_a_used_address_says_how_to_get_back_in() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let key = web.address().rsplit('#').next().expect("the key").to_owned();
    let now_at = client.eval("location.href");
    assert!(!now_at.as_str().expect("an address").contains(&key), "{now_at}");
    for _ in 0..2 {
        client.reload();
        client.shows(SECRET);
    }
    client.goto(web.address());
    client.shows("already used");
    says_how_to_get_back_in(&mut client);
    client.reload();
    client.shows(SECRET);
    client.open(web.address());
    client.shows("already used");
    says_how_to_get_back_in(&mut client);
    client.open(web.origin());
    says_how_to_get_back_in(&mut client);
}

#[track_caller]
fn remedy(s: &Sandbox) -> String {
    let doc = s.pinax(&["links", "--to", "archive-move", "--json"]).ok().json();
    doc["store"]["remedy"].as_str().expect("a remedy").replace('`', "")
}

#[track_caller]
fn closed(client: &mut Client, says: &str, remedy: &str, never: &str) {
    client.shows(says);
    let text = client.text().replace('`', "");
    assert!(text.contains(remedy), "expected {remedy:?} in:\n{text}");
    assert!(!text.contains(never), "expected no {never:?} in:\n{text}");
    for heard in client.traffic() {
        for held in [SECRET, "archive-move", "GITCRYPT"] {
            assert!(!heard.body.contains(held), "{} holds {held}: {}", heard.url, heard.body);
        }
    }
    assert_eq!(client.audit()["violations"], json!([]));
}

fn an_origin_with_a_page() -> (Sandbox, String) {
    let s = Sandbox::new().at(NOW).with_dstask();
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    let page = project(SECRET, &[("due", "2026-12-05")]);
    std::fs::write(origin.join("projects/archive-move.md"), page).expect("a page written");
    s.commit_all_at(&origin, "projects: 1 file");
    let key = s.origin_key().to_str().expect("UTF-8").to_owned();
    (s, key)
}

fn cloned(s: &Sandbox) {
    let (from, to) = (s.root().join("origin"), s.store());
    let from = from.to_str().expect("UTF-8");
    s.git_in(s.root(), &["clone", "-q", from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
}

fn locked_with_a_page() -> (Sandbox, String) {
    let (s, key) = an_origin_with_a_page();
    cloned(&s);
    (s, key)
}

fn installs(s: &Sandbox, key: &str) {
    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("the key's directory");
    std::fs::copy(key, &installed).expect("the key installed");
}

fn decrypts(s: &Sandbox, files: &[&str]) {
    for rel in files {
        let plain = std::fs::read_to_string(s.root().join("origin").join(rel)).expect("the origin's text");
        s.write(rel, &plain);
    }
}

#[test]
fn ac120d_a_locked_store_says_so_with_its_remedy_and_the_page_follows_the_unlock() {
    let (s, key) = locked_with_a_page();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    let unlock = remedy(&s);
    assert!(unlock.contains("pinax encrypt --unlock"), "{unlock}");
    closed(&mut client, "locked", &unlock, "pinax init");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.reload();
    client.shows(SECRET);
    assert!(!client.text().contains(&unlock), "{}", client.text());
    s.pinax(&["encrypt", "--lock"]).ok();
    client.reload();
    closed(&mut client, "locked", &unlock, SECRET);
}

#[test]
fn ac120d_a_store_cloned_while_it_serves_is_read_as_it_is_on_the_next_load() {
    let (s, key) = an_origin_with_a_page();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("no pinax store");
    cloned(&s);
    client.reload();
    closed(&mut client, "locked", &remedy(&s), "pinax init");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.reload();
    client.shows(SECRET);
    let text = client.text();
    for wrong in ["not a git repository", "encryption off"] {
        assert!(!text.contains(wrong), "{text}");
    }
}

#[test]
fn ac120d_a_load_waits_for_an_unlock_still_decrypting_and_an_interrupt_for_neither() {
    let (s, key) = locked_with_a_page();
    let mut web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("locked");
    installs(&s, &key);
    let lock = s.hold_unlock_lock(&s.store());
    client.reload();
    web.notes(WAITING);
    s.filter_at(&s.store());
    decrypts(&s, &["projects/archive-move.md", "projects/p.md", ".pinax-version"]);
    drop(lock);
    client.shows(SECRET);
    s.git(&["config", "--local", "--unset", "filter.git-crypt.smudge"]).ok();
    let _lock = s.hold_unlock_lock(&s.store());
    client.reload();
    web.notes(WAITING);
    web.interrupt().ok();
}

#[test]
fn ac120d_no_store_says_so_with_its_remedy() {
    let s = Sandbox::new().at(NOW);
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    let make = remedy(&s);
    assert!(make.contains("pinax init"), "{make}");
    closed(&mut client, "no pinax store", &make, "--unlock");
    assert!(!client.text().contains("locked"), "{}", client.text());
}

#[test]
fn ac120d_a_store_not_encrypted_is_read_as_the_day_reads_it() {
    let s = store();
    s.git_init();
    s.commit_on("2026-12-01", "the store");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows("store is not encrypted (plain)");
}

#[test]
fn ac120a_the_default_store_under_a_fixed_clock_is_refused_before_anything_is_served() {
    let s = Sandbox::new().at(NOW);
    let run = s.pinax(&["--store", s.default_store().to_str().expect("UTF-8"), "web"]).code(1);
    assert_eq!(run.stdout, "");
    assert!(run.said().concat().contains("refusing `web` on the default store"), "{}", run.stderr);
}

fn unlocked_with_a_page() -> Sandbox {
    let (s, key) = locked_with_a_page();
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    s
}

fn changes(s: &Sandbox, next: &str) {
    s.write("projects/archive-move.md", &project(SECRET, &[("due", "2026-12-05"), ("next", next)]));
}

#[track_caller]
fn heard_nothing_of_the_store(client: &mut Client) {
    let heard = client.traffic();
    assert!(!heard.iter().any(|h| h.body.contains(SECRET)), "{heard:?}");
}

#[track_caller]
fn waits(client: &mut Client) {
    client.shows(UNLOCKING);
    let text = client.text();
    assert!(text.contains("Locked store"), "{text}");
    for never in ["pinax ", "--unlock", SECRET] {
        assert!(!text.contains(never), "expected no {never:?} in:\n{text}");
    }
}

#[test]
fn ac133a_while_a_screen_waits_for_an_unlock_the_app_opens_in_that_browser_and_in_another() {
    let s = unlocked_with_a_page();
    let (mut web, unspent) = (s.serve(&[]), s.serve(&[]));
    let mut client = opened(&s, &web);
    let _lock = s.hold_unlock_lock(&s.store());
    changes(&s, "Call the harbour");
    web.notes(WAITING);
    let app = client.request("GET", web.origin(), &[]).map(|said| said.status);
    assert_eq!(app, Ok(200), "the app is answered while a screen waits");
    waits(&mut client);
    client.reload();
    waits(&mut client);
    let loaded = client.traffic();
    let files: Vec<&Heard> = loaded.iter().filter(|h| !h.url.contains("/api/")).collect();
    assert!(files.len() > 1, "expected the app's files: {files:?}");
    let mut another = s.client();
    another.open(web.address());
    another.shows("already used");
    for file in files {
        let said = another.request(&file.method, &file.url, &[]).expect("an answer");
        assert_eq!((said.status, &said.body), (200, &file.body), "{}", file.url);
    }
    another.open(unspent.address());
    waits(&mut another);
    waits(&mut client);
}

#[test]
fn ac133a_a_request_without_the_token_is_refused_while_a_screen_waits_as_it_is_at_any_time() {
    let s = unlocked_with_a_page();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let lock = s.hold_unlock_lock(&s.store());
    changes(&s, "Call the harbour");
    waits(&mut client);
    drop(lock);
    client.shows("Call the harbour");
    let asked = client.traffic();
    let asked: Vec<&Heard> = asked.iter().filter(|h| h.sent.iter().any(|(name, _)| name == "authorization")).collect();
    assert!(!asked.is_empty(), "expected requests that carry the token");
    let _lock = s.hold_unlock_lock(&s.store());
    changes(&s, "Call the bank");
    waits(&mut client);
    let host = format!("127.0.0.1:{}", web.port());
    for asked in asked {
        refused(&mut client, asked, &with(&[], "host", &host));
        refused(&mut client, asked, &with(&sent(asked), "origin", "http://evil.example"));
    }
}

#[test]
fn ac133b_an_unlock_that_ends_with_the_store_still_locked_leaves_todays_locked_page() {
    let (s, key) = locked_with_a_page();
    installs(&s, &key);
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("pinax encrypt");
    let before = client.text();
    let lock = s.hold_unlock_lock(&s.store());
    client.reload();
    waits(&mut client);
    client.eval("globalThis.neverReloaded = true");
    drop(lock);
    client.gone(UNLOCKING);
    closed(&mut client, "Locked store", &remedy(&s), "This page opens");
    assert_eq!(client.text(), before, "the locked page as it was, its message and its command");
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true);
}

#[test]
fn ac133c_a_browser_closed_while_it_waits_holds_back_no_other_and_an_interrupt_ends_the_run() {
    let s = unlocked_with_a_page();
    let web = s.serve(&[]);
    let mut closed = opened(&s, &web);
    let mut client = s.client();
    client.open_let_in_as(&mut closed, web.origin());
    client.shows(SECRET);
    let lock = s.hold_unlock_lock(&s.store());
    changes(&s, "Call the harbour");
    waits(&mut closed);
    waits(&mut client);
    drop(closed);
    drop(lock);
    client.shows("Call the harbour");
    let _lock = s.hold_unlock_lock(&s.store());
    changes(&s, "Call the bank");
    waits(&mut client);
    web.interrupt().ok();
}

#[test]
fn ac133c_a_store_half_unlocked_is_never_shown_and_an_unlock_still_asking_for_its_key_is_not_waited_for() {
    let (s, key) = locked_with_a_page();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("pinax encrypt");
    let lock = s.hold_unlock_lock(&s.store());
    client.reload();
    closed(&mut client, "Locked store", &remedy(&s), UNLOCKING);
    installs(&s, &key);
    s.filter_at(&s.store());
    decrypts(&s, &["projects/archive-move.md"]);
    waits(&mut client);
    client.reload();
    waits(&mut client);
    heard_nothing_of_the_store(&mut client);
    client.goto(&format!("{}/projects/archive-move.md", web.origin()));
    waits(&mut client);
    heard_nothing_of_the_store(&mut client);
    decrypts(&s, &["projects/p.md", ".pinax-version"]);
    client.reload();
    waits(&mut client);
    heard_nothing_of_the_store(&mut client);
    drop(lock);
    client.shows(SECRET);
}
