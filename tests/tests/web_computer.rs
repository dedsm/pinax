use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use pinax_spec::computer::{GATE_SAID, HALL};
use pinax_spec::first_start::{ANTIGRAVITY, CLAUDE, is_marked_by, manifest};
use pinax_spec::newest::{NEW, NEWER, REST, page_of};
use pinax_spec::noted::news;
use pinax_spec::reading::{SHAPES, headings, never_says, reads_well};
use pinax_spec::store::VERSION;
use pinax_spec::waiting::{Reading, named, script, the_box};
use pinax_spec::walking::step;
use pinax_spec::{Client, Sandbox, reminders_files};
use serde_json::{Value, json};

const COMPUTER: &str = "Pinax on this computer";

const IS_BEHIND: &str =
    "The manual in your brain is of an older Pinax. A sync brings it up to date, and tells what is new.";

const ASKED_ON_THE_DAY: &str = "the store's manual is not this Pinax's — run pinax sync";

const TO_CHECK: &str =
    "You wrote your own instructions in PERSONAL.md. Some may go against the new manual. Ask Claude Code to read them:";

const TO_THE_AGENT: &str = "/pinax --sync I ran the sync already: read what I wrote for you against the new manual";

const NOTHING_YET: &str = "Nothing yet. Claude Code can learn to use your brain, and this computer can show reminders.";

const BOTH: &str = "Claude Code knows your brain, and this computer looks every 15 minutes whether something is due.";

const UP_TO_DATE: &str =
    "[...document.querySelectorAll('main span')].filter((at) => at.textContent === 'Up to date').length";

const LAST_OF_THE_BAR: &str = "(() => {
    const right = (at) => at.getBoundingClientRect().right;
    const all = [...document.querySelectorAll('header:not(main *) :is(a, button)')].filter((at) => at.checkVisibility());
    const last = all.sort((a, b) => right(a) - right(b)).at(-1);
    return [last?.getAttribute('href'), last?.getAttribute('aria-current')];
})()";

fn behind() -> Sandbox {
    let s = Sandbox::new().with_timers();
    s.left_by_an_older_pinax();
    s
}

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout
}

#[track_caller]
fn has_the_gear_last(client: &mut Client, is_there: bool) {
    client.has(script(LAST_OF_THE_BAR).called("the last of the bar"), json!(["/computer", is_there.then_some("page")]));
}

#[test]
fn ac268a_ac268c_ac268d_ac268e_ac268g_the_store_is_synced_from_the_page_of_this_computer() {
    let s = behind();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let before = head(&s);

    step(client, "the gear is the last of the bar, and what the day says of the manual opens its page", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.offers("link", ASKED_ON_THE_DAY);
        has_the_gear_last(client, false);
        client.choose("link", ASKED_ON_THE_DAY);
        client.offers("heading", COMPUTER);
        client.is_at(&format!("{}/computer", web.origin()));
        client.is_titled(COMPUTER);
        has_the_gear_last(client, true);
    });
    step(client, "it has three boxes, and says why a sync is asked for", |client| {
        client.has(
            "[...document.querySelectorAll('h1')].filter((at) => at.checkVisibility()).map((at) => at.textContent)",
            json!([COMPUTER]),
        );
        client.has(headings(), [&format!("Pinax {VERSION}"), "Your agent's manual", "Connected"].map(str::to_owned));
        client.shows(IS_BEHIND);
        client.shows(NOTHING_YET);
        client.has(UP_TO_DATE, 0);
        reads_well(client, COMPUTER, shape);
    });
    step(client, "the box says what a sync changes, and Not now leaves all as it was", |client| {
        client.choose("button", "Sync…");
        client.offers("dialog", &format!("Sync your brain with Pinax {VERSION}"));
        client.shows("This changes, in one commit that is sent as any other:");
        client.shows("1 file of your agent's manual");
        client.shows("1 page, whose milestones get a code");
        client.shows("What you wrote stays as it is. The fields at the top of a page may be put in order.");
        client.shows("Do you use this brain on another computer?");
        client.shows("Update Pinax there first. An older Pinax may not be able to read what a sync changes.");
        reads_well(client, "what a sync changes", shape);
        client.choose("button", "Not now");
        client.has_so_many(&the_box(), 0);
        client.is_focused(&named("button", "Sync…"));
        assert_eq!(head(&s), before);
    });
    step(client, "one that is refused says why, with the file, and offers to try again", |client| {
        let hall = s.read(HALL);
        s.write(HALL, &format!("{hall}\nNot committed.\n"));
        client.choose("button", "Sync…");
        client.shows("1 page, whose milestones get a code");
        client.choose("button", "Sync");
        client.shows("Nothing was synced");
        client.shows(&format!(
            "1 file holds changes that are not committed yet: {HALL}. If your agent is at work, let it end first."
        ));
        client.offers("button", "Try again");
        reads_well(client, "a sync that is refused", shape);
        assert_eq!(head(&s), before);
        s.write(HALL, &hall);
    });
    step(client, "tried again it is made, and tells what is new and what the agent is to read", |client| {
        client.hold_answers("/api/computer/sync");
        client.choose("button", "Try again");
        client.press_on(&the_box(), "Escape");
        client.let_answers_come();
        client.offers("dialog", &format!("Your brain is synced with Pinax {VERSION}"));
        client.offers("heading", "New in Pinax since the last sync");
        client.offers("heading", "One more thing for your agent");
        for note in &news()[..2] {
            client.shows(&note.line.replace('`', ""));
            client.shows(&note.way().expect("how to try what is new").replace('`', ""));
        }
        client.has("document.querySelectorAll('[role=dialog] li a[href^=\"https://dedsm.github.io/\"]').length", 2);
        client.shows(TO_CHECK);
        client.shows(TO_THE_AGENT);
        reads_well(client, "a store that is synced", shape);
        assert_ne!(head(&s), before);
    });
    step(client, "and the page says it is up to date", |client| {
        client.choose("button", "Done");
        client.has(UP_TO_DATE, 1);
        client.shows(&format!("Synced with Pinax {VERSION}."));
        client.has_so_many(&named("button", "Sync…"), 0);
        reads_well(client, "a manual that is up to date", shape);
    });
}

