use pinax_spec::reading::{SHAPES, never_says, shuts_the_menu};
use pinax_spec::session_beside::{
    AT_THE_TITLE_S_RIGHT, BUY, CLAUDE, CLOSE, END, HARBOUR, IN_THE_SESSION, KEEP, NOW, PLANNER, ROPE, SESSIONS, SHOW,
    START, STARTED_FROM, YOUR_DAY, address_of, bare, does_not_start, ends, hc_has, heard, hide, is_as_wide, is_said_to,
    listed, machine, more_has, names, opened_at, opens, page, picks_another, reads_well, roped, sent, start, store,
    stored, tabs_to, typed, with, works_on,
};
use pinax_spec::waiting::{field, named, the_page, the_session};
use pinax_spec::walking::{step, step_that_complains};
use pinax_spec::workload::project;
use pinax_spec::{Client, HERDR_ON_PATH, Heard, Sandbox, fm, resolved, review_page};
use serde_json::{Value, json};

const MOVE: &str = "Work on this page";

const FROM_A_PAGE: &str = "/api/session?from=projects/x.md&cols=80&rows=24";

const UNREADABLE: &str = "Working on a page that cannot be read";

const NOW_ON_PAT: &str = "I am now on resources/pat.md: \"this page\" means that one from here on.";

const UNDER_THE_BAR: &str = "(says) => {
    const session = document.querySelector('[aria-label=\"Agent sessions\"]');
    const is = (text) => (says instanceof RegExp ? says.test(text) : text === says);
    const said = [...session.querySelectorAll('p')].find((at) => is(at.textContent.trim()));
    const named = (at) => at.ariaLabel ?? document.getElementById(at.getAttribute('aria-labelledby'))?.textContent;
    const cross = [...session.querySelectorAll('button')].find((at) => ['Hide the session', 'Close the session'].includes(named(at)));
    if (!said) return false;
    const [red, green, blue] = getComputedStyle(said).color.match(/[\\d.]+/g).map(Number);
    const top = said.getBoundingClientRect().top;
    const [bar, screen] = [cross, session.querySelector('.xterm')].map((at) => at.getBoundingClientRect());
    return top >= bar.bottom && top < screen.top && red > green + 60 && red > blue + 60;
}";

#[track_caller]
fn never_offers(client: &mut Client, words: &str) {
    #[expect(
        clippy::disallowed_methods,
        reason = "what the session works on was waited for, and is drawn with its buttons"
    )]
    let said = client.eval(IN_THE_SESSION);
    assert!(!said.as_str().expect("a text").contains(words), "{said}");
}

#[track_caller]
fn offers_no_move(client: &mut Client) {
    never_offers(client, MOVE);
}

#[track_caller]
fn no_longer_offers_a_move(client: &mut Client) {
    client.waits_for(IN_THE_SESSION, &format!("without {MOVE:?}"), |said| {
        said.as_str().is_some_and(|said| !said.contains(MOVE))
    });
}

#[track_caller]
fn says_under_the_bar(client: &mut Client, says: &str) {
    client.until(&format!("({UNDER_THE_BAR})({says:?})"));
}

fn space_of(s: &Sandbox, address: &Value) -> Value {
    let held = s.terminals();
    let started = held.iter().find(|one| one["address"] == *address).expect("the session it started");
    started["labels"]["herdr.space"].clone()
}

