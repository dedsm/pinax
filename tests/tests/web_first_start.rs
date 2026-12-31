use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use pinax_spec::closed::{
    LOCKED, NOT_ITS_PASSWORD, OPEN_IT, SECRET, UNLOCK, an_origin_with_a_key_file, an_origin_with_a_page,
    an_origin_with_a_password,
};
use pinax_spec::first_start::{
    ANTIGRAVITY, BRING_IT, CHOOSE, CLAUDE, CONNECTS, IS_OPEN, LATER, MAKE_ONE, NONE_YET, OPEN_ONE, Online, READY,
    SAVE_A_COPY, Stick, TAKEN_WHILE_OPEN, THERE_ALREADY, TODAY, WELCOME, WHAT_ADDRESS, WHAT_NAME, WHAT_OPENS,
    WHAT_PASSWORD, WHERE, asks_for_an_address, connects_nothing, ends_with, goes_on_to, is_kept_from_every_answer,
    is_kept_from_every_other_answer, is_marked_by, is_told_where_it_is_and_what_protects_it, leads_to,
    reaches_what_opens_it, six_words,
};
use pinax_spec::reading::{SHAPES, reads_well, reads_well_but_for_its_segmented_control};
use pinax_spec::typed::{ASKED, LOCKED_KEY, OFFERED, PASSWORD};
use pinax_spec::waiting::{field, named, page_text, script};
use pinax_spec::walking::{interrupted, step};
use pinax_spec::workload::project;
use pinax_spec::{Client, RECIPIENTS, Sandbox, Serving, on_path, reminders_files};

const EASY: &str = "password1";

const EASY_TO_GUESS: &str = "This password is easy to guess";

const WHY_NOT: &str = "Whoever gets the online copy of your brain can try passwords on their own computer, without end, and you would not know.";

const NOT_THE_SAME: &str = "This is not the same as the first.";

const GPG_HERE: &str = "The GPG key you have here: main, main@example.invalid";

const SAVED_TO: &str = "Where to save it";

const NOT_READ_BACK: &str = "The copy is not good";

#[track_caller]
fn opens(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
}

fn path(at: &Path) -> &str {
    at.to_str().expect("UTF-8")
}

#[track_caller]
fn opens_elsewhere(s: &Sandbox, password: &str) {
    let there = s.root().join("there");
    s.pinax(&["clone", path(&s.store()), path(&there)]).ok();
    s.typing_in(&there, &["encrypt", "--unlock"], &[(ASKED, password)]).ok();
    assert!(fs::read_to_string(there.join("AGENTS.md")).expect("the manual").contains("pinax"));
}

#[derive(Debug, PartialEq, Eq)]
struct Made {
    commit: String,
    files: Vec<(String, Option<String>)>,
    changed: String,
}

fn made(s: &Sandbox) -> Made {
    let git = |args: &[&str]| s.git(args).ok().stdout;
    s.pinax(&["hooks", "--check"]).ok();
    let text = |name: &str| (name != LOCKED_KEY).then(|| s.read(name));
    let names = git(&["ls-tree", "-r", "--name-only", "HEAD"]);
    Made {
        commit: git(&["log", "--all", "--format=%s%n%b"]),
        files: names.lines().map(|name| (name.to_owned(), text(name))).collect(),
        changed: git(&["status", "--porcelain"]),
    }
}

fn has_the_key_of_another(s: &Sandbox) {
    let another = Sandbox::new();
    another.gpg_key("away");
    let public = s.root().join("away.asc");
    fs::write(&public, another.gpg(&["--armor", "--export"])).expect("the public key of another");
    s.gpg(&["--import", path(&public)]);
}

fn as_a_terminal_makes_it() -> Made {
    let s = Sandbox::with_nothing_yet();
    s.typing(&["init", "--password"], &[(OFFERED, "")]).ok();
    let files = s.git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"]).ok().stdout;
    s.pinax_with_input(&["commit", "--paths-from-stdin"], &files).ok();
    made(&s)
}