#[test]
fn ac268a_ac268f_what_is_left_is_connected_from_the_page_also_while_what_is_private_is_hidden() {
    let s = behind();
    s.home_dir(".claude");
    let in_the_way = s.home().join(".claude/skills");
    fs::write(&in_the_way, "not a folder").expect("a file in the way");
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "the gear is there on a page, on a list and while what is private is hidden", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.offers("link", COMPUTER);
        for path in ["lists/projects", HALL] {
            client.goto(&format!("{}/{path}", web.origin()));
            client.shows("Hall");
            has_the_gear_last(client, false);
        }
        client.choose("button", "Privacy");
        client.pick("Hide what is private");
        client.offers("button", "Privacy, on");
        has_the_gear_last(client, false);
        client.choose("link", COMPUTER);
        client.offers("heading", COMPUTER);
        client.shows(NOTHING_YET);
        client.gone("Hall");
        reads_well(client, "with what is private hidden", shape);
    });
    step(client, "Connect opens the step of the first start in a box", |client| {
        client.choose("button", "Connect…");
        client.offers("dialog", "Connect it to this computer");
        client.has_so_many(&named("checkbox", "Claude Code"), 1);
        client.has_so_many(&named("checkbox", "Reminders"), 1);
        reads_well(client, "what is left to connect", shape);
        client.choose("button", "Not now");
        client.has_so_many(&the_box(), 0);
        client.shows(NOTHING_YET);
        assert_eq!(s.timers().running(), None);
    });
    step(client, "what fails is told there, and what was done stays", |client| {
        client.choose("button", "Connect…");
        client.choose("button", "Connect");
        client.shows("Claude Code could not be connected");
        client.shows("The reminders are started.");
        client.choose("button", "Go on without it");
        client.has_so_many(&the_box(), 0);
        client.shows(
            "This computer looks every 15 minutes whether something is due. Claude Code can learn to use your brain.",
        );
        assert!(s.timers().running().is_some());
    });
    step(client, "with nothing left there is no button", |client| {
        fs::remove_file(&in_the_way).expect("the file taken away");
        client.choose("button", "Connect…");
        client.has_so_many(&named("checkbox", "Reminders"), 0);
        client.choose("button", "Connect");
        client.shows(BOTH);
        client.shows("Claude Code, and reminders");
        client.has_so_many(&named("button", "Connect…"), 0);
        reads_well(client, "with all connected", shape);
        assert!(manifest(&s, CLAUDE).is_file());
    });
    step(client, "what Home Manager wrote is said to be its, with no button", |client| {
        is_marked_by(&manifest(&s, CLAUDE), "Home Manager");
        reminders_files(&s).iter().for_each(|file| is_marked_by(file, "Home Manager"));
        client.reload();
        client.shows("By Home Manager");
        client.shows("Claude Code, and reminders. You change them in your configuration.");
        client.has_so_many(&named("button", "Connect…"), 0);
        reads_well(client, "by Home Manager", shape);
    });
}

