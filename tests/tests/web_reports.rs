use pinax_spec::Sandbox;
use pinax_spec::changing::{UNDO, done, press_in};
use pinax_spec::reading::{SHAPES, in_order, never_says, reads_well};
use pinax_spec::reports::{AROUND, FAULT, WISH, asked_for, reported, three};
use pinax_spec::waiting::{Reading, named, script, texts};
use pinax_spec::walking::step;
use serde_json::Value;

const REPORTS: &str = "Reports about Pinax";

const COMPUTER: &str = "Pinax on this computer";

const ASKS: &str = "Ask agents to report what went wrong with Pinax";

const LISTED: &str = "document.querySelectorAll('[data-rows=\"Reports about Pinax\"] > li').length";

const FOCUSED_IN: &str =
    "document.activeElement?.closest('[data-rows=\"Reports about Pinax\"] > li')?.textContent ?? ''";

fn is_on() -> Reading<Value> {
    script(
        "[...document.querySelectorAll('main button[aria-pressed]')].find((at) => at.checkVisibility())
            ?.getAttribute('aria-pressed') ?? 'no switch'",
    )
    .called("the switch")
}

fn ids(s: &Sandbox) -> usize {
    s.pinax(&["report", "--json"]).ok().json()["reports"].as_array().expect("the reports").len()
}

const FIRST: &str = "[aria-label='Reports about Pinax'] > li:first-child";

fn buttons() -> Reading<Vec<String>> {
    texts(&format!("[...document.querySelectorAll(\"{FIRST} button\")].map((at) => at.textContent.trim())"))
}

#[test]
fn ac276a_ac276b_ac276e_reports_are_told_on_the_day_and_read_copied_and_put_away_on_their_page() {
    let s = asked_for();
    three(&s);
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client_with_a_browser_of_its_own();
    let origin = web.origin().to_owned();

    step(client, "the day begins with how many there are and what the newest says", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        in_order(client, &["3 reports about Pinax", &format!("The newest: {AROUND}"), "Wednesday 9 December"]);
        reads_well(client, "a day with a message of reports", shape);
    });
    step(client, "Read them opens their page, the newest first", |client| {
        client.choose("button", "Read them");
        client.is_at(&format!("{origin}/reports"));
        client.is_titled(REPORTS);
        let gear = "document.querySelector('header a[href=\"/computer\"]').getAttribute('aria-current')";
        client.has(script(gear).called("the mark of the gear"), "true");
        client.offers("heading", REPORTS);
        in_order(
            client,
            &[
                "What your agents ran into while they used it. They stay in this brain.",
                "Went around it",
                "Today, 11:20 · Shelves for the hall",
                AROUND,
                "Used: pinax find. Did instead: grep over log.md.",
                "Wish",
                "Yesterday, 16:05",
                WISH,
                "Fault",
                "Monday, 09:40",
                FAULT,
                "Used: pinax meet --list.",
                ASKS,
            ],
        );
        client.has(is_on(), "true");
        reads_well(client, "the reports", shape);
    });
    step(client, "Copy puts one on the clipboard as text, without the page it was about", |client| {
        client.may_read_the_clipboard();
        client.has(buttons(), ["Copy", "Done"].map(str::to_owned).to_vec());
        press_in(client, FIRST, "Copy");
        let copied =
            format!("Went around it, 2026-12-09 11:20\n{AROUND}\nUsed: pinax find\nDid instead: grep over log.md.");
        client.has(script("navigator.clipboard.readText()").called("the clipboard"), copied);
        client.shows("Copied");
    });
    step(client, "Done takes it away, the next one has the focus, and Undo brings it back", |client| {
        press_in(client, FIRST, "Done");
        done(client, "The report is put away");
        client.has(LISTED, 2);
        client.gone(AROUND);
        client.waits_for(script(FOCUSED_IN), "the focus in the next one", |at| {
            at.as_str().is_some_and(|text| text.contains(WISH))
        });
        assert_eq!(ids(&s), 2);
        reads_well(client, "with one put away", shape);
        client.choose("button", UNDO);
        done(client, "Undone: it is listed again");
        client.shows(AROUND);
        assert_eq!(ids(&s), 3);
    });
    step(client, "closed on the day, the message stays away until there is a newer one", |client| {
        client.goto(&format!("{origin}/"));
        client.shows("3 reports about Pinax");
        client.choose("button", "Dismiss banner");
        client.gone("3 reports about Pinax");
        client.reload();
        never_says(client, "Wednesday 9 December", &["reports about Pinax"]);
        let beside = &mut s.client();
        beside.open_let_in_as(client, &format!("{origin}/"));
        never_says(beside, "Wednesday 9 December", &["reports about Pinax"]);
        reported(&s, "2026-12-09T11:40:00Z", &["wish", "One more"]);
        client.shows("4 reports about Pinax");
        client.shows("The newest: One more");
    });
    step(client, "a file that is no report is named on the page", |client| {
        client.choose("button", "Read them");
        client.shows("One more");
        let newest = s.pinax(&["report"]).ok().stdout[..4].to_owned();
        let file = format!("reports/{newest}.toml");
        let held = s.read(&file);
        s.write(&file, "text = 3\n");
        client.shows("Not every report can be read");
        client.shows(&file);
        client.has(LISTED, 3);
        client.shows(AROUND);
        reads_well(client, "a report that cannot be read", shape);
        s.write(&file, &held);
        client.shows("One more");
        client.gone("Not every report can be read");
    });
    step(client, "what is on the page goes as what is private is hidden, and the day has no word of it", |client| {
        client.choose("button", "Privacy");
        client.pick("Hide what is private");
        client.offers("button", "Privacy, on");
        client.gone("One more");
        client.offers("heading", REPORTS);
        never_says(client, ASKS, &["One more", AROUND, WISH, FAULT, "Went around it"]);
        reads_well(client, "the page while what is private is hidden", shape);
        client.goto(&format!("{origin}/"));
        never_says(client, "Wednesday 9 December", &["about Pinax", "One more", WISH]);
    });
}