#[test]
fn ac238a_ac238c_ac238d_ac238g_ac238h_a_store_is_made_with_six_words_and_no_terminal_and_the_day_opens() {
    let s = Sandbox::with_nothing_yet().with_timers();
    s.home_dir(".gemini");
    has_the_key_of_another(&s);
    let settings = fs::read_to_string(s.local_toml()).expect("the settings");
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client_with_a_browser_of_its_own();
    let mut words = String::new();

    step(client, "with no store it welcomes, on any address", |client| {
        opens(client, &web, shape);
        client.offers("heading", WELCOME);
        client.shows("what leaves this computer is encrypted.");
        client.shows(NONE_YET);
        client.offers("button", OPEN_ONE);
        client.shows("If you made one on another computer, and keep it online too.");
        client.gone("pinax init");
        client.has("document.querySelectorAll('header, nav').length", 0);
        reads_well(client, WELCOME, shape);
        client.goto(&format!("{}/projects/x.md", web.origin()));
        client.offers("heading", WELCOME);
    });
    step(client, "where it is kept is asked first, and what opens it after that", |client| {
        reaches_what_opens_it(client, &s.store());
        client.shows("Day to day you are not asked.");
        client.has_so_many(&named("radio", "A password"), 1);
        client.has(
            "[...document.querySelectorAll('input[type=radio]')].map((at) => at.checked)",
            serde_json::json!([true, false]),
        );
        client.shows("On another computer you need the address of your brain and this password, and nothing else.");
        client.shows("You keep the file yourself and need it on each new computer.");
        client.gone("The GPG key you have here");
        reads_well(client, WHAT_OPENS, shape);
    });
    step(client, "six words are offered, and others when they are asked for", |client| {
        goes_on_to(client, CHOOSE);
        let first = six_words(client);
        client.choose("button", "Other words");
        client.waits_for(
            script("document.querySelector('[aria-label=\"Six words\"]').innerText"),
            "other words",
            |now| now.as_str().is_some_and(|now| now.split_whitespace().collect::<Vec<_>>().join(" ") != first),
        );
        words = six_words(client);
        client.may_read_the_clipboard();
        client.choose("button", "Copy");
        client.has(script("navigator.clipboard.readText()").called("the clipboard"), words.as_str());
        client.shows("Nobody can reset it:");
        client.shows("Put it away now,");
        reads_well_but_for_its_segmented_control(client, CHOOSE, shape);
        assert!(!s.store().exists(), "nothing is made before it is asked for");
    });
    step(client, "back, and there again, the words put away are the same", |client| {
        client.choose("button", "Back");
        client.offers("heading", WHAT_OPENS);
        goes_on_to(client, CHOOSE);
        assert_eq!(six_words(client), words);
    });
    step(client, "it is made, and the last screen says where it is and what opens it", |client| {
        client.choose("button", "Make my brain");
        client.offers("heading", CONNECTS);
        let before = s.files_of_home();
        connects_nothing(client, READY);
        assert_eq!((s.files_of_home(), s.timers().running()), (before, None), "nothing is written or started");
        is_told_where_it_is_and_what_protects_it(client, path(&s.store()));
        client.shows("Your password");
        client.shows("On a new computer, and here after you lock your brain");
        client.shows("the password does not bring them back.");
        reads_well(client, READY, shape);
        is_kept_from_every_other_answer(client, &words);
    });
    step(client, "the day opens, and what changes in the store shows by itself", |client| {
        client.choose("button", "Go to your day");
        client.offers("heading", TODAY);
        client.gone("Pinax cannot follow your store");
        s.write("projects/lease.md", &project("Renew the lease", &[("due", "2026-12-05")]));
        client.shows("Renew the lease");
        client.reload();
        client.offers("heading", TODAY);
        is_kept_from_every_answer(client, &words);
    });

    let run = interrupted(client, web);
    assert!(!run.stdout.contains(&words) && !run.stderr.contains(&words), "it prints no word of them");
    fs::remove_file(s.store().join("projects/lease.md")).expect("the page taken away");
    s.holds_nowhere(&words);
    assert_eq!(made(&s), as_a_terminal_makes_it(), "what `pinax init` makes, with its first commit");
    assert_eq!(fs::read_to_string(s.local_toml()).expect("the settings"), settings, "its usual place is not noted");
    assert_eq!(s.git(&["rev-list", "--all", "--count"]).ok().stdout, "1\n");
    opens_elsewhere(&s, &words);
}

