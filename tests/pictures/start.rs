use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use pinax_spec::closed::{
    BRAIN_LOCKED, NOT_ITS_PASSWORD, OPEN_IT, an_origin_with_a_key_file, an_origin_with_a_password,
};
use pinax_spec::first_start::{
    BRING_IT, CHOOSE, CONNECTS, IS_OPEN, MAKE_ONE, Online, READY, SAVE_A_COPY, Stick, THERE_ALREADY, WELCOME,
    WHAT_NAME, WHAT_OPENS, WHAT_PASSWORD, WHERE, asks_for_an_address, connects_nothing, goes_on_to, six_words,
};
use pinax_spec::typed::{OWN, PASSWORD};
use pinax_spec::{Client, Sandbox, Serving, on_path};

use crate::Draw;

const OF_ONES_OWN: &str = "nine grey herons at low tide";

fn a_computer() -> Sandbox {
    Sandbox::new().without("PINAX_DIR").without("PINAX_NOW").with_timers()
}

fn connects(client: &mut Client, then: &str) {
    client.offers("heading", CONNECTS);
    client.choose("button", "Connect");
    client.offers("heading", then);
}

fn welcomed(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.offers("heading", WELCOME);
    client
}

fn asked_where(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = welcomed(s, web);
    client.choose("button", MAKE_ONE);
    client.offers("heading", WHERE);
    client
}

fn asked_what_opens_it(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = asked_where(s, web);
    goes_on_to(&mut client, WHAT_OPENS);
    client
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
    let mut client = asked_what_opens_it(&s, &web);
    goes_on_to(&mut client, CHOOSE);
    draws(&mut client);
}

fn with_one_of_their_own(first: &str, again: &str, draws: impl FnOnce(&mut Client)) {
    with_a_password(|client| {
        client.choose("button", "One of my own");
        client.fill("Password", first);
        client.fill("The same again", again);
        draws(client);
    });
}

fn with_a_key_file(draws: impl FnOnce(&Sandbox, &mut Client)) {
    let s = a_computer();
    let web = s.serve(&[]);
    let mut client = asked_what_opens_it(&s, &web);
    client.choose("radio", "A key file");
    client.choose("button", "Make my brain");
    client.offers("heading", SAVE_A_COPY);
    draws(&s, &mut client);
}

fn saves(client: &mut Client, at: &Path) {
    client.fill("Where to save it", &at.to_string_lossy());
    client.choose("button", "Save the copy");
}

fn is_seen_at_a_usual_place(client: &mut Client, stick: &Stick) {
    let folder = stick.at().parent().expect("where sticks are").display().to_string();
    client.does(&format!(
        "(() => {{
            const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
            while (texts.nextNode()) texts.currentNode.data = texts.currentNode.data.replaceAll('{folder}', '/media/pat');
        }})()"
    ));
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

pub fn name(draw: Draw<'_>) {
    let s = a_computer();
    for held in ["user.name", "user.email"] {
        s.git_in(s.root(), &["config", "--global", "--unset", held]).ok();
    }
    let web = s.serve(&[]);
    let mut client = welcomed(&s, &web);
    client.choose("button", MAKE_ONE);
    client.offers("heading", WHAT_NAME);
    draw(&mut client);
}

pub fn place(draw: Draw<'_>) {
    let s = a_computer();
    let web = s.serve(&[]);
    draw(&mut asked_where(&s, &web));
}

pub fn folder_there(draw: Draw<'_>) {
    let s = a_computer();
    let there = s.home().join("notes");
    fs::create_dir(&there).expect("a folder");
    fs::write(there.join("notes.txt"), "Ferry times\n").expect("a file in it");
    let web = s.serve(&[]);
    let mut client = asked_where(&s, &web);
    client.fill("Folder", "~/notes");
    client.choose("button", "Go on");
    client.shows(THERE_ALREADY);
    draw(&mut client);
}

pub fn opens(draw: Draw<'_>) {
    let s = a_computer();
    s.gpg_key("main");
    let web = s.serve(&[]);
    draw(&mut asked_what_opens_it(&s, &web));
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

fn asked_what_to_connect(s: &Sandbox, draws: impl FnOnce(&mut Client)) {
    let web = s.serve(&[]);
    let mut client = asked_what_opens_it(s, &web);
    goes_on_to(&mut client, CHOOSE);
    six_words(&mut client);
    client.choose("button", "Make my brain");
    client.offers("heading", CONNECTS);
    draws(&mut client);
}

pub fn connect(draw: Draw<'_>) {
    asked_what_to_connect(&a_computer(), |client| draw(client));
}

pub fn connect_both(draw: Draw<'_>) {
    let s = a_computer();
    s.home_dir(".gemini");
    asked_what_to_connect(&s, |client| draw(client));
}

pub fn connect_one(draw: Draw<'_>) {
    let s = a_computer();
    s.pinax(&["setup", "--yes", "--no-reminders"]).ok();
    asked_what_to_connect(&s, |client| draw(client));
}

pub fn not_started(draw: Draw<'_>) {
    let s = a_computer();
    s.timers().refuses();
    asked_what_to_connect(&s, |client| {
        client.choose("button", "Connect");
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
    asked_what_to_connect(&s, |client| {
        client.choose("button", "Connect");
        client.shows("Claude Code and Antigravity could not be connected");
        draw(client);
    });
}

pub fn ready(draw: Draw<'_>) {
    asked_what_to_connect(&a_computer(), |client| {
        connects(client, READY);
        draw(client);
    });
}

pub fn ready_with_nothing_connected(draw: Draw<'_>) {
    asked_what_to_connect(&a_computer(), |client| {
        connects_nothing(client, READY);
        draw(client);
    });
}

pub fn ready_by_gpg(draw: Draw<'_>) {
    let s = a_computer();
    s.gpg_key("main");
    let web = s.serve(&[]);
    let mut client = asked_what_opens_it(&s, &web);
    client.choose("radio", "The GPG key you have here: main, main@example.invalid");
    client.choose("button", "Make my brain");
    connects(&mut client, READY);
    draw(&mut client);
}

pub fn ready_by_a_file(draw: Draw<'_>) {
    with_a_key_file(|_, client| {
        let stick = Stick::put_in();
        saves(client, &stick.at().join("pinax.key"));
        client.offers("heading", "The copy is good");
        client.choose("button", "Go on");
        connects(client, READY);
        draw(client);
    });
}

pub fn ready_with_no_copy(draw: Draw<'_>) {
    with_a_key_file(|_, client| {
        client.choose("button", "Go on without a copy");
        connects(client, READY);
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
        connects(client, IS_OPEN);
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
