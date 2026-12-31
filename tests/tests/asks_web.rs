use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use pinax_spec::closed::{
    BY_ITSELF, LOCKED, NOW, PAGE, SECRET, UNLOCK, an_origin_with_a_password, changes, decrypts, installs,
    is_opened_elsewhere, keeps_to_its_origin, locked_with_a_key_file, locked_with_a_page, locked_with_a_password, page,
    store, unlocked_with_a_page,
};
use pinax_spec::first_start::a_place_that_wants_a_name;
use pinax_spec::typed::{ASKED, OWN, PASSWORD};
use pinax_spec::work_changed::is_a_program;
use pinax_spec::{Asking, Heard, RECIPIENTS, Sandbox, on_path};
use serde_json::{Value, json};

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

struct Ways {
    name: &'static str,
    store: fn() -> Sandbox,
    password: bool,
    gpg: bool,
    file: bool,
}

const WAYS: [Ways; 6] = [
    Ways {
        name: "a password it was made with",
        store: locked_with_a_password,
        password: true,
        gpg: false,
        file: false,
    },
    Ways { name: "a key file alone", store: || locked_with_a_key_file().0, password: false, gpg: false, file: true },
    Ways {
        name: "a key file, and a password it was given later",
        store: || {
            let (s, key) = locked_with_a_key_file();
            s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
            s.typing(&["encrypt", "--password"], &OWN).ok();
            s.commit_all_past_the_gate("store: 1 file");
            s.pinax(&["encrypt", "--lock"]).ok();
            s
        },
        password: true,
        gpg: false,
        file: true,
    },
    Ways {
        name: "a password given to a store whose GPG key is elsewhere",
        store: || {
            let (s, key) = locked_with_a_key_file();
            s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
            is_opened_elsewhere(&s.store());
            s.typing(&["encrypt", "--password"], &OWN).ok();
            s.commit_all_past_the_gate("store: 2 files");
            s.pinax(&["encrypt", "--lock"]).ok();
            s
        },
        password: true,
        gpg: false,
        file: true,
    },
    Ways {
        name: "a password it was made with, and a GPG key it was given later, which is elsewhere",
        store: || {
            let s = locked_with_a_password();
            s.typing(&["encrypt", "--unlock"], &[(ASKED, PASSWORD)]).ok();
            is_opened_elsewhere(&s.store());
            s.commit_all_past_the_gate("store: 1 file");
            s.pinax(&["encrypt", "--lock"]).ok();
            s
        },
        password: true,
        gpg: false,
        file: false,
    },
    Ways {
        name: "a GPG key that is here",
        store: || {
            let s = Sandbox::new().at(NOW);
            s.gpg_locked_clone();
            s
        },
        password: false,
        gpg: true,
        file: true,
    },
];

#[test]
fn ac263c_a_locked_store_is_opened_by_what_opens_it_and_no_other_is_offered() {
    for Ways { name, store, password, gpg, file } in WAYS {
        let s = store();
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let answer = app.get("/api/day");
        let opens = &answer["locked"]["opens"];
        let offered = [opens["password"] == true, opens["gpg"].is_string(), opens["file"] == true];
        assert_eq!(offered, [password, gpg, file], "{name}: {answer}");
        if password {
            let opened = app.answer("POST", "/api/start/open", &json!({ "password": PASSWORD }).to_string());
            assert_eq!(opened.status, 200, "{name}: {}", opened.body);
            assert_eq!(s.pinax(&["encrypt", "--status", "--json"]).ok().json()["state"], "unlocked", "{name}");
        }
    }
    let (s, _) = locked_with_a_page();
    let web = s.serve(&[]);
    let answer = web.asked_by(&s).get("/api/day");
    assert_eq!(answer["locked"]["opens"], json!(null), "a GPG key that is not here: {answer}");
}

#[test]
fn ac263c_ac263e_what_opens_a_store_is_taken_only_while_it_is_locked_and_never_told_back() {
    let s = locked_with_a_password();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let by = |password: &str| json!({ "password": password }).to_string();
    let elsewhere = app.answer_sent_with(("origin", "http://evil.example"), "/api/start/open", &by(PASSWORD));
    assert_eq!(elsewhere.status, 403, "asked from another site");
    let wrong = app.answer("POST", "/api/start/open", &by("ten herons"));
    assert_eq!((wrong.status, wrong.body.contains("herons")), (200, false), "{}", wrong.body);
    assert_eq!(s.pinax(&["encrypt", "--status", "--json"]).ok().json()["state"], "locked");
    let opened = app.answer("POST", "/api/start/open", &by(PASSWORD));
    assert_eq!((opened.status, opened.body.contains(PASSWORD)), (200, false), "{}", opened.body);
    assert_eq!(s.pinax(&["encrypt", "--status", "--json"]).ok().json()["state"], "unlocked");
    let again = app.answer("POST", "/api/start/open", &by(PASSWORD));
    assert_eq!(again.status, 404, "an open store is opened by nothing: {}", again.body);
    let brought = app.answer("POST", "/api/start/bring", &json!({"address": "/none", "place": "~/x"}).to_string());
    assert_eq!(brought.status, 404, "none is brought where there is one: {}", brought.body);
}