#[test]
fn ac183c_ac183d_ac183e_ac183j_a_session_is_in_the_one_space_brain_whatever_run_starts_it_and_starts_without_one() {
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let first = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    let spaces = herdr.spaces();
    let made = &spaces[2];
    let of_it = |key: &str| made[key].as_str().map(str::to_owned);
    assert_eq!(of_it("name").as_deref(), Some("Brain"));
    assert_eq!(std::fs::canonicalize(of_it("folder").expect("a folder")).expect("a folder"), {
        std::fs::canonicalize(s.store()).expect("the store")
    });
    assert_eq!(made["active"], false, "what the window shows does not change");
    assert_eq!(space_of(&s, &first), made["id"]);
    let second = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &second), made["id"]);
    drop(web);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let third = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!((space_of(&s, &third), herdr.spaces().len()), (made["id"].clone(), 3), "no second space is made");

    let asked = herdr.asked();
    machine(&s, "labels = [\"herdr.space=sp1\"]");
    let named = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!((space_of(&s, &named), herdr.asked()), (json!("sp1"), asked.clone()), "herdr is asked nothing");
    machine(&s, "labels = []");
    drop(web);

    let other = s.herdr_at("another-herdr");
    let s = s.with_env("PINAX_HERDR", other.to_str().expect("UTF-8"));
    let web = s.serve(&[]);
    let by_variable = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &by_variable), s.herdr("another-herdr").spaces()[2]["id"]);
    assert_eq!(herdr.asked(), asked, "the one PATH has is not asked");
    drop(web);
    let s = s.with_env("PINAX_HERDR", "");
    let web = s.serve(&[]);
    let by_path = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &by_path), made["id"]);
    assert!(herdr.asked().len() > asked.len(), "an empty variable is none");
    drop(web);
    for missing in ["/nonexistent/herdr", "/dev/null"] {
        let web = s.serve_with(&[("PINAX_HERDR", missing)]);
        let with_none = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
        assert_eq!(space_of(&s, &with_none), Value::Null, "{missing}");
    }
}

#[test]
fn ac183e_a_session_starts_with_no_space_when_herdr_never_answers() {
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    for word in ["ls", "space.new"] {
        herdr.is_well();
        herdr.hangs_at(word);
        let started = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
        assert_eq!(space_of(&s, &started), Value::Null, "it hangs at {word}");
        assert!(herdr.asked().iter().any(|asked| asked.contains(word)), "{word}: {:?}", herdr.asked());
    }
}

#[test]
fn ac183c_ac183e_a_session_s_foot_says_why_it_is_not_in_herdr_s_window_until_another_run() {
    const CLOSED: &str = "Not in herdr's window: it was closed when this session started.";
    const NOT_MADE: &str = "Not in herdr's window: herdr did not make its space.";
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let mut client = s.client();
    let says_nothing = |client: &mut Client| {
        never_says(client, "Same session in a terminal", &["Not in herdr"]);
    };
    let starts = |client: &mut Client, path: &str, shows: &str| {
        page(client, &web, path, shows);
        start(client);
        client.shows("ready");
    };

    step(&mut client, "in its space, the day's session says nothing of the window", |client| {
        opened_at(client, &web, "", "Nothing is late");
        start(client);
        client.shows("ready");
        says_nothing(client);
        assert_eq!(s.terminals()[0]["labels"]["herdr.space"], herdr.spaces()[2]["id"]);
    });
    step(&mut client, "with the window closed it says so, and still does once hidden and shown", |client| {
        herdr.is_closed();
        starts(client, "projects/x.md", PLANNER);
        client.shows(CLOSED);
        reads_well(client, "a session not in the window", ("light", 1279));
        hide(client);
        client.choose("button", SHOW);
        client.shows(CLOSED);
        client.reload();
        client.choose("button", SHOW);
        client.shows(CLOSED);
        assert_eq!(s.terminals()[1]["labels"]["herdr.space"], Value::Null);
    });
    step(&mut client, "with an answer that lists no spaces it says no space was made", |client| {
        herdr.is_well();
        herdr.lists_no_spaces();
        starts(client, "projects/y.md", HARBOUR);
        client.shows(NOT_MADE);
    });
    drop(client);
    drop(web);
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run says neither", |client| {
        opened_at(client, &web, "projects/x.md", SHOW);
        client.choose("button", SHOW);
        client.shows("ready");
        says_nothing(client);
        page(client, &web, "projects/y.md", SHOW);
        client.choose("button", SHOW);
        client.shows("ready");
        says_nothing(client);
    });
    let s = stored(Sandbox::new().at(NOW).with_hc()).with_herdr();
    s.herdr(HERDR_ON_PATH).makes_no_space();
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "with no space made it says that too", |client| {
        opened_at(client, &web, "projects/x.md", START);
        start(client);
        client.shows("ready");
        client.shows(NOT_MADE);
    });
    let s = store().without_herdr();
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "with no herdr on the machine nothing is said", |client| {
        opened_at(client, &web, "projects/x.md", START);
        start(client);
        client.shows("ready");
        says_nothing(client);
    });
}

