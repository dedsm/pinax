use std::fs;

use pinax_spec::computer::HALL;
use pinax_spec::first_start::{CLAUDE, is_marked_by, manifest};
use pinax_spec::newest::NEWER;
use pinax_spec::updating::NEXT;
use pinax_spec::{Client, Sandbox, Serving, reminders_files};

use crate::Draw;

const TITLE: &str = "Pinax on this computer";

fn of_the_persons_own(s: Sandbox) -> Sandbox {
    fs::rename(s.store(), s.home().join("pinax")).expect("the store goes where Pinax looks for one");
    let s = s.without("PINAX_DIR").without("PINAX_NOW");
    s.pinax(&["hooks", "--install"]).ok();
    s
}

fn behind() -> Sandbox {
    let s = Sandbox::new().with_timers();
    s.left_by_an_older_pinax();
    s
}

fn on_the_page(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.choose("link", TITLE);
    client.offers("heading", TITLE);
    client
}

fn drawn(s: &Sandbox, draw: Draw<'_>, does: impl FnOnce(&mut Client)) {
    let web = s.serve(&[]);
    let mut client = on_the_page(s, &web);
    does(&mut client);
    draw(&mut client);
}

fn syncs(client: &mut Client) {
    client.choose("button", "Sync…");
    client.shows("Do you use this brain on another computer?");
    client.shows("your agent's manual");
}

pub fn a_sync_asked_for(draw: Draw<'_>) {
    drawn(&of_the_persons_own(behind()), draw, |client| client.offers("button", "Sync…"));
}

pub fn what_a_sync_changes(draw: Draw<'_>) {
    drawn(&of_the_persons_own(behind()), draw, syncs);
}

pub fn a_sync_refused(draw: Draw<'_>) {
    let s = behind();
    s.write(HALL, "# Mine\n");
    s.write("log.md", "# Log\n");
    drawn(&of_the_persons_own(s), draw, |client| {
        syncs(client);
        client.choose("button", "Sync");
        client.shows("Nothing was synced");
    });
}

pub fn synced(draw: Draw<'_>) {
    drawn(&of_the_persons_own(behind()), draw, |client| {
        syncs(client);
        client.choose("button", "Sync");
        client.shows("One more thing for your agent");
    });
}

pub fn of_a_newer_pinax(draw: Draw<'_>) {
    let s = behind();
    s.synced_by("99.0.0", "2026-01-01T00:00:00Z");
    drawn(&of_the_persons_own(s), draw, |client| client.shows("synced by a newer Pinax"));
}

pub fn what_is_left_to_connect(draw: Draw<'_>) {
    drawn(&of_the_persons_own(behind()), draw, |client| {
        client.choose("button", "Connect…");
        client.shows("Two things make your brain more useful here.");
    });
}

fn all_connected() -> Sandbox {
    let s = Sandbox::new().with_timers();
    s.committed_store();
    let s = of_the_persons_own(s);
    s.pinax(&["setup", "--yes"]).ok();
    s
}

pub fn up_to_date_and_connected(draw: Draw<'_>) {
    drawn(&all_connected(), draw, |client| client.shows("Claude Code knows your brain"));
}

pub fn by_home_manager(draw: Draw<'_>) {
    let s = all_connected();
    is_marked_by(&manifest(&s, CLAUDE), "Home Manager");
    reminders_files(&s).iter().for_each(|file| is_marked_by(file, "Home Manager"));
    drawn(&s, draw, |client| client.shows("By Home Manager"));
}

fn with_a_store() -> Sandbox {
    let s = Sandbox::new().with_curl();
    s.committed_store();
    s
}

pub fn never_looked(draw: Draw<'_>) {
    let s = with_a_store();
    s.curl().is_offline();
    drawn(&s, draw, |client| {
        client.shows("Not looked yet.");
        client.choose("button", "Look for a newer one");
        client.shows("GitHub gave no answer.");
    });
}

pub fn the_newest(draw: Draw<'_>) {
    let s = with_a_store();
    s.newest_is("0.0.9");
    drawn(&s, draw, |client| {
        client.offers("heading", TITLE);
        client.shows("Looked today at");
    });
}

pub fn a_newer_one_is_out(draw: Draw<'_>) {
    let s = Sandbox::new().with_pinax_installed().with_curl().with_no_program_that_takes_a_sum();
    s.committed_store();
    s.newest_is(NEWER);
    let web = s.serve_by(&s.installed());
    let mut client = on_the_page(&s, &web);
    client.shows("the line you installed it with");
    draw(&mut client);
}

pub fn a_newer_one_is_told_on_the_day(draw: Draw<'_>) {
    let s = with_a_store();
    s.newest_is(NEWER);
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.offers("button", "What is new");
    draw(&mut client);
}

fn with_the_next() -> Sandbox {
    let s = Sandbox::new().with_the_next_released();
    s.committed_store();
    s.installed_pinax().run(&["setup", "--yes"]).ok();
    s
}

pub fn an_update_is_offered(draw: Draw<'_>) {
    let s = with_the_next();
    let web = s.serve_by(&s.installed());
    let mut client = on_the_page(&s, &web);
    client.offers("button", "Update");
    draw(&mut client);
}

pub fn an_update_on_its_way(draw: Draw<'_>) {
    let s = with_the_next();
    let web = s.serve_by(&s.installed());
    let mut client = on_the_page(&s, &web);
    client.hold_answers("/api/computer/update");
    client.choose("button", "Update");
    client.shows("Leave Pinax open.");
    draw(&mut client);
}

pub fn an_update_that_failed(draw: Draw<'_>) {
    let s = with_the_next();
    let web = s.serve_by(&s.installed());
    let mut client = on_the_page(&s, &web);
    client.offers("button", "Update");
    s.curl().is_offline();
    client.choose("button", "Update");
    client.shows("Pinax was not updated");
    draw(&mut client);
}

fn updated(s: &Sandbox, draw: Draw<'_>) {
    let mut web = s.serve_by(&s.installed());
    let mut client = on_the_page(s, &web);
    client.choose("button", "Update");
    web.goes_on_as_the_next();
    client.shows(&format!("You have Pinax {} now", *NEXT));
    draw(&mut client);
}

pub fn after_an_update(draw: Draw<'_>) {
    updated(&with_the_next(), draw);
}

pub fn after_an_update_that_left_a_part(draw: Draw<'_>) {
    let s = with_the_next();
    s.timers().is_silent();
    updated(&s, draw);
}

pub fn an_update_is_offered_on_the_day(draw: Draw<'_>) {
    let s = with_the_next();
    let web = s.serve_by(&s.installed());
    let mut client = s.client();
    client.open(web.address());
    client.offers("button", "What is new");
    draw(&mut client);
}