const BY_A_NEWER: &str =
    "Your brain was synced by a newer Pinax than the one on this computer. Bring this one up to date.";

#[test]
fn ac268b_ac268d_ac268e_ac268g_what_the_command_says_is_said_in_the_box_and_a_newer_pinax_offers_no_sync() {
    let s = behind();
    fs::remove_file(s.store().join(".pinax-version")).expect("the stamp");
    s.is_saved_as_it_is();
    let git = s.git_that_refuses_a_commit();
    let web = s.serve_with(&[("PINAX_GIT", &git.program)]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "what the gate said is in the box", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.choose("link", COMPUTER);
        client.choose("button", "Sync…");
        client.choose("button", "Sync");
        client.shows("Nothing was synced");
        client.shows("the store is as it was");
        client.shows(GATE_SAID);
        reads_well(client, "a sync the gate refuses", shape);
    });
    step(client, "and what the command says besides, once it is made", |client| {
        git.commits_again();
        client.choose("button", "Try again");
        client.offers("dialog", &format!("Your brain is synced with Pinax {VERSION}"));
        client.shows("NOT stamped — check the store with");
        reads_well(client, "a sync with more to say", shape);
        client.choose("button", "Done");
    });
    step(client, "one synced by a newer Pinax is said to be, and no sync is offered", |client| {
        s.write(".pinax-version", "24\n");
        s.synced_by("99.0.0", "2020-01-01T00:00:00Z");
        client.reload();
        client.shows(BY_A_NEWER);
        client.has_so_many(&named("button", "Sync…"), 0);
        reads_well(client, "synced by a newer Pinax", shape);
    });
    step(client, "nor does what the day says of it open the page", |client| {
        client.choose("link", "Pinax");
        let says = "the store was synced by a newer Pinax — bring this machine up to date";
        client.shows(says);
        client.has_so_many(&named("link", says), 0);
    });
}

#[test]
fn ac268f_beside_what_home_manager_and_somebody_else_wrote_what_is_left_is_offered() {
    let s = behind();
    s.home_dir(".gemini");
    s.pinax(&["setup", "--yes"]).ok();
    is_marked_by(&manifest(&s, CLAUDE), "Home Manager");
    fs::remove_dir_all(s.home().join(ANTIGRAVITY)).expect("one that is not there");
    reminders_files(&s).iter().for_each(|file| is_marked_by(file, "another"));
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "each is told by who wrote it, and the one that is left is offered", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.choose("link", COMPUTER);
        client.shows(
            "Antigravity can learn to use your brain. Home Manager connected Claude Code: you change that in your \
             configuration. Pinax leaves what is there for the reminders as it is, and pinax setup says why.",
        );
        reads_well(client, "what each wrote", shape);
        client.choose("button", "Connect…");
        client.has_so_many(&named("checkbox", "Antigravity"), 1);
        client.has("document.querySelectorAll('[role=dialog] input').length", 1);
    });
    step(client, "with it connected nothing is offered any more, and what another wrote is still left", |client| {
        client.choose("button", "Connect");
        client.shows("Antigravity knows your brain.");
        client.shows("Pinax leaves what is there for the reminders as it is");
        client.has_so_many(&named("button", "Connect…"), 0);
    });
}

const IS_OUT: &str = "Pinax 99.0.0 is out";

const DAILY: &str = "Look for a newer Pinax once a day, while Pinax is open";

const SAYS_WHAT_IS_ASKED: &str = "It asks GitHub for the number of the latest one, and sends nothing about your brain.";

const NO_ANSWER: &str = "GitHub gave no answer. Try again later.";

const GUIDE: &str = "https://dedsm.github.io/pinax/guides/look-after-the-store/#after-you-install-a-newer-pinax";

const INSTALL_LINE: &str = "curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh";

const MESSAGE: &str =
    "[...document.querySelectorAll('section')].filter((at) => at.textContent.includes('Pinax 99.0.0 is out')).length";

