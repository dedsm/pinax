use std::fs;

use pinax_spec::computer::HALL;
use pinax_spec::first_start::{CLAUDE, is_marked_by, manifest};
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
