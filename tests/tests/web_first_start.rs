use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use pinax_spec::first_start::{
    CHOOSE, MAKE_ONE, NONE_YET, READY, SAVE_A_COPY, Stick, THERE_ALREADY, TODAY, WELCOME, WHAT_NAME, WHAT_OPENS, WHERE,
    goes_on_to, is_kept_from_every_answer, is_kept_from_every_other_answer, is_told_where_it_is_and_what_protects_it,
    leads_to, reaches_what_opens_it, six_words,
};
use pinax_spec::reading::{SHAPES, reads_well, reads_well_but_for_its_segmented_control};
use pinax_spec::typed::{ASKED, LOCKED_KEY, OFFERED, PASSWORD};
use pinax_spec::waiting::{field, named, page_text, script};
use pinax_spec::walking::{interrupted, step};
use pinax_spec::workload::project;
use pinax_spec::{Client, RECIPIENTS, Sandbox, Serving, on_path};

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
    let s = Sandbox::with_nothing_yet();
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
        client.gone("Open a brain you have");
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
        client.offers("heading", READY);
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
        is_told_where_it_is_and_what_protects_it(client, path(&s.store()));
        client.shows("Your key file");
        client.shows("You have no copy of it yet.");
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

    step(client, "both are missing, and nothing is asked before they are there", |client| {
        opens(client, &web, shape);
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
        client.offers("heading", READY);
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
