use pinax_spec::closed::{PAGE, SECRET, an_origin_with_a_page, cloned, locked_with_a_page, page, unlocked_with_a_page};
use pinax_spec::reading::{SHAPES, never_says, reads_well};
use pinax_spec::waiting::{field, page_text, script, text_of};
use pinax_spec::walking::{NOBODY_ANSWERS, interrupted, step, step_that_complains, step_to_nothing};
use pinax_spec::{Asking, Client, Heard, Sandbox, Serving};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const WAITING: &str = "another command is unlocking the store: waiting for it to finish";

const UNLOCKING: &str = "Another command is unlocking it. This page opens by itself once it is unlocked.";

const LOCKED: &str = "Your store is locked";

const UNLOCK: &str = "Run pinax encrypt --unlock in a terminal.";

const BY_ITSELF: &str = "This page opens by itself once it is unlocked.";

const USED: &str = "This address was already used";

const NONE_HERE: &str = "There is no page here";

const ABSENT: &str = "There is no store here";

const MAKE: &str = "Run pinax init to make one, or pinax clone <url> to bring one here. Then reload this page.";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(PAGE, &page(&[]));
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
fn opens(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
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
fn says_how_to_get_back_in(client: &mut Client) -> String {
    let text = client.waits_for(page_text(), "how to get back in", |text| {
        ["run it again", "Stop", "pinax web"].iter().all(|words| text.contains(words))
    });
    let held: Vec<Heard> = client.traffic().into_iter().filter(|h| h.body.contains(SECRET)).collect();
    assert!(held.is_empty() && !text.contains(SECRET), "{text}\n{held:?}");
    text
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
fn ac120a_the_default_store_under_a_fixed_clock_is_refused_before_anything_is_served() {
    let s = Sandbox::new().at(NOW);
    let run = s.pinax(&["--store", s.default_store().to_str().expect("UTF-8"), "web"]).code(1);
    assert_eq!(run.stdout, "");
    assert!(run.said().concat().contains("refusing `web` on the default store"), "{}", run.stderr);
}

#[track_caller]
fn closed(client: &mut Client, says: &str, remedy: &str, never: &str) -> String {
    client.shows(says);
    let bare = page_text().map(|text| text.replace('`', ""));
    let text = client.waits_for(bare, &format!("with {remedy:?}"), |text| text.contains(remedy));
    assert!(!text.contains(never), "expected no {never:?} in:\n{text}");
    for heard in client.traffic() {
        for held in [SECRET, "archive-move", "GITCRYPT"] {
            assert!(!heard.body.contains(held), "{} holds {held}: {}", heard.url, heard.body);
        }
    }
    assert_eq!(client.audit()["violations"], json!([]));
    text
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

fn changes(s: &Sandbox, next: &str) {
    s.write(PAGE, &page(&[("next", next)]));
}

#[track_caller]
fn heard_nothing_of_the_store(client: &mut Client) {
    let heard = client.traffic();
    assert!(!heard.iter().any(|h| h.body.contains(SECRET)), "{heard:?}");
}

#[track_caller]
fn waits(client: &mut Client) {
    client.shows(UNLOCKING);
    never_says(client, LOCKED, &["pinax ", "--unlock", SECRET]);
}

#[track_caller]
fn says_in_one_screen(client: &mut Client, title: &str, says: &str, typed: &[&str]) {
    client.shows(title);
    let headings =
        "[...document.querySelectorAll('h1')].filter((at) => at.checkVisibility()).map((at) => at.textContent)";
    client.has(headings, json!([title]));
    client.waits_for(page_text(), &format!("with {says:?}"), |text| text.contains(says));
    let commands = "[...document.querySelectorAll('code')].filter((at) => at.checkVisibility() && /^pinax /.test(at.textContent)).map((at) => at.textContent)";
    client.has(script(commands).called(format!("{title}: a command only when it must be typed")), json!(typed));
}

const BARS: &str = "[...document.querySelectorAll('header, nav')].filter((at) => at.checkVisibility()).length";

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

const TOLD_NOTHING: &str = "403";

#[test]
fn ac120a_ac120c_ac120d_ac120h_ac142c_ac142d_an_address_opens_pinax_once_for_its_run_alone() {
    let s = store();
    s.git_init();
    s.commit_on("2026-12-01", "the store");
    let web = s.serve(&[]);
    let (origin, port) = (web.origin().to_owned(), web.port().to_string());
    let key = web.address().rsplit('#').next().expect("the key").to_owned();
    let shape = SHAPES[0];
    let client = &mut s.client();
    let mut asked = Vec::new();

    step(client, "its address opens the day, and is told to nobody", |client| {
        opens(client, &web, shape);
        client.shows(SECRET);
        client.shows("store is not encrypted (plain)");
        client.shows("Your work");
        client.waits_for(text_of("location.href"), "an address without the key", |at| !at.contains(&key));
        for asked in client.traffic() {
            assert!(!asked.url.contains(&key), "{}", asked.url);
        }
    });
    step(client, "what holds the store's text is refused without the token or from elsewhere", |client| {
        asked = of_the_store(client);
        let host = format!("127.0.0.1:{port}");
        for asked in &asked {
            let headers = sent(asked);
            let said = client.request(&asked.method, &asked.url, &headers).expect("an answer");
            assert_eq!(said.status, 200, "as the page asks it: {}", said.body);
            assert!(said.body.contains(SECRET), "{}", said.body);
            refused(client, asked, &with(&[], "host", &host));
            let named = format!("localhost:{port}");
            for elsewhere in ["evil.example", "localhost", &named, "127.0.0.1", "127.0.0.1:1", &format!("{host}1")] {
                refused(client, asked, &with(&headers, "host", elsewhere));
            }
            let (secure, longer) = (format!("https://{host}"), format!("http://{host}1"));
            for site in ["http://evil.example", "null", &secure, "http://127.0.0.1:1", &longer] {
                refused(client, asked, &with(&headers, "origin", site));
            }
        }
    });
    step(client, "every answer is checked and carries the policy, and none sets a cookie", |client| {
        let mut answers = client.traffic();
        for asked in answers.clone() {
            for (name, value) in [("host", "evil.example"), ("origin", "http://evil.example")] {
                refused(client, &asked, &with(&sent(&asked), name, value));
            }
        }
        for (method, path) in [("GET", "/nothing-here"), ("POST", "/"), ("DELETE", "/")] {
            let said = client.request(method, &format!("{origin}{path}"), &[]).expect("an answer");
            assert!((400..500).contains(&said.status), "{method} {path}: {}", said.status);
            answers.push(said);
        }
        for answer in &answers {
            keeps_to_its_origin(answer);
            assert_eq!(answer.headers.get("set-cookie"), None, "{} {}", answer.method, answer.url);
        }
        assert_eq!(client.cookies(), json!([]));
        client.has("document.cookie", "");
    });
    step(client, "the side bar folded is the one cookie, and holds no token", |client| {
        client.until("document.querySelector('header button[aria-expanded=true]') !== null || document.querySelector('[aria-label=\"Lists\"]') !== null");
        client.does("document.querySelector('header button').click()");
        let token = client.waits_for("sessionStorage.getItem('pinax.token')", "the token", Value::is_string);
        let token = token.as_str().expect("the token");
        client.waits_for(text_of("document.cookie"), "the side bar's alone, with no token", |kept| {
            kept.starts_with("pinax.side=") && !kept.contains(';') && !kept.contains(token)
        });
    });
    step(client, "a reload keeps the page open, twice", |client| {
        for _ in 0..2 {
            client.reload();
            client.shows(SECRET);
        }
    });
    step_that_complains(client, "the address used again says how to get back in", &[TOLD_NOTHING], |client| {
        client.goto(web.address());
        client.shows("already used");
        says_how_to_get_back_in(client);
    });
    step(client, "and a reload after it opens the day", |client| {
        client.reload();
        client.shows(SECRET);
    });
    step_to_nothing(client, "where no page is, it says where it looked and leads to finding one", |client| {
        client.goto(&format!("{origin}/projects/{}.md", LONG.repeat(8)));
        client.shows(NONE_HERE);
        reads_well(client, NONE_HERE, shape);
        client.goto(&format!("{origin}/projects/berth%20planner.md"));
        let says = "Nothing in your store is at projects/berth planner.md. It may have been renamed or removed.";
        says_in_one_screen(client, NONE_HERE, says, &[]);
        let button = "[...document.querySelectorAll('main button')].find((at) => at.textContent === 'Find a page')";
        client.until(&format!("!!{button}"));
        client.does(&format!("{button}.click()"));
        client.type_on(&field("Title or name"), "archive");
        client.until("document.querySelectorAll('[role=\"option\"]').length === 1");
        client.press_on(&field("Title or name"), "Enter");
        client.until("location.pathname === '/projects/archive-move.md'");
    });
    step_that_complains(client, "a page asked of a run that has ended says so", NOBODY_ANSWERS, |client| {
        client.goto(&origin);
        client.shows(SECRET);
        interrupted(client, web);
        client.shows("This is the page as it was at");
        client.follow(SECRET);
        let silent = "It does not answer. Run pinax web again and open the address it prints.";
        says_in_one_screen(client, "Pinax has stopped", silent, &["pinax web"]);
        client.gone("as it was at");
    });
    let again = s.serve(&["--port", &port]);
    step_that_complains(
        client,
        "the token ended with its run, and the new address opens the day",
        &[TOLD_NOTHING],
        |client| {
            for asked in &asked {
                refused(client, asked, &sent(asked));
            }
            client.reload();
            let ended =
                "The run that opened it has ended. Stop pinax web, run it again, and open the new address it prints.";
            says_in_one_screen(client, "This page is from an earlier run", ended, &["pinax web"]);
            says_how_to_get_back_in(client);
            client.goto(again.address());
            client.shows(SECRET);
        },
    );
    step_that_complains(
        client,
        "in another window the address used says so, and tells no page that is there apart",
        &[TOLD_NOTHING],
        |client| {
            let key = again.address().rsplit('#').next().expect("the key");
            let mut told = |path: &str| {
                client.open_as(&format!("{origin}/{path}#{key}"), shape.0, (shape.1, 900));
                client.shows("already used");
                let text = says_how_to_get_back_in(client);
                assert!(!text.contains("projects/") && !text.contains(SECRET), "{text}");
                let mut heard: Vec<(u64, String)> = client.traffic().into_iter().map(|h| (h.status, h.body)).collect();
                heard.sort();
                (text, heard)
            };
            let there = told(PAGE);
            assert!(there == told("projects/none.md"), "a page that is not there is told apart");
            let used = "Each address opens Pinax once, so nobody else can reuse it. Stop pinax web, run it again, and open the new \
                    address it prints.";
            says_in_one_screen(client, USED, used, &["pinax web"]);
            client.has(script(BARS).called("a bar over a screen that serves nothing"), 0);
            reads_well(client, USED, shape);
        },
    );
    step(client, "with no key it says how to get in", |client| {
        client.open(&origin);
        let how = "Its key is missing. Stop pinax web, run it again, and open the new address it prints.";
        says_in_one_screen(client, "This address does not open Pinax", how, &["pinax web"]);
        says_how_to_get_back_in(client);
    });
}

const LONG: &str = "a-long-name-with-no-end";

#[test]
fn ac120d_ac133c_ac142c_ac142d_a_locked_store_shows_nothing_until_it_is_wholly_unlocked() {
    let (s, key) = locked_with_a_page();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let mut lock = None;

    step(client, "a locked store says so, with what to type", |client| {
        opens(client, &web, shape);
        closed(client, LOCKED, UNLOCK, "pinax init");
        says_in_one_screen(client, LOCKED, &format!("{UNLOCK} {BY_ITSELF}"), &["pinax encrypt --unlock"]);
        reads_well(client, LOCKED, shape);
    });
    step(client, "it names neither a page there is nor one there is not", |client| {
        let mut told = |path: &str| {
            client.goto(&format!("{}/{path}", web.origin()));
            closed(client, LOCKED, UNLOCK, "projects/")
        };
        let there = told(PAGE);
        assert_eq!(there, told("projects/none.md"));
    });
    step(client, "unlocked, it opens by itself and at a load", |client| {
        client.goto(web.origin());
        client.shows(LOCKED);
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows(SECRET);
        client.reload();
        let text = client.waits_for(page_text(), "the day", |text| text.contains(SECRET));
        assert!(!text.contains("--unlock"), "{text}");
    });
    step(client, "locked again, it says so again", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows(LOCKED);
        client.reload();
        closed(client, LOCKED, UNLOCK, SECRET);
    });
    step(client, "an unlock still asking for its key is not waited for", |client| {
        lock = Some(s.hold_unlock_lock(&s.store()));
        client.reload();
        closed(client, LOCKED, UNLOCK, UNLOCKING);
    });
    step(client, "a store half unlocked is waited for, with no reload and with one", |client| {
        installs(&s, &key);
        s.filter_at(&s.store());
        decrypts(&s, &[PAGE]);
        waits(client);
        client.reload();
        waits(client);
        heard_nothing_of_the_store(client);
        reads_well(client, UNLOCKING, shape);
    });
    step(client, "nor is a page of it shown, until the unlock ends", |client| {
        client.goto(&format!("{}/{PAGE}", web.origin()));
        waits(client);
        heard_nothing_of_the_store(client);
        decrypts(&s, &["projects/p.md", ".pinax-version"]);
        client.reload();
        waits(client);
        heard_nothing_of_the_store(client);
    });
    step(client, "it is shown with no reload once the unlock ends", |client| {
        drop(lock.take());
        client.shows(SECRET);
    });
}

#[test]
fn ac120d_ac133b_ac142e_an_unlock_that_opens_nothing_leaves_the_locked_page_and_one_that_ends_is_followed() {
    let (s, key) = locked_with_a_page();
    installs(&s, &key);
    let mut web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();
    let repoint = "Run pinax encrypt --repoint in a terminal.";
    let mut before = String::new();
    let mut lock = None;

    step(client, "a store whose key is there says what to type, dark and narrow", |client| {
        opens(client, &web, shape);
        before = closed(client, LOCKED, repoint, "Another command");
        reads_well(client, LOCKED, shape);
    });
    step(client, "while another command unlocks it, the page waits", |client| {
        lock = Some(s.hold_unlock_lock(&s.store()));
        client.reload();
        waits(client);
        reads_well(client, UNLOCKING, shape);
        client.does("globalThis.neverReloaded = true");
    });
    step(client, "an unlock that ends with the store still locked leaves the page as it was", |client| {
        drop(lock.take());
        client.gone(UNLOCKING);
        let after = closed(client, LOCKED, repoint, "Another command");
        assert_eq!(after, before, "the locked page as it was, its message and its command");
        client.has("globalThis.neverReloaded === true", true);
    });
    step(client, "a load waits for an unlock still decrypting", |client| {
        web.notes(WAITING);
        lock = Some(s.hold_unlock_lock(&s.store()));
        client.reload();
        web.notes(WAITING);
        s.filter_at(&s.store());
        decrypts(&s, &[PAGE, "projects/p.md", ".pinax-version"]);
        drop(lock.take());
        client.shows(SECRET);
    });
    step_that_complains(client, "an interrupt waits for neither", NOBODY_ANSWERS, |client| {
        s.git(&["config", "--local", "--unset", "filter.git-crypt.smudge"]).ok();
        lock = Some(s.hold_unlock_lock(&s.store()));
        client.reload();
        web.notes(WAITING);
        interrupted(client, web);
    });
}

#[test]
fn ac120d_ac142c_ac142e_a_store_cloned_while_it_serves_is_read_as_it_is_on_the_next_load() {
    let (s, key) = an_origin_with_a_page();
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "no store says so, and how to have one, dark and narrow", |client| {
        opens(client, &web, shape);
        is_absent(client, &s);
        reads_well(client, ABSENT, shape);
    });
    step(client, "cloned, it is locked at the next load, and is not followed", |client| {
        cloned(&s);
        client.reload();
        closed(client, "locked", UNLOCK, BY_ITSELF);
        client.shows("Pinax cannot follow your store");
    });
    step(client, "unlocked, it is read at the next", |client| {
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.reload();
        let text = client.waits_for(page_text(), "the day", |text| text.contains(SECRET));
        for wrong in ["not a git repository", "encryption off"] {
            assert!(!text.contains(wrong), "{text}");
        }
    });
    let web = s.serve(&[]);
    step_to_nothing(client, "where no page of a long name is", |client| {
        opens(client, &web, shape);
        client.shows(SECRET);
        client.goto(&format!("{}/projects/{}.md", web.origin(), LONG.repeat(8)));
        client.shows(NONE_HERE);
        reads_well(client, NONE_HERE, shape);
    });
    step_that_complains(client, "an address already used", &[TOLD_NOTHING], |client| {
        opens(client, &web, shape);
        client.shows(USED);
        reads_well(client, USED, shape);
    });
}

#[track_caller]
fn is_absent(client: &mut Client, s: &Sandbox) {
    let text = closed(client, ABSENT, MAKE, "--unlock");
    assert!(!text.contains("locked"), "{text}");
    let at = std::fs::canonicalize(s.root()).expect("the sandbox").join("store");
    let says = format!("Pinax looked for it at {}. {MAKE}", at.display());
    says_in_one_screen(client, ABSENT, &says, &["pinax init", "pinax clone <url>"]);
}

#[test]
fn ac120d_ac133a_ac142c_while_a_screen_waits_for_an_unlock_the_app_opens_and_refuses_as_at_any_time() {
    let s = unlocked_with_a_page();
    let (mut web, unspent) = (s.serve(&[]), s.serve(&[]));
    let client = &mut s.client();
    let another = &mut s.client();
    let mut lock = None;
    let mut files = Vec::new();

    step(client, "a change that comes while the store is unlocked is waited for, and the app is answered", |client| {
        opens(client, &web, SHAPES[0]);
        client.shows(SECRET);
        lock = Some(s.hold_unlock_lock(&s.store()));
        changes(&s, "Call the harbour");
        web.notes(WAITING);
        let app = client.request("GET", web.origin(), &[]).map(|said| said.status);
        assert_eq!(app, Ok(200), "the app is answered while a screen waits");
        waits(client);
    });
    step(client, "a load waits too, and has the app's files", |client| {
        client.reload();
        waits(client);
        says_in_one_screen(client, LOCKED, UNLOCKING, &[]);
        files = client.traffic().into_iter().filter(|h| !h.url.contains("/api/")).collect();
        assert!(files.len() > 1, "expected the app's files: {files:?}");
    });
    step_that_complains(another, "so does another window, its address used", &[TOLD_NOTHING], |another| {
        another.open(web.address());
        another.shows("already used");
        for file in &files {
            let said = another.request(&file.method, &file.url, &[]).expect("an answer");
            assert_eq!((said.status, &said.body), (200, &file.body), "{}", file.url);
        }
    });
    step(another, "and one let in waits as the first does", |another| {
        another.open(unspent.address());
        waits(another);
        waits(client);
    });
    step(client, "both show the change once the unlock ends", |client| {
        drop(lock.take());
        client.shows("Call the harbour");
    });
    let traffic = client.traffic();
    let is_let_in = |heard: &&Heard| heard.sent.iter().any(|(name, _)| name == "authorization");
    let asks: Vec<&Heard> = traffic.iter().filter(is_let_in).collect();
    step(client, "a request without the token, or from elsewhere, is refused while a screen waits", |client| {
        assert!(!asks.is_empty(), "expected requests that carry the token");
        lock = Some(s.hold_unlock_lock(&s.store()));
        changes(&s, "Call the bank");
        waits(client);
        let host = format!("127.0.0.1:{}", web.port());
        for asked in &asks {
            refused(client, asked, &with(&[], "host", &host));
            refused(client, asked, &with(&sent(asked), "origin", "http://evil.example"));
        }
        drop(lock.take());
        client.shows("Call the bank");
    });
    step(client, "a page still locked says so on its screen", |client| {
        std::fs::write(s.store().join(PAGE), b"\0GITCRYPT\0still so").expect("a page still locked");
        client.goto(&format!("{}/{PAGE}", web.origin()));
        says_in_one_screen(
            client,
            "This page is still locked",
            &format!("{UNLOCK} {BY_ITSELF}"),
            &["pinax encrypt --unlock"],
        );
    });
    let none = Sandbox::new().at(NOW);
    let nowhere = none.serve(&[]);
    step(client, "where there is no store it says so, light and wide", |client| {
        opens(client, &nowhere, SHAPES[0]);
        is_absent(client, &none);
        reads_well(client, ABSENT, SHAPES[0]);
    });
}

fn files_named_by(app: &Heard) -> Vec<String> {
    let named = app.body.split('"').filter(|text| text.starts_with("/assets/"));
    named.map(str::to_owned).collect()
}

#[test]
fn ac177a_the_app_s_script_and_stylesheet_are_kept_for_good_and_no_other_answer_is() {
    let s = store();
    s.git_init();
    s.commit_on("2026-12-01", "the store");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let files = files_named_by(&app.answer("GET", "/", ""));
    let kinds: Vec<&str> = files.iter().filter_map(|file| file.rsplit('.').next()).collect();
    assert_eq!(kinds, ["js", "css"], "the app names its script and its stylesheet: {files:?}");
    for file in &files {
        let of_its_bytes = file.strip_prefix("/assets/index-").and_then(|name| name.split('.').next());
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
    let (script, sheet) = (files[0].as_str(), files[1].as_str());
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

const FILES_SENT: &str = "performance.getEntriesByType('resource')
    .filter((at) => new URL(at.name).pathname.startsWith('/assets/') && at.decodedBodySize > 0)
    .map((at) => [at.name.split('.').pop(), at.transferSize > 0]).sort()";

#[test]
fn ac177b_a_page_opened_again_in_a_window_asks_for_neither_file_again() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let kept = json!([["css", false], ["js", false]]);

    step(client, "a window that opens the app is sent both files", |client| {
        opens(client, &web, SHAPES[0]);
        client.shows(SECRET);
        client.has(FILES_SENT, json!([["css", true], ["js", true]]));
    });
    step(client, "loaded again, it is sent neither", |client| {
        client.reload();
        client.shows(SECRET);
        client.has(FILES_SENT, kept.clone());
    });
    step(client, "nor is another page opened in it", |client| {
        client.goto(&format!("{}/{PAGE}", web.origin()));
        client.shows(SECRET);
        client.has(FILES_SENT, kept);
    });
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
