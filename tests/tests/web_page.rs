use std::os::unix::fs::symlink;

use pinax_spec::page_read::{
    DECIDED, HISTORY, MENTIONED, NOW, OPEN, PEOPLE, PLACE, SHEETS, TODAY, WORKED, body, chapters, fields, heading,
    left_by_keyboard, path_of, rows_of, said, said_of, section, sections, store, tells, the_day,
};
use pinax_spec::reading::{SHAPES, at, breaks_no_rule, headings, long_lines, reads_well, under};
use pinax_spec::waiting::{Reading, history, items, page_text, script};
use pinax_spec::walking::{step, step_to_nothing};
use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Sandbox, fm, meeting_with, task, words};
use serde_json::{Value, json};

const SECRET: &str = "Move the archive to Lisbon";

const HELD: &str = "Paint the hall";

const BODY_CODE: &str = ":not(section) > p code";

fn links() -> Reading<Value> {
    body("a", "[at.textContent, at.origin === location.origin ? decodeURIComponent(at.pathname) + at.hash : at.href]")
}

#[track_caller]
fn has_nothing_around(client: &mut Client) {
    for list in [PEOPLE, MENTIONED, HISTORY] {
        client.has(items(list), Vec::<Vec<String>>::new());
    }
}

const BODY: &str = "
Opening words with *stress*, **weight**, ~~a slip~~ and `a_name`,
on two lines.

## The plan

1. First
2. Second
   - Inside

> Said before

- [ ] 2026-12-20 — sign off
- [x] 2026-12-01 — kick off

| Port | Boats |
| --- | --- |
| North | 12 |

```
let x = \"**raw**\";
```
";

