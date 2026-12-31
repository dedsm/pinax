#![cfg(target_os = "linux")]

use std::fs;
use std::net::TcpListener;

use pinax_spec::changing::commits;
use pinax_spec::closed::{BRAIN_LOCKED, SECRET, locked_with_a_key_file};
use pinax_spec::first_start::{
    CHOOSE, OPEN_ONE, READY, Stick, TO_THE_DAY, WELCOME, asks_to_make, makes_it_with_a_key_file, opens_what_is_advanced,
};
use pinax_spec::meeting_open::{EMPTY, ONE, TODAY, meeting, saved_with};
use pinax_spec::newest::{NEW, NEWER};
use pinax_spec::session_beside::{self, NOW, PLANNER, SHOW, START, stored};
use pinax_spec::updating::NEXT;
use pinax_spec::waiting::{at, field, named, page_text, script, text_of, the_page, the_session};
use pinax_spec::walking::{step, step_that_complains};
use pinax_spec::workload::project;
use pinax_spec::{APP, Client, Desk, RESOURCES, Sandbox, bin, path_of_meeting};
use serde_json::{Value, json};

const THE_DAY: &str = "Wednesday 9 December";

const AGAIN: &str = "Start it again";

const FOLDER: &str = "home/.config/pinax-app";

fn a_store() -> Sandbox {
    stored(Sandbox::new().at(NOW))
}

#[track_caller]
fn opens(app: &mut Client, page: &str) {
    app.follow(page);
    app.offers("heading", page);
}

#[track_caller]
fn sized(app: &mut Client, desk: &Desk<'_>, key: &str, is_it: fn(i64, i64) -> bool) {
    let was = app.waits_for(script("innerWidth"), "a width", serde_json::Value::is_i64).as_i64().expect("a width");
    desk.presses(key);
    app.waits_for(script("innerWidth"), &format!("another than {was} by {key}"), |is| {
        is_it(is.as_i64().expect("a width"), was)
    });
}

fn serves(origin: &str) -> bool {
    let port = origin.rsplit(':').next().and_then(|port| port.parse::<u16>().ok()).expect("a port");
    std::net::TcpStream::connect(("127.0.0.1", port)).is_ok()
}

fn kept(s: &Sandbox) -> Vec<Value> {
    let held = fs::read_dir(s.root().join(FOLDER)).expect("the app's folder");
    let files: Vec<_> = held.map(|file| file.expect("a file").path()).collect();
    assert_eq!(files.len(), 1, "one file: {files:?}");
    let held: Value = serde_json::from_slice(&fs::read(&files[0]).expect("a file")).expect("JSON");
    held.as_object().expect("values by name").values().cloned().collect()
}

#[test]
fn ac224a_its_window_shows_the_day_of_the_store_a_terminal_reaches_with_no_key_or_address() {
    let s = a_store().without("PINAX_DIR");
    let store = s.store().display().to_string();
    let shell = s.program("a-shell", &format!("echo 'Welcome back'\nexport PINAX_DIR='{store}'\nexec sh \"$@\""));
    let desk = s.desk();
    let mut app = desk.opens_with(&[("SHELL", &shell.display().to_string())]);
    step(&mut app, "the day is there", |app| {
        app.offers("heading", THE_DAY);
        app.shows(PLANNER);
    });
    app.has(text_of("location.hash"), "");
    let title = desk.title();
    let shown = app.waits_for(page_text(), "the day", |text| text.contains(PLANNER));
    for said in [title.as_str(), shown.as_str()] {
        assert!(!said.contains("127.0.0.1") && !said.contains("http"), "{said}");
    }
    assert!(title.contains("Pinax"), "{title}");
    app.closes();
}

#[test]
fn ac224a_the_store_the_settings_name_is_the_app_s() {
    let s = a_store().without("PINAX_DIR").without("PINAX_NOW");
    s.write_local(&format!("store = '{}'\n", s.store().display()));
    let desk = s.desk();
    let mut app = desk.opens();
    app.offers("link", "Pinax");
    app.does("void location.assign('/projects/x.md')");
    app.offers("heading", PLANNER);
    app.closes();
}

