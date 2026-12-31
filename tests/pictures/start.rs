use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use pinax_spec::closed::{
    BRAIN_LOCKED, NOT_ITS_PASSWORD, OPEN_IT, an_origin_with_a_key_file, an_origin_with_a_password,
};
use pinax_spec::first_start::{
    BRING_IT, BY_A_KEY_FILE, CHOOSE, IS_OPEN, MAKE_IT, MAKE_ONE, Online, READY, Stick, THERE_ALREADY, TO_THE_DAY,
    WELCOME, WHAT_OPENS, WHAT_PASSWORD, asks_for_an_address, asks_to_make, makes_it_with_a_key_file,
    opens_what_is_advanced, six_words,
};
use pinax_spec::typed::{OWN, PASSWORD};
use pinax_spec::{Client, Sandbox, Serving, on_path};

use crate::Draw;

const OF_ONES_OWN: &str = "nine grey herons at low tide";

fn a_computer() -> Sandbox {
    Sandbox::new().without("PINAX_DIR").without("PINAX_NOW").with_timers()
}

fn welcomed(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.offers("heading", WELCOME);
    client
}

fn asked_to_make(s: &Sandbox, web: &Serving<'_>, title: &str) -> Client {
    let mut client = welcomed(s, web);
    asks_to_make(&mut client, title);
    client
}

fn beside_a_key(names: &[&str], draws: impl FnOnce(&mut Client)) {
    let s = a_computer();
    for name in names {
        s.gpg_key(name);
    }
    let web = s.serve(&[]);
    draws(&mut asked_to_make(&s, &web, WHAT_OPENS));
}

fn is_offered_the_words_drawn(client: &mut Client) {
    six_words(client);
    client.does(
        "['marble', 'thicket', 'oboe', 'lantern', 'gravel', 'pickle'].forEach((word, at) =>
            (document.querySelectorAll('[aria-label=\"Six words\"] li')[at].firstChild.data = word))",
    );
    client.shows("thicket");
}

fn with_a_password(draws: impl FnOnce(&mut Client)) {
    let s = a_computer();
    let web = s.serve(&[]);
    draws(&mut asked_to_make(&s, &web, CHOOSE));
}

fn with_one_of_their_own(first: &str, again: &str, draws: impl FnOnce(&mut Client)) {
    with_a_password(|client| {
        client.choose("button", "Use one of my own");
        client.fill("Password", first);
        client.fill("The same again", again);
        draws(client);
    });
}

fn with_a_key_file(draws: impl FnOnce(&Sandbox, &mut Client)) {
    let s = a_computer();
    let web = s.serve(&[]);
    let mut client = asked_to_make(&s, &web, CHOOSE);
    opens_what_is_advanced(&mut client, "~/pinax");
    makes_it_with_a_key_file(&mut client);
    draws(&s, &mut client);
}

fn saves(client: &mut Client, at: &Path) {
    client.fill("Where to save it", &at.to_string_lossy());
    client.choose("button", "Save the copy");
}

fn reads(client: &mut Client, held: &str, as_if: &str) {
    client.does(&format!(
        "(() => {{
            const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
            while (texts.nextNode()) texts.currentNode.data = texts.currentNode.data.replaceAll({held:?}, {as_if:?});
        }})()"
    ));
}

fn is_seen_at_a_usual_place(client: &mut Client, stick: &Stick) {
    let folder = stick.at().parent().expect("where sticks are").display().to_string();
    reads(client, &folder, "/media/pat");
    client.gone(&folder);
}

fn saved_on_a_stick(goes_to: Option<&str>, shows: &str, draw: Draw<'_>) {
    with_a_key_file(|_, client| {
        let stick = Stick::put_in();
        let at = stick.at().join("pinax.key");
        if let Some(place) = goes_to {
            symlink(place, &at).expect("a stick that keeps nothing");
        }
        saves(client, &at);
        client.shows(shows);
        if goes_to.is_some() {
            client.fill("Where to save it", "/media/pat/BLUE STICK/pinax.key");
        }
        is_seen_at_a_usual_place(client, &stick);
        draw(client);
    });
}

pub fn first(draw: Draw<'_>) {
    let s = a_computer();
    let web = s.serve(&[]);
    draw(&mut welcomed(&s, &web));
}

fn missing(with_git: bool, shows: &str, draw: Draw<'_>) {
    let s = a_computer();
    let programs = s.path_without("git-crypt");
    if !with_git {
        fs::remove_file(Path::new(&programs).join("git")).expect("no git");
    }
    symlink(on_path("true"), Path::new(&programs).join("apt")).expect("a system with apt");
    let web = s.serve_with(&[("PATH", &programs)]);
    let mut client = welcomed(&s, &web);
    client.choose("button", MAKE_ONE);
    client.offers("heading", shows);
    draw(&mut client);
}