#[test]
fn ac121a_ac138h_a_body_is_drawn_as_markdown_says_its_links_go_where_they_say_and_nothing_of_it_runs() {
    let s = store();
    s.write("projects/route.md", &(project("Route planner", &[]) + BODY));
    s.write("projects/bare.md", "# Plain\n\nNo fields at all.\n");
    s.write("projects/dup.md", &project("One", &[]));
    s.write("areas/dup.md", &page("Other", "area", "active", "2026-12-01", &[]));
    s.write("projects/hub.md", &project("The hub", &[]));
    s.write("log.md", "# Log\n\n- 2026-12-08 — moved [[hub]]\n");
    s.write("raw/Böse Notiz 100%.md", "---\ntitle: A note\n---\n\nIts *text*, see [[hub]].\n");
    let links_of = "\nBare [[hub]], [[projects/hub|the `hub`]] and [[hub#The plan]]; [[log]]; [[raw/Böse Notiz 100%]].\n\n\
                Gone [[nowhere]], [[dup|twice]] and [[areas/dup]].\n\n\
                `é [[hub]]` then [[hub|after code]]\n\n\
                | Who | What |\n| --- | --- |\n| [[hub|The hub]] | x |\n\n\
                ```\n[[hub]]\n```\n\n    [[hub]] indented\n";
    s.write("projects/from.md", &(project("From", &[("parent", "[[hub]]"), ("source", "[[nowhere]]")]) + links_of));
    s.write("projects/child.md", &project("Child", &[("parent", "hub")]));
    let odd = "\nBefore <b onclick=\"ran = 1\">bold</b> <script>ran = 2</script>\n\n\
                <div onmouseover=\"ran = 3\">\nblock <img src=x onerror=\"ran = 4\"> [[hub]]\n</div>\n\n\
                <!-- a remark -->\n\n\
                [press](javascript:ran=5) [task](dstask:6) [near](other.md) [top](#top) [far](https://example.com/a?b=c)\n\n\
                ![a map](https://example.com/map.png)\n";
    s.write("projects/odd.md", &(project("<i>Odd</i>", &[("next", "<script>ran = 6</script>")]) + odd));
    s.write("projects/deep.md", &format!("{}\n{}bottom\n", project("Deep", &[]), "> ".repeat(20_000)));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let hub = "/projects/hub.md";

    step(client, "the day", |client| the_day(client, &web));
    step(client, "a page's body at its store path, the same once loaded again", |client| {
        at(client, &web, "projects/route.md", "Opening words");
        for _ in 0..2 {
            client.has(path_of(), "/projects/route.md");
            client.has(heading(), json!(["Route planner"]));
            client.is_titled("Route planner");
            for (selector, texts) in [
                ("em", json!(["stress"])),
                ("strong", json!(["weight"])),
                ("del", json!(["a slip"])),
                (BODY_CODE, json!(["a_name"])),
                ("ol > li", json!(["First", "SecondInside"])),
                ("ol li li", json!(["Inside"])),
                ("blockquote", json!(["Said before"])),
                ("th", json!(["Port", "Boats"])),
                ("td", json!(["North", "12"])),
                ("pre", json!(["let x = \"**raw**\";"])),
            ] {
                client.has(said(selector).called(selector), texts);
            }
            let ticked = "[...document.querySelectorAll('main li input')].map((at) => at.checked)";
            client.has(ticked, json!([false, true]));
            let once = "with the title once, a heading that repeats it not shown";
            client.waits_for(page_text(), once, |text| {
                text.contains("a_name, on two lines.") && text.matches("Route planner").count() == 1
            });
            client.reload();
            client.shows("Opening words");
        }
    });
    step(client, "a page with no fields", |client| {
        at(client, &web, "projects/bare.md", "No fields at all.");
        client.has(heading(), json!(["bare"]));
        client.has(fields(), json!([]));
        client.is_titled("bare");
        client.has(under("Plain"), ["No fields at all."]);
    });
    step(client, "what a body holds is shown as text and never run", |client| {
        at(client, &web, "projects/odd.md", "Before");
        let shown = [
            "<b onclick=\"ran = 1\">bold</b>",
            "<script>ran = 2</script>",
            "<div onmouseover=\"ran = 3\">",
            "block <img src=x onerror=\"ran = 4\">",
            "</div>",
            "<!-- a remark -->",
            "<script>ran = 6</script>",
            "press (javascript:ran=5) task (dstask:6) near (other.md) top (#top) far",
            "a map",
        ];
        tells(client, &shown);
        client.has(heading(), json!(["<i>Odd</i>"]));
        let far =
            json!([["The hub", hub], ["far", "https://example.com/a?b=c"], ["a map", "https://example.com/map.png"]]);
        client.has(links(), far);
        let made = "[typeof ran, document.querySelectorAll('img, #root script, b, div[onmouseover]').length]";
        client.has(made, json!(["undefined", 0]));
    });
    step(client, "a quote as deep as anyone writes, and deeper", |client| {
        at(client, &web, "projects/deep.md", "bottom")
    });
    step(client, "a wikilink goes to its page or its file, and an unresolved one nowhere", |client| {
        at(client, &web, "projects/from.md", "Gone");
        let all = json!([
            ["The hub", hub],
            ["the `hub`", hub],
            ["The hub", hub],
            ["log", "/log.md"],
            ["raw/Böse Notiz 100%", "/raw/Böse Notiz 100%.md"],
            ["Other", "/areas/dup.md"],
            ["after code", hub],
            ["The hub", hub],
        ]);
        client.has(links(), all);
        let source = json!(["Source", "nowhere (no such page)"]);
        client.waits_for(fields(), &format!("with {source}"), |fields| rows_of(fields).contains(&source));
        tells(client, &["Gone nowhere (no such page), twice (more than one page) and Other."]);
        client.has(said("td"), json!(["The hub", "x"]));
        client.has(said("pre"), json!(["[[hub]]", "[[hub]] indented"]));
        client.has(said(BODY_CODE), json!(["é [[hub]]"]));
    });
    step(client, "to a file that is no page, the same once loaded again", |client| {
        client.follow("raw/Böse Notiz 100%");
        client.shows("Its text");
        client.has(path_of(), "/raw/Böse Notiz 100%.md");
        client.has(said("em"), json!(["text"]));
        client.has(heading(), json!(["A note"]));
        client.is_titled("A note");
        client.has(fields(), json!([]));
        has_nothing_around(client);
        client.reload();
        client.shows("Its text");
    });
    step(client, "from it to a page, and back", |client| {
        client.follow("The hub");
        client.shows(WORKED);
        client.has(path_of(), hub);
        client.back();
        client.shows("Its text");
        client.back();
        client.shows("Gone");
    });
    step(client, "to the log", |client| {
        client.follow("log");
        client.shows("moved");
        client.has(path_of(), "/log.md");
        client.has(heading(), json!(["log"]));
        client.is_titled("log");
        has_nothing_around(client);
    });
    let mut app = web.asked_beside(&s, client);
    assert_eq!(app.sheet("projects/child.md")["above"]["pages"], json!([{"path": &hub[1..], "title": "The hub"}]));
}