#[test]
fn ac238c_ac238d_ac238h_a_password_of_one_s_own_is_typed_twice_and_a_weak_one_is_warned_of_and_taken() {
    let s = Sandbox::with_nothing_yet();
    s.gpg_key("main");
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "the GPG key that is here is named among what opens it", |client| {
        opens(client, &web, shape);
        reaches_what_opens_it(client, &s.store());
        client.has_so_many(&named("radio", GPG_HERE), 1);
        client.shows("Whoever loses it loses the brain.");
        reads_well(client, WHAT_OPENS, shape);
    });
    step(client, "two that differ are said to, and nothing is made", |client| {
        goes_on_to(client, CHOOSE);
        client.choose("button", "One of my own");
        client.fill("Password", PASSWORD);
        client.fill("The same again", "nine herons");
        client.choose("button", "Make my brain");
        client.shows(NOT_THE_SAME);
        reads_well_but_for_its_segmented_control(client, NOT_THE_SAME, shape);
        client.offers("heading", CHOOSE);
        assert!(!s.store().exists(), "nothing is made");
    });
    step(client, "the same twice, it is said to be hard to guess", |client| {
        client.fill("The same again", PASSWORD);
        client.shows("This one is hard to guess. Use it for nothing else.");
        client.gone(NOT_THE_SAME);
        client.gone(EASY_TO_GUESS);
        client.has("[...document.querySelectorAll('main input')].map((at) => at.type).join()", "password,password");
        client.choose("button", "Show the password");
        client.has("[...document.querySelectorAll('main input')].filter((at) => at.type === 'text').length", 1);
        reads_well_but_for_its_segmented_control(client, "a password of one's own", shape);
    });
    step(client, "an easy one is warned of", |client| {
        client.fill("Password", EASY);
        client.fill("The same again", EASY);
        client.shows(EASY_TO_GUESS);
        client.shows(WHY_NOT);
        client.shows("Six words from Pinax are much safer.");
        reads_well_but_for_its_segmented_control(client, EASY_TO_GUESS, shape);
        assert!(!s.store().exists(), "nothing is made");
    });
    step(client, "and it is taken", |client| {
        client.choose("button", "Make my brain");
        connects_nothing(client, READY);
        client.shows("Your password");
        reads_well(client, READY, shape);
    });

    is_kept_from_every_answer(client, EASY);
    is_kept_from_every_answer(client, PASSWORD);
    let run = interrupted(client, web);
    assert!(!run.stdout.contains(EASY) && !run.stderr.contains(EASY), "it does not print it");
    s.holds_nowhere(EASY);
    assert!(!s.store().join(RECIPIENTS).exists(), "no GPG key opens it");
    opens_elsewhere(&s, EASY);
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "a stick is put in at a folder a Linux has")]
fn ac238e_ac238g_a_copy_of_the_key_is_saved_where_the_person_says_and_what_became_of_it_is_told() {
    let s = Sandbox::with_nothing_yet();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let here = s.home().join("pinax.key");
    let key = || fs::read(s.installed_key(&s.store())).expect("the store's key");

    step(client, "the brain is made, and a copy of its key is asked for", |client| {
        opens(client, &web, shape);
        reaches_what_opens_it(client, &s.store());
        client.choose("radio", "A key file");
        client.choose("button", "Make my brain");
        client.offers("heading", SAVE_A_COPY);
        client.shows(
            "Without a copy, nobody can open your brain on another computer: not you, and not the makers of Pinax.",
        );
        client.offers("button", "Go on without a copy");
        reads_well(client, SAVE_A_COPY, shape);
        assert_eq!(s.git(&["rev-list", "--all", "--count"]).ok().stdout, "1\n");
    });
    let stick = Stick::put_in();
    let (full, broken, good) =
        (stick.at().join("full.key"), stick.at().join("broken.key"), stick.at().join("pinax.key"));
    symlink("/dev/full", &full).expect("a place with no room");
    symlink("/dev/null", &broken).expect("a place that keeps nothing");
    let saves = |client: &mut Client, at: &Path, by: &str| {
        client.fill(SAVED_TO, path(at));
        client.choose("button", by);
    };
    step(client, "one that could not be written", |client| {
        saves(client, &full, "Save the copy");
        client.shows("The copy could not be saved");
        client.shows("There is no room left on BLUE STICK. Make some room there, or save the copy in another place.");
        reads_well(client, "a copy not written", shape);
    });
    step(client, "one that is not the same as the key", |client| {
        saves(client, &broken, "Save it again");
        client.shows(NOT_READ_BACK);
        client.shows("Pinax read the file back from BLUE STICK, and it is not the same as your key. Do not rely on that file. Save it again, best on another stick.");
        reads_well(client, NOT_READ_BACK, shape);
    });
    step(client, "one that is still on this computer", |client| {
        saves(client, &here, "Save it again");
        client.offers("heading", "The copy is good, but it is still on this computer");
        client.shows("~/pinax.key");
        client.shows("Look that the file is there, then delete it from this computer.");
        reads_well(client, "a copy still here", shape);
        assert_eq!(fs::read(&here).expect("the copy"), key());
        assert_eq!(fs::metadata(&here).expect("the copy").permissions().mode() & 0o777, 0o600, "nobody else reads it");
    });
    step(client, "a file that is there is left as it is", |client| {
        fs::write(&good, "the key of another").expect("another file");
        client.choose("button", "Save another copy");
        saves(client, &good, "Save the copy");
        client.shows("The copy could not be saved");
        client
            .shows("There is a file of that name on BLUE STICK already. Pinax leaves it as it is: type another name.");
        assert_eq!(fs::read_to_string(&good).expect("the file"), "the key of another");
        fs::remove_file(&good).expect("the other taken away");
    });
    step(client, "one that is whole and off this computer", |client| {
        saves(client, &good, "Save it again");
        client.offers("heading", "The copy is good");
        client.shows("Pinax read the file back, and it is the same as your key.");
        client.shows("On the USB stick BLUE STICK");
        client.shows("Eject the stick before you take it out");
        reads_well(client, "a good copy", shape);
        assert_eq!(fs::read(&good).expect("the copy"), key());
    });
    step(client, "the last screen names the copy, and the day opens", |client| {
        client.choose("button", "Go on");
        connects_nothing(client, READY);
        is_told_where_it_is_and_what_protects_it(client, path(&s.store()));
        client.shows("Your key file");
        client.shows("pinax.key, the copy you saved on BLUE STICK");
        client.shows("the key file does not bring them back.");
        reads_well(client, "ready, by a key file", shape);
        client.choose("button", "Go to your day");
        client.offers("heading", TODAY);
    });
}

#[test]
fn ac238e_ac238g_who_goes_on_without_a_copy_is_told_what_that_means_and_their_day_opens() {
    let s = Sandbox::with_nothing_yet();
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "no copy is saved", |client| {
        opens(client, &web, shape);
        reaches_what_opens_it(client, &s.store());
        client.choose("radio", "A key file");
        client.choose("button", "Make my brain");
        client.offers("heading", SAVE_A_COPY);
        client.choose("button", "Go on without a copy");
    });
    step(client, "the last screen says that there is none, and how to save one later", |client| {
        connects_nothing(client, READY);
        is_told_where_it_is_and_what_protects_it(client, path(&s.store()));
        client.shows("Your key file");
        client.shows("You have no copy of it yet");
        client.gone("the copy you saved");
        leads_to(client, "on keeping its key", "guides/keep-the-stores-key");
        reads_well(client, "ready, with no copy", shape);
        client.choose("button", "Go to your day");
        client.offers("heading", TODAY);
    });
    assert!(!s.home().join("pinax.key").exists(), "nothing was copied");
}