#[test]
fn ac263c_ac271h_what_kept_a_store_shut_with_nothing_changed_is_told_apart_from_what_stopped_midway() {
    let by_its_password = json!({ "password": PASSWORD }).to_string();
    let is_refused = |app: &mut Asking, why: &str| {
        let said: Value =
            serde_json::from_str(&app.answer("POST", "/api/start/open", &by_its_password).body).expect(why);
        said["refused"].as_str().unwrap_or_else(|| panic!("{why}: {said}")).to_owned()
    };
    let s = locked_with_a_password();
    let path = s.path_without("git-crypt");
    let s = s.with_env("PATH", &path);
    let web = s.serve(&[]);
    let why = is_refused(&mut web.asked_by(&s), "git-crypt is not here");
    assert!(why.contains("git-crypt"), "{why}");
    assert!(!s.installed_key(&s.store()).exists(), "no key is left");

    let s = locked_with_a_password();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let elsewhere = s.hold_unlock_lock(&s.store());
    let why = is_refused(&mut app, "another command holds the unlock");
    assert!(why.contains("Another command") && !why.contains("waited"), "{why}");
    drop(elsewhere);
    let folder = s.store().join("projects");
    let may_be_written = |mode| fs::set_permissions(&folder, Permissions::from_mode(mode)).expect("its mode");
    may_be_written(0o555);
    let halted = |app: &mut Asking| -> String {
        let said: Value =
            serde_json::from_str(&app.answer("POST", "/api/start/open", &by_its_password).body).expect("JSON");
        said["halted"].as_str().unwrap_or_else(|| panic!("a page cannot be written: {said}")).to_owned()
    };
    app.post("/api/privacy", &json!({"hidden": true}));
    let hidden = halted(&mut app);
    assert!(hidden.to_lowercase().contains("permission denied"), "why, there and then: {hidden}");
    for name in ["projects", "archive-move"] {
        assert!(!hidden.contains(name), "what is private is hidden: {hidden}");
    }
    let _ = fs::remove_file(s.installed_key(&s.store()));
    app.post("/api/privacy", &json!({"hidden": false}));
    let told = halted(&mut app);
    may_be_written(0o755);
    assert!(told.contains("projects/"), "which page it was: {told}");
}

#[test]
fn ac271h_what_git_says_of_an_unlock_that_stopped_is_told_with_no_page_s_name_while_what_is_private_is_hidden() {
    let s = locked_with_a_password();
    let page = s.store().join(PAGE);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    fs::write(s.store().join(".git/index.lock"), "").expect("another git at work");
    app.post("/api/privacy", &json!({"hidden": true}));
    let said = app.post("/api/start/open", &json!({ "password": PASSWORD }));
    let why = said["halted"].as_str().unwrap_or_else(|| panic!("git's index is taken: {said}"));
    assert!(why.contains("index.lock"), "git's own words: {why}");
    assert!(!why.contains("archive-move"), "{why}");
    assert!(page.exists());
}

#[test]
fn ac271h_where_git_s_reason_is_not_known_a_person_is_told_what_says_it() {
    let filter = "smudge filter git-crypt failed";
    for (reason, tells) in [(filter, filter), ("it is Thursday", UNLOCK)] {
        let s = locked_with_a_password();
        let git = s.root().join("git-that-stops");
        let does = format!(
            "case \" $* \" in *\" checkout-index \"*) echo \"fatal: {PAGE}: {reason}\" >&2; exit 128 ;; esac\nexec \"{}\" \"$@\"",
            on_path("git").display()
        );
        is_a_program(&git, &does);
        let s = s.with_env("PINAX_GIT", &git.display().to_string());
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        app.post("/api/privacy", &json!({"hidden": true}));
        let said = app.post("/api/start/open", &json!({ "password": PASSWORD }));
        let why = said["halted"].as_str().unwrap_or_else(|| panic!("git stopped: {said}"));
        assert!(why.contains(tells) && !why.contains("archive-move"), "{why}");
        let again = s.pinax(&["encrypt", "--unlock"]).code(1);
        assert!(again.stderr.contains(&format!("{PAGE}: {reason}")), "it goes on, and says it: {}", again.stderr);
    }
}

const CANCELLED: &str = r#"case " $* " in
    *" --decrypt "*)
        echo "gpg: public key decryption failed: Operation cancelled" >&2
        case " $* " in *" --status-fd=2 "*) echo "[GNUPG:] ERROR pkdecrypt_failed 83886179" >&2 ;; esac
        exit 2 ;;
esac
exec "$GPG_OF_THE_TEST" "$@""#;