#[test]
fn ac121c_ac121e_a_sensitive_page_is_read_like_any_other_and_the_browser_keeps_its_neutral_id_alone() {
    let s = store();
    s.series("n-abc123", "Pat and me", &["pat-doe"]);
    let day = "2026-12-09";
    let meeting = format!("resources/n-abc123/{day}-n-abc123.md");
    s.write(&meeting, &meeting_with("n-abc123", day, "planned", &[], &["Pat gets a raise"]));
    let about = |title: &str, tag: &str| fm(title, "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
    s.write("resources/n-abc124.md", &about("Pat judged", "perf-review"));
    s.write("resources/n-abc125.md", &about("What Pat did", "evidence"));
    s.write("resources/kept.md", &about("More on Pat", "evidence"));
    let body = "\nTalk in [[n-abc123#Raise for Pat|the talks]], [[n-abc124]], [[n-abc125]] and [[kept]].\n";
    s.write("projects/hr.md", &(project("Raises", &[]) + body));
    let route = project("Route planner", &[]) + "\n## Milestones\n\n- [ ] 2026-12-09 — Port sign-off\n";
    s.write("projects/route.md", &route);
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    let mut notes = task("11111111-1111-4111-8111-111111111111", 1, &["they-wait", "pat-doe"], "");
    notes["summary"] = json!("Send the notes");
    s.tasks(&json!([notes]));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a milestone and a meeting of the day name the page they are on, and a task none", |client| {
        the_day(client, &web);
        client.shows("Send the notes");
        let picks = "[...document.querySelectorAll('[aria-label=Soon] li a')].map((at) => [at.textContent, at.pathname]).sort()";
        client.has(picks, json!([["Pat and me", format!("/{meeting}")], ["Port sign-off", "/projects/route.md"]]));
    });
    step(client, "from the day to a meeting", |client| {
        client.follow("Pat and me");
        client.shows("Pat gets a raise");
        client.has(heading(), json!(["1:1 with Pat"]));
    });
    step(client, "to all of its meetings, the same once loaded again", |client| {
        client.follow("All meetings");
        client.shows("Every week");
        client.has(heading(), json!(["Pat and me"]));
        client.reload();
        client.shows("Every week");
    });
    step(client, "to a page that names it, and back by its link", |client| {
        client.follow("Raises");
        client.shows("Talk in");
        client.follow("the talks");
        client.shows("Every week");
    });
    step(client, "to a review and to evidence", |client| {
        for (link, title) in [("n-abc124", "Review of pat-doe"), ("n-abc125", "What Pat did"), ("kept", "More on Pat")]
        {
            at(client, &web, "projects/hr.md", "Talk in");
            client.follow(link);
            client.shows(title);
            client.has(heading(), json!([title]));
        }
    });
    step(client, "the browser keeps the neutral id of each, and no title", |client| {
        let kept = history().map(|entries| {
            entries.into_iter().filter(|entry| entry[0].starts_with("http")).collect::<Vec<Vec<String>>>()
        });
        let entry = |path: &str, title: &str| vec![format!("{}/{path}", web.origin()), title.to_owned()];
        let hr = entry("projects/hr.md", "Raises");
        let series = entry("resources/n-abc123.md", "n-abc123");
        client.has(
            kept,
            [
                entry("", "Pinax"),
                entry(&meeting, "n-abc123"),
                series.clone(),
                hr.clone(),
                series,
                hr.clone(),
                entry("resources/n-abc124.md", "n-abc124"),
                hr.clone(),
                entry("resources/n-abc125.md", "n-abc125"),
                hr,
                entry("resources/kept.md", "Pinax"),
            ],
        );
    });
    step(client, "a meeting whose series cannot be read keeps its neutral id", |client| {
        s.write("resources/n-abc123.md", "---\ntitle: half an edit\n");
        at(client, &web, &meeting, "Pat gets a raise");
        client.is_titled("n-abc123");
    });
    step(client, "a milestone of the day opens the page it is on", |client| {
        client.follow("Pinax");
        client.shows(TODAY);
        client.follow("Port sign-off");
        client.shows("0 of 1 reached");
        client.has(heading(), json!(["Route planner"]));
    });
}