#[test]
fn ac238c_ac238f_ac238g_who_git_does_not_know_is_asked_their_name_first_and_a_gpg_key_opens_the_store() {
    let s = Sandbox::with_nothing_yet();
    let key = s.gpg_key("main");
    for held in ["user.name", "user.email"] {
        s.git_in(s.root(), &["config", "--global", "--unset", held]).ok();
    }
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "the name is asked for before the place", |client| {
        opens(client, &web, shape);
        client.choose("button", MAKE_ONE);
        client.offers("heading", WHAT_NAME);
        client.shows("Nothing is sent to it.");
        client.choose("button", "Go on");
        client.shows("Type a name.");
        client.shows("Type an address.");
        reads_well(client, WHAT_NAME, shape);
        client.fill("Your name", "Robin Vale");
        client.fill("Your email address", "robin@example.org");
        goes_on_to(client, WHERE);
    });
    step(client, "back, what was typed is there", |client| {
        client.choose("button", "Back");
        client.has_value(&field("Your name"), "Robin Vale");
        goes_on_to(client, WHERE);
        goes_on_to(client, WHAT_OPENS);
    });
    step(client, "the GPG key opens it, and the last screen says to keep a copy of it", |client| {
        client.choose("radio", GPG_HERE);
        client.choose("button", "Make my brain");
        connects_nothing(client, READY);
        is_told_where_it_is_and_what_protects_it(client, path(&s.store()));
        client.shows("Your GPG key");
        client.shows("Keep a copy of your GPG key off this computer.");
        client.shows("the key does not bring them back.");
        reads_well(client, "ready, by a GPG key", shape);
    });
    interrupted(client, web);

    assert!(s.store().join(RECIPIENTS).join(format!("{key}.gpg")).is_file(), "the key given opens it");
    assert!(!s.store().join(LOCKED_KEY).exists(), "no password does");
    let git = |args: &[&str]| s.git(args).ok().stdout.trim().to_owned();
    assert_eq!(
        git(&["log", "--format=%an <%ae>, %cn <%ce>"]),
        "Robin Vale <robin@example.org>, Robin Vale <robin@example.org>"
    );
    assert_eq!(git(&["config", "--local", "user.name"]), "Robin Vale");
    assert_eq!(git(&["config", "--local", "user.email"]), "robin@example.org");
    s.git_in(s.root(), &["config", "--global", "user.name"]).code(1);
}

#[test]
fn ac238f_what_is_missing_is_told_with_how_to_install_it_and_looked_for_again() {
    let s = Sandbox::with_nothing_yet();
    let programs = s.path_without("git-crypt");
    let git = Path::new(&programs).join("git");
    fs::remove_file(&git).expect("no git");
    symlink(on_path("true"), Path::new(&programs).join("apt")).expect("a system with apt");
    let web = s.serve_with(&[("PATH", &programs)]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "both are missing for a brain that is brought here too", |client| {
        opens(client, &web, shape);
        client.choose("button", OPEN_ONE);
        client.offers("heading", "Two programs are missing on this computer");
        client.shows("sudo apt install git git-crypt");
        client.gone(WHAT_ADDRESS);
        client.reload();
    });
    step(client, "both are missing, and nothing is asked before they are there", |client| {
        client.choose("button", MAKE_ONE);
        client.offers("heading", "Two programs are missing on this computer");
        client.shows("It keeps every version of your pages.");
        client.shows("It encrypts what leaves this computer, so that only you can open it.");
        client.shows("sudo apt install git git-crypt");
        client.shows("Nothing has been made yet.");
        leads_to(client, "Install the programs Pinax needs", "guides/install-the-programs-pinax-needs");
        reads_well(client, "two programs missing", shape);
    });
    step(client, "looked for again, one is there and the other alone is named", |client| {
        symlink(on_path("git"), &git).expect("git installed");
        client.choose("button", "Look again");
        client.offers("heading", "One program is missing on this computer");
        client.shows("Is here");
        client.shows("Is missing");
        client.waits_for(page_text(), "the line for the one that is missing", |text| {
            text.contains("sudo apt install git-crypt")
        });
        reads_well(client, "one program missing", shape);
    });
    step(client, "looked for again with nothing changed, it says the same", |client| {
        client.choose("button", "Look again");
        client.shows("It is still missing.");
        client.offers("heading", "One program is missing on this computer");
    });
    step(client, "once it is there, it goes on", |client| {
        symlink(on_path("git-crypt"), Path::new(&programs).join("git-crypt")).expect("git-crypt installed");
        client.choose("button", "Look again");
        client.offers("heading", WHERE);
    });
    assert!(!s.store().exists(), "nothing was made");
}