#[test]
fn ac183a_ac183b_ac183k_ac183l_a_session_starts_from_the_day_is_called_your_day_and_can_move_to_a_page() {
    let s = store();
    s.hc(&[("PINAX_DIR", "/elsewhere"), ("PINAX_PAGE", "projects/other.md")], &["server", "start"]).set_up();
    machine(&s, "labels = [\"note=a=b\"]");
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let mut client = s.client();

    step(&mut client, "the day has the button at the right of its title, at both widths", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(START);
        for width in [1440, 760] {
            client.resize(width, 900);
            client.until(&format!("innerWidth === {width} && ({AT_THE_TITLE_S_RIGHT})('{START}')"));
        }
        reads_well(client, "the day", shape);
        client.resize(1440, 900);
    });
    step(&mut client, "it starts the agent in the store, of no page", |client| {
        start(client);
        client.shows("ready");
        is_as_wide(client, 600);
        let store = resolved(&s.store());
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "note": "a=b" }));
        let lines = ["ran claude with 0", &format!("in {store}"), "page ", "skip unset", &format!("store: {store}")];
        assert_eq!(s.agent_saw(), lines);
        works_on(client, "Working on your day", None);
        offers_no_move(client);
        client.gone(START);
        client.shows("Nothing is late");
    });
    step(&mut client, "hidden, the day shows it again, with a menu beside the button", |client| {
        hide(client);
        client.until(&format!("({AT_THE_TITLE_S_RIGHT})('{SHOW}')"));
        does_not_start(client, "Nothing is late");
        more_has(client, &[&["Start another"]]);
        shuts_the_menu(client);
        listed(client, SESSIONS, &[&[CLAUDE, YOUR_DAY, "Running"]]);
    });
    let another = s.session(None, &["claude"]);
    step(&mut client, "its button opens the one that waits, and its menu has the other", |client| {
        s.tell(&another, "wait");
        more_has(client, &[&["Claude Code", "Running"], &["Start another"]]);
        shuts_the_menu(client);
        client.choose("button", SHOW);
        client.shows("did wait");
        is_said_to(client, "Claude Code", "Waiting for you");
        works_on(client, "Working on your day", None);
        hide(client);
        s.hc(&[], &["kill", &another]).set_up();
        s.hc(&[], &["rm", &another]).set_up();
        more_has(client, &[&["Start another"]]);
        shuts_the_menu(client);
    });
    step(&mut client, "one that cannot start says why on the day", |client| {
        machine(&s, "agent = \"not-there\"");
        picks_another(client, "Start another");
        client.shows("No session was started: not-there cannot be run. Put it on PATH");
        client.shows(SHOW);
        machine(&s, "agent = \"claude\"");
    });
    drop(client);
    drop(web);
    let web = s.serve(&[]);
    let mut client = s.client();
    step(&mut client, "a later run knows it too, and shows it beside a page", |client| {
        opened_at(client, &web, "projects/x.md", START);
        opens(client, SESSIONS, YOUR_DAY);
        client.shows("ready");
        works_on(client, "Working on your day", None);
    });
    step(&mut client, "told to work on that page, it is the page's, and the day may start another", |client| {
        client.choose("button", MOVE);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        no_longer_offers_a_move(client);
        heard(&s, &["wait", "I am now on projects/x.md: \"this page\" means that one from here on."]);
        listed(client, SESSIONS, &[&[CLAUDE, PLANNER, "Running"]]);
        client.follow("Pinax");
        client.shows("Nothing is late");
        client.shows(START);
    });
}