#[test]
fn ac224a_what_is_set_where_a_terminal_alone_reads_it_is_the_app_s_too() {
    let s = a_store().without("PINAX_DIR");
    let zsh = s.shell("command -v zsh", &[]).ok().stdout.trim().to_owned();
    let settings = s.home().join(".zshrc");
    fs::write(
        &settings,
        format!("echo 'Welcome back' >&2\nprintf 'a title'\nexport PINAX_DIR='{}'\n", s.store().display()),
    )
    .expect("zsh's settings");
    let desk = s.desk_with(&s.program("pinax-here", &format!("exec '{}' \"$@\"", bin().display())));
    let mut app = desk.opens_with(&[("SHELL", &zsh)]);
    app.offers("heading", THE_DAY);
    app.shows(PLANNER);
    app.closes();
    s.program(
        "pinax-here",
        "echo 'the tide is out' >&2
exit 1",
    );
    let mut app = desk.opens_with(&[("SHELL", &zsh)]);
    app.offers("heading", "Pinax did not start");
    app.shows("the tide is out");
    app.gone("Welcome back");
    app.closes();
}

#[test]
fn ac224b_started_while_it_is_open_it_brings_its_window_to_the_front_and_starts_nothing() {
    let s = a_store();
    let desk = s.desk_with(
        &s.program("pinax-here", &format!("echo \"$*\" >> \"$HOME/started\"\nexec '{}' \"$@\"", bin().display())),
    );
    let mut app = desk.opens();
    opens(&mut app, PLANNER);
    app.does("globalThis.isTheSamePage = true");
    desk.puts_it_away();
    desk.starts_it_again().ok();
    desk.is_there();
    let has_the_focus = || script("document.hasFocus()").called("whether the window has the focus");
    app.has(has_the_focus(), true);
    app.has("globalThis.isTheSamePage", true);
    let _covered = desk.covers_it();
    app.has(has_the_focus(), false);
    desk.starts_it_again().ok();
    app.has(has_the_focus(), true);
    app.stands_still();
    app.closes();
    assert_eq!(fs::read_to_string(s.home().join("started")).expect("what was started"), "web\n");
}

const SLOW_TO_COMMIT: &str = "case \" $* \" in *\" commit\"*) [ ! -p \"$HOME/begun\" ] || { echo > \"$HOME/begun\"; read -r _ < \"$HOME/goes-on\"; } ;; esac
exec git \"$@\"";

#[test]
fn ac224c_closed_during_a_change_it_waits_for_it_and_nothing_runs_on_but_the_sessions() {
    let s = Sandbox::new().at(NOW).with_hc();
    let slow = s.program("slow-git", SLOW_TO_COMMIT).display().to_string();
    let s = s.with_env("PINAX_GIT", &slow);
    s.hooked_store();
    s.write("projects/x.md", &project(PLANNER, &[]));
    s.commit_all("begun");
    let desk = s.desk();
    let mut app = desk.opens();
    opens(&mut app, PLANNER);
    app.choose("button", START);
    app.shows("ready");
    let origin = app.serves();
    s.shell("mkfifo \"$HOME/begun\" \"$HOME/goes-on\"", &[]).ok();
    let before = commits(&s);
    app.choose("button", "Put in focus");
    s.shell("timeout 20 sh -c 'read -r _ < \"$HOME/begun\"'", &[]).ok();
    desk.presses("ctrl+w");
    app.shuts_its_window();
    assert_eq!(commits(&s), before, "the change is still being made");
    s.shell("timeout 20 sh -c 'echo > \"$HOME/goes-on\"'", &[]).ok();
    app.is_over();
    assert!(!serves(&origin), "`pinax web` ended");
    assert_eq!((commits(&s), s.git(&["status", "--porcelain"]).ok().stdout), (before + 1, String::new()));
    assert!(s.read("projects/x.md").contains("\nattention: focus\n"), "{}", s.read("projects/x.md"));
    assert_eq!(s.terminals()[0]["state"], "live");
}

