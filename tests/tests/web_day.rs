use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Sandbox, fm, golden, meeting_with, review_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const PICKS: &str = "Pick";

fn busy() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write(
        "pinax.toml",
        "[due]\nlead_days = 3\n[day]\npick_max = 12\n[limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[tasks]\n\
         owed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 3\n",
    );
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05"), ("next", "call the bank")]));
    s.write("projects/o2.md", &project("<b>Bold</b> & <img src=x onerror=alert(1)>", &[("due", "2026-12-06")]));
    s.write("projects/f1.md", &project("Write the talk", &[("attention", "focus"), ("next", "the outline")]));
    s.write("projects/l1.md", &project("Book the train", &[("due", "2026-12-11")]));
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-20")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-09-01", &[]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    s.write("projects/t1.md", &project("Watch the market", &[("attention", "tracking")]));
    let task = |uuid: &str, summary: &str, tag: &str| {
        let mut task = task(uuid, 1, &[tag, "pat-doe"], "");
        task["summary"] = json!(summary);
        task
    };
    s.tasks(&json!([
        task("11111111-1111-4111-8111-111111111111", "Send Pat the notes", "they-wait"),
        task("22222222-2222-4222-8222-222222222222", "Get the keys back", "i-wait"),
    ]));
    s.series("n-abc123", "Pat / me", &["pat-doe"]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
    s
}

fn quiet() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

fn rows(client: &mut Client, named: &str) -> Vec<String> {
    client.items(named).iter().map(|leaves| leaves.join(" ")).collect()
}

fn left_out(client: &mut Client) -> Vec<String> {
    let leaves = client.leaves();
    let Some(at) = leaves.iter().position(|leaf| leaf == "Not in the list:") else { return Vec::new() };
    let counted = |leaf: &&String| leaf.starts_with(|c: char| c.is_ascii_digit());
    leaves[at + 1..].iter().take_while(counted).cloned().collect()
}

fn told(client: &mut Client) -> String {
    client.text().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn heading(client: &mut Client) -> String {
    client.eval("document.querySelector('h1').textContent").as_str().expect("a heading").to_owned()
}

fn owed(uuid: u32, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), uuid, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

fn with_milestone(page: String, date: &str, text: &str) -> String {
    format!("{page}\n## Milestones\n\n- [ ] {date} — {text}\n")
}

#[test]
fn ac125a_the_head_says_the_date_the_counts_each_limit_passed_and_the_balance() {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    assert_eq!(heading(&mut client), "Wednesday 9 December");
    let text = told(&mut client);
    let head = "2 overdue, 1 owed too long, 2 due soon, 1 meeting today. 6 active, your limit is 3. Overdue";
    assert!(text.contains(head), "expected {head:?} in:\n{text}");

    let s = quiet();
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Nothing is late or due soon.");
    assert!(!client.text().contains("your limit is"));

    let s = quiet();
    s.series("n-abc123", "Pat / me", &["pat-doe"]);
    s.series("n-abc124", "Sam / me", &["sam-roe"]);
    for sid in ["n-abc123", "n-abc124"] {
        s.write(&format!("resources/{sid}/2026-12-09-{sid}.md"), &meeting_with(sid, "2026-12-09", "planned", &[], &[]));
    }
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Pat / me");
    assert!(client.leaves().contains(&"2 meetings today.".to_owned()), "{:?}", client.leaves());

    let s = quiet();
    s.write("pinax.toml", "[limits.focus]\nmax = 1\n[limits.active]\nmax = 4\n[limits.tracking]\nmax = 1\n");
    for (slug, attention) in [("f1", "focus"), ("f2", "focus"), ("t1", "tracking"), ("t2", "tracking")] {
        s.write(&format!("projects/{slug}.md"), &project(slug, &[("attention", attention)]));
    }
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Nothing is late or due soon.");
    let text = told(&mut client);
    let head = "Nothing is late or due soon. 2 in focus, your limit is 1. 2 tracked, your limit is 1. Nothing to pick.";
    assert!(text.contains(head), "expected {head:?} in:\n{text}");

    let s = quiet();
    s.git_init();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-09-01", "the store");
    let deep = page("Deep", "project", "active", "2026-12-08", &[]);
    s.write("pinax.toml", "[limits.active]\nmax = 1\n");
    s.write("projects/deep.md", &deep);
    s.commit_on("2026-12-08", "deep");
    s.write("projects/deep.md", &(deep + "\nworked on it today\n"));
    s.commit_on("2026-12-09", "deep again");
    s.write("projects/idle.md", &page("Idle", "project", "active", "2026-10-01", &[]));
    s.commit_on("2026-10-01", "idle");
    let doc = s.day(&[]);
    let line = doc["summary"]["balance"]["line"].as_str().expect("a balance line");
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Nothing is late or due soon.");
    let text = told(&mut client);
    let head = format!("Nothing is late or due soon. 2 active, your limit is 1. {line} Quiet");
    assert!(text.contains(&head), "expected {head:?} in:\n{text}");
}

const LOOK: &str = "(word) => {
    const at = [...document.querySelectorAll('li *')].filter((at) => at.textContent.startsWith(word)).at(-1);
    const { color, backgroundColor, borderColor } = getComputedStyle(at);
    return [color, backgroundColor, borderColor].join(' ');
}";