#[test]
fn ac121d_a_path_that_names_no_markdown_file_answers_404_and_nothing_tells_without_the_token() {
    let s = store();
    s.git_init();
    let secret = project(SECRET, &[]);
    s.write(".gitignore", "private/\n");
    s.write("private/kept.md", &secret);
    s.write("raw/n.txt", SECRET);
    s.write("tmp/draft.md", &secret);
    s.write("projects/open.md", &project(HELD, &[]));
    std::fs::write(s.root().join("outside.md"), &secret).expect("a file outside the store");
    symlink(s.root().join("outside.md"), s.store().join("projects/out.md")).expect("a link out of the store");
    let web = s.serve(&[]);
    let client = &mut s.client();
    let host = [("host".to_owned(), format!("127.0.0.1:{}", web.port()))];
    let without_token = |client: &mut Client, path: &str, shows: &str| {
        at(client, &web, path, shows);
        client.until("document.querySelector('header button') !== null");
        let mut answers = Vec::new();
        for asked in client.traffic() {
            let said = client.request(&asked.method, &asked.url, &host).expect("an answer");
            assert!(said.status == 403 || !asked.body.contains(HELD), "{said:?}");
            assert!(!said.body.contains(HELD), "{said:?}");
            answers.push((said.status, said.body));
        }
        answers.sort();
        answers
    };
    let is_absent = |client: &mut Client, path: &str| {
        let heard = client.traffic();
        assert!(heard.iter().any(|answer| answer.status == 404), "{path}: {heard:?}");
        assert!(!heard.iter().any(|answer| answer.body.contains(SECRET)), "{path}: {heard:?}");
    };

    step(client, "the day", |client| the_day(client, &web));
    let mut told = Vec::new();
    step(client, "without the token nothing of a page is told", |client| {
        told = without_token(client, "projects/open.md", HELD);
        assert!(told.iter().any(|(status, _)| *status == 403), "{told:?}");
    });
    step_to_nothing(client, "nor that there is none", |client| {
        let absent = without_token(client, "projects/none.md", "here is no page here");
        assert!(told == absent, "a page that is not there is told apart");
        is_absent(client, "projects/none.md");
    });
    step_to_nothing(client, "a link out of the store is no page", |client| {
        at(client, &web, "projects/out.md", "There is no page here");
        is_absent(client, "projects/out.md");
    });
    step_to_nothing(client, "nor is a file that is none", |client| {
        at(client, &web, ".git/config", "nothing here");
        is_absent(client, ".git/config");
    });
    let mut app = web.asked_beside(&s, client);
    let absolute = s.real().join("outside.md").to_str().expect("UTF-8").replace('/', "%2F");
    for path in [
        absolute.as_str(),
        "..%2Foutside.md",
        "projects%2F..%2F..%2Foutside.md",
        "projects/out.md",
        "private/kept.md",
        "tmp/draft.md",
        "raw/n.txt",
        "projects/none.md",
        "projects%00.md",
        "projects",
        ".git/config",
    ] {
        let answers = [format!("/{path}"), format!("/api/page?path={path}")].map(|at| app.answer("GET", &at, ""));
        assert_eq!(answers[1].status, 404, "{path}: {}", answers[1].body);
        assert_eq!(answers[0].status, if path.ends_with(".md") { 200 } else { 404 }, "{path}");
        assert!(!answers.iter().any(|answer| answer.body.contains(SECRET)), "{path}: {answers:?}");
    }
}

#[test]
fn ac121d_a_page_of_a_locked_store_is_the_locked_page_and_the_unlock_shows_it() {
    let s = Sandbox::new().at(NOW);
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    std::fs::write(origin.join("projects/open.md"), project(SECRET, &[])).expect("a page written");
    s.commit_all_at(&origin, "projects: 1 file");
    let (from, to) = (origin.to_str().expect("UTF-8").to_owned(), s.store());
    s.git_in(s.root(), &["clone", "-q", &from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the locked page in place of the day", |client| {
        client.open(web.address());
        client.shows("Your store is locked");
    });
    step(client, "the locked page in place of a page, and no answer holds it", |client| {
        at(client, &web, "projects/open.md", "Your store is locked");
        tells(client, &["pinax encrypt --unlock"]);
        assert!(!client.traffic().iter().any(|heard| heard.body.contains(SECRET) || heard.body.contains("GITCRYPT")));
    });
    step(client, "the page once the store is unlocked", |client| {
        let key = s.origin_key();
        s.pinax(&["encrypt", "--unlock", "--key-file", key.to_str().expect("UTF-8")]).ok();
        client.reload();
        client.shows(SECRET);
    });
}

#[test]
fn ac121e_a_pick_opens_its_page_and_back_returns_to_the_day_where_it_was() {
    let s = store();
    for n in 1..=8 {
        s.write(&format!("projects/o{n}.md"), &project(&format!("Late {n}"), &[("due", &format!("2026-12-0{n}"))]));
        s.write(&format!("projects/u{n}.md"), &project(&format!("Going {n}"), &[]));
    }
    s.write("pinax.toml", "[day]\npick_max = 8\n");
    let web = s.serve(&[]);
    let client = &mut s.client();
    let is_at = |client: &mut Client, path: &str| {
        client.shows(WORKED);
        client.has(path_of(), path);
        client.has("scrollY", 0);
    };
    let is_back = |client: &mut Client, left: &Value| {
        client.back();
        client.shows(TODAY);
        client.has(path_of(), "/");
        client.has(PLACE, left.clone());
    };

    step(client, "the day, in a low window", |client| {
        client.open_as(web.address(), "light", (1024, 300));
        client.shows(TODAY);
    });
    step(client, "a pick opened by the keyboard, and back where it was", |client| {
        let left = left_by_keyboard(client, "Late 7");
        is_at(client, "/projects/o7.md");
        is_back(client, &left);
    });
    step(client, "one of a list opened whole, through the day again, and back to the list as it was", |client| {
        client.shows("Show 4 more");
        client.click("Show 4 more");
        let left = left_by_keyboard(client, "Going 7");
        is_at(client, "/projects/u7.md");
        client.follow("Pinax");
        client.shows(TODAY);
        client.has(path_of(), "/");
        client.back();
        client.shows(WORKED);
        is_back(client, &left);
    });
    step(client, "and opened again by its link", |client| {
        client.follow("Going 7");
        client.shows(WORKED);
        client.has(path_of(), "/projects/u7.md");
    });
}