#[test]
fn ac238a_ac238b_another_place_is_kept_in_this_computer_s_settings_and_every_command_finds_the_store() {
    let s = Sandbox::new().without("PINAX_DIR").without("PINAX_NOW");
    let place = s.home().join("my-brain");
    let at = fs::canonicalize(s.home()).expect("the home").join("my-brain");
    let settings = |store: &str| {
        format!(
            "# mine\nfetch_timeout = 7 # a slow line\nstore = \"{store}\" # where it is\n\n[stores.\"{}\".hooks]\nwarm = \"off\" # quiet\n",
            at.display()
        )
    };
    s.write_local(&settings("~/notes"));
    let photos = s.home().join("photos");
    fs::create_dir(&photos).expect("a folder");
    fs::write(photos.join("lisbon.jpg"), "a tram").expect("a photo");
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "the place the settings name is filled in", |client| {
        opens(client, &web, shape);
        client.choose("button", MAKE_ONE);
        client.offers("heading", WHERE);
        client.has_value(&field("Folder"), "~/notes");
        client.shows("A new folder named notes, in your home folder.");
        client.gone("Choose a folder");
        reads_well(client, WHERE, shape);
    });
    step(client, "a folder with files in it is said to be so", |client| {
        client.fill("Folder", "~/photos");
        client.choose("button", "Go on");
        client.shows(THERE_ALREADY);
        client.shows("Type another name, such as ~/my-brain.");
        reads_well(client, THERE_ALREADY, shape);
        client.fill("Folder", "photos");
        client.choose("button", "Go on");
        client.shows("Type a folder that begins with / or with ~/.");
    });
    step(client, "settings that cannot be written are told before anything is made", |client| {
        fs::set_permissions(s.local_toml(), fs::Permissions::from_mode(0o444)).expect("settings nobody writes");
        client.fill("Folder", "~/my-brain");
        client.choose("button", "Go on");
        client.shows("Pinax cannot note that place in your settings on this computer");
        client.shows(&s.local_toml().display().to_string());
        fs::set_permissions(s.local_toml(), fs::Permissions::from_mode(0o644)).expect("settings that are written");
        assert!(!place.exists(), "nothing is made");
        assert_eq!(fs::read_to_string(s.local_toml()).expect("the settings"), settings("~/notes"));
    });
    step(client, "it is made there, and the day opens on it", |client| {
        goes_on_to(client, WHAT_OPENS);
        goes_on_to(client, CHOOSE);
        six_words(client);
        client.choose("button", "Make my brain");
        connects_nothing(client, READY);
        client.shows("The folder my-brain, in your home folder");
        client.shows("~/my-brain");
        client.choose("button", "Go to your day");
        client.gone(READY);
        client.choose("button", "Side bar");
        client.follow("Areas 0");
        client.offers("heading", "Areas");
        client.gone("Pinax cannot follow your store");
    });
    interrupted(client, web);

    assert_eq!(fs::read_to_string(s.local_toml()).expect("the settings"), settings("~/my-brain"));
    assert!(!s.home().join("notes").exists() && !s.home().join("pinax").exists(), "no other is made");
    assert_eq!(fs::read_to_string(photos.join("lisbon.jpg")).expect("the photo"), "a tram");
    assert!(s.pinax(&["encrypt", "--status"]).ok().stdout.starts_with("state: unlocked\n"), "a bare pinax finds it");
}

const NOT_BROUGHT: &str = "Your brain could not be brought here";

const WRONG: &str = "ten herons";

fn names_a_store(s: &Sandbox) -> bool {
    fs::read_to_string(s.local_toml()).is_ok_and(|settings| settings.contains("store ="))
}

#[track_caller]
fn is_on_its_way(client: &mut Client, place: &str) {
    client.shows(&format!("Your brain is on its way to {place}. It can take some minutes."));
    client.offers("button", "Stop");
}

#[test]
fn ac263a_ac263c_ac263d_ac263e_a_store_kept_online_is_brought_here_and_its_password_opens_it() {
    let s = an_origin_with_a_password();
    let online = Online::of(&s);
    online.is_slow();
    let (by, ssh) = online.reached_by();
    let web = s.serve_with(&[(by, &ssh)]);
    let shape = SHAPES[0];
    let place = path(&s.store()).to_owned();
    let client = &mut s.client();
    let other = &mut s.client();

    step(client, "its address is asked for, and where to keep it", |client| {
        opens(client, &web, shape);
        asks_for_an_address(client, &place);
        client.shows("That website shows the address, often under “Clone”.");
        client.shows("Next: Pinax brings it here, then asks for its password.");
        client.choose("button", BRING_IT);
        client.shows("Type the address of your brain.");
        reads_well(client, WHAT_ADDRESS, shape);
        assert!(!s.store().exists(), "nothing is brought before it is asked for");
    });
    step(client, "while it is on its way that is said", |client| {
        client.fill("Address", Online::ADDRESS);
        client.choose("button", BRING_IT);
        is_on_its_way(client, &place);
        client.gone("Keep it in");
        client.gone(BRING_IT);
        reads_well(client, "a brain on its way", shape);
    });
    step(client, "loaded again, it is still on its way", |client| {
        client.reload();
        client.offers("heading", WELCOME);
        client.choose("button", OPEN_ONE);
        is_on_its_way(client, &place);
        client.has_value(&field("Address"), Online::ADDRESS);
    });
    step(client, "stopped, it leaves nothing, and what was typed is there", |client| {
        let fetching = online.is_asked();
        assert!(s.store().exists(), "it has begun");
        client.choose("button", "Stop");
        client.offers("button", BRING_IT);
        fetching.has_ended();
        assert!(!s.store().exists(), "nothing is left of it");
        client.has_value(&field("Address"), Online::ADDRESS);
        client.has_value(&field("Keep it in"), &place);
        client.gone(NOT_BROUGHT);
    });
    step(client, "brought here, it is locked, and its password is asked for", |client| {
        client.choose("button", BRING_IT);
        is_on_its_way(client, &place);
        online.answers_at_last();
        client.offers("heading", WHAT_PASSWORD);
        client.shows("Your brain is here now, and still locked.");
        client.gone("Use the key file");
        client.gone("Use your GPG key");
        client.has("document.querySelectorAll('header, nav').length", 0);
        reads_well(client, WHAT_PASSWORD, shape);
        assert!(s.pinax(&["encrypt", "--status"]).ok().stdout.starts_with("state: locked"));
        online.is_asked_with_no_question_to_a_person();
        client.reload();
        client.offers("heading", WHAT_PASSWORD);
    });
    other.open_let_in_as(client, web.origin());
    step(other, "another window has the locked store too", |other| other.offers("button", OPEN_IT));
    step(client, "a wrong password is said to be wrong, and changes nothing", |client| {
        let before = s.tree();
        client.fill("Password", WRONG);
        client.choose("button", OPEN_IT);
        client.shows(NOT_ITS_PASSWORD);
        client.shows("try again as often as you like. Nobody can reset it.");
        client.has_value(&field("Password"), WRONG);
        reads_well(client, NOT_ITS_PASSWORD, shape);
        assert_eq!(s.tree(), before);
    });
    step(client, "the right one opens it, and what that means is told", |client| {
        client.fill("Password", PASSWORD);
        client.choose("button", OPEN_IT);
        connects_nothing(client, IS_OPEN);
        client.shows("You are asked for the password again only after you lock it.");
        client.shows(TAKEN_WHILE_OPEN);
        reads_well(client, IS_OPEN, shape);
        is_kept_from_every_answer(client, PASSWORD);
        is_kept_from_every_answer(client, WRONG);
    });
    step(client, "the day opens", |client| {
        client.choose("button", "Go to your day");
        client.offers("heading", TODAY);
        client.shows(SECRET);
        client.gone("Pinax cannot follow your store");
        client.reload();
        client.offers("heading", TODAY);
        is_kept_from_every_answer(client, PASSWORD);
        is_kept_from_every_answer(client, WRONG);
    });
    step(other, "and the other window its own, by itself", |other| {
        other.offers("heading", TODAY);
        other.shows(SECRET);
    });

    let run = interrupted(client, web);
    for typed in [PASSWORD, WRONG] {
        assert!(!run.stdout.contains(typed) && !run.stderr.contains(typed), "it does not print it");
        s.holds_nowhere(typed);
    }
    s.pinax(&["hooks", "--check"]).ok();
    assert_eq!(s.git(&["remote", "get-url", "origin"]).ok().stdout.trim(), Online::ADDRESS);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "git sees the opened files unchanged");
}