#[test]
fn ac125b_a_pick_says_first_why_it_is_there() {
    let s = quiet();
    s.write(
        "pinax.toml",
        "[due]\nlead_days = 1\n[day]\npick_max = 20\n[tasks]\nowed_tag = \"they-wait\"\nowed_alert_days = 3\n",
    );
    for (slug, title, due) in [
        ("o1", "Renew the lease", "2026-12-07"),
        ("o2", "Return the keys", "2026-12-08"),
        ("d1", "Sign the form", "2026-12-09"),
        ("d2", "Book the train", "2026-12-10"),
        ("d3", "Order the shelves", "2026-12-13"),
    ] {
        s.write(&format!("projects/{slug}.md"), &project(title, &[("due", due)]));
    }
    s.write("projects/f1.md", &project("Write the talk", &[("attention", "focus"), ("next", "The outline")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[]));
    s.series("n-abc123", "Pat / me", &["pat-doe"]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait"], "2026-12-02"),
        owed(2, "Lend the drill", &["they-wait"], "2026-12-07"),
        owed(3, "Find the photo", &["they-wait"], "0001-01-01"),
    ]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    assert_eq!(
        rows(&mut client, PICKS),
        [
            "Overdue 2 days late Renew the lease",
            "Overdue 1 day late Return the keys",
            "Owed too long 7 days Send the notes",
            "Due today Sign the form",
            "Due tomorrow Book the train",
            "Meeting today Pat / me",
            "Focus Write the talk Next: The outline",
            "Owed 2 days Lend the drill",
            "Owed Find the photo",
            "Due in 4 days Order the shelves",
            "Quiet 24 days Learn to sail",
        ]
    );
    let mut look = |word: &str| client.eval(&format!("({LOOK})({word:?})"));
    let (overdue, others) = (look("Overdue"), ["Owed too long", "Due today", "Focus", "Quiet"].map(look));
    assert!(!others.contains(&overdue), "Overdue in {overdue}, the others in {others:?}");
}

#[test]
fn ac125c_a_pick_s_line_says_only_what_its_first_column_has_not() {
    let s = quiet();
    s.write(
        "pinax.toml",
        "[due]\nlead_days = 3\n[day]\npick_max = 20\nfocus_reserve = 5\n[limits.focus]\nmax = 1\n\
         statuses = [\"active\", \"blocked\"]\nowner = \"other\"\n[tasks]\nowed_tag = \"they-wait\"\n",
    );
    s.write("resources/ines.md", &fm("Ines", "resource", "active", &["person"], ""));
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    let focus = |title: &str, status: &str, more: &[(&str, &str)]| {
        page(title, "project", status, "2026-12-01", &[&[("attention", "focus")], more].concat())
    };
    let (next, theirs) = (("next", "Send the revised offer"), ("owner", "sam-roe"));
    s.write("projects/a1.md", &focus("Print the posters", "active", &[("due", "2026-12-30"), ("next", "Ask for a quote")]));
    s.write("projects/a2.md", &focus("Move the archive", "blocked", &[("due", "2027-01-05"), next, theirs]));
    s.write("projects/a3.md", &focus("Fit the kitchen", "blocked", &[next]));
    s.write("projects/a4.md", &focus("Tune the piano", "active", &[("next", "Call the tuner."), theirs]));
    s.write("projects/planner.md", &with_milestone(project("Route planner rewrite", &[]), "2026-12-11", "Port sign-off"));
    s.write("projects/t1.md", &project("Watch the market", &[("attention", "tracking"), ("due", "2026-12-08")]));
    s.write("projects/w1.md", &page("<b>Bold</b> <img src=x>", "project", "planned", "2026-12-01", &[("due", "2026-12-08")]));
    s.series("n-abc123", "Pat / me", &["pat-doe"]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-06"),
        owed(2, "Lend the drill", &["they-wait", "ines", "pat-doe"], "2026-12-07"),
    ]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Print the posters");
    assert_eq!(
        rows(&mut client, PICKS),
        [
            "Overdue 1 day late Watch the market",
            "Overdue 1 day late <b>Bold</b> <img src=x>",
            "Due in 2 days Port sign-off, of Route planner rewrite",
            "Meeting today Pat / me",
            "Focus Print the posters Due 30 December. Next: Ask for a quote",
            "Focus Move the archive Blocked. Over your limit. Due 5 January 2027. Next: Send the revised offer",
            "Focus Fit the kitchen Blocked. Next: Send the revised offer",
            "Focus Tune the piano Over your limit. Next: Call the tuner.",
            "Owed 3 days Send the notes With Ines.",
            "Owed 2 days Lend the drill With Ines and Pat Doe.",
        ]
    );
    assert_eq!(client.eval("document.querySelectorAll('img[src=x]').length"), 0);
}

fn every_group() -> Sandbox {
    let s = quiet();
    s.write(
        "pinax.toml",
        "[due]\nwindow_days = 7\n[day]\npick_max = 1\nfocus_reserve = 0\n[tasks]\nowed_tag = \"they-wait\"\n\
         waiting_tag = \"i-wait\"\n",
    );
    s.write("resources/ines.md", &fm("Ines", "resource", "active", &["person"], ""));
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/o2.md", &project("Return the keys", &[("due", "2026-12-06")]));
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-15")]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[("next", "Wait for the paint")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[("parent", "[[g4]]")]));
    s.write("projects/u1.md", &with_milestone(project("Sort the photos", &[]), "2026-12-16", "Albums printed"));
    s.write("projects/u2.md", &project("Write the talk", &[("attention", "focus"), ("next", "The outline")]));
    s.write("projects/p1.md", &page("Build a shed", "project", "planned", "2026-12-01", &[]));
    s.write("goals/g1.md", &page("Speak Dutch", "goal", "active", "2026-10-01", &[]));
    s.write("goals/g3.md", &page("Run a race", "goal", "active", "2026-12-01", &[]));
    s.write("goals/g4.md", &page("Keep a boat", "goal", "active", "2026-10-01", &[]));
    let alps = page("Cross the Alps", "goal", "active", "2026-12-01", &[("horizon", "year"), ("due", "2027-03-01")]);
    s.write("goals/g2.md", &with_milestone(alps, "2027-01-14", "port sign-off"));
    s.write("resources/r1.md", &review_page("2026-12-19", "active", None, "2026-12-01", ""));
    for (sid, title, date) in [("n-abc123", "Pat / me", "2026-12-09"), ("n-abc124", "Sam / me", "2026-12-10")] {
        s.series(sid, title, &["ines"]);
        s.write(&format!("resources/{sid}/{date}-{sid}.md"), &meeting_with(sid, date, "planned", &[], &[]));
    }
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-04"),
        owed(2, "Get the keys back", &["i-wait", "ines"], "2026-12-08"),
        owed(3, "Swap the drills", &["they-wait", "i-wait", "ines"], "2026-12-07"),
    ]));
    s
}