const SAID_ONCE: [(&str, usize); 5] = [
    ("The way there, by night. It is long.", 1),
    ("The way there,\nby night", 1),
    ("The way there, by nightfall.", 2),
    ("Not The way there, by night", 2),
    ("## The way there, by night\n\nSo.", 2),
];

const NEXT_STEPS: [(&str, &str, &str, Option<&str>); 8] = [
    ("project", "active", "", Some("No next step is set")),
    ("initiative", "planned", "", Some("No next step is set")),
    ("goal", "blocked", "", Some("No next step is set")),
    ("project", "done", "", None),
    ("goal", "archived", "", None),
    ("area", "active", "", None),
    ("resource", "active", "", None),
    ("area", "active", "Ask Sam", Some("Ask Sam")),
];

#[test]
fn ac138c_a_summary_the_text_says_is_said_once_and_which_page_has_a_next_step() {
    let s = store();
    for (nth, (text, _)) in SAID_ONCE.iter().enumerate() {
        let said = project("Said once", &[("summary", "The way there, by night")]);
        s.write(&format!("projects/said-{nth}.md"), &(said + "\n" + text + "\n"));
    }
    for (nth, (kind, status, next, _)) in NEXT_STEPS.iter().enumerate() {
        let step = [("next", *next)];
        let fields = if next.is_empty() { &[][..] } else { &step };
        s.write(
            &format!("projects/k-{nth}.md"),
            &(page("Of a kind", kind, status, "2026-12-01", fields) + "\nIn the text.\n"),
        );
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, (text, times)) in SAID_ONCE.iter().enumerate() {
        let sheet = app.sheet(&format!("projects/said-{nth}.md"));
        let shown = format!("{}\n{}", said_of(&sheet["summary"]["said"]), said_of(&sheet["body"]));
        assert_eq!(shown.matches("The way there, by night").count(), *times, "{text:?}: {shown}");
    }
    for (nth, (kind, status, next, band)) in NEXT_STEPS.iter().enumerate() {
        let sheet = app.sheet(&format!("projects/k-{nth}.md"));
        let said = sheet["next"].is_object().then(|| said_of(&sheet["next"]["said"]));
        assert_eq!(said.as_deref(), *band, "{kind} {status}");
        assert_eq!(sheet["next"]["is_set"].as_bool(), band.map(|_| !next.is_empty()), "{kind} {status}");
        assert_eq!(said_of(&sheet["body"]), SHEETS);
    }
}

#[test]
fn ac138h_a_template_s_comment_is_not_told_and_any_other_is_told_as_text() {
    let s = store();
    for (kind, slug) in [
        ("project", "new-one"),
        ("goal", "new-goal"),
        ("area", "new-area"),
        ("moc", "new-map"),
        ("resource", "new-note"),
    ] {
        s.pinax(&["new", kind, slug, "--status", "active"]).ok();
    }
    for (shape, slug) in [("--org", "new-org"), ("--event", "2026-12-09-new-event")] {
        s.pinax(&["new", "resource", slug, shape]).ok();
    }
    s.write("raw/2026-01-10-contract.md", "As it came.\n");
    s.pinax(&["new", "resource", "new-digest", "--digest-of", "raw/2026-01-10-contract.md"]).ok();
    let written = s.read("projects/new-one.md");
    let why = "<!-- The rationale, written once so it isn't re-litigated. Touch only if the premise changes. -->";
    let open = "<!-- Questions, risks, blockers. Delete lines as they close — this section should SHRINK. -->";
    assert!(written.contains(why) && written.contains(open), "{written}");
    let kept = written
        .replace(why, &format!("{why}\n\nSo that boats arrive.\n\n<!-- Ask Sam:\n     is it so? -->"))
        .replace(open, "<!-- Questions, risks and blockers. -->\n\n`<!-- in code -->`")
        .replace("## Tracker\n", &format!("## Tracker\n\n    {why}\n"));
    s.write("projects/kept.md", &kept);
    let new_store = s.root().join("made");
    s.pinax(&["init", new_store.to_str().expect("UTF-8"), "--no-gpg"]).ok();
    let maps = ["goals", "now", "people", "orgs", "meetings"].map(|name| format!("mocs/{name}.md"));
    for map in &maps {
        s.write(map, &std::fs::read_to_string(new_store.join(map)).expect("a map of a new store"));
    }
    let made = ["org", "event", "digest", "note"].map(|name| match name {
        "event" => "resources/2026-12-09-new-event.md".to_owned(),
        name => format!("resources/new-{name}.md"),
    });
    let work = ["projects/new-one.md", "goals/new-goal.md", "areas/new-area.md", "mocs/new-map.md"].map(str::to_owned);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for path in work.iter().chain(&made).chain(&maps) {
        let answer = app.page(path);
        let (sheet, told) = (&answer["page"]["laid"]["sheet"], answer.to_string());
        assert!(sheet["body"].is_array(), "{path}: {told}");
        assert!(!told.contains("<!--") && !told.contains("-->"), "{path}: {told}");
        let empty = [
            "Why this exists",
            "Why this goal",
            "Current state",
            "Decisions",
            "Milestones",
            "Pages",
            "Takeaway",
            "Before",
            "What happened",
            "Not covered",
            "Why this order",
            "Not doing this quarter",
        ];
        assert!(!sections(&sheet["body"]).iter().any(|name| empty.contains(&name.as_str())), "{path}: {told}");
    }
    let body = app.sheet("projects/kept.md")["body"].clone();
    assert_eq!(sections(&body)[..3], ["Why this exists", "Open", "Tracker"]);
    for (name, told) in [
        ("Why this exists", &["So that boats arrive.", "<!-- Ask Sam:", "is it so? -->"][..]),
        ("Open", &["<!-- Questions, risks and blockers. -->", "<!-- in code -->"]),
        ("Tracker", &[why]),
    ] {
        assert_eq!(words(&Value::from(section(&body, name))), told, "{name}");
    }
}

