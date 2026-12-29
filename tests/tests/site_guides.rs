use std::fs;

use pinax_spec::filmed::{CAPTURED, DAY, JUDGED, store, walk};
use pinax_spec::inbox::is_there;
use pinax_spec::site::{
    BY_HAND, CONNECT, FIRST_STORE, LOOK_AFTER, ONE_TO_ONE, QUARTER, SECOND, Site, address, films, followed,
    is_all_committed, page, sandbox, title,
};
use pinax_spec::waiting::{page_text, script, texts};
use pinax_spec::{Client, Sandbox};
use serde_json::json;

const THE_DAY: &str = "Monday 11 January";

#[test]
fn ac185b_the_first_store_has_a_goal_a_project_and_its_day_in_the_browser() {
    let s = sandbox();
    let page = page(FIRST_STORE);
    s.follows(FIRST_STORE, &page);
    let held = s.pinax(&["q", "--json"]).ok().json();
    let pages = held.as_array().expect("the pages").clone();
    let titled = |kind: &str| -> Vec<String> {
        let of_it = pages.iter().filter(|page| page["kind"] == kind);
        of_it.map(|page| page["title"].as_str().expect("a title").to_owned()).collect()
    };
    let (goals, projects) = (titled("goal"), titled("project"));
    assert_eq!((goals.len(), projects.len()), (1, 1), "{goals:?} {projects:?}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "all of it is committed");

    assert!(page.contains("\npinax web\n"), "the page has the command that opens the day, on a line of its own");
    let web = s.serve(&[]);
    let client = &mut s.client();
    client.open(web.address());
    client.shows(THE_DAY);
    client.shows(&projects[0]);
    assert!(page.contains("under **In focus**"), "the page says where the project is");
    client.offers("heading", "In focus");
    let text = client.waits_for(page_text(), "with what is in focus", |text| text.contains("In focus"));
    assert!(!text.contains("Soon"), "and it is there: {text}");
    client.shows(&goals[0]);
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac185e_a_one_to_one_is_held_as_the_guide_says_from_opening_it_to_closing_it() {
    let s = sandbox();
    let guide = page(ONE_TO_ONE);
    let is_made_up = |line: &str| line.starts_with("$ ") && (line.contains("n-2cb487") || line.contains("2027"));
    assert!(!guide.lines().any(is_made_up), "no reader has the name or the day of the test's own meeting to type");
    s.follows(ONE_TO_ONE, &guide);

    let web = s.serve(&[]);
    let film = walk("hold-a-one-to-one");
    let client = &mut film.begins(&s, web.address(), THE_DAY);
    film.is_walked(client, ONE_TO_ONE, &guide);
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2027-01-18  planned") && held.contains("2027-01-11  held"), "the next one is ready: {held}");

    let site = Site::built();
    site.opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    client.offers("heading", "Hold a 1:1");
    let shown = films(client);
    assert!(shown.len() == 1 && shown[0].src.ends_with("/hold-a-one-to-one.webm"), "its screen, at work: {shown:?}");
    let asks = texts("[...document.querySelectorAll('main blockquote')].map((at) => at.innerText.trim())");
    client.waits_for(asks, "what to tell the agent", |asks| asks.iter().any(|asked| asked.contains("Ines")));
    client.waits_for(page_text(), "with who is told it", |text| text.to_lowercase().contains("tell your agent"));
    assert_eq!(client.complaints(), Vec::<String>::new());
}

const EACH_DAY: [(&str, &str); 4] = [
    ("add-date-and-finish-tasks", "Remind me to"),
    ("empty-the-inbox", "my Inbox"),
    ("find-a-page-and-see-what-changed", "What changed"),
    ("work-with-an-agent", "Make that the next step"),
];

#[track_caller]
fn walked(s: &Sandbox, name: &str) {
    let guide = format!("guides/{name}.mdx");
    let web = s.serve(&[]);
    let film = walk(name);
    film.is_walked(&mut film.begins(s, web.address(), DAY), &guide, &page(&guide));
}

#[test]
fn ac186a_a_task_is_added_dated_put_under_a_page_and_finished_as_the_guide_says() {
    let s = store();
    walked(&s, "add-date-and-finish-tasks");
    let done = fs::read_dir(s.tasks_folder().join("done")).expect("the finished tasks").flatten();
    let done: Vec<String> = done.map(|task| fs::read_to_string(task.path()).expect("a task")).collect();
    let has = |line: &str| done[0].lines().any(|held| held == line);
    assert!(done.len() == 1 && done[0].contains("Order the winter gloves"), "{done:?}");
    assert!(
        has("due = 2027-01-04") && has("project = \"drills\""),
        "on the day it was moved to, under its page: {done:?}"
    );
}

#[test]
fn ac186a_the_inbox_is_emptied_as_the_guide_says_each_note_in_its_place() {
    let s = store();
    walked(&s, "empty-the-inbox");
    let left = s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).count();
    assert_eq!(left, 0, "the Inbox is empty");
    let log = s.read("log.md");
    let is_told = |page: &str, words: &str| log.lines().any(|line| line.contains(page) && line.contains(words));
    assert!(is_told("[[berth]]", "test credentials on Monday"), "in the page's history: {log}");
    assert!(is_told("[[test-the-planner-in-halmsund]]", "for two weeks"), "a project of its own: {log}");
    assert!(
        is_there(&s, "projects/test-the-planner-in-halmsund.md") && !log.contains("coffee"),
        "one is taken off: {log}"
    );
}

#[test]
fn ac186a_a_page_is_found_and_what_changed_is_read_as_the_guide_says() {
    let s = store();
    let changed = |s: &Sandbox| {
        let web = s.serve(&[]);
        let rows = web.asked_by(s).get("/api/list?of=changed")["changed"]["unseen"]["rows"].clone();
        let rows = rows.as_array().expect("what is not seen yet").iter();
        rows.map(|row| json!([row["path"], row["when"]])).collect::<Vec<_>>()
    };
    let both = [json!(["projects/berth.md", "today, 07:55"]), json!(["projects/drills.md", "today, 07:55"])];
    assert_eq!(changed(&s), both, "two pages changed since they were seen");
    walked(&s, "find-a-page-and-see-what-changed");
    assert!(changed(&s).is_empty(), "one was read, the other marked as seen");
}

#[test]
fn ac186a_an_agent_works_on_a_page_then_on_a_task_as_the_guide_says() {
    let s = store();
    walked(&s, "work-with-an-agent");
    let route = s.read("projects/route.md");
    assert!(route.contains("next: test it at Halmsund for two weeks in January"), "the agent wrote it: {route}");
    assert_eq!(s.git(&["status", "--porcelain", "--", "projects"]).ok().stdout, "", "and committed it");
    assert!(s.terminals().is_empty(), "its session is ended");
}

const ITS_AGENT: &str = "Have your agent do it";

const TO_THE_AGENT: &str = "(under) => {
    const headings = [...document.querySelectorAll('main h2')];
    const heading = headings.find((at) => at.innerText.trim() === under);
    const above = (at) => headings.findLast((one) => one.compareDocumentPosition(at) & Node.DOCUMENT_POSITION_FOLLOWING);
    return [...document.querySelectorAll('main blockquote')]
        .filter((at) => heading && above(at) === heading)
        .map((at) => at.innerText.trim());
}";