const GROUPS: [(&str, &str, &[&str]); 11] = [
    ("1 overdue", "Overdue", &["Overdue 3 days late Return the keys"]),
    ("2 owed", "Owed", &["Owed 5 days Send the notes With Ines.", "Owed 2 days Swap the drills With Ines."]),
    ("2 due later", "Due later", &["Due later 6 days left Order the shelves", "Due later 7 days left Albums printed, of Sort the photos"]),
    ("2 meetings", "Meetings", &["Meetings today Pat / me", "Meetings 1 day left Sam / me"]),
    ("1 to prepare", "To prepare", &["To prepare 10 days left Review"]),
    ("1 blocked", "Blocked", &["Blocked 8 days quiet Paint the hall Next: Wait for the paint"]),
    ("1 waiting on others", "Waiting on others", &["Waiting on others 1 day Get the keys back With Ines."]),
    (
        "4 gone quiet",
        "Gone quiet",
        &["Gone quiet 24 days Learn to sail", "Gone quiet 69 days Speak Dutch Stalled. No live work serves it.", "Gone quiet 8 days Run a race No live work serves it.", "Gone quiet 69 days Keep a boat Stalled."],
    ),
    (
        "2 under way",
        "Under way",
        &["Under way 8 days quiet Write the talk Next: The outline", "Under way 8 days quiet Sort the photos"],
    ),
    ("1 with no date", "With no date", &["With no date Build a shed"]),
    (
        "1 further ahead",
        "Further ahead",
        &["Further ahead 82 days left Cross the Alps Then 14 January 2027: port sign-off."],
    ),
];