const LONG: &str = "Agree with the harbour master on the winter berths, the fuel dock and the timetable of ferries";

fn crowded() -> Sandbox {
    let s = store();
    let long = "Unbroken".repeat(20);
    let zeros = "0".repeat(400);
    let (next, summary) = (format!("1{zeros}"), format!("2{zeros}"));
    let table = format!("| {long} | x |\n| - | - |\n| y | {long} |\n");
    let milestones = format!("- [x] 2026-12-01 — {long}\n- [ ] 2026-12-20 — off\n- [x] 2026-12-05 — 3{zeros}\n");
    let decided = format!("{DECIDED}\n### 4{zeros} — 2026-12-03\n\n5{zeros}\n\nWith [[pat-doe]].\n");
    let body = format!(
        "{BODY}\nSee [[hub]], [[nowhere]] and {long}.\n\n{zeros}\n\n    {long}\n\n{table}\n{}\n## Milestones\n\n{milestones}",
        chapters(&["One of them", "Another of them", "A third of them, with a longer name", "A fourth"]),
    );
    let fields =
        [("parent", "[[hub]]"), ("attention", "focus"), ("due", "2026-12-04"), ("next", &next), ("summary", &summary)];
    s.person("pat-doe");
    let hub = page("The hub", "goal", "active", "2026-12-01", &[("parent", "[[sea]]")]);
    s.write("goals/hub.md", &(hub + "\nBack to [[route]].\n"));
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &[("summary", "All of the water")]));
    s.write(
        "projects/adrift.md",
        &page(LONG, "project", "blocked", "2026-12-01", &[("parent", "[[sea]]"), ("due", "2026-12-01")]),
    );
    s.write("projects/sunk.md", &page("Sunk", "project", "done", "2026-12-01", &[("parent", "[[sea]]")]));
    s.write(
        "resources/tides.md",
        &(page("The tides", "resource", "active", "2026-12-01", &[]) + "\nIts text.\n\n7" + &zeros + " [[bare]]\n"),
    );
    s.write("projects/bare.md", "Only words.\n");
    s.write("projects/noted.md", &format!("---\ntitle: 9{zeros}\nkind: project\nowner: 8{zeros}\n---\n\nIts text.\n"));
    s.write("projects/route.md", &(project(LONG, &fields) + &body + &decided));
    s.write("projects/feed.md", &page(LONG, "project", "blocked", "2026-12-01", &[("parent", "[[hub]]")]));
    s.write("log.md", &format!("# Log\n\n- 2026-12-08 — 6{zeros} [[route]]\n"));
    s
}

const BESIDE_OR_BELOW: &str = "(() => {
    const box = (at) => at.getBoundingClientRect();
    const of = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name);
    return [box(of('Details')).top > box(of('History')).bottom, box(of('Details')).left > box(of('History')).right];
})()";

#[track_caller]
fn no_long_line(client: &mut Client, widths: &[u32], texts: &[(&str, u64)]) {
    for width in widths {
        client.resize(*width, 900);
        client.waits_for(
            long_lines(),
            &format!("each of {texts:?} in lines of so many at least and 80 at most, at {width}"),
            |lines| {
                texts.iter().all(|(text, least)| {
                    let of_it = lines.iter().find(|(found, _)| found == text);
                    of_it.is_some_and(|(_, widest)| (*least..=80).contains(widest))
                })
            },
        );
    }
    client.resize(widths[0], 900);
}