#[test]
fn ac224c_started_again_while_it_waits_for_a_change_it_opens_once_that_is_made() {
    let s = Sandbox::new().at(NOW);
    let slow = s.program("slow-git", SLOW_TO_COMMIT).display().to_string();
    let s = s.with_env("PINAX_GIT", &slow);
    s.hooked_store();
    s.write("projects/x.md", &project(PLANNER, &[]));
    s.commit_all("begun");
    let desk = s.desk();
    let mut app = desk.opens();
    opens(&mut app, PLANNER);
    s.shell("mkfifo \"$HOME/begun\" \"$HOME/goes-on\"", &[]).ok();
    let before = commits(&s);
    app.choose("button", "Put in focus");
    s.shell("timeout 20 sh -c 'read -r _ < \"$HOME/begun\"'", &[]).ok();
    desk.presses("ctrl+w");
    app.shuts_its_window();
    desk.starts_it_again().ok();
    app.has_a_window_again();
    app.offers("heading", "Pinax is starting");
    assert_eq!(commits(&s), before, "the change is still being made");
    s.shell("timeout 20 sh -c 'echo > \"$HOME/goes-on\"'", &[]).ok();
    app.offers("heading", THE_DAY);
    assert_eq!(commits(&s), before + 1);
    app.closes();
}

#[test]
fn ac224c_closed_while_the_person_s_shell_still_starts_it_ends_and_starts_nothing() {
    let s = a_store();
    let bash = s.shell("command -v bash", &[]).ok().stdout.trim().to_owned();
    let holds = "flock \"$HOME/held\" sh -c 'echo > \"$HOME/begun\"; cat \"$HOME/goes-on\"'\n";
    fs::write(s.home().join(".bash_profile"), holds).expect("bash's settings");
    s.shell("mkfifo \"$HOME/begun\" \"$HOME/goes-on\"", &[]).ok();
    let desk = s.desk_with(&s.program("pinax-here", "echo started > \"$HOME/started\""));
    let mut app = desk.opens_with(&[("SHELL", &bash)]);
    app.offers("heading", "Pinax is starting");
    s.shell("timeout 20 sh -c 'read -r _ < \"$HOME/begun\"'", &[]).ok();
    app.closes();
    s.shell("timeout 20 flock \"$HOME/held\" true", &[]).ok();
    assert!(!s.home().join("started").exists(), "nothing is left to start it");
}

#[test]
fn ac224c_ac224d_what_the_person_s_shell_leaves_running_holds_neither_the_window_s_words_nor_its_end() {
    let s = a_store();
    let bash = s.shell("command -v bash", &[]).ok().stdout.trim().to_owned();
    let leaves = "flock \"$HOME/held\" cat \"$HOME/goes-on\" &\nsetsid cat \"$HOME/goes-on\" &\n";
    fs::write(s.home().join(".bash_profile"), leaves).expect("bash's settings");
    s.shell("mkfifo \"$HOME/goes-on\"", &[]).ok();
    let desk =
        s.desk_with(&s.program("pinax-here", &format!("echo $$ > \"$HOME/pid\"\nexec '{}' \"$@\"", bin().display())));
    let mut app = desk.opens_with(&[("SHELL", &bash)]);
    app.offers("heading", THE_DAY);
    step_that_complains(&mut app, "it says that Pinax stopped", &["ERR_"], |app| {
        s.shell("kill -9 $(cat \"$HOME/pid\")", &[]).ok();
        app.offers("heading", "Pinax has stopped");
    });
    step_that_complains(&mut app, "and starts it again", &["ERR_"], |app| {
        app.choose("button", AGAIN);
        app.offers("heading", THE_DAY);
    });
    desk.presses("ctrl+w");
    app.ends();
    s.shell("timeout 20 flock \"$HOME/held\" true", &[]).ok();
    s.shell("timeout 20 sh -c 'echo > \"$HOME/goes-on\"'", &[]).ok();
}

#[test]
fn ac224a_a_shell_that_prints_each_command_before_it_runs_says_its_variables_all_the_same() {
    let s = a_store().without("PINAX_DIR");
    let bash = s.shell("command -v bash", &[]).ok().stdout.trim().to_owned();
    let settings =
        format!("export PINAX_DIR='{}'\ntrap 'printf \"%s\\n\" \"$BASH_COMMAND\"' DEBUG\n", s.store().display());
    fs::write(s.home().join(".bash_profile"), settings).expect("bash's settings");
    let desk = s.desk();
    let mut app = desk.opens_with(&[("SHELL", &bash)]);
    app.offers("heading", THE_DAY);
    app.shows(PLANNER);
    app.closes();
}

#[test]
fn ac224d_a_shell_that_says_nothing_or_never_ends_does_not_keep_the_store_away() {
    let s = a_store();
    let desk = s.desk();
    for shell in ["exit 1", "exec cat \"$HOME/goes-on\""] {
        let shell = s.program("a-shell", shell).display().to_string();
        s.shell("rm -f \"$HOME/goes-on\"; mkfifo \"$HOME/goes-on\"", &[]).ok();
        let mut app = desk.opens_with(&[("SHELL", &shell)]);
        app.offers("heading", THE_DAY);
        app.closes();
    }
}