#[test]
fn ac263a_ac263b_ac263c_an_address_that_lets_nobody_in_says_so_and_once_it_does_its_key_file_opens_the_store() {
    let (s, key) = an_origin_with_a_key_file();
    let s = s.without("PINAX_DIR").without("PINAX_NOW");
    let brain = s.home().join("my-brain");
    let photos = s.home().join("photos");
    fs::create_dir(&photos).expect("a folder");
    fs::write(photos.join("lisbon.jpg"), "a tram").expect("a photo");
    let online = Online::of(&s);
    online.lets_nobody_in();
    let (by, ssh) = online.reached_by();
    let web = s.serve_with(&[(by, &ssh)]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "a folder with files in it is not taken", |client| {
        opens(client, &web, shape);
        asks_for_an_address(client, "~/pinax");
        client.shows("A new folder named pinax, in your home folder.");
        client.gone("Choose a folder");
        client.fill("Address", Online::ADDRESS);
        client.fill("Keep it in", "~/photos");
        client.choose("button", BRING_IT);
        client.shows(THERE_ALREADY);
        reads_well(client, WHAT_ADDRESS, shape);
    });
    step(client, "an address that lets nobody in is said to, in git's own words", |client| {
        client.fill("Keep it in", "~/my-brain");
        client.choose("button", BRING_IT);
        client.shows(NOT_BROUGHT);
        client.shows("robin@example.org: Permission denied (publickey).");
        client.shows("Nothing was left on this computer.");
        leads_to(client, "Sign in to a private address", "guides/sign-in-to-a-private-address");
        client.has_value(&field("Address"), Online::ADDRESS);
        client.has_value(&field("Keep it in"), "~/my-brain");
        reads_well(client, NOT_BROUGHT, shape);
        assert!(!brain.exists(), "nothing is left");
        assert!(!names_a_store(&s), "and the settings name none");
    });
    step(client, "tried again once it lets in, it comes, and its key file is asked for alone", |client| {
        online.lets_in();
        client.choose("button", "Try again");
        client.shows("Your brain is here now, and still locked.");
        client.offers("button", "Use the key file…");
        client.has_so_many(&field("Password"), 0);
        client.gone("Use your GPG key");
        reads_well(client, "a brain with a key file", shape);
    });
    step(client, "another file opens nothing", |client| {
        client.picks_a_file("button", "Use the key file…", &photos.join("lisbon.jpg"));
        client.shows("This file is not the key of your brain. Nothing was changed.");
        reads_well(client, "a file that is no key", shape);
    });
    step(client, "the key opens it", |client| {
        client.picks_a_file("button", "Use the key file…", Path::new(&key));
        connects_nothing(client, IS_OPEN);
        client.shows("You are asked for the key file again only after you lock it.");
        client.choose("button", "Go to your day");
        client.shows(SECRET);
    });
    interrupted(client, web);

    assert!(brain.join(".git/hooks/pre-commit").exists(), "its hooks are there");
    assert!(fs::read_to_string(s.local_toml()).expect("the settings").contains("store = \"~/my-brain\"\n"));
    assert!(!s.home().join("pinax").exists(), "no other is made");
    assert!(s.pinax(&["encrypt", "--status"]).ok().stdout.starts_with("state: unlocked\n"), "a bare pinax finds it");
}

#[test]
fn ac263a_pinax_ended_while_a_store_is_on_its_way_leaves_nothing_of_it() {
    let s = an_origin_with_a_password().without("PINAX_DIR").without("PINAX_NOW");
    let brain = s.home().join("my-brain");
    let online = Online::of(&s);
    online.is_slow();
    let (by, ssh) = online.reached_by();
    let web = s.serve_with(&[(by, &ssh)]);
    let client = &mut s.client();
    let mut fetching = None;

    step(client, "it is on its way", |client| {
        opens(client, &web, SHAPES[0]);
        asks_for_an_address(client, "~/pinax");
        client.fill("Address", Online::ADDRESS);
        client.fill("Keep it in", "~/my-brain");
        client.choose("button", BRING_IT);
        is_on_its_way(client, "~/my-brain");
        fetching = Some(online.is_asked());
        assert!(brain.exists(), "it has begun");
    });
    interrupted(client, web);
    fetching.expect("a fetch").has_ended();
    assert!(!brain.exists() && !names_a_store(&s), "nothing is left of it");
}