#[test]
fn ac183f_ac183h_a_session_that_ended_well_is_gone_at_once_and_one_that_ended_badly_is_closed_by_its_cross() {
    let s = store();
    let lost = s.session(Some("resources/n-abc123.md"), &["cat"]);
    s.hc_is_killed();
    let over = s.session_of_another_store(&["sh", "-c", "exit 0"]);
    let other = s.session_of_another_store(&["cat"]);
    let well = s.session(Some("projects/x.md"), &["claude"]);
    let badly = s.session(Some("projects/y.md"), &["claude"]);
    let killed = s.session(None, &["sh", "-c", "kill -9 $$"]);
    s.tell(&well, "end");
    s.tell(&badly, "fail");
    for address in [&over, &well, &badly, &killed] {
        s.hc(&[], &["wait", address]);
    }
    let web = s.serve(&[]);
    hc_has(&s, &[&lost, &over, &other, &badly, &killed]);
    let client = &mut s.client();

    step(client, "one that ended well while no pinax web ran is not listed, those that ended badly are", |client| {
        opened_at(client, &web, "projects/x.md", START);
        listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"], &[CLAUDE, HARBOUR, "Ended"], &["n-abc123", "Ended"]]);
    });
    step(client, "one that was lost has ended too, and its cross takes it away", |client| {
        opens(client, SESSIONS, "n-abc123");
        is_said_to(client, "cat", "Ended");
        client.choose("button", CLOSE);
        listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"], &[CLAUDE, HARBOUR, "Ended"]]);
        hc_has(&s, &[&over, &other, &badly, &killed]);
    });
    step(client, "the cross of one that ended badly takes it away", |client| {
        opens(client, SESSIONS, HARBOUR);
        client.shows("bye now");
        is_said_to(client, "Claude Code", "Ended");
        works_on(client, "Working on The harbour", Some("/projects/y.md"));
        never_offers(client, END);
        offers_no_move(client);
        reads_well(client, "a session that ended", ("light", 1279));
        client.choose("button", CLOSE);
        client.until("document.querySelector('[aria-label=\"Agent sessions\"]') === null");
        listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"]]);
        hc_has(&s, &[&over, &other, &killed]);
        acts_on_no_other(client, &badly, &other);
        acts_on_no_other(client, &badly, &over);
        hc_has(&s, &[&over, &other, &killed]);
        assert_eq!(s.terminals()[1]["state"], "live");
    });
    step(
        client,
        "one that ends well leaves the menu and hc at once, its last screen staying until it is hidden",
        |client| {
            start(client);
            client.shows("ready");
            typed(client, "hello");
            client.type_on(&the_session(), "end");
            client.press_on(&the_session(), "Enter");
            client.shows("bye now");
            is_said_to(client, "Claude Code", "Ended");
            hc_has(&s, &[&over, &other, &killed]);
            listed(client, SESSIONS, &[&["sh", YOUR_DAY, "Ended"]]);
            client.shows("did hello");
            never_says(client, START, &["no longer followed"]);
            client.choose("button", CLOSE);
            client.gone("did hello");
            client.shows(START);
        },
    );
    step(client, "or until another is opened", |client| {
        start(client);
        client.shows("ready");
        client.type_on(&the_session(), "end");
        client.press_on(&the_session(), "Enter");
        client.shows("bye now");
        opens(client, SESSIONS, YOUR_DAY);
        client.gone("bye now");
        client.choose("button", CLOSE);
        client.gone(SESSIONS);
        hc_has(&s, &[&over, &other]);
    });
}