#[test]
fn ac224c_ac247b_it_asks_before_it_drops_what_is_written_and_not_kept() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", EMPTY))]);
    let desk = s.desk();
    let mut app = desk.opens();
    app.offers("link", "Pinax");
    app.does(&format!("void location.assign('/{path}')"));
    let notes = at("main textarea[aria-label=\"Notes\"]:visible");
    app.focuses(&notes);
    app.type_on(&notes, "Ask the harbour");
    desk.presses("ctrl+w");
    desk.asks();
    desk.presses("Return");
    app.has_value(&notes, "Ask the harbour");
    step(&mut app, "the question took the focus from the notes, which keeps them", |app| app.shows("Saved"));
    app.focuses(&notes);
    app.type_on(&notes, " and the pilot");
    desk.presses("ctrl+w");
    desk.asks();
    desk.presses("Tab");
    desk.presses("Return");
    app.is_over();
}

#[test]
fn ac224d_when_pinax_stops_under_what_is_written_it_says_so_and_loaded_again_it_starts_it() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", EMPTY))]);
    let desk =
        s.desk_with(&s.program("pinax-here", &format!("echo $$ > \"$HOME/pid\"\nexec '{}' \"$@\"", bin().display())));
    let mut app = desk.opens();
    app.offers("link", "Pinax");
    app.does(&format!("void location.assign('/{path}')"));
    let notes = at("main textarea[aria-label=\"Notes\"]:visible");
    app.focuses(&notes);
    app.type_on(&notes, "Ask the harbour");
    step_that_complains(&mut app, "the page is kept open for what is written", &["ERR_"], |app| {
        s.shell("kill -9 $(cat \"$HOME/pid\")", &[]).ok();
        desk.asks();
        desk.presses("Return");
        app.has_value(&notes, "Ask the harbour");
    });
    step_that_complains(&mut app, "loaded again it says that Pinax stopped", &["ERR_"], |app| {
        desk.presses("ctrl+r");
        desk.asks();
        desk.presses("Tab");
        desk.presses("Return");
        app.offers("heading", "Pinax has stopped");
    });
    step_that_complains(&mut app, "and starts it again", &["ERR_"], |app| {
        app.choose("button", AGAIN);
        app.offers("link", "Pinax");
    });
    app.closes();
}

#[test]
fn ac224d_without_pinax_the_window_says_so_and_starts_it_again() {
    let s = a_store();
    let pinax = s.root().join("not-there");
    let desk = s.desk_with(&pinax);
    let mut app = desk.opens();
    let again = named("button", AGAIN);
    step(&mut app, "pinax is not found", |app| {
        app.offers("heading", "Pinax was not found");
        app.shows(&pinax.display().to_string());
        app.has_the_focus(&again);
    });
    std::os::unix::fs::symlink(s.program("pinax-here", "echo 'pinax: the <b>tide</b> is out' >&2\nexit 1"), &pinax)
        .expect("there");
    step(&mut app, "it ends before it says its address", |app| {
        app.press_on(&again, "Enter");
        app.offers("heading", "Pinax did not start");
        app.shows("pinax: the <b>tide</b> is out");
    });
    s.shell("mkfifo \"$HOME/goes-on\"", &[]).ok();
    let slow = "read -r _ < \"$HOME/goes-on\"\n\"$PINAX\" \"$@\" &\necho $! > \"$HOME/pid\"\nwait $!\necho 'pinax: the tide took it' >&2";
    s.program("pinax-here", &format!("PINAX='{}'\n{slow}", bin().display()));
    step(&mut app, "it takes its time", |app| {
        app.choose("button", AGAIN);
        app.offers("heading", "Pinax is starting");
        app.gone(AGAIN);
    });
    step(&mut app, "it starts", |app| {
        s.shell("timeout 20 sh -c 'echo > \"$HOME/goes-on\"'", &[]).ok();
        app.offers("heading", THE_DAY);
        app.shows(PLANNER);
    });
    step_that_complains(&mut app, "it ends while the window is open", &["ERR_"], |app| {
        s.shell("kill -9 $(cat \"$HOME/pid\")", &[]).ok();
        app.offers("heading", "Pinax has stopped");
        app.shows("pinax: the tide took it");
        app.offers("button", AGAIN);
        app.gone(PLANNER);
    });
    s.program("pinax-here", &format!("exec '{}' \"$@\"", bin().display()));
    step_that_complains(&mut app, "and it starts again", &["ERR_"], |app| {
        app.choose("button", AGAIN);
        app.offers("heading", THE_DAY);
    });
    app.closes();
    s.program("pinax-here", "exit 1");
    let mut app = desk.opens();
    app.offers("heading", "Pinax did not start");
    app.shows("It did not say why.");
    app.closes();
}

