use pinax_spec::reports::{asked_for, reported, three};
use pinax_spec::waiting::named;
use pinax_spec::{Client, Sandbox};

use crate::Draw;

const TITLE: &str = "Reports about Pinax";

fn drawn(s: &Sandbox, at: &str, draw: Draw<'_>, waits: impl FnOnce(&mut Client)) {
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.offers("button", "Capture");
    client.goto(&format!("{}{at}", web.origin()));
    waits(&mut client);
    draw(&mut client);
}

fn with_three() -> Sandbox {
    let s = asked_for();
    three(&s);
    s
}

pub fn told_on_the_day(draw: Draw<'_>) {
    drawn(&with_three(), "/", draw, |client| client.shows("3 reports about Pinax"));
}

pub fn listed(draw: Draw<'_>) {
    drawn(&with_three(), "/reports", draw, |client| client.shows("Went around it"));
}

pub fn one_put_away(draw: Draw<'_>) {
    drawn(&with_three(), "/reports", draw, |client| {
        client.shows("Went around it");
        client.does("[...document.querySelectorAll('main button')].find((at) => at.textContent === 'Done').click()");
        client.shows("The report is put away");
    });
}

pub fn none_and_off(draw: Draw<'_>) {
    let s = asked_for();
    s.wants_reports(Some(false));
    drawn(&s, "/reports", draw, |client| client.offers("heading", TITLE));
}

pub fn one_not_read(draw: Draw<'_>) {
    let s = with_three();
    s.write("reports/0000.toml", "text = 3\n");
    drawn(&s, "/reports", draw, |client| client.shows("Not every report can be read"));
}

pub fn a_long_one(draw: Draw<'_>) {
    let s = asked_for();
    let text = "Wanted every page that names `projects/the-long-name-of-a-project-nobody-would-choose/its-history.md`, and what was \
                shown had them cut at the end of the line, so that two of them could not be told apart. ";
    reported(&s, "2026-12-09T11:20:00Z", &["fault", text.repeat(3).trim(), "--used", "pinax find --backlinks"]);
    drawn(&s, "/reports", draw, |client| client.shows("Fault"));
}

pub fn asked_after_a_sync(draw: Draw<'_>) {
    let s = Sandbox::new().with_timers();
    s.left_by_an_older_pinax();
    s.wants_reports(None);
    drawn(&s, "/computer", draw, |client| {
        client.choose("button", "Sync…");
        client.choose("button", "Sync");
        client.shows("One question");
        client.has_so_many(&named("button", "Yes, write them down"), 1);
    });
}