#[track_caller]
fn reached(client: &mut Client, control: &str) {
    let mut passed = Vec::new();
    while client.eval("document.activeElement.textContent") != control {
        assert!(passed.len() < 40, "Tab reaches {control:?}: {passed:?}");
        client.press("Tab");
        passed.push(client.eval("document.activeElement.textContent"));
    }
}

#[test]
fn ac125d_what_no_pick_shows_is_counted_once_by_group_and_each_group_opens_in_place() {
    let s = every_group();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    assert_eq!(rows(&mut client, PICKS), ["Overdue 4 days late Renew the lease"]);
    client.shows("2 overdue, 1 owed too long, 1 meeting today.");
    assert_eq!(left_out(&mut client), GROUPS.map(|(count, _, _)| count));
    for (_, named, _) in GROUPS {
        assert_eq!(rows(&mut client, named), Vec::<String>::new(), "{named} is closed");
    }
    for (count, named, items) in GROUPS {
        reached(&mut client, count);
        client.press("Enter");
        assert_eq!(rows(&mut client, named), items, "{named}, opened by keyboard");
    }
    client.press("Enter");
    assert_eq!(rows(&mut client, "Further ahead"), Vec::<String>::new(), "closed by keyboard");
    for shown in [false, true] {
        client.click("2 due later");
        assert_eq!(rows(&mut client, "Due later").is_empty(), !shown, "by mouse");
    }
}