const LINKS: &str =
    "\n[The tide tables](https://tides.example/today)\n\n[Write to the harbour](mailto:harbour@example.org)\n";

const NO_FILE: &str = "Not allowed to load local resource: file:";

const LINK: &str = "((says) => [...document.querySelectorAll('main a')].find((at) => at.textContent === says))";

const TRIES: &str = "async () => {
    const isGiven = (said) => { if (said !== 'granted') throw { name: said } }
    const place = (yes, no) => navigator.geolocation.getCurrentPosition(yes, ({ code }) => no({ name: code }))
    const asks = {
        camera: () => navigator.mediaDevices.getUserMedia({ video: true }), microphone: () => navigator.mediaDevices.getUserMedia({ audio: true }),
        screen: () => navigator.mediaDevices.getDisplayMedia(), screens: () => getScreenDetails(), place: () => new Promise(place),
        notices: async () => isGiven(await Notification.requestPermission()), idle: async () => isGiven(await IdleDetector.requestPermission()),
        midi: () => navigator.requestMIDIAccess({ sysex: true }), awake: () => navigator.wakeLock.request() }
    const said = {}
    for (const [name, ask] of Object.entries(asks)) said[name] = await ask().then(() => 'given', (why) => why.name)
    await navigator.clipboard.writeText('the rope')
    said.clipboard = await navigator.clipboard.readText()
    const names = ['geolocation', 'notifications', 'camera', 'microphone', 'midi', 'local-fonts', 'clipboard-read', 'clipboard-write',
        'persistent-storage', 'idle-detection', 'window-management', 'storage-access', 'background-sync', 'accelerometer', 'screen-wake-lock',
        'display-capture', 'payment-handler', 'captured-surface-control', 'keyboard-lock', 'pointer-lock', 'local-network-access']
    said.has = []
    for (const name of names) if ((await navigator.permissions.query({ name })).state === 'granted') said.has.push(name)
    said.reaches = ['require', 'process', 'module', 'electron', 'Buffer'].filter((name) => name in globalThis)
    return said
}";