#[test]
fn ac183g_ac183h_a_session_is_ended_once_agreed_and_stays_with_the_reason_when_hc_cannot_stop_it() {
    let s = store().with_hc_that_refuses_at_times();
    let other = s.session_of_another_store(&["cat"]);
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let mine = |s: &Sandbox| s.terminals()[1]["address"].as_str().expect("an address").to_owned();

    step(client, "it asks first, and the one that keeps it has the focus", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), shape.0, (shape.1, 900));
        start(client);
        client.shows("ready");
        typed(client, "work");
        client.choose("button", END);
        client.shows("End this session?");
        client.shows("Claude Code stops, and what it was doing is left as it is. What it wrote in the store stays.");
        client.until(&format!("document.activeElement?.textContent.trim() === '{KEEP}'"));
        reads_well(client, "the question", shape);
        client.press_on(&named("button", KEEP), "Enter");
        client.gone("End this session?");
        is_said_to(client, "Claude Code", "Working");
        assert_eq!(s.terminals()[1]["state"], "live");
    });
    step(client, "hc refuses to stop it, and it stays", |client| {
        s.has_hc_refuse("terminal.kill");
        client.choose("button", END);
        ends(client);
        says_under_the_bar(client, "The session was not ended: hc refused (the core is full).");
        reads_well(client, "a session not ended", shape);
        assert_eq!(s.terminals()[1]["state"], "live");
        listed(client, SESSIONS, &[&[CLAUDE, PLANNER, "Working"]]);
    });
    step(client, "hc does not answer, and it says so instead", |client| {
        s.has_hc_fall_silent_at("terminal.kill");
        client.choose("button", END);
        ends(client);
        client.until(&format!("({UNDER_THE_BAR})(/^The session was not ended: hc does not answer \\(.+\\)\\. Try hc ls in a terminal\\.$/)"));
        s.has_hc_fall_silent_at("");
    });
    let address = mine(&s);
    step(client, "agreed, it is stopped and gone, its last screen staying", |client| {
        s.has_hc_refuse("");
        client.choose("button", END);
        ends(client);
        is_said_to(client, "Claude Code", "Ended");
        client.shows("did work");
        client.gone(SESSIONS);
        client.gone("The session was not ended");
        hc_has(&s, &[&other]);
        client.choose("button", CLOSE);
        client.shows(START);
        client.gone("did work");
    });
    step(client, "no other terminal is ended by the request that ended it, whoever asks", |client| {
        acts_on_no_other(client, &address, &other);
        assert_eq!(s.terminals()[0]["state"], "live", "a terminal that is no session of the store's was stopped");
    });
    step(
        client,
        "one that hc would not take away is only hidden next, and asked about again once reopened",
        |client| {
            start(client);
            client.shows("ready");
            client.type_on(&the_session(), "fail");
            client.press_on(&the_session(), "Enter");
            is_said_to(client, "Claude Code", "Ended");
            s.has_hc_refuse("terminal.rm");
            client.choose("button", CLOSE);
            says_under_the_bar(client, "The session was not closed: hc refused (the core is full).");
            client.choose("button", CLOSE);
            client.gone("bye now");
            s.has_hc_refuse("");
            opens(client, SESSIONS, PLANNER);
            client.shows("bye now");
            client.gone("The session was not closed");
            client.choose("button", CLOSE);
            client.gone(SESSIONS);
            hc_has(&s, &[&other]);
        },
    );
}

fn naming(heard: &Heard, address: &str) -> bool {
    names(heard, address) || heard.posted.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word == address)
}

#[track_caller]
fn acts_on_no_other(client: &mut Client, mine: &str, other: &str) {
    let acts = |heard: &Heard| heard.method != "GET" && naming(heard, mine);
    client.hears(&format!("something of the session {mine}"), acts);
    for heard in client.traffic().into_iter().filter(acts) {
        refuses_for(client, &heard, mine, other);
    }
}

#[track_caller]
fn refuses_for(client: &mut Client, heard: &Heard, mine: &str, other: &str) {
    let swapped = |text: &str| text.replace(mine, other);
    let (url, posted, headers) = (swapped(&heard.url), swapped(&heard.posted), sent(heard));
    let mut status = |headers: &[(String, String)]| {
        client.request_with(&heard.method, &url, headers, &posted).expect("an answer").status
    };
    assert_eq!(status(&headers), 404, "{url} {posted}");
    assert_eq!(status(&bare(&headers)), 403, "{url} {posted}, with no token");
    assert_eq!(status(&with(&headers, "origin", "http://evil.example")), 403, "{url} {posted}, from elsewhere");
}