pub fn both_missing(draw: Draw<'_>) {
    missing(false, "Two programs are missing on this computer", draw);
}

pub fn one_missing(draw: Draw<'_>) {
    missing(true, "One program is missing on this computer", draw);
}

pub fn folder_there(draw: Draw<'_>) {
    let s = a_computer();
    let there = s.home().join("notes");
    fs::create_dir(&there).expect("a folder");
    fs::write(there.join("notes.txt"), "Ferry times\n").expect("a file in it");
    let web = s.serve(&[]);
    let mut client = asked_to_make(&s, &web, CHOOSE);
    is_offered_the_words_drawn(&mut client);
    opens_what_is_advanced(&mut client, "~/pinax");
    client.fill("Folder", "~/notes");
    client.choose("button", MAKE_IT);
    client.shows(THERE_ALREADY);
    draw(&mut client);
}

pub fn advanced(draw: Draw<'_>) {
    with_a_password(|client| {
        is_offered_the_words_drawn(client);
        opens_what_is_advanced(client, "~/pinax");
        draw(client);
    });
}

pub fn by_a_key_file(draw: Draw<'_>) {
    with_a_password(|client| {
        opens_what_is_advanced(client, "~/pinax");
        client.choose("checkbox", BY_A_KEY_FILE);
        client.shows("A key file opens it.");
        draw(client);
    });
}

pub fn gpg(draw: Draw<'_>) {
    beside_a_key(&["main"], |client| draw(client));
}

pub fn several_gpg_keys(draw: Draw<'_>) {
    beside_a_key(&["main", "work"], |client| draw(client));
}

pub fn beside_gpg(draw: Draw<'_>) {
    beside_a_key(&["main"], |client| {
        client.choose("button", "A password");
        is_offered_the_words_drawn(client);
        draw(client);
    });
}

pub fn six(draw: Draw<'_>) {
    with_a_password(|client| {
        is_offered_the_words_drawn(client);
        draw(client);
    });
}

pub fn own(draw: Draw<'_>) {
    with_one_of_their_own(OF_ONES_OWN, OF_ONES_OWN, |client| {
        client.shows("This one is hard to guess.");
        draw(client);
    });
}

pub fn differ(draw: Draw<'_>) {
    with_one_of_their_own(OF_ONES_OWN, "seven grey herons", |client| {
        client.choose("button", "Make my brain");
        client.shows("This is not the same as the first.");
        draw(client);
    });
}

pub fn weak(draw: Draw<'_>) {
    with_one_of_their_own("password1", "password1", |client| {
        client.shows("This password is easy to guess");
        draw(client);
    });
}

pub fn save(draw: Draw<'_>) {
    with_a_key_file(|_, client| draw(client));
}

pub fn still_here(draw: Draw<'_>) {
    with_a_key_file(|s, client| {
        saves(client, &s.home().join("pinax.key"));
        client.offers("heading", "The copy is good, but it is still on this computer");
        draw(client);
    });
}

pub fn good(draw: Draw<'_>) {
    saved_on_a_stick(None, "On the USB stick BLUE STICK", draw);
}

pub fn not_written(draw: Draw<'_>) {
    saved_on_a_stick(Some("/dev/full"), "The copy could not be saved", draw);
}

pub fn not_whole(draw: Draw<'_>) {
    saved_on_a_stick(Some("/dev/null"), "The copy is not good", draw);
}

fn made(s: &Sandbox, draws: impl FnOnce(&mut Client)) {
    let web = s.serve(&[]);
    let mut client = asked_to_make(s, &web, CHOOSE);
    six_words(&mut client);
    client.choose("button", MAKE_IT);
    client.offers("heading", READY);
    draws(&mut client);
}

pub fn ready(draw: Draw<'_>) {
    made(&a_computer(), |client| draw(client));
}

pub fn ready_for_both(draw: Draw<'_>) {
    let s = a_computer();
    s.home_dir(".gemini");
    made(&s, |client| draw(client));
}

pub fn ready_for_one(draw: Draw<'_>) {
    let s = a_computer();
    s.pinax(&["setup", "--yes", "--no-reminders"]).ok();
    made(&s, |client| draw(client));
}

pub fn ready_with_nothing_to_offer(draw: Draw<'_>) {
    let s = a_computer();
    s.pinax(&["setup", "--yes"]).ok();
    made(&s, |client| draw(client));
}