#[test]
fn ac224e_a_link_to_another_place_opens_in_the_browser_and_a_page_reaches_nothing_of_the_computer() {
    let s = a_store();
    s.write("projects/tides.md", &(project("Tide watch", &[]) + LINKS));
    let desk = s.desk();
    let mut app = desk.opens();
    opens(&mut app, "Tide watch");
    let here = app.waits_for(text_of("location.href"), "a page of pinax web", |at| at.starts_with("http://127.0.0.1"));
    let opened = |app: &mut Client, wanted: &[&str]| {
        let told = s.home().join("opened");
        let said =
            move |_| fs::read_to_string(&told).unwrap_or_default().lines().map(str::to_owned).collect::<Vec<_>>();
        app.waits_for(script("0").called("what the browser was given").map(said), &format!("{wanted:?}"), |had| {
            *had == wanted
        });
    };
    let (tides, mail) = ("https://tides.example/today", "mailto:harbour@example.org");
    let other = TcpListener::bind("127.0.0.1:0").expect("another program that serves");
    let other = format!("http://{}/", other.local_addr().expect("its address"));
    let others = [other.as_str(), "http://127.0.0.1:1@tides.example/", "http://tides.example/"];
    let mut given = vec![tides, mail];
    let words = app.its_page_is_run_with();
    assert!(
        words.iter().any(|word| word == "--enable-sandbox"),
        "its page is to be in the engine's sandbox: {words:?}"
    );
    step(&mut app, "a link to another place", |app| {
        app.does(&format!("{LINK}('The tide tables').focus()"));
        desk.presses("Return");
        opened(app, &[tides]);
        app.does(&format!("{LINK}('Write to the harbour').focus()"));
        desk.presses("Return");
        opened(app, &[tides, mail]);
        app.has(text_of("location.href"), here.as_str());
    });
    step_that_complains(&mut app, "what is no link, and what no browser opens", &[NO_FILE], |app| {
        app.does(
            "void open('file:///etc/passwd'); void open('data:text/html,no'); void open('vscode://file/etc/passwd')",
        );
        for to in ["file:///etc/passwd", "vscode://file/etc/passwd", "pinax-app:again"] {
            app.does(&format!("void (location.href = '{to}')"));
        }
        for to in &others {
            for goes in [format!("void open('{to}')"), format!("void (location.href = '{to}')")] {
                app.does(&goes);
                given.push(to);
                opened(app, &given);
            }
        }
        app.has(text_of("location.href"), here.as_str());
        app.waits_for(page_text(), "the page it was", |text| text.contains("Write to the harbour"));
    });
    step_that_complains(&mut app, "a page of its own opened apart is shown in the window", &[NO_FILE], |app| {
        app.does("void open('/projects/x.md')");
        app.offers("heading", PLANNER);
    });
    step_that_complains(&mut app, "what a page asks for", &[NO_FILE], |app| {
        app.has(
            script(&format!("({TRIES})()")).called("what a page is given"),
            json!({"camera": "NotAllowedError", "microphone": "NotAllowedError", "screen": "NotAllowedError", "screens": "NotAllowedError",
                "place": 1, "notices": "denied", "idle": "denied", "midi": "NotAllowedError", "awake": "NotAllowedError",
                "clipboard": "the rope", "has": ["clipboard-read", "clipboard-write"], "reaches": []}),
        );
    });
    app.closes();
    let opened = fs::read_to_string(s.home().join("opened")).expect("what the browser was given");
    assert_eq!(opened.lines().collect::<Vec<_>>(), given);
}

#[test]
fn ac224e_ac224j_it_asks_for_the_engine_s_sandbox_and_opens_nothing_where_none_is_given() {
    let s = a_store();
    let desk = s.desk_with(&s.program("pinax-here", "echo started > \"$HOME/started\""));
    let (ended_by, said) = desk.starts_it_as_a_menu_does();
    assert!(
        ended_by.is_some() && said.to_lowercase().contains("sandbox"),
        "expected it to end for want of one: {said}"
    );
    assert!(!s.home().join("started").exists(), "and to start nothing");
}

#[test]
fn ac224f_it_keeps_the_size_and_place_of_its_window_and_no_word_of_the_store() {
    let s = a_store();
    s.write("projects/secret.md", &(project("Quicksilver", &[]) + "\nA word such as marmalade.\n"));
    let desk = s.desk();
    let mut app = desk.opens();
    opens(&mut app, "Quicksilver");
    app.shows("marmalade");
    app.does("void caches?.open('marmalade').then((held) => held.put('/kept', new Response('marmalade')))");
    app.does("localStorage.setItem('kept', 'marmalade'); document.cookie = 'kept=marmalade; max-age=9999'");
    app.does("void indexedDB.open('marmalade')");
    desk.puts_it_at((210, 95), (901, 702));
    app.waits_for(script("innerWidth"), "narrower, as it was made", |wide| {
        wide.as_i64().is_some_and(|wide| wide <= 901)
    });
    app.closes();
    let mut places = Vec::new();
    for _ in 0..3 {
        let mut app = desk.opens();
        app.offers("heading", THE_DAY);
        app.has(script("[localStorage.kept, document.cookie]").called("what an earlier run kept"), json!([null, ""]));
        places.push(desk.place());
        app.closes();
        let kept = kept(&s);
        assert!(kept.iter().all(|value| value.is_number() || value.is_boolean()), "a size and a place alone: {kept:?}");
    }
    let is_near = |place: &Vec<i32>| place.iter().zip([210, 95, 901, 702]).all(|(is, was)| (is - was).abs() <= 10);
    assert!(places.iter().all(is_near) && places[1] == places[2], "where it was left, each time: {places:?}");
    let words = ["Quicksilver", "secret.md", "marmalade", "127.0.0.1"];
    let found = words.map(|word| {
        s.shell("grep -rlaF --exclude-dir=store --exclude-dir=app -- \"$WORD\" \"$TMPDIR/\"; true", &[("WORD", word)])
            .ok()
            .stdout
    });
    assert_eq!(found, ["", "", "", ""], "no word of the store on the disk");
}