#[test]
fn ac183h_ac183k_ac183l_ac183m_a_session_moves_to_the_page_beside_it_by_one_message_and_says_what_it_works_on() {
    let s = store().with_hc_that_refuses_at_times();
    let finished = "resources/n-abc203.md";
    let review = "resources/n-abc202.md";
    s.write("resources/pat.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    s.write(finished, &review_page("2026-12-08", "done", None, "2026-12-01", "\n## Outcome\n\nMade a captain.\n"));
    s.write(review, &review_page("2027-06-08", "planned", Some("pat"), "2026-12-01", ""));
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let mut client = s.client();

    step(&mut client, "beside its own page it names it, and there is nothing to move to", |client| {
        client.open_as(&address_of(&web, "projects/x.md"), shape.0, (shape.1, 900));
        start(client);
        client.shows("ready");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        offers_no_move(client);
        reads_well(client, "a session beside its page", shape);
    });
    step(&mut client, "beside the day, a list or a finished review neither", |client| {
        client.follow("Pinax");
        client.shows("Nothing is late");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        offers_no_move(client);
        for (link, shows) in [("Projects 2", "Active"), ("Reviews 1", "Past")] {
            client.choose("button", "Side bar");
            client.follow(link);
            client.shows(shows);
            offers_no_move(client);
        }
        client.until(&format!(
            "[...document.querySelectorAll('main a[href=\"/{finished}\"]')].filter((at) => at.checkVisibility()).map((at) => at.click()).length === 1"
        ));
        client.shows("Made a captain.");
        offers_no_move(client);
    });
    step(&mut client, "beside another page it can move, but not while it asks something", |client| {
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "Control+k");
        client.fill("Title or name", "Pat Doe");
        client.press_on(&field("Title or name"), "Enter");
        client.until(
            "[...document.querySelectorAll('h1')].some((at) => at.checkVisibility() && at.textContent === 'Pat Doe')",
        );
        client.offers("button", MOVE);
        s.tell("t1", "wait");
        is_said_to(client, "Claude Code", "Waiting for you");
        client.choose("button", MOVE);
        says_under_the_bar(client, "The session was not told: it is waiting for your answer. Answer it first.");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        reads_well(client, "a session not told", shape);
        heard(&s, &["wait"]);
    });
    step(&mut client, "nor when hc does not send it", |client| {
        s.tell("t1", "work");
        is_said_to(client, "Claude Code", "Working");
        s.has_hc_refuse("terminal.send");
        client.choose("button", MOVE);
        says_under_the_bar(client, "The session was not told: hc refused (the core is full).");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        heard(&s, &["wait", "work"]);
        s.has_hc_refuse("");
    });
    step(&mut client, "told, once what is half typed was sent, it is that page's", |client| {
        client.focuses(&the_session());
        client.type_on(&the_session(), "half");
        client.shows("half");
        client.choose("button", MOVE);
        let sent = || s.hc_was_asked().iter().filter(|asked| asked.contains("terminal.send")).count();
        assert!((0..20000).any(|_| sent() == 3), "expected hc to be asked to send it: {:?}", s.hc_was_asked());
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        assert_eq!(s.agent_heard(), ["wait", "work"], "it waits for what is half typed");
        hide(client);
        opens(client, SESSIONS, PLANNER);
        client.shows("half");
        client.until("[...document.querySelectorAll('[aria-label=\"Agent sessions\"] button')].filter((one) => one.textContent.includes('Work on this page')).map((one) => one.click()).length === 1");
        client.stands_still();
        assert_eq!(sent(), 3, "it is told once, also when it was hidden meanwhile");
        client.focuses(&the_session());
        client.press_on(&the_session(), "Enter");
        works_on(client, "Working on Pat Doe", Some("/resources/pat.md"));
        client.gone("The session was not told");
        no_longer_offers_a_move(client);
        heard(&s, &["wait", "work", "half", NOW_ON_PAT]);
        assert_eq!(s.terminals()[0]["labels"]["pinax.page"], "resources/pat.md");
        listed(client, SESSIONS, &[&[CLAUDE, "Pat Doe", "Working"]]);
    });
    step(&mut client, "hidden, that page shows it and the first may start one", |client| {
        hide(client);
        client.shows(SHOW);
        page(client, &web, "projects/x.md", START);
    });
    step(&mut client, "its hook names the page it is on when its context is cleared", |client| {
        s.tell("t1", "clear");
        opens(client, SESSIONS, "Pat Doe");
        client.shows("did clear");
        let store = format!("store: {}", resolved(&s.store()));
        assert_eq!(s.where_said(), [store, STARTED_FROM.replace("projects/x.md", "resources/pat.md")]);
    });
    step(&mut client, "no other terminal is told by the request that told it", |client| {
        let other = s.session_of_another_store(&["cat"]);
        page(client, &web, "projects/x.md", START);
        opens(client, SESSIONS, "Pat Doe");
        client.choose("button", MOVE);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        acts_on_no_other(client, "t1", &other);
        let held = s.terminals();
        assert_eq!(held[1]["labels"], json!({ "pinax.store": format!("{}2", resolved(&s.store())) }));
        assert!(!s.hc(&[], &["read", &other]).ok().stdout.contains("I am now on"));
    });
    drop(client);
    drop(web);

    let web = s.serve(&[]);
    let mut client = s.client();
    let gone = "a later run knows the page it is on, and says when that page is gone";
    step_that_complains(&mut client, gone, &["404"], |client| {
        opened_at(client, &web, "projects/x.md", SHOW);
        client.choose("button", SHOW);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        std::fs::remove_file(s.store().join("projects/x.md")).expect("a page gone");
        client.shows("There is no page here");
        works_on(client, UNREADABLE, None);
        s.write("projects/x.md", &project(PLANNER, &[]));
        client.gone("There is no page here");
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
    });
    let of_the_review = s.session(Some(review), &["claude"]);
    let unreadable = "a review that cannot be read is one too, whatever its path tells";
    step_that_complains(&mut client, unreadable, &["404"], |client| {
        opens(client, SESSIONS, "n-abc202");
        works_on(client, "Working on n-abc202", Some(&format!("/{review}")));
        std::fs::write(s.store().join(review), [0xff, 0xfe]).expect("a page that cannot be read");
        works_on(client, UNREADABLE, None);
    });
    let named = "under 768 px, where the page is out of view, the line says which one the button means";
    step_that_complains(&mut client, named, &["404"], |client| {
        client.resize(760, 900);
        client.shows("This page is Route planner");
        client.offers("button", MOVE);
        client.resize(1440, 900);
        client.gone("This page is");
    });
    let closed = "one that was not told, and then ended badly, is still taken away by its cross";
    step_that_complains(&mut client, closed, &["404"], |client| {
        typed(client, "wait");
        is_said_to(client, "Claude Code", "Waiting for you");
        client.choose("button", MOVE);
        says_under_the_bar(client, "The session was not told: it is waiting for your answer. Answer it first.");
        client.focuses(&the_session());
        client.type_on(&the_session(), "fail");
        client.press_on(&the_session(), "Enter");
        is_said_to(client, "Claude Code", "Ended");
        client.choose("button", CLOSE);
        client.gone("bye now");
        assert!(s.terminals().iter().all(|one| one["address"] != *of_the_review), "hc still holds it");
    });
}