fn reads(shape: (&'static str, u32), widths: &[u32]) {
    let s = crowded();
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "the day", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(TODAY);
    });
    step(client, "a page of work, with every block", |client| {
        at(client, &web, "projects/route.md", "Opening words");
        breaks_no_rule(client, "a page of work", shape);
        client.has(headings().map(|names| names.iter().filter(|name| *name == "Details").count()), 1);
        client.has(script(BESIDE_OR_BELOW).called("what is beside it"), json!([shape.1 == 760, shape.1 != 760]));
        no_long_line(client, widths, &["", "1", "2", "3", "4", "5", "6"].map(|text| (text, 40)));
    });
    step(client, "a goal", |client| {
        at(client, &web, "goals/hub.md", "Back to");
        reads_well(client, "a goal", shape);
        no_long_line(client, widths, &[("Next: 1", 40)]);
    });
    step(client, "an area", |client| {
        at(client, &web, "areas/sea.md", OPEN);
        reads_well(client, "an area", shape);
    });
    step(client, "a page that is no work", |client| {
        at(client, &web, "resources/tides.md", "Its text");
        reads_well(client, "a reference", shape);
    });
    step(client, "what mentions a page, its fields and its title hold no long line", |client| {
        at(client, &web, "projects/bare.md", "Only words");
        no_long_line(client, widths, &[("7", 20)]);
        at(client, &web, "projects/noted.md", "Its text");
        no_long_line(client, widths, &[("8", 20), ("9", 40)]);
    });
}

#[test]
fn ac138i_a_page_reads_in_light_wide_with_what_is_beside_it_and_no_line_past_eighty_characters() {
    reads(SHAPES[0], &[1440, 1270]);
}

#[test]
fn ac138i_a_page_reads_in_dark_narrow_with_what_is_beside_it_below_and_no_line_past_eighty_characters() {
    reads(SHAPES[1], &[760]);
}

const FIRST: &str = "projects/p1.md";

const OTHER: &str = "projects/p2.md";

fn counted_store(pages: usize) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    for n in 1..=pages {
        let fields = [("next", "Call the bank"), ("due", "2026-12-20")];
        s.write(&format!("projects/p{n}.md"), &(project(&format!("Page {n}"), &fields) + "\n## One\n\nFirst.\n"));
    }
    s.write("log.md", "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-10-02 — [[p1]]: begun\n");
    s.pinax(&["reindex"]).ok();
    let s = s.counting_programs();
    s.commit_uncounted("store: the pages");
    s.bare_remote();
    s
}

fn rewritten(s: &Sandbox, path: &str, says: &str) {
    let text = s.read(path);
    let (head, _) = text.split_once("\n## One\n").expect("its section");
    s.write(path, &format!("{head}\n## One\n\n{says}\n"));
}

const PAGE_AT: &str = "/api/page?path=projects/p1.md";

const OTHER_AT: &str = "/api/page?path=projects/p2.md";

const LISTS: [&str; 2] = ["/api/list?of=projects", "/api/list?of=changed"];

const OPENED: [(&str, usize); 4] = [(PAGE_AT, 6), (OTHER_AT, 6), (LISTS[0], 4), (LISTS[1], 4)];

#[track_caller]
fn starts(s: &Sandbox, at_most: usize, what: &str, does: impl FnOnce()) -> (String, Vec<String>) {
    s.programs_started();
    does();
    let programs = s.programs_started();
    assert!(
        programs.len() <= at_most,
        "{what}: {} programs, at most {at_most}:\n{}",
        programs.len(),
        programs.join("\n")
    );
    (what.to_owned(), programs)
}

fn programs_of_the_app(pages: usize) -> Vec<(String, Vec<String>)> {
    let s = counted_store(pages);
    let git = s.watched_git();
    let s = s.with_env("PINAX_GIT", &git.program);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let screens = [PAGE_AT, "/api/side", LISTS[0], LISTS[1]];
    for at in screens {
        app.get(at);
    }
    let mut counts = vec![starts(&s, 0, "everything opened again with nothing changed", || {
        for at in screens {
            app.get(at);
        }
    })];
    for (nth, (at, at_most)) in OPENED.into_iter().enumerate() {
        counts.push(starts(&s, at_most, &format!("{at} after another program wrote a page"), || {
            rewritten(&s, OTHER, &format!("Written for the {nth}th time."));
            app.is_told_of(OTHER);
            app.get(at);
        }));
        rewritten(&s, OTHER, &format!("Committed{}.", " again".repeat(nth)));
        s.age_file(OTHER);
        s.pinax(&["commit", "--log", &format!("[[p2]]: written {nth}"), OTHER]).ok();
        git.has_pushed();
        s.programs_started();
        app.is_told_of(OTHER);
        app.get(at);
        counts.push(starts(&s, 0, &format!("{at} opened again"), || drop(app.get(at))));
    }
    let mut undo = Value::Null;
    let page = |change: Value| json!({"path": FIRST, "change": change});
    for (what, at, asked) in [
        ("a step done", "/api/change", page(json!({"step": {"was": "Call the bank", "to": "Rest"}}))),
        ("its undoing", "/api/undo", Value::Null),
        ("a status", "/api/change", page(json!({"standing": {"was": "active", "to": "blocked"}}))),
        ("a date", "/api/change", page(json!({"due": {"was": "2026-12-20", "to": "2026-12-21"}}))),
        ("a capture", "/api/capture", json!({"text": "Ask the harbour", "about": FIRST})),
    ] {
        counts.push(starts(&s, 40, &format!("{what} in the app, and what it draws after it"), || {
            let asked = if asked.is_null() { json!({"undo": undo}) } else { asked };
            let answer = app.post(at, &asked);
            let made = &answer["made"];
            assert!(made["said"].is_string(), "{what}: {answer}");
            undo = made["undo"].clone();
            app.get(PAGE_AT);
            app.get("/api/side");
            git.has_pushed();
        }));
    }
    drop(web);
    rewritten(&s, OTHER, "At last.");
    s.age_file(OTHER);
    counts.push(starts(&s, 30, "pinax commit of one page", || {
        s.pinax(&["commit", "--log", "[[p2]]: at last", OTHER]).ok();
        git.has_pushed();
    }));
    counts
}