#[test]
fn ac271g_a_gpg_key_that_did_not_open_a_store_is_told_apart_from_all_else_that_kept_it_shut() {
    let locked = || {
        let s = Sandbox::new().at(NOW);
        let fpr = s.gpg_locked_clone();
        (s, fpr)
    };
    let said = |s: &Sandbox, path: &str| {
        let web = s.serve_with(&[("PATH", path)]);
        web.asked_by(s).post("/api/start/open", &json!("gpg"))
    };
    let path = std::env::var("PATH").expect("PATH");
    let nothing_changed = |s: &Sandbox| assert!(!s.installed_key(&s.store()).exists(), "no key is left");

    let (s, _) = locked();
    let why = said(&s, &s.path_without("git-crypt"));
    assert!(why["refused"].as_str().is_some_and(|why| why.contains("git-crypt")), "git-crypt is not here: {why}");
    nothing_changed(&s);

    let hooks = s.store().join(".git/hooks");
    fs::remove_dir_all(&hooks).expect("no hooks");
    fs::write(&hooks, "a file where the hooks go").expect("a file");
    let why = said(&s, &path);
    assert!(why["refused"].as_str().is_some_and(|why| why.contains("hooks")), "a hook cannot be installed: {why}");
    nothing_changed(&s);

    let (s, _) = locked();
    let gpg = s.root().join("gpg-cancelled");
    is_a_program(&gpg, &CANCELLED.replace("$GPG_OF_THE_TEST", &on_path("gpg").display().to_string()));
    let s = s.with_env("PINAX_GPG", &gpg.display().to_string());
    let why = said(&s, &path);
    assert!(why["refused"].as_str().is_some_and(|why| why.contains("Operation cancelled")), "nobody typed it: {why}");
    nothing_changed(&s);

    let (s, fpr) = locked();
    let its_key = s.store().join(RECIPIENTS).join(format!("{fpr}.gpg"));
    fs::write(&its_key, "no message of gpg's").expect("a file gpg cannot open");
    let why = said(&s, &path);
    assert!(why["unopened"].as_str().is_some_and(|why| why.contains("gpg could not decrypt")), "the key: {why}");
    nothing_changed(&s);

    fs::write(&its_key, s.foreign_recipient(&fpr)).expect("the key of another store, for the same person");
    let why = said(&s, &path);
    assert!(why["unopened"].as_str().is_some_and(|why| why.contains("another store")), "another's key: {why}");
    nothing_changed(&s);
}

fn brought_from(app: &mut Asking, address: &str, place: &str) -> Value {
    let begun = app.post("/api/start/bring", &json!({"address": address, "place": place}));
    assert!(begun["settled"].is_string(), "it is on its way: {begun}");
    loop {
        let became = app.answer("GET", "/api/start/brought", "");
        if became.status == 200 {
            return serde_json::from_str(&became.body).expect("what became of it");
        }
    }
}

#[test]
fn ac263b_a_place_that_wants_a_name_fails_at_once_and_no_program_asks_a_person_for_it() {
    let s = Sandbox::with_nothing_yet().without("PINAX_DIR").without("PINAX_NOW");
    let (asks, asked) = (s.root().join("askpass"), s.root().join("asked"));
    fs::write(&asks, format!("#!/bin/sh\necho \"$1\" >>'{}'\necho robin\n", asked.display()))
        .expect("a program that asks");
    fs::set_permissions(&asks, Permissions::from_mode(0o755)).expect("a program");
    let asks = asks.to_str().expect("UTF-8").to_owned();
    s.git_in(s.root(), &["config", "--global", "core.askPass", &asks]).ok();
    let web = s.serve_with(&[("GIT_ASKPASS", &asks), ("SSH_ASKPASS", &asks)]);
    let became = brought_from(&mut web.asked_by(&s), &a_place_that_wants_a_name(), "~/brains/mine");
    let says = became["unfetched"].as_str().unwrap_or_else(|| panic!("git's own words: {became}"));
    assert!(says.contains("could not read Username"), "{says}");
    assert!(!asked.exists(), "nobody was asked: {}", fs::read_to_string(&asked).unwrap_or_default());
    assert!(!s.home().join("brains").exists(), "nothing is left, nor the folder above it");
}

#[test]
fn ac263a_a_store_that_came_and_cannot_be_kept_leaves_nothing_nor_the_folders_above_it() {
    let s = an_origin_with_a_password().without("PINAX_DIR").without("PINAX_NOW");
    let template = s.root().join("no-hooks");
    fs::create_dir(&template).expect("a template");
    fs::write(template.join("hooks"), "a file where the hooks go").expect("a file");
    s.git_in(s.root(), &["config", "--global", "init.templateDir", template.to_str().expect("UTF-8")]).ok();
    let web = s.serve(&[]);
    let origin = s.root().join("origin");
    let became = brought_from(&mut web.asked_by(&s), origin.to_str().expect("UTF-8"), "~/brains/of/mine");
    assert!(became["refused"].is_string(), "its hooks cannot be installed: {became}");
    assert!(!s.home().join("brains").exists(), "nothing is left, nor the folders above it");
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