const NOW_ON_ROPE: &str =
    "I am now on task:0000000b: \"this task\" means that one from here on. pinax task show task:0000000b reads it.";

#[test]
fn ac184i_a_session_starts_on_a_task_moves_to_a_page_and_back_and_hc_is_told_its_id_alone() {
    let s = store().with_hc_that_refuses_at_times();
    s.hc(&[("PINAX_TASK", "elsewhere")], &["server", "start"]).set_up();
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut client = s.client();
    let of_the_task = format!("tasks/{ROPE}");
    let link = format!("/{of_the_task}");
    let store = resolved(&s.store());

    step(&mut client, "from its screen, with its whole id and of no page", |client| {
        client.open_as(&address_of(&web, &of_the_task), SHAPES[0].0, (SHAPES[0].1, 900));
        client.offers("heading", BUY);
        client.until(&format!("({AT_THE_TITLE_S_RIGHT})('{START}')"));
        tabs_to(client, "Tab", &format!("page: {START}"));
        client.press_on(&named("button", START), "Enter");
        client.shows("ready");
        works_on(client, "Working on Buy the rope", Some(&link));
        offers_no_move(client);
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "pinax.task": ROPE }));
        let saw = s.agent_saw();
        assert_eq!(saw[2..5], ["page ".to_owned(), format!("task {ROPE}"), "skip unset".to_owned()]);
        assert!(saw[6].contains("task:0000000b 'Buy the rope'"), "{saw:?}");
        reads_well(client, "a session on a task", SHAPES[0]);
    });
    step(&mut client, "hidden, its screen shows it, and the menu names it by its text", |client| {
        hide(client);
        client.shows(SHOW);
        does_not_start(client, SHOW);
        listed(client, SESSIONS, &[&[CLAUDE, BUY, "Running"]]);
        s.pinax(&["task", "set", ROPE, "--text", "Buy the blue rope"]).ok();
        client.offers("heading", "Buy the blue rope");
        listed(client, SESSIONS, &[&[CLAUDE, "Buy the blue rope", "Running"]]);
        s.pinax(&["task", "set", ROPE, "--text", BUY]).ok();
        client.offers("heading", BUY);
    });
    step(&mut client, "moved to a page it is that page's alone", |client| {
        page(client, &web, "projects/x.md", START);
        opens(client, SESSIONS, BUY);
        client.choose("button", MOVE);
        works_on(client, "Working on Route planner", Some("/projects/x.md"));
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "pinax.page": "projects/x.md" }));
        hide(client);
        page(client, &web, &of_the_task, START);
    });
    step(&mut client, "and back to the task, told by one message", |client| {
        opens(client, SESSIONS, PLANNER);
        client.choose("button", MOVE);
        works_on(client, "Working on Buy the rope", Some(&link));
        no_longer_offers_a_move(client);
        heard(&s, &["I am now on projects/x.md: \"this page\" means that one from here on.", NOW_ON_ROPE]);
        assert_eq!(s.terminals()[0]["labels"], json!({ "pinax.store": store, "pinax.task": ROPE }));
        s.tell("t1", "clear");
        client.shows("did clear");
        assert!(s.where_said()[1].contains("task:0000000b 'Buy the rope'"), "{:?}", s.where_said());
    });
    step(&mut client, "a finished task's session goes on", |client| {
        client.choose("button", "Done");
        client.shows("Done 9 December");
        works_on(client, "Working on Buy the rope", Some(&link));
        client.focuses(&the_session());
        typed(client, "work");
        hide(client);
        client.shows(SHOW);
        listed(client, SESSIONS, &[&[CLAUDE, BUY, "Working"]]);
    });
    for asked in s.hc_was_asked().iter().chain(&s.terminals().iter().map(Value::to_string).collect::<Vec<_>>()) {
        assert!(!asked.contains("rope") && !asked.contains("Buy"), "hc is told a word of the task: {asked}");
    }
}