#[test]
fn ac125d_an_item_of_several_sections_is_counted_in_the_first_and_none_left_says_nothing() {
    let s = quiet();
    s.write(
        "pinax.toml",
        "[day]\npick_max = 1\nfocus_reserve = 0\n[limits.active]\nstatuses = [\"active\", \"blocked\"]\n",
    );
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    assert_eq!(rows(&mut client, PICKS), ["Overdue 4 days late Renew the lease"]);
    assert!(!client.text().contains("Not in the list"), "{}", client.text());

    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[("due", "2026-12-20")]));
    let doc = s.day(&[]);
    for section in ["due_soon", "blocked", "in_flight"] {
        let held = list(&doc["sections"][section]).iter().any(|item| item["id"] == "projects/b1.md");
        assert!(held, "{section} holds it");
    }
    client.reload();
    client.shows("Not in the list:");
    assert_eq!(left_out(&mut client), ["1 due later"]);
    client.click("1 due later");
    assert_eq!(rows(&mut client, "Due later"), ["Due later 11 days left Paint the hall Blocked."]);
}

fn token(doc: &Value, key: &str) -> Option<[String; 2]> {
    let token = list(&doc["tokens"]).iter().find(|token| token["key"] == key)?;
    Some(["detail", "remedy"].map(|part| token[part].as_str().expect("a text").replace('`', "")))
}

fn without_dstask() -> Sandbox {
    let s = quiet();
    let nowhere = s.root().join("nowhere/dstask").to_str().expect("a path").to_owned();
    let s = s.with_env("PINAX_DSTASK", &nowhere);
    s.write("projects/o1.md", &page("Renew the lease", "project", "active", "2026-11-15", &[("verified", "\"\"")]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    s
}

#[track_caller]
fn mentions(text: &str, doc: &Value, key: &str) {
    for part in token(doc, key).unwrap_or_else(|| panic!("no {key} token in {}", doc["tokens"])) {
        let foot = text.split_once("Not in the list: 1 blocked").map(|(_, foot)| foot).unwrap_or_default();
        assert!(foot.contains(&part), "expected {part:?} of {key} at the foot of:\n{text}");
    }
}

#[test]
fn ac125e_a_source_is_mentioned_by_the_token_the_day_raises_for_it() {
    let s = without_dstask();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    let (doc, text) = (s.day(&[]), told(&mut client));
    for key in ["dstask", "clock"] {
        mentions(&text, &doc, key);
    }
    assert_eq!(text.matches("not a git repository").count(), 1, "the clock's token alone says it:\n{text}");
    assert!(!text.contains("encryption"), "{text}");

    s.git_init();
    s.commit_on("2026-12-01", "store");
    s.write("PERSONAL.md", "# Personal\n");
    s.commit_on("2026-12-02", "theirs");
    s.bare_remote();
    s.git(&["reset", "-q", "--hard", "HEAD~1"]).ok();
    s.write("log.md", "# Log\n");
    s.commit_on("2026-12-02", "log");
    client.reload();
    client.shows("Not in the list:");
    let (doc, text) = (s.day(&[]), told(&mut client));
    for key in ["dstask", "hooks", "encryption", "behind", "ahead"] {
        mentions(&text, &doc, key);
    }
}

#[test]
fn ac125e_the_foot_says_a_task_of_no_person_and_nothing_of_what_is_well_or_unused() {
    let s = quiet();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait"], "2026-12-07")]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Send the notes");
    mentions(&told(&mut client), &s.day(&[]), "dstask_unmatched");
    s.dstask_mode("exit1");
    client.reload();
    client.shows("Nothing to pick.");
    let doc = s.day(&[]);
    assert_eq!(doc["sources"]["dstask"]["state"], "unavailable");
    mentions(&told(&mut client), &doc, "dstask");

    let s = without_dstask();
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Renew the lease");
    let (doc, text) = (s.day(&[]), told(&mut client));
    assert_eq!((&doc["sources"]["dstask"]["state"], token(&doc, "dstask")), (&json!("absent"), None));
    assert!(!text.contains("dstask"), "{text}");
    let [unverified, _] = token(&doc, "unverified").expect("a token of no source");
    assert!(!text.contains(&unverified), "{text}");

    let s = clean_store(NOW);
    let doc = s.day(&[]);
    assert_eq!(doc["tokens"], json!([]));
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Nothing is late or due soon.");
    assert_eq!(told(&mut client), "Pinax Find a page / Wednesday 9 December Nothing is late or due soon. Nothing to pick.");
}

fn count(client: &mut Client) -> String {
    let leaves = client.leaves();
    let counted = leaves.iter().find(|leaf| leaf.ends_with(" due soon.") || leaf.starts_with("Nothing is late"));
    counted.unwrap_or_else(|| panic!("no count in {leaves:?}")).clone()
}

#[test]
fn ac122g_the_count_leaves_out_no_row_that_says_it_is_due_and_the_list_has_its_name_without_a_heading() {
    let s = quiet();
    let picks = |max: u32| s.write("pinax.toml", &format!("[due]\nlead_days = 3\n[day]\npick_max = {max}\nfocus_reserve = 0\n"));
    picks(9);
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-13")]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Order the shelves");
    assert_eq!(rows(&mut client, PICKS), ["Overdue 4 days late Renew the lease", "Due in 4 days Order the shelves"]);
    assert_eq!(count(&mut client), "1 overdue, 1 due soon.");
    assert!(!client.leaves().contains(&PICKS.to_owned()), "{:?}", client.leaves());

    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    client.reload();
    client.shows("Book the train");
    assert_eq!(count(&mut client), "1 overdue, 2 due soon.", "one inside the lead and one past it, each once");

    std::fs::remove_file(s.store().join("projects/s1.md")).expect("a page removed");
    picks(1);
    client.reload();
    client.shows("Not in the list:");
    assert_eq!(rows(&mut client, PICKS), ["Overdue 4 days late Renew the lease"]);
    assert_eq!(count(&mut client), "1 overdue, 1 due soon.", "the list has no room for the one due tomorrow");

    std::fs::remove_file(s.store().join("projects/o1.md")).expect("a page removed");
    std::fs::remove_file(s.store().join("projects/d1.md")).expect("a page removed");
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-13")]));
    client.reload();
    client.shows("Order the shelves");
    assert!(client.leaves().contains(&"1 due soon.".to_owned()), "{:?}", client.leaves());

    let s = quiet();
    s.write("projects/d1.md", &project("Sign the form", &[("due", "2026-12-09")]));
    s.write("projects/d2.md", &project("Book the train", &[("due", "2026-12-10")]));
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Sign the form");
    assert_eq!(rows(&mut client, PICKS), ["Due today Sign the form", "Due tomorrow Book the train"]);
    assert_eq!(count(&mut client), "2 due soon.", "with no lead set");
}