#[test]
fn ac162a_a_change_a_page_a_list_and_a_commit_start_few_programs_and_no_more_in_a_store_of_200_pages() {
    for ((what, few), (_, many)) in programs_of_the_app(10).into_iter().zip(programs_of_the_app(200)) {
        assert_eq!(few.len(), many.len(), "{what}, ten pages, then two hundred:\n{few:#?}\n{many:#?}");
    }
}

#[test]
fn ac162a_what_a_commit_made_beside_the_app_costs_its_next_answer_is_as_little() {
    let s = counted_store(10);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, (at, at_most)) in OPENED.into_iter().enumerate() {
        app.get(at);
        rewritten(&s, OTHER, &format!("Committed{}.", " again".repeat(nth)));
        app.is_told_of(OTHER);
        app.get(at);
        starts(&s, at_most, &format!("{at} after another program committed a page"), || {
            s.commit_uncounted("projects: 1 file");
            app.is_told();
            app.get(at);
        });
    }
}

#[test]
fn ac162b_what_another_program_does_shows_in_the_next_answer_and_a_locked_store_shows_nothing() {
    let s = Sandbox::new().at(NOW);
    let page = |says: &str| project("Page 1", &[("due", "2026-12-08")]) + "\n## One\n\n" + says + "\n";
    s.clone_unlocked(&[(FIRST, &page("First.")), (OTHER, &project("Page 2", &[]))]);
    let s = s.counting_programs();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let projects = |app: &mut pinax_spec::Asking| app.get(LISTS[0]).to_string();
    app.page(FIRST);
    projects(&mut app);
    s.programs_started();
    assert!(app.page(FIRST).to_string().contains("First."));
    projects(&mut app);
    assert_eq!(s.programs_started(), Vec::<String>::new(), "nothing changed, and it is known");

    s.write(FIRST, &page("Second."));
    let shown = app.page(FIRST).to_string();
    assert!(shown.contains("Second.") && !shown.contains("First."), "written: {shown}");
    let was = s.store().join(FIRST);
    let modified = std::fs::metadata(&was).and_then(|held| held.modified()).expect("when it was written");
    s.write(FIRST, &page("Thirds."));
    std::fs::File::options().write(true).open(&was).and_then(|at| at.set_modified(modified)).expect("its time kept");
    assert!(app.page(FIRST).to_string().contains("Thirds."), "written in the same moment, as long as it was");
    std::fs::rename(&was, s.store().join("projects/renamed.md")).expect("renamed");
    assert_eq!(app.answer("GET", PAGE_AT, "").status, 404, "renamed");
    assert!(app.page("projects/renamed.md").to_string().contains("Thirds."));
    for at in [LISTS[0], LISTS[1], "/api/day"] {
        let answer = app.get(at).to_string();
        assert!(answer.contains("projects/renamed.md") && !answer.contains(FIRST), "{at}, renamed: {answer}");
    }
    std::fs::remove_file(s.store().join("projects/renamed.md")).expect("removed");
    for at in [LISTS[0], LISTS[1], "/api/day", "/api/side"] {
        assert!(!app.get(at).to_string().contains("renamed.md"), "{at}, removed");
    }
    s.git(&["checkout", "-q", "--", FIRST]).ok();
    assert!(app.page(FIRST).to_string().contains("First."), "written back by git");

    s.pinax(&["encrypt", "--lock"]).ok();
    for at in [PAGE_AT, "/api/side", LISTS[0], LISTS[1], "/api/day"] {
        let heard = app.answer("GET", at, "");
        let says_so = at == "/api/side" || heard.body.contains("Your store is locked");
        assert!(heard.status == 200 && says_so, "{at}, locked: {} {}", heard.status, heard.body);
        let answer = heard.body;
        assert!(!["First.", "Page 1", "Page 2"].iter().any(|word| answer.contains(word)), "{at}, locked: {answer}");
    }
}