#[track_caller]
fn tells_the_agent(client: &mut Client, guide: &str, heading: &str, asked: &[&str]) {
    let told = texts(&format!("({TO_THE_AGENT})({heading:?})")).called(format!("{guide}: what to tell the agent"));
    client.waits_for(told, &format!("with {asked:?}"), |told| {
        asked.iter().all(|asked| told.iter().any(|said| said.contains(asked)))
    });
}

const PART: &str = "document.querySelector('nav[aria-label=Main] a[aria-current=page]')?.closest('details').querySelector('summary').innerText.trim()";

#[track_caller]
fn is_in_its_part(site: &Site, client: &mut Client, name: &str, part: &str) {
    site.opened(client, &address(name), "light", (1440, 900));
    client.offers("heading", &title(name));
    client.has(script(PART).called(name), part);
}

#[track_caller]
fn is_a_guide(site: &Site, client: &mut Client, guide: &str) {
    is_in_its_part(site, client, guide, "How-to guides");
}

#[track_caller]
fn shows_the_video(client: &mut Client, name: &str) {
    let shown = films(client);
    assert!(shown.len() == 1 && shown[0].src == format!("/pinax/videos/{name}.webm"), "{name}: {shown:?}");
}

#[test]
fn ac186a_each_day_s_guide_has_its_video_and_says_what_to_tell_the_agent_instead() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for (name, asked) in EACH_DAY {
        let guide = format!("guides/{name}.mdx");
        is_a_guide(&site, client, &guide);
        shows_the_video(client, name);
        tells_the_agent(client, &guide, ITS_AGENT, &[asked]);
        assert_eq!(client.complaints(), Vec::<String>::new(), "{guide}");
    }
}

const REVIEW: &str = "guides/prepare-a-performance-review.mdx";

const FIRST_WEEK: &str = "tutorials/your-first-week.mdx";