#[test]
fn ac125f_the_picks_are_the_day_s_in_its_order_and_the_day_s_own_text_is_unchanged() {
    let s = busy();
    let picks: Vec<String> = list(&s.day(&[])["pick"])
        .iter()
        .map(|pick| pick["item"]["title"].as_str().expect("a title").to_owned())
        .collect();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    let shown = client.items(PICKS);
    assert_eq!(shown.len(), picks.len(), "{shown:?}");
    for (leaves, title) in shown.iter().zip(&picks) {
        assert!(leaves.contains(title), "expected {title:?} in {leaves:?}");
        assert!(leaves[0].starts_with(|c: char| c.is_ascii_uppercase()), "the reason comes first: {leaves:?}");
    }
    golden("day-text", &s.pinax(&["day", "--full"]).ok().stdout);
}

#[test]
fn ac120b_a_day_with_nothing_to_pick_says_so_and_each_load_reads_the_store_again() {
    let s = quiet();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("nothing to pick");
    assert_eq!(client.items(PICKS), Vec::<Vec<String>>::new());
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    client.reload();
    client.shows("Renew the lease");
}

const BACKDROP: &str = "(() => {
    let at = document.querySelector('li');
    while (at && /^(transparent|rgba\\(.*, 0\\))$/.test(getComputedStyle(at).backgroundColor)) at = at.parentElement;
    const [red, green, blue] = getComputedStyle(at ?? document.body).backgroundColor.match(/[\\d.]+/g).map(Number);
    return (red + green + blue) / 3;
})()";