#[test]
fn ac224g_the_session_s_program_gets_the_keys_and_elsewhere_they_are_the_window_s() {
    let s = session_beside::store();
    session_beside::machine(&s, "agent = \"raw-agent\"");
    let desk = s.desk();
    let mut app = desk.opens();
    opens(&mut app, PLANNER);
    app.does("globalThis.isTheSamePage = true");
    step(&mut app, "in a session they reach the program", |app| {
        app.choose("button", START);
        app.shows("half caf");
        app.type_on(&the_session(), "ab");
        app.shows("columns");
        for key in ["ctrl+t", "ctrl+n", "ctrl+w", "ctrl+l", "ctrl+r", "ctrl+shift+n"] {
            app.has_the_focus(&the_session());
            desk.presses(key);
        }
        app.shows("^T^N^W^L^R^N");
        app.has("globalThis.isTheSamePage", true);
    });
    step(&mut app, "what is copied is pasted into it", |app| {
        app.does("void navigator.clipboard.writeText('rope')");
        app.has(script("navigator.clipboard.readText()").called("the clipboard"), "rope");
        app.has_the_focus(&the_session());
        desk.presses("ctrl+shift+v");
        app.shows("^Nrope");
    });
    step(&mut app, "beside the session they are the window's", |app| {
        app.focuses(&named("button", "Put in focus"));
        sized(app, &desk, "ctrl+minus", |is, was| is > was);
        sized(app, &desk, "ctrl+0", |is, was| is < was);
        app.has("globalThis.isTheSamePage", true);
    });
    step(&mut app, "elsewhere they change the size and load the page again", |app| {
        app.choose("button", session_beside::HIDE);
        app.offers("button", SHOW);
        app.focuses(&the_page());
        sized(app, &desk, "ctrl+minus", |is, was| is > was);
        sized(app, &desk, "ctrl+0", |is, was| is < was);
        sized(app, &desk, "ctrl+plus", |is, was| is < was);
        sized(app, &desk, "ctrl+equal", |is, was| is < was);
        desk.presses("ctrl+r");
        app.has("globalThis.isTheSamePage === undefined", true);
        app.offers("heading", PLANNER);
    });
    app.closes();
    assert_eq!(s.terminals()[0]["state"], "live");
}

#[test]
fn ac224g_on_a_mac_its_menu_has_the_keys_of_any_app() {
    let s = a_store();
    let said = s.desk().its_keys_on_a_mac().to_lowercase();
    let of_any_app = [("undo", "z"), ("cut", "x"), ("copy", "c"), ("paste", "v"), ("selectall", "a"), ("quit", "q")];
    let of_the_window = [("close", "w"), ("reload", "r"), ("zoomin", "plus"), ("zoomout", "-"), ("resetzoom", "0")];
    for (role, key) in of_any_app.into_iter().chain(of_the_window) {
        let line = format!("{role} commandorcontrol+{key}");
        assert!(said.lines().any(|has| has == line), "{line} in:\n{said}");
    }
}