#[test]
fn ac191a_each_guide_for_now_and_then_is_there_and_says_what_to_tell_the_agent_but_before_there_is_one() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for (guide, heading, asked) in [
        (REVIEW, ITS_AGENT, &["Keep this for Bo", "tell me what I have"][..]),
        (QUARTER, ITS_AGENT, &["plan the quarter"]),
        (CONNECT, "Say which folders it tracks", &["Track this", "Never ask about this folder", "Ask me again"]),
        (BY_HAND, ITS_AGENT, &["The second gate is open. Finish it"]),
        (LOOK_AFTER, ITS_AGENT, &["what my store needs", "Remind me on"]),
    ] {
        is_a_guide(&site, client, guide);
        tells_the_agent(client, guide, heading, asked);
        assert_eq!(client.complaints(), Vec::<String>::new(), "{guide}");
    }
    is_a_guide(&site, client, SECOND);
    client.has(
        script("document.querySelectorAll('main blockquote').length").called(format!("{SECOND} comes before an agent")),
        0,
    );
    for guide in [SECOND, CONNECT] {
        assert!(!page(guide).contains(ITS_AGENT), "{guide} comes before there is an agent");
    }
    let connects = page(CONNECT);
    let before = connects.split("## Say which folders it tracks").next().expect("how it is connected");
    assert!(!before.lines().any(|line| line.starts_with('>')), "the connecting itself is told to no agent");
    site.opened(client, &address(REVIEW), "light", (1440, 900));
    shows_the_video(client, "prepare-a-performance-review");
    for guide in [QUARTER, SECOND, CONNECT, BY_HAND, LOOK_AFTER] {
        assert!(page(guide).lines().any(|line| line.starts_with("$ pinax ")), "{guide} shows its commands");
    }
}

#[test]
fn ac191a_evidence_is_kept_and_a_review_prepared_by_the_guide_s_commands_and_in_the_app() {
    let s = followed(REVIEW);
    is_all_committed(&s);
    assert!(!s.pinax(&["evidence", "bo-dahl", "--list"]).ok().stdout.contains("no evidence"));
    assert!(s.pinax(&["perf", "--list"]).ok().stdout.contains("Bo Dahl: next review 2027-"));

    let s = store();
    walked(&s, "prepare-a-performance-review");
    let review = s.read("resources/n-3fd205.md");
    let assessed = review.split_once("## Assessment\n").and_then(|(_, rest)| rest.split("\n## ").next());
    assert!(assessed.is_some_and(|assessed| assessed.contains(JUDGED)), "in its place: {review}");
    assert_eq!(s.git(&["status", "--porcelain", "--", "resources"]).ok().stdout, "", "and committed");
}

#[test]
fn ac191b_the_first_week_is_done_as_its_page_says_from_its_first_command_to_looking_back() {
    let film = walk("your-first-week");
    let week = page(FIRST_WEEK);
    let s = followed(FIRST_STORE);
    let beside = |line: &str| if line.starts_with("Started (") { "...".to_owned() } else { line.to_owned() };
    s.follows(FIRST_WEEK, &week.lines().map(beside).collect::<Vec<_>>().join("\n"));
    is_all_committed(&s);
    let web = s.serve(&[]);
    let mut client = film.begins(&s, web.address(), THE_DAY);
    film.is_walked(&mut client, FIRST_WEEK, &week);
    let did = "time the new solver on a calm day";
    client.waits_for(page_text(), "with the week in the page's history", |seen| {
        seen.contains(did) && seen.contains(CAPTURED)
    });
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2027-01-18  planned") && held.contains("2027-01-11  held"), "{held}");
    let notes = s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).count();
    assert_eq!(notes, 0, "what was captured has its place");
    assert!(week.contains("\n$ pinax review --since 7\n"), "the week is looked back on");
    let back = s.pinax(&["review", "--since", "7"]).ok().stdout;
    assert!(back.contains("route-planner") && back.contains("Log entries  2"), "the step and the thought: {back}");

    let s = store();
    let web = s.serve(&[]);
    film.is_walked(&mut film.begins(&s, web.address(), DAY), FIRST_WEEK, &week);
}

#[test]
fn ac191b_the_first_week_is_the_second_tutorial_has_its_video_and_the_first_one_leads_to_it() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    is_in_its_part(&site, client, FIRST_WEEK, "Tutorials");
    assert_eq!(title(FIRST_WEEK), "Your first week");
    shows_the_video(client, "your-first-week");
    let tutorials = "[...document.querySelector('nav[aria-label=Main] a[aria-current=page]').closest('details').querySelectorAll('a')].map((at) => at.innerText.trim())";
    client.has(tutorials, json!(["Your first store", "Your first week"]));
    assert!(page(FIRST_STORE).contains(&address(FIRST_WEEK)), "the first tutorial leads to it");
    assert_eq!(client.complaints(), Vec::<String>::new());
}