#[track_caller]
fn accessible(client: &mut Client, scheme: &str) {
    let audit = client.audit();
    assert_eq!((&audit["violations"], &audit["incomplete"]), (&json!([]), &json!([])), "in {scheme}");
    let passed: Vec<&Value> = list(&audit["passes"]).iter().map(|rule| &rule["id"]).collect();
    for rule in ["color-contrast", "document-title", "html-has-lang"] {
        assert!(passed.contains(&&json!(rule)), "{rule} judged nothing in {scheme}: {passed:?}");
    }
}

const OVERFLOW: &str = "document.documentElement.scrollWidth - document.documentElement.clientWidth";

#[test]
fn ac125f_the_day_reads_in_light_and_dark_at_700_pixels_with_a_group_open_and_closed() {
    let s = every_group();
    s.write("projects/u3.md", &project(&"Unbroken".repeat(20), &[]));
    let mut backdrops = Vec::new();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        let mut client = s.client();
        client.open_as(web.address(), scheme, (700, 800));
        client.shows("Not in the list:");
        accessible(&mut client, scheme);
        assert_eq!(client.eval(OVERFLOW), 0, "a group closed, in {scheme}");
        client.click("3 under way");
        assert_eq!(rows(&mut client, "Under way").len(), 3);
        accessible(&mut client, scheme);
        assert_eq!(client.eval(OVERFLOW), 0, "a group open, in {scheme}");
        assert_eq!(client.complaints(), Vec::<String>::new());
        backdrops.push(client.eval(BACKDROP).as_f64().expect("a colour"));
    }
    assert!(backdrops[0] > 200.0 && backdrops[1] < 60.0, "light, then dark: {backdrops:?}");
}

const ENDS_IN_VIEW: &str = "new Promise((done) => {
    const last = [...document.querySelectorAll('li')].filter((at) => at.checkVisibility()).at(-1);
    let frames = 0;
    const look = () => {
        const reached = last.getBoundingClientRect().bottom <= innerHeight;
        if (reached || ++frames > 120) done(reached);
        else requestAnimationFrame(look);
    };
    look();
})";

const CONTROLS: &str = "[...document.querySelectorAll('a, button, input, select, textarea, summary, [role=button], [role=link], \
                        [tabindex]')].filter((at) => at.checkVisibility() && at.tabIndex >= 0).length";

const CLICKABLE_BUT_UNREACHABLE: &str = "[...document.querySelectorAll('body *')].filter((at) => \
                                         getComputedStyle(at).cursor === 'pointer' && \
                                         !at.closest('a, button, input, select, textarea, summary, label, [tabindex=\"0\"]')\
                                         ).map((at) => at.outerHTML)";

const FOCUSED: &str = "(() => {
    const seen = (globalThis.reached ??= new Set());
    if (document.activeElement && document.activeElement !== document.body) seen.add(document.activeElement);
    return seen.size;
})()";

#[test]
fn ac120e_the_whole_day_is_reached_by_keyboard_alone() {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1024, 260));
    client.shows("Renew the lease");
    assert_eq!(client.eval(ENDS_IN_VIEW), false, "the day is taller than the window");
    client.press("End");
    assert_eq!(client.eval(ENDS_IN_VIEW), true, "the End key brings the last pick into view");
    assert_eq!(client.eval(CLICKABLE_BUT_UNREACHABLE), json!([]));
    let controls = client.eval(CONTROLS).as_u64().expect("a count");
    for _ in 0..controls {
        client.press("Tab");
        client.eval(FOCUSED);
    }
    assert_eq!(client.eval(FOCUSED), json!(controls), "Tab reaches each control");
}