#[test]
fn ac263c_a_store_brought_here_that_nothing_here_can_open_names_what_to_type() {
    let (s, _) = an_origin_with_a_page();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "it is brought from a folder, as a terminal brings it", |client| {
        opens(client, &web, SHAPES[1]);
        asks_for_an_address(client, path(&s.store()));
        client.fill("Address", path(&s.root().join("origin")));
        client.choose("button", BRING_IT);
        client.shows(LOCKED);
        client.waits_for(page_text(), "what to type", |text| text.contains(UNLOCK));
        client.gone(OPEN_IT);
        client.gone("Use the key file");
    });
}

const BOTH_AGENTS: &str = "Claude Code and Antigravity";

const FOR_CLAUDE_CODE: &str = "It learns to use your brain: you can ask what you owe someone, or tell it to note something down. It reads a page when it needs it, and sends what it read to the company that makes it. If you have no Claude Code yet, it finds your brain once you install it.";

const FOR_BOTH_AGENTS: &str = "They learn to use your brain: you can ask what you owe someone, or tell them to note something down. Each reads a page when it needs it, and sends what it read to the company that makes it.";

const FOR_THE_REMINDERS: &str = "This computer shows a notification when something in your brain is due. It looks every 15 minutes, also while Pinax is closed, and tells nobody else.";

const TWO_THINGS: &str = "Two things make your brain more useful here. Untick what you do not want.";

const ONE_THING: &str = "This makes your brain more useful here. Untick it if you do not want it.";

const CLAUDE_AND_REMINDERS: &str = "Claude Code, and reminders";

const OPEN_NOW: &str = "A Claude Code that is open now knows of it once you start it again";

const IN_THE_WAY: &str = "Put right what is in the way there and try again, or go on, and do it later from the gear at the top right of any \
     page.";

const NOT_STARTED: &str = "The reminders could not be started";

#[track_caller]
fn offers_ticked(client: &mut Client, boxes: &[&str]) {
    client.offers("heading", CONNECTS);
    for name in boxes {
        client.has_so_many(&named("checkbox", name), 1);
    }
    client.has(
        "[...document.querySelectorAll('main input')].map((at) => at.checked)",
        serde_json::json!(vec![true; boxes.len()]),
    );
}

const OF_ANOTHER: &str = "This computer shows a notification when something in the brain in ~/pinax is due, and none for this one, which PINAX_DIR or --store names for this run alone. It looks every 15 minutes, also while Pinax is closed, and tells nobody else.";

fn reminded_of_its_own() -> Sandbox {
    Sandbox::with_nothing_yet().without("PINAX_DIR").without("PINAX_NOW").with_timers()
}

#[track_caller]
fn makes_one_with_a_key_file(client: &mut Client, web: &Serving<'_>, shape: (&str, u32)) {
    opens(client, web, shape);
    reaches_what_opens_it(client, Path::new("~/pinax"));
    client.choose("radio", "A key file");
    client.choose("button", "Make my brain");
    client.offers("heading", SAVE_A_COPY);
    client.choose("button", "Go on without a copy");
}

#[test]
fn ac267a_ac267b_ac267d_ac267e_both_agents_are_one_box_one_that_fails_is_offered_again_and_what_is_unticked_is_left() {
    let s = reminded_of_its_own();
    s.home_dir(".gemini");
    s.home_dir(".claude");
    let in_the_way = s.home().join(".claude/skills");
    fs::write(&in_the_way, "not a folder").expect("a file in the way");
    s.home_dir(".gemini/config");
    let in_its_way = s.home().join(".gemini/config/plugins");
    fs::write(&in_its_way, "not a folder").expect("a file in the way");
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "once it is made, both are offered, and ticked", |client| {
        makes_one_with_a_key_file(client, &web, shape);
        offers_ticked(client, &[BOTH_AGENTS, "Reminders"]);
        client.shows(TWO_THINGS);
        client.shows(FOR_BOTH_AGENTS);
        client.shows(FOR_THE_REMINDERS);
        client.shows("Next: your brain is ready.");
        client.gone("Back");
        reads_well(client, CONNECTS, shape);
        assert!(!s.home().join(ANTIGRAVITY).exists(), "nothing is written before it is asked for");
    });
    step(client, "both that cannot be connected are told in one, as the one box they are", |client| {
        client.choose("checkbox", "Reminders");
        client.choose("button", "Connect");
        client.shows("Claude Code and Antigravity could not be connected");
        client.shows(path(&in_the_way));
        client.shows(path(&in_its_way));
        offers_ticked(client, &[BOTH_AGENTS]);
        reads_well(client, "no agent connected", shape);
    });
    step(client, "one that still cannot is named, and offered again alone", |client| {
        fs::remove_file(&in_its_way).expect("the file taken away");
        client.choose("button", "Try again");
        client.shows("Claude Code could not be connected");
        client.shows(&format!("Antigravity is connected. {}", in_the_way.display()));
        client.shows(IN_THE_WAY);
        client.gone(NOT_STARTED);
        offers_ticked(client, &["Claude Code"]);
        client.offers("button", "Go on without it");
        reads_well(client, "an agent not connected", shape);
    });
    step(client, "tried again it is, and the last screen names the agents alone", |client| {
        fs::remove_file(&in_the_way).expect("the file taken away");
        client.choose("button", "Try again");
        ends_with(
            client,
            READY,
            BOTH_AGENTS,
            "A Claude Code or Antigravity that is open now knows of it once you start it again",
        );
        reads_well(client, "ready, with both agents", shape);
        assert!(s.home().join(CLAUDE).join("SKILL.md").is_file());
        assert!(s.home().join(ANTIGRAVITY).join("plugin.json").is_file());
        assert_eq!(s.timers().running(), None);
    });
    step(client, "and the day opens", |client| {
        client.choose("button", "Go to your day");
        client.shows("Nothing needs you today");
    });
}