#[test]
fn ac184i_a_session_starts_on_a_task_there_is_and_on_no_other() {
    let s = store();
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let start = |app: &mut pinax_spec::Asking, of: &str| {
        app.answer("POST", &format!("/api/session?from=tasks/{of}&cols=80&rows=24"), "").status
    };
    for of in [ROPE.replace("0b-", "0c-").as_str(), "task:0000000b", "0000000b", "..", ""] {
        assert_eq!(start(&mut app, of), 404, "{of:?}");
    }
    assert!(s.terminals().is_empty());
    assert_eq!(start(&mut app, ROPE), 200);
    assert_eq!(s.terminals()[0]["labels"]["pinax.task"], ROPE);
    let on_a_page = s.session(Some("projects/x.md"), &["cat"]);
    let moves = |app: &mut pinax_spec::Asking, to: &str| {
        app.answer("POST", &format!("/api/session/page?at={on_a_page}&to=tasks/{to}"), "").status
    };
    let labels = |s: &Sandbox| {
        s.terminals().into_iter().find(|one| one["address"] == *on_a_page).expect("the session")["labels"].clone()
    };
    let was = labels(&s);
    for to in [ROPE.replace("0b-", "0c-").as_str(), "task:0000000b", "0000000b", "..", ""] {
        assert_eq!(moves(&mut app, to), 404, "{to:?}");
    }
    assert_eq!(labels(&s), was);
    assert!(!s.hc(&[], &["read", &on_a_page]).ok().stdout.contains("I am now on"));
    assert_eq!(moves(&mut app, ROPE), 200);
    assert_eq!(labels(&s)["pinax.task"], ROPE);
}

#[test]
fn ac184i_a_task_that_cannot_be_read_has_its_short_id_for_a_name_and_none_of_its_words() {
    let s = Sandbox::new().at(NOW).with_hc();
    let key = s.clone_unlocked(&[("projects/x.md", &project(PLANNER, &[]))]);
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let at = format!("tasks/{ROPE}");
    let named = |app: &mut pinax_spec::Asking| {
        app.post("/api/titles", &json!({ "pages": [at] }))["titles"][&at].as_str().expect("a name").to_owned()
    };
    assert_eq!(named(&mut app), BUY);
    s.pinax(&["encrypt", "--lock"]).ok();
    assert_eq!(named(&mut app), "task:0000000b", "locked");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    assert_eq!(named(&mut app), BUY);
    let file = s.tasks_folder().join(format!("open/{ROPE}.toml"));
    let kept = std::fs::read(&file).expect("the task's file");
    std::fs::write(&file, "text = \n").expect("the file, broken");
    assert_eq!(named(&mut app), "task:0000000b", "broken");
    std::fs::write(&file, kept).expect("the file, as it was");
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert_eq!(named(&mut app), "task:0000000b", "with the tasks off");
}