pub fn ready_named(draw: Draw<'_>) {
    let s = a_computer();
    s.forgets_who_commits(&["user.name", "user.email"]);
    let path = s.path_with_an_account(true);
    let s = s.with_env("PATH", &path);
    made(&s, |client| {
        let address = format!("{}@localhost", s.login());
        client.shows(&address);
        reads(client, &address, "robin@localhost");
        client.shows("carries the name Robin Vale and the address robin@localhost.");
        draw(client);
    });
}

pub fn not_started(draw: Draw<'_>) {
    let s = a_computer();
    s.timers().refuses();
    made(&s, |client| {
        client.choose("button", TO_THE_DAY);
        client.shows("The reminders could not be started");
        draw(client);
    });
}

pub fn none_connected(draw: Draw<'_>) {
    let s = a_computer();
    s.home_dir(".gemini");
    s.home_dir(".claude");
    fs::write(s.home().join(".claude/skills"), "not a folder").expect("a file in the way");
    s.home_dir(".gemini/config");
    fs::write(s.home().join(".gemini/config/plugins"), "not a folder").expect("a file in the way");
    s.timers().refuses();
    made(&s, |client| {
        client.choose("button", TO_THE_DAY);
        client.shows("Claude Code and Antigravity could not be connected");
        draw(client);
    });
}

pub fn ready_with_no_copy(draw: Draw<'_>) {
    with_a_key_file(|_, client| {
        client.choose("button", "Go on without a copy");
        client.offers("heading", READY);
        draw(client);
    });
}

fn elsewhere(s: Sandbox) -> Sandbox {
    s.without("PINAX_DIR").without("PINAX_NOW").with_timers()
}

fn asked_for_an_address(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = welcomed(s, web);
    asks_for_an_address(&mut client, "~/pinax");
    client
}

pub fn open_address(draw: Draw<'_>) {
    let s = a_computer();
    let web = s.serve(&[]);
    draw(&mut asked_for_an_address(&s, &web));
}

fn brought(s: &Sandbox, online: &Online, shows: &str, draw: impl FnOnce(&mut Client)) {
    let (by, ssh) = online.reached_by();
    let web = s.serve_with(&[(by, &ssh)]);
    let mut client = asked_for_an_address(s, &web);
    client.fill("Address", Online::ADDRESS);
    client.choose("button", BRING_IT);
    client.shows(shows);
    draw(&mut client);
}

pub fn open_bringing(draw: Draw<'_>) {
    let s = elsewhere(an_origin_with_a_password());
    let online = Online::of(&s);
    online.is_slow();
    brought(&s, &online, "Your brain is on its way", draw);
}

pub fn not_fetched(draw: Draw<'_>) {
    let s = a_computer();
    let online = Online::of(&s);
    online.lets_nobody_in();
    brought(&s, &online, "Your brain could not be brought here", draw);
}

fn brought_with_a_password(draw: impl FnOnce(&mut Client)) {
    let s = elsewhere(an_origin_with_a_password());
    brought(&s, &Online::of(&s), WHAT_PASSWORD, draw);
}

pub fn open_password(draw: Draw<'_>) {
    brought_with_a_password(|client| draw(client));
}

pub fn password_wrong(draw: Draw<'_>) {
    brought_with_a_password(|client| {
        client.fill("Password", "nine herons stole the plum jan");
        client.choose("button", OPEN_IT);
        client.shows(NOT_ITS_PASSWORD);
        draw(client);
    });
}

pub fn open_by_a_key_file(draw: Draw<'_>) {
    let s = elsewhere(an_origin_with_a_key_file().0);
    brought(&s, &Online::of(&s), "Use the key file…", draw);
}

pub fn open_done(draw: Draw<'_>) {
    brought_with_a_password(|client| {
        client.fill("Password", PASSWORD);
        client.choose("button", OPEN_IT);
        client.offers("heading", IS_OPEN);
        draw(client);
    });
}

fn locked_at_home(s: &Sandbox) -> String {
    let home = s.home().join("pinax");
    let (from, to) = (s.root().join("origin").display().to_string(), home.display().to_string());
    s.pinax(&["clone", &from, &to]).ok();
    to
}

pub fn locked_here(draw: Draw<'_>) {
    let s = elsewhere(an_origin_with_a_password());
    locked_at_home(&s);
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.offers("heading", BRAIN_LOCKED);
    draw(&mut client);
}

pub fn open_other_ways(draw: Draw<'_>) {
    let (s, _) = an_origin_with_a_key_file();
    let origin = s.root().join("origin");
    let fpr = s.gpg_key("main");
    s.add_recipient_at(&origin, &fpr);
    s.typing_in(&origin, &["encrypt", "--password"], &OWN).ok();
    s.commit_all_at(&origin, "store: 1 file");
    let s = elsewhere(s);
    brought(&s, &Online::of(&s), WHAT_PASSWORD, draw);
}