fn leads_to(link: &str) -> Reading<Value> {
    script(&format!("[...document.querySelectorAll('main a')].find((at) => at.textContent === '{link}')?.href ?? ''"))
}

#[test]
fn ac269b_ac269c_ac269d_a_newer_pinax_is_told_on_the_day_and_in_the_bar_and_its_page_says_how_it_is_had() {
    let s = Sandbox::new().with_pinax_installed().with_curl();
    s.committed_store();
    s.newest_is(NEWER);
    let web = s.serve_by(&s.installed());
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "the day has a message, and the bar a button", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.offers("button", IS_OUT);
        client.has(MESSAGE, 1);
        client.shows(&NEW[0].replace('`', ""));
        client.has_so_many(&named("button", "Update"), 0);
        reads_well(client, "a day with a message of a newer one", shape);
    });
    step(client, "What is new opens the page, with what is new and how it is had", |client| {
        client.choose("button", "What is new");
        client.is_at(&format!("{}/computer", web.origin()));
        client.offers("heading", IS_OUT);
        client.shows(&format!("You have {VERSION}."));
        NEW.iter().for_each(|line| client.shows(&line.replace('`', "")));
        client.shows(REST);
        client.has(leads_to("All that changed"), page_of(NEWER));
        client.shows("run in a terminal the line you installed it with");
        client.shows(INSTALL_LINE);
        client.has(leads_to("the guide"), GUIDE);
        client.offers("button", IS_OUT);
        reads_well(client, "how a newer one is had", shape);
    });
    step(client, "the message is closed once, and the button stays, on a page too", |client| {
        client.goto(&format!("{}/", web.origin()));
        client.has(MESSAGE, 1);
        client.choose("button", "Dismiss banner");
        client.has(MESSAGE, 0);
        client.reload();
        client.offers("button", IS_OUT);
        client.offers("button", "Capture");
        client.has(MESSAGE, 0);
        client.goto(&format!("{}/lists/projects", web.origin()));
        client.choose("button", IS_OUT);
        client.offers("heading", IS_OUT);
    });
    step(client, "once this one is the newest, neither is there", |client| {
        s.newest_is(VERSION);
        client.choose("button", "Look again");
        client.shows("The newest");
        client.shows("Looked today at 09:00.");
        client.has_so_many(&named("button", IS_OUT), 0);
        reads_well(client, "the newest", shape);
    });
}

#[test]
fn ac269b_ac269d_ac269e_before_any_answer_it_says_so_and_the_switch_turns_the_daily_look_off() {
    let s = Sandbox::new().with_curl();
    s.committed_store();
    s.curl().is_offline();
    let heard = s.hears_curl();
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();
    let switch = named("button", DAILY);
    let is_on = || {
        script(&format!(
            "document.querySelector('main button[aria-pressed]')?.getAttribute('aria-pressed') ?? '{DAILY}'"
        ))
    };

    step(client, "not looked yet, with the button to look, and what is asked of whom", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.choose("link", COMPUTER);
        client.shows("Not looked yet.");
        client.has("document.body.textContent.includes('The newest')", false);
        client.shows(SAYS_WHAT_IS_ASKED);
        client.has(is_on(), "true");
        heard.was_asked();
        client.reload();
        never_says(client, "Not looked yet.", &[NO_ANSWER]);
        reads_well(client, "before any answer", shape);
    });
    step(client, "a look a person asks for says that it got no answer", |client| {
        client.choose("button", "Look for a newer one");
        client.shows(NO_ANSWER);
        client.shows("Not looked yet.");
        reads_well(client, "no answer", shape);
    });
    step(client, "the switch writes the setting", |client| {
        client.has_so_many(&switch, 1);
        client.choose("button", DAILY);
        client.has(is_on(), "false");
        let held = fs::read_to_string(s.local_toml()).expect("the settings");
        assert!(held.starts_with("look_for_updates = false\n[stores."), "{held}");
        client.reload();
        client.has(is_on(), "false");
    });
    step(client, "where the settings cannot be written it cannot be moved, and says where they are", |client| {
        fs::set_permissions(s.local_toml(), fs::Permissions::from_mode(0o444)).expect("settings nobody writes");
        client.reload();
        client.shows("look_for_updates");
        client.shows("local.toml");
        client.has(script("document.querySelector('main button[aria-pressed]')?.ariaDisabled ?? null"), "true");
        reads_well(client, "a switch that cannot be moved", shape);
    });
}