#[test]
fn ac276b_ac276c_the_gear_leads_to_the_page_whose_switch_turns_the_setting_and_which_is_followed() {
    let s = asked_for();
    s.wants_reports(None);
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();
    let wanted = || s.pinax(&["report", "--json"]).ok().json()["wanted"].clone();

    step(client, "with none there is the switch alone, off", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.choose("link", COMPUTER);
        client.choose("link", REPORTS);
        client.is_at(&format!("{}/reports", web.origin()));
        client.offers("heading", REPORTS);
        client
            .shows("They write down a fault, a wish, or a time they went around a feature. Nothing is sent anywhere.");
        client.has(is_on(), "false");
        client.has(LISTED, 0);
        reads_well(client, "no reports", shape);
    });
    step(client, "the switch turns the setting on, and off again", |client| {
        client.has_so_many(&named("button", ASKS), 1);
        client.choose("button", ASKS);
        client.has(is_on(), "true");
        assert_eq!(wanted(), true);
        client.choose("button", ASKS);
        client.has(is_on(), "false");
        assert_eq!(wanted(), false);
        client.choose("button", ASKS);
        client.has(is_on(), "true");
    });
    step(client, "one that cannot be turned says why, until it is pressed again", |client| {
        let settings = s.read("pinax.toml");
        s.write("pinax.toml", &format!("{settings}\n[quiet]\nfocus = -1\n"));
        client.has(is_on(), "false");
        client.choose("button", ASKS);
        client.shows("quiet.focus");
        s.write("pinax.toml", &settings);
        client.has(is_on(), "true");
        client.choose("button", ASKS);
        client.has(is_on(), "false");
        client.gone("quiet.focus");
        client.choose("button", ASKS);
        client.has(is_on(), "true");
        assert_eq!(wanted(), true);
    });
    step(client, "what an agent writes is there at once", |client| {
        three(&s);
        client.has(LISTED, 3);
        in_order(client, &["Went around it", AROUND, "Wish", WISH, "Fault", FAULT]);
        reads_well(client, "the reports", shape);
    });
    step(client, "and the day tells of them", |client| {
        client.choose("link", "Pinax");
        client.shows("3 reports about Pinax");
        reads_well(client, "a day with a message of reports", shape);
    });
}