#[test]
fn ac267a_ac267b_ac267d_ac267e_a_part_that_fails_is_offered_again_and_a_store_that_is_opened_ends_connected() {
    let s = an_origin_with_a_password().with_timers();
    s.timers().refuses();
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "once it is open, Claude Code and the reminders are offered", |client| {
        opens(client, &web, shape);
        asks_for_an_address(client, path(&s.store()));
        client.fill("Address", path(&s.root().join("origin")));
        client.choose("button", BRING_IT);
        client.offers("heading", WHAT_PASSWORD);
        client.fill("Password", PASSWORD);
        client.choose("button", OPEN_IT);
        offers_ticked(client, &["Claude Code", "Reminders"]);
        client.shows(TWO_THINGS);
        client.shows(FOR_CLAUDE_CODE);
        client.shows(OF_ANOTHER);
        reads_well(client, CONNECTS, shape);
    });
    step(client, "the reminders do not start, and are offered again alone", |client| {
        client.choose("button", "Connect");
        client.shows(NOT_STARTED);
        client.shows("Claude Code is connected. The timer did not start (");
        offers_ticked(client, &["Reminders"]);
        client.offers("button", "Go on without them");
        reads_well(client, NOT_STARTED, shape);
        assert!(s.home().join(".claude/skills/pinax/SKILL.md").is_file(), "what was done stays done");
    });
    step(client, "tried again they start, and the last screen names both", |client| {
        s.timers().is_well();
        client.choose("button", "Try again");
        ends_with(client, IS_OPEN, CLAUDE_AND_REMINDERS, OPEN_NOW);
        client.shows("The reminders are of the brain in ~/pinax, not of this one");
        reads_well(client, IS_OPEN, shape);
        assert!(s.timers().running().is_some());
    });
    step(client, "and the day opens", |client| {
        client.choose("button", "Go to your day");
        client.offers("heading", TODAY);
        client.shows(SECRET);
    });
}

#[test]
fn ac267b_ac267c_ac267d_ac267e_one_that_is_left_is_offered_alone_and_can_be_gone_on_without() {
    let s = reminded_of_its_own();
    s.pinax(&["setup", "--yes", "--no-reminders"]).ok();
    s.timers().refuses();
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "with Claude Code connected the reminders alone are offered", |client| {
        makes_one_with_a_key_file(client, &web, shape);
        offers_ticked(client, &["Reminders"]);
        client.shows(ONE_THING);
        client.shows(FOR_THE_REMINDERS);
        reads_well(client, ONE_THING, shape);
    });
    step(client, "they do not start, and it goes on without them", |client| {
        client.choose("button", "Connect");
        client.shows(NOT_STARTED);
        client.choose("button", "Go on without them");
        ends_with(client, READY, "Claude Code", OPEN_NOW);
    });
}

fn of(s: &Sandbox, who: &str) {
    let files = [s.home().join(CLAUDE).join(".claude-plugin/plugin.json")].into_iter().chain(reminders_files(s));
    files.for_each(|file| is_marked_by(&file, who));
}

#[test]
fn ac267c_ac267e_ac268g_with_nothing_left_to_offer_the_step_is_not_shown_and_what_somebody_else_wrote_does_not_count() {
    let cases = [
        ((|_| {}) as fn(&Sandbox), CLAUDE_AND_REMINDERS, OPEN_NOW),
        (|s| of(s, "Home Manager"), CLAUDE_AND_REMINDERS, OPEN_NOW),
        (|s| of(s, "another"), "Nothing yet", LATER),
    ];
    for (plant, connected, says) in cases {
        let s = reminded_of_its_own();
        s.pinax(&["setup", "--yes"]).ok();
        plant(&s);
        let web = s.serve(&[]);
        let client = &mut s.client();
        step(client, "the last screen comes at once", |client| {
            makes_one_with_a_key_file(client, &web, SHAPES[0]);
            ends_with(client, READY, connected, says);
        });
    }
}

#[test]
fn ac267c_ac267e_beside_an_agent_s_folder_of_somebody_else_the_reminders_alone_are_offered_and_named() {
    let s = reminded_of_its_own();
    s.pinax(&["setup", "--yes", "--no-reminders"]).ok();
    is_marked_by(&s.home().join(CLAUDE).join(".claude-plugin/plugin.json"), "another");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the reminders alone are offered", |client| {
        makes_one_with_a_key_file(client, &web, SHAPES[0]);
        offers_ticked(client, &["Reminders"]);
    });
    step(client, "and the last screen names them alone", |client| {
        client.choose("button", "Connect");
        ends_with(client, READY, "Reminders", "This computer looks every 15 minutes, also while Pinax is closed");
        assert!(s.timers().running().is_some());
    });
}