#[test]
fn ac238a_ac238b_ac238e_ac271d_with_no_store_it_makes_one_and_the_system_s_own_window_is_asked_for_each_place() {
    let s = Sandbox::new().without("PINAX_DIR").without("PINAX_NOW");
    let brain = fs::canonicalize(s.home()).expect("the home").join("brain");
    fs::create_dir(&brain).expect("an empty folder");
    s.write_local(&format!("[stores.\"{}\".hooks]\nwarm = \"off\"\n", brain.display()));
    let desk = s.desk();
    let mut app = desk.opens();
    step(&mut app, "so is the place of a brain that is brought here", |app| {
        app.offers("heading", WELCOME);
        app.choose("button", OPEN_ONE);
        app.has_value(&field("Keep it in"), "~/pinax");
        app.choose("button", "Choose a folder…");
        desk.is_shown_a_folder("Choose a folder for your brain", &brain);
        app.has_value(&field("Keep it in"), "~/brain");
        app.choose("button", "Back");
    });
    step(&mut app, "a folder is chosen in the system's own window", |app| {
        asks_to_make(app, CHOOSE);
        opens_what_is_advanced(app, "~/pinax");
        app.choose("button", "Choose a folder…");
        desk.is_shown_a_folder("Choose a folder for your brain", &brain);
        app.has_value(&field("Folder"), "~/brain");
        app.shows("The folder brain, in your home folder.");
    });
    step(&mut app, "a window that is shut chooses nothing", |app| {
        makes_it_with_a_key_file(app);
        app.gone("Where to save it");
        app.choose("button", "Save the copy…");
        desk.shuts_the_window_that_asks("Save a copy of your key");
        app.offers("button", "Save the copy…");
        app.gone("The copy could not be saved");
    });
    let stick = Stick::put_in();
    step(&mut app, "the copy goes where it is said there", |app| {
        app.choose("button", "Save the copy…");
        desk.is_told_where_to_save("Save a copy of your key", &stick.at().join("pinax.key"));
        app.offers("heading", "The copy is good");
        app.shows("On the USB stick BLUE STICK");
        app.choose("button", "Go on");
        app.offers("heading", READY);
        app.choose("button", TO_THE_DAY);
        app.offers("link", "Pinax");
    });
    app.closes();
    assert!(fs::read_to_string(s.local_toml()).expect("the settings").starts_with("store = \"~/brain\"\n"));
    let mut app = desk.opens();
    app.offers("link", "Pinax");
    app.gone(WELCOME);
    app.closes();
}

#[test]
fn ac263c_the_system_s_own_window_asks_for_the_key_file_of_a_locked_store() {
    let (s, key) = locked_with_a_key_file();
    let desk = s.desk();
    let mut app = desk.opens();
    step(&mut app, "the window shut opens nothing", |app| {
        app.offers("heading", BRAIN_LOCKED);
        app.choose("button", "Use the key file…");
        desk.shuts_the_window_that_asks("Open File");
        app.offers("button", "Use the key file…");
        app.gone("Your brain could not be opened");
    });
    step(&mut app, "the key chosen there opens it, and the day is there", |app| {
        app.choose("button", "Use the key file…");
        desk.is_shown_a_file("Open File", std::path::Path::new(&key));
        app.offers("heading", THE_DAY);
        app.shows(SECRET);
    });
    app.closes();
}

#[test]
fn ac269c_the_app_tells_of_a_newer_pinax_as_a_browser_does_and_opens_its_page() {
    let s = a_store().with_curl();
    s.newest_is(NEWER);
    let desk = s.desk();
    let mut app = desk.opens();
    step(&mut app, "the day and the bar tell of it", |app| {
        app.offers("button", &format!("Pinax {NEWER} is out"));
        app.shows(&NEW[0].replace('`', ""));
    });
    step(&mut app, "and the button opens the page that says how it is had", |app| {
        app.choose("button", &format!("Pinax {NEWER} is out"));
        app.offers("heading", &format!("Pinax {NEWER} is out"));
        app.shows("the guide");
    });
    app.closes();
}

#[test]
fn ac270b_ac270c_updated_in_the_app_it_is_the_app_that_starts_again_and_opens_the_page() {
    let s = stored(Sandbox::new().at(NOW).with_the_next_released());
    s.installed_pinax().run(&["setup", "--yes", "--app"]).ok();
    let app_there = s.home().join(APP).join(RESOURCES).join("app");
    let desk = s.desk_of(app_there.clone());
    let mut app = desk.opens();
    step(&mut app, "the day and the bar have Update", |app| {
        app.offers("button", &format!("Update to {}", *NEXT));
        app.offers("button", "Update");
    });
    app.choose("button", "Privacy");
    app.pick("Hide what is private");
    app.offers("button", "Privacy, on");
    app.choose("button", "Update");
    app.starts_itself_again();
    step(&mut app, "the new one opens the page, and says what is of it", |app| {
        app.offers("heading", &format!("Pinax {}", *NEXT));
        app.shows(&format!("You have Pinax {} now", *NEXT));
        app.shows(&format!("The app, Claude Code's part and the reminders are of {} too.", *NEXT));
        app.has(text_of("location.pathname + location.hash"), "/computer");
        app.offers("button", "Privacy, on");
    });
    let manifest = fs::read_to_string(app_there.join("package.json")).expect("the app's manifest");
    assert!(manifest.contains(NEXT.as_str()), "{manifest}");
    app.follow("Pinax");
    app.offers("heading", THE_DAY);
    app.closes_the_one_it_started();
}
