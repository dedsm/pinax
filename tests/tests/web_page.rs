use std::os::unix::fs::symlink;

use pinax_spec::reading::{BAR, above, at, bar, headings, in_order, opened, under};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Sandbox, fm, meeting_page, meeting_with, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const SECRET: &str = "Move the archive to Lisbon";

const HELD: &str = "Paint the hall";

const LINKED: &str = "Linked from";

const ABOVE: &str = "Above";

const LOG: &str = "Log";

const PEOPLE: &str = "People";

const MENTIONED: &str = "Mentioned in";

const HISTORY: &str = "History";

const WORKED: &str = "Worked on 8 days ago";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

fn path_of(client: &mut Client) -> String {
    client.eval("decodeURIComponent(location.pathname) + location.hash").as_str().expect("a path").to_owned()
}

fn heading(client: &mut Client) -> Value {
    client.eval("[...document.querySelectorAll('h1')].filter((at) => at.checkVisibility()).map((at) => at.textContent)")
}

fn body(client: &mut Client, selector: &str, tells: &str) -> Value {
    client.eval(&format!(
        "[...document.querySelectorAll('{selector}')].filter((at) => at.checkVisibility() && !at.closest(':is(ul, \
         ol):is([aria-label], [aria-labelledby]), nav')).map((at) => {tells})"
    ))
}

const BODY_CODE: &str = ":not(section) > p code";

fn said(client: &mut Client, selector: &str) -> Value {
    body(client, selector, "at.textContent.trim()")
}

fn links(client: &mut Client) -> Value {
    body(
        client,
        "a",
        "[at.textContent, at.origin === location.origin ? decodeURIComponent(at.pathname) + at.hash : at.href]",
    )
}

fn around(client: &mut Client) -> Vec<Vec<Vec<String>>> {
    [PEOPLE, MENTIONED, HISTORY].iter().map(|list| client.items(list)).collect()
}

fn being_read(client: &mut Client, section: &str) {
    client.until(&format!(
        "JSON.stringify({BAR}.filter((at) => at.ariaCurrent).map((at) => at.textContent)) === '[\"{section}\"]'"
    ));
}

fn fields(client: &mut Client) -> Value {
    body(client, "dt", "[at.textContent, at.nextElementSibling.textContent]")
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
fn ac121a_a_page_s_body_is_rendered_at_its_store_path() {
    let s = store();
    s.write("projects/route.md", &(project("Route planner", &[]) + BODY));
    s.write("projects/bare.md", "# Plain\n\nNo fields at all.\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", "Opening words");
    for _ in 0..2 {
        assert_eq!(path_of(&mut client), "/projects/route.md");
        assert_eq!(heading(&mut client), json!(["Route planner"]));
        assert_eq!(client.eval("document.title"), "Route planner");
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
            assert_eq!(said(&mut client, selector), texts, "{selector}");
        }
        let ticked = "[...document.querySelectorAll('main li input')].map((at) => at.checked)";
        assert_eq!(client.eval(ticked), json!([false, true]));
        let text = client.text();
        assert!(text.contains("a_name, on two lines."), "{text}");
        assert_eq!(text.matches("Route planner").count(), 1, "a heading that repeats the title is not shown: {text}");
        client.reload();
        client.shows("Opening words");
    }
    at(&mut client, &web, "projects/bare.md", "No fields at all.");
    assert_eq!((heading(&mut client), fields(&mut client)), (json!(["bare"]), json!([])));
    assert_eq!(client.eval("document.title"), "bare");
    assert_eq!(under(&mut client, "Plain"), ["No fields at all."]);
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac121a_a_page_kept_with_a_meeting_that_is_none_shows_its_kind_s_fields() {
    let s = store();
    s.series("n-abc123", "Pat and me", &["pat-doe", "sam-roe"]);
    let kept = "resources/n-abc123/plan.md";
    s.write(kept, &meeting_page("n-abc123", "2026-12-01"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, kept, "owner");
    let every = [
        ["kind", "resource"],
        ["status", "done"],
        ["owner", "me"],
        ["created", "2026-12-01"],
        ["updated", "2026-12-01"],
        ["parent", "n-abc123"],
        ["tags", "event"],
    ];
    assert_eq!(fields(&mut client), json!(every));
}

#[test]
fn ac138h_a_wikilink_goes_to_its_page_or_its_file_by_its_words_or_its_title_and_an_unresolved_one_nowhere() {
    let s = store();
    s.write("projects/dup.md", &project("One", &[]));
    s.write("areas/dup.md", &page("Other", "area", "active", "2026-12-01", &[]));
    s.write("projects/hub.md", &project("The hub", &[]));
    s.write("log.md", "# Log\n\n- 2026-12-08 — moved [[hub]]\n");
    s.write("raw/Böse Notiz 100%.md", "---\ntitle: A note\n---\n\nIts *text*, see [[hub]].\n");
    let body = "\nBare [[hub]], [[projects/hub|the `hub`]] and [[hub#The plan]]; [[log]]; [[raw/Böse Notiz 100%]].\n\n\
                Gone [[nowhere]], [[dup|twice]] and [[areas/dup]].\n\n\
                `é [[hub]]` then [[hub|after code]]\n\n\
                | Who | What |\n| --- | --- |\n| [[hub|The hub]] | x |\n\n\
                ```\n[[hub]]\n```\n\n    [[hub]] indented\n";
    s.write("projects/from.md", &(project("From", &[("parent", "[[hub]]"), ("source", "[[nowhere]]")]) + body));
    s.write("projects/child.md", &project("Child", &[("parent", "hub")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/from.md", "Gone");
    let hub = "/projects/hub.md";
    assert_eq!(
        links(&mut client),
        json!([
            ["The hub", hub],
            ["the `hub`", hub],
            ["The hub", hub],
            ["log", "/log.md"],
            ["raw/Böse Notiz 100%", "/raw/Böse Notiz 100%.md"],
            ["Other", "/areas/dup.md"],
            ["after code", hub],
            ["The hub", hub],
        ])
    );
    let source = json!(["Source", "nowhere (no such page)"]);
    assert!(fields(&mut client).as_array().expect("a list").contains(&source));
    let text = client.text();
    let unresolved = "Gone nowhere (no such page), twice (more than one page) and Other.";
    assert!(text.contains(unresolved), "expected {unresolved:?} in:\n{text}");
    assert_eq!(said(&mut client, "td"), json!(["The hub", "x"]));
    assert_eq!(said(&mut client, "pre"), json!(["[[hub]]", "[[hub]] indented"]));
    assert_eq!(said(&mut client, BODY_CODE), json!(["é [[hub]]"]));

    client.follow("raw/Böse Notiz 100%");
    client.shows("Its text");
    assert_eq!(path_of(&mut client), "/raw/Böse Notiz 100%.md");
    assert_eq!(said(&mut client, "em"), json!(["text"]));
    assert_eq!((heading(&mut client), client.eval("document.title")), (json!(["A note"]), json!("A note")));
    assert_eq!(fields(&mut client), json!([]));
    assert_eq!(around(&mut client), vec![Vec::<Vec<String>>::new(); 3]);
    client.reload();
    client.shows("Its text");
    client.follow("The hub");
    client.shows("The hub");
    assert_eq!(path_of(&mut client), hub);
    client.back();
    client.shows("Its text");
    at(&mut client, &web, "projects/from.md", "Gone");
    client.follow("log");
    client.shows("moved");
    assert_eq!(path_of(&mut client), "/log.md");
    assert_eq!((heading(&mut client), client.eval("document.title")), (json!(["log"]), json!("log")));
    assert_eq!(around(&mut client), vec![Vec::<Vec<String>>::new(); 3]);
    at(&mut client, &web, "projects/child.md", "Child");
    assert_eq!(above(&mut client), json!([["The hub", hub]]));
}

#[test]
fn ac121a_what_a_body_holds_is_shown_as_text_and_never_run() {
    let s = store();
    s.write("projects/hub.md", &project("The hub", &[]));
    let body = "\nBefore <b onclick=\"ran = 1\">bold</b> <script>ran = 2</script>\n\n\
                <div onmouseover=\"ran = 3\">\nblock <img src=x onerror=\"ran = 4\"> [[hub]]\n</div>\n\n\
                <!-- a remark -->\n\n\
                [press](javascript:ran=5) [task](dstask:6) [near](other.md) [top](#top) [far](https://example.com/a?b=c)\n\n\
                ![a map](https://example.com/map.png)\n";
    s.write("projects/odd.md", &(project("<i>Odd</i>", &[("next", "<script>ran = 6</script>")]) + body));
    s.write("projects/deep.md", &format!("{}\n{}bottom\n", project("Deep", &[]), "> ".repeat(20_000)));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/odd.md", "Before");
    let text = client.text();
    for shown in [
        "<b onclick=\"ran = 1\">bold</b>",
        "<script>ran = 2</script>",
        "<div onmouseover=\"ran = 3\">",
        "block <img src=x onerror=\"ran = 4\">",
        "</div>",
        "<!-- a remark -->",
        "<script>ran = 6</script>",
        "press (javascript:ran=5) task (dstask:6) near (other.md) top (#top) far",
        "a map",
    ] {
        assert!(text.contains(shown), "expected {shown:?} in:\n{text}");
    }
    assert_eq!(heading(&mut client), json!(["<i>Odd</i>"]));
    assert_eq!(
        links(&mut client),
        json!([
            ["The hub", "/projects/hub.md"],
            ["far", "https://example.com/a?b=c"],
            ["a map", "https://example.com/map.png"]
        ])
    );
    assert_eq!(client.eval("[typeof ran, document.querySelectorAll('img, #root script, b, div[onmouseover]').length]"), json!(["undefined", 0]));
    assert_eq!(client.complaints(), Vec::<String>::new());
    at(&mut client, &web, "projects/deep.md", "bottom");
}

#[test]
fn ac121b_beside_a_page_of_a_meeting_are_the_pages_that_link_to_it_those_above_it_and_its_log() {
    let s = store();
    let above = |parent| [("parent", parent)];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &[]));
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &above("[[sea]]")));
    s.write("resources/walks.md", &series_page("Walks", &[], "parent: \"[[sail]]\"\n"));
    let boat = fm("The boat", "resource", "active", &["event"], "parent: \"[[walks]]\"\n");
    s.write("resources/p.md", &(boat + "\nItself: [[p]]\n"));
    s.write(
        "projects/z.md",
        &(project("Harbour", &above("[[p]]"))
            + "\nFirst [[p]], and again [[p|it]].\n\n```\n[[p]] in code\n```\n\n- [ ] then [[resources/p#part]]\n"),
    );
    let twice = "---\ntitle: Twice\nkind: project\nstatus: active\nlinks:\n  - \"[[q]]\"\n  - \"[[p]]\"\nparent: p\n---\n\
                 `é` one line, [[p]]\nanother\none line, [[p]]\n`é` one line, [[p]]\n";
    s.write("areas/twice.md", twice);
    s.write("projects/q.md", &(project("Elsewhere", &[]) + "\n[[z]] and `[[p]]`\n"));
    s.write("index.md", "[[p]]\n");
    s.write("raw/n.md", "[[p]]\n");
    s.write(
        "log.md",
        "# Log\n\n- 2026-12-05 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n",
    );
    s.write(
        "log-archive/2025.md",
        "- 2025-03-01 — began [[p]]\n- 2025-02-01 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n",
    );
    s.write("log-archive/2024.md", "- 2025-04-01 — [[p]] again\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "resources/p.md", "Itself");

    let linked = client.items(LINKED);
    let doc = s.pinax(&["links", "--to", "p", "--json"]).ok().json();
    let titles: Vec<&str> = doc["from"].as_array().expect("a list").iter().map(|from| from["title"].as_str().expect("a title")).collect();
    assert_eq!(linked.iter().map(|from| from[0].as_str()).collect::<Vec<_>>(), titles);
    assert_eq!(
        linked,
        [
            vec!["Twice", "links", "parent", "`é` one line, [[p]]", "one line, [[p]]", "`é` one line, [[p]]"],
            vec!["Harbour", "parent", "First [[p]], and again [[p|it]].", "- [ ] then [[resources/p#part]]"],
        ]
    );

    assert_eq!(client.items(ABOVE), [["Walks"], ["Sail far"], ["The sea"]]);

    let log = s.pinax(&["log", "--for", "p"]).ok().stdout;
    let unlinked = |line: &str| line.trim_start_matches("- ").replace("[[", "").replace("]]", "");
    let shown: Vec<String> = client.items(LOG).iter().map(|leaves| leaves.join(" ")).collect();
    assert_eq!(shown, log.lines().map(unlinked).collect::<Vec<_>>());
    assert_eq!(shown, [
        "2026-12-08 — moved p past q",
        "2026-12-05 — resources/p",
        "2025-04-01 — p again",
        "2025-03-01 — began p"
    ]);

    client.follow("Harbour");
    client.shows("and again");
    assert_eq!(path_of(&mut client), "/projects/z.md");
    client.back();
    client.shows("Itself");
    client.follow("The sea");
    client.shows("Open work");
    assert_eq!(path_of(&mut client), "/areas/sea.md");
}

#[test]
fn ac121c_a_sensitive_page_is_read_like_any_other_and_the_browser_keeps_its_neutral_id_alone() {
    let s = store();
    s.series("n-abc123", "Pat and me", &["pat-doe"]);
    let day = "2026-12-09";
    let met = meeting_with("n-abc123", day, "planned", &[], &["Pat gets a raise"]);
    s.write(&format!("resources/n-abc123/{day}-n-abc123.md"), &met);
    let about = |title: &str, tag: &str| fm(title, "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
    s.write("resources/n-abc124.md", &about("Pat judged", "perf-review"));
    s.write("resources/n-abc125.md", &about("What Pat did", "evidence"));
    s.write("resources/kept.md", &about("More on Pat", "evidence"));
    let body = "\nTalk in [[n-abc123#Raise for Pat|the talks]], [[n-abc124]], [[n-abc125]] and [[kept]].\n";
    s.write("projects/hr.md", &(project("Raises", &[]) + body));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Pat and me");
    client.follow("Pat and me");
    client.shows("Pat gets a raise");
    assert_eq!(heading(&mut client), json!(["1:1 with Pat"]));
    client.follow("All meetings");
    client.shows("Every week");
    assert_eq!(heading(&mut client), json!(["Pat and me"]));
    client.reload();
    client.shows("Every week");
    client.follow("Raises");
    client.shows("Talk in");
    client.follow("the talks");
    client.shows("Every week");
    for (link, title) in [("n-abc124", "Review of pat-doe"), ("n-abc125", "What Pat did"), ("kept", "More on Pat")] {
        at(&mut client, &web, "projects/hr.md", "Talk in");
        client.follow(link);
        client.shows(title);
        assert_eq!(heading(&mut client), json!([title]));
    }
    let kept: Vec<Vec<String>> = client.history().into_iter().filter(|entry| entry[0].starts_with("http")).collect();
    let entry = |path: &str, title: &str| vec![format!("{}/{path}", web.origin()), title.to_owned()];
    let hr = entry("projects/hr.md", "Raises");
    let series = entry("resources/n-abc123.md", "n-abc123");
    assert_eq!(
        kept,
        [
            entry("", "Pinax"),
            entry(&format!("resources/n-abc123/{day}-n-abc123.md"), "n-abc123"),
            series.clone(),
            hr.clone(),
            series,
            hr.clone(),
            entry("resources/n-abc124.md", "n-abc124"),
            hr.clone(),
            entry("resources/n-abc125.md", "n-abc125"),
            hr,
            entry("resources/kept.md", "Pinax"),
        ]
    );
    s.write("resources/n-abc123.md", "---\ntitle: half an edit\n");
    let meeting = format!("resources/n-abc123/{day}-n-abc123.md");
    at(&mut client, &web, &meeting, "Pat gets a raise");
    assert_eq!(client.eval("document.title"), "n-abc123", "a meeting whose series cannot be read");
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
    let mut client = opened(&s, &web);
    let host = [("host".to_owned(), format!("127.0.0.1:{}", web.port()))];
    let mut without_token = |path: &str, shows: &str| {
        at(&mut client, &web, path, shows);
        client.until("document.querySelector('header button') !== null");
        let heard = client.traffic();
        let answers = heard.iter().map(|asked| {
            let said = client.request(&asked.method, &asked.url, &host).expect("an answer");
            assert!(said.status == 403 || !asked.body.contains(HELD), "{said:?}");
            assert!(!said.body.contains(HELD), "{said:?}");
            (said.status, said.body)
        });
        let mut answers: Vec<(u64, String)> = answers.collect();
        answers.sort();
        answers
    };
    let told = without_token("projects/open.md", HELD);
    assert!(told.iter().any(|(status, _)| *status == 403), "{told:?}");
    assert!(told == without_token("projects/none.md", "here is no page here"), "a page that is not there is told apart");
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
        client.goto(&format!("{}/{path}", web.origin()));
        client.shows(if path.ends_with(".md") { "There is no page here" } else { "nothing here" });
        let heard = client.traffic();
        assert!(heard.iter().any(|answer| answer.status == 404), "{path}: {heard:?}");
        assert!(!heard.iter().any(|answer| answer.body.contains(SECRET)), "{path}: {heard:?}");
    }
}

#[track_caller]
fn left_by_keyboard(client: &mut Client, link: &str) -> Value {
    let to = format!(
        "[...document.querySelectorAll('a')].find((at) => at.checkVisibility() && at.textContent === '{link}')?.focus() \
         ?? (scrollBy(0, 40), [scrollY, document.activeElement.textContent])"
    );
    let left = client.eval(&to);
    assert!(left[0].as_f64().is_some_and(|y| y > 40.0) && left[1] == link, "{left}");
    client.press("Enter");
    left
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
    let mut client = s.client();
    client.open_as(web.address(), "light", (1024, 300));
    client.shows("Wednesday 9 December");
    let place = "[scrollY, document.activeElement.textContent]";

    let left = left_by_keyboard(&mut client, "Late 7");
    client.shows(WORKED);
    assert_eq!((path_of(&mut client), client.eval("scrollY")), ("/projects/o7.md".to_owned(), json!(0)));
    client.back();
    client.shows("Wednesday 9 December");
    assert_eq!((path_of(&mut client), client.eval(place)), ("/".to_owned(), left));

    client.shows("Show 4 more");
    client.click("Show 4 more");
    let left = left_by_keyboard(&mut client, "Going 7");
    client.shows(WORKED);
    assert_eq!((path_of(&mut client), client.eval("scrollY")), ("/projects/u7.md".to_owned(), json!(0)));
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    assert_eq!(path_of(&mut client), "/");
    client.back();
    client.shows(WORKED);
    client.back();
    client.shows("Wednesday 9 December");
    assert_eq!((path_of(&mut client), client.eval(place)), ("/".to_owned(), left));
    client.follow("Going 7");
    client.shows(WORKED);
    assert_eq!(path_of(&mut client), "/projects/u7.md");
}

#[test]
fn ac121e_a_milestone_and_a_meeting_open_the_page_they_are_on_and_a_task_none() {
    let s = store();
    let route = project("Route planner", &[]) + "\n## Milestones\n\n- [ ] 2026-12-09 — Port sign-off\n";
    s.write("projects/route.md", &route);
    s.series("n-abc123", "Pat and me", &["pat-doe"]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    let mut notes = task("11111111-1111-4111-8111-111111111111", 1, &["they-wait", "pat-doe"], "");
    notes["summary"] = json!("Send the notes");
    s.tasks(&json!([notes]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Send the notes");
    let picks = "[...document.querySelectorAll('[aria-label=Soon] li a')].map((at) => [at.textContent, at.pathname]).sort()";
    assert_eq!(
        client.eval(picks),
        json!([
            ["Pat and me", "/resources/n-abc123/2026-12-09-n-abc123.md"],
            ["Port sign-off", "/projects/route.md"]
        ])
    );
    client.follow("Port sign-off");
    client.shows("0 of 1 reached");
    assert_eq!(heading(&mut client), json!(["Route planner"]));
}

#[test]
fn ac121d_a_page_of_a_locked_store_is_the_locked_page_and_the_unlock_shows_it() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    std::fs::write(origin.join("projects/open.md"), project(SECRET, &[])).expect("a page written");
    s.commit_all_at(&origin, "projects: 1 file");
    let (from, to) = (origin.to_str().expect("UTF-8").to_owned(), s.store());
    s.git_in(s.root(), &["clone", "-q", &from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Your store is locked");
    at(&mut client, &web, "projects/open.md", "Your store is locked");
    assert!(client.text().contains("pinax encrypt --unlock"), "{}", client.text());
    assert!(!client.traffic().iter().any(|heard| heard.body.contains(SECRET) || heard.body.contains("GITCRYPT")));
    let key = s.origin_key();
    s.pinax(&["encrypt", "--unlock", "--key-file", key.to_str().expect("UTF-8")]).ok();
    client.reload();
    client.shows(SECRET);
}

fn plain_facts(client: &mut Client, title: &str) -> Vec<String> {
    let mut said = under(client, title);
    let sheet = said.iter().position(|text| text.contains("ext step") || text == "In the text.");
    said.truncate(sheet.unwrap_or(said.len()));
    said
}

#[test]
fn ac138a_above_the_title_are_the_pages_above_it_and_under_it_what_to_know_of_it() {
    let s = clean_store(NOW);
    let done = [("due", "2026-12-04"), ("finished", "2026-12-03"), ("parent", "[[sail]]")];
    let of = |title: &str, kind: &str, status: &str, fields: &[(&str, &str)]| {
        page(title, kind, status, "2026-11-01", fields) + "\nIn the text.\n"
    };
    s.write("areas/sea.md", &of("The sea", "area", "active", &[]));
    s.write("goals/sail.md", &of("Sail far", "goal", "blocked", &[("parent", "[[sea]]"), ("due", "2027-01-29")]));
    s.write("projects/fleet.md", &of("The fleet", "initiative", "planned", &[("parent", "[[sail]]"), ("due", "2026-12-04"), ("attention", "focus")]));
    s.write("goals/ebb.md", &of("The ebb", "goal", "active", &[("due", "2026-12-08"), ("attention", "focus")]));
    s.write("projects/done.md", &of("The keel", "project", "done", &done));
    s.write("archive/aside.md", &of("The sloop", "project", "archived", &done));
    s.write("projects/idea.md", &of("The jib", "project", "idea", &[("due", "2026-12-09")]));
    s.write("resources/tides.md", &of("The tides", "resource", "active", &[]));
    s.write("mocs/ports.md", &of("The ports", "moc", "active", &[]));
    s.write("resources/yard.md", &of("The yard", "resource", "active", &[("tags", "[org]")]));
    s.write("resources/fair.md", &of("The fair", "resource", "active", &[("tags", "[event]")]));
    s.write("raw/notes.md", "In the text.\n");
    s.commit_on("2026-12-01", "the rest");
    let steps = s.read("projects/fleet.md").replace("\nstatus:", "\nnext: Buy paint\nstatus:");
    s.write("projects/fleet.md", &steps);
    s.commit_on("2026-12-05", "a next step alone");
    s.write("resources/tides.md", &(s.read("resources/tides.md") + "\nFrom the port.\n"));
    s.commit_on("2026-12-06", "the tides told");
    let boat = [("parent", "[[fleet]]"), ("due", "2026-12-20"), ("attention", "focus")];
    s.write("projects/boat.md", &of("The boat", "project", "active", &boat));
    let late = of("The mast", "project", "active", &[("due", "2026-12-04"), ("parent", "[[boat]]")]);
    s.write("projects/late.md", &late);
    s.commit_on("2026-12-08", "the boat");
    s.write("log.md", "# Log\n\n- 2026-12-08 — launched [[idea]]\n");
    s.commit_on("2026-12-08", "a line of the log");
    s.write("projects/late.md", &(late + "\nNot committed yet.\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let sea = ["The sea", "/areas/sea.md"];
    let sail = ["Sail far", "/goals/sail.md"];
    let fleet = ["The fleet", "/projects/fleet.md"];
    let boat = ["The boat", "/projects/boat.md"];
    let old = "Worked on 8 days ago";
    for (path, title, icon, over, facts) in [
        (
            "projects/boat.md",
            "The boat",
            "Project",
            &[sea, sail, fleet][..],
            &["Active", "Due 20 December", "In focus", "Worked on yesterday"][..],
        ),
        (
            "projects/late.md",
            "The mast",
            "Project",
            &[sea, sail, fleet, boat],
            &["Active", "5 days late", "Put in focus", "Worked on today"],
        ),
        ("projects/fleet.md", "The fleet", "Initiative", &[sea, sail], &["Not started", "5 days late", "In focus", old]),
        ("goals/ebb.md", "The ebb", "Goal", &[], &["Active", "1 day late", "In focus", old]),
        ("goals/sail.md", "Sail far", "Goal", &[sea], &["Blocked", "Due 29 January 2027", old]),
        ("projects/done.md", "The keel", "Project", &[sea, sail], &["Done", old]),
        ("archive/aside.md", "The sloop", "Project", &[sea, sail], &["Set aside", old]),
        ("projects/idea.md", "The jib", "Project", &[], &["Not started", "Due 9 December", "Put in focus", "Worked on yesterday"]),
        ("areas/sea.md", "The sea", "Area", &[], &["Changed today"]),
        ("resources/tides.md", "The tides", "Reference", &[], &["Reference", "Changed 3 days ago"]),
        ("mocs/ports.md", "The ports", "Map", &[], &["Changed 8 days ago"]),
        ("resources/yard.md", "The yard", "Organisation", &[], &["Changed 8 days ago"]),
        ("resources/fair.md", "The fair", "Event", &[], &["Changed 8 days ago"]),
        ("raw/notes.md", "notes", "File", &[], &[]),
    ] {
        at(&mut client, &web, path, facts.last().unwrap_or(&"In the text."));
        assert_eq!(heading(&mut client), json!([title]));
        assert_eq!(above(&mut client), json!(over), "{path}");
        assert_eq!(plain_facts(&mut client, title), facts, "{path}");
        let named = format!("document.querySelectorAll('main [role=img][aria-label=\"{icon}\"]').length");
        assert_eq!(client.eval(&named), 1, "the icon of {path}");
    }
    at(&mut client, &web, "projects/boat.md", "Worked on yesterday");
    client.follow("Sail far");
    client.shows("Due 29 January 2027");
    assert_eq!(path_of(&mut client), "/goals/sail.md");
}

fn chapters(names: &[&str]) -> String {
    let words: String = (1..=30).map(|n| format!("Line {n} of it.\n\n")).collect();
    names.iter().map(|name| format!("\n## {name}\n\n{words}")).collect()
}

const TOP_OF: &str = "(name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
    .getBoundingClientRect().top";

#[test]
fn ac138b_a_bar_goes_to_each_section_and_marks_the_one_being_read() {
    let s = store();
    let route = project("Route planner", &[]);
    s.write("projects/route.md", &(route + &chapters(&["Why it is", "How it goes", "What is left"])));
    s.write("projects/one.md", &(project("One section", &[]) + "\nOpening words.\n\n## Why it is\n\nBecause.\n"));
    s.write("projects/two.md", &(project("Two sections", &[]) + "\n## Why it is\n\nBecause.\n"));
    s.write("log.md", "# Log\n\n- 2026-12-08 — began [[two]]\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", WORKED);
    client.eval("globalThis.neverReloaded = true");
    let names = ["Why it is", "How it goes", "What is left"];
    assert_eq!((headings(&mut client)[..3].to_vec(), bar(&mut client)), (names.map(str::to_owned).to_vec(), names.map(str::to_owned).to_vec()));
    being_read(&mut client, "Why it is");
    for name in ["What is left", "How it goes"] {
        client.follow(name);
        being_read(&mut client, name);
        client.until(&format!("(({TOP_OF})({name:?}) >= 48) && (({TOP_OF})({name:?}) < innerHeight / 2)"));
        assert_eq!(path_of(&mut client), "/projects/route.md");
    }
    client.eval(&format!("scrollBy(0, ({TOP_OF})('What is left') - 100)"));
    being_read(&mut client, "What is left");
    client.eval("scrollTo(0, 0)");
    being_read(&mut client, "Why it is");
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true, "a section is gone to on the page itself");
    at(&mut client, &web, "projects/two.md", WORKED);
    assert_eq!(bar(&mut client), ["Why it is", HISTORY]);
    client.follow(HISTORY);
    being_read(&mut client, HISTORY);
    at(&mut client, &web, "projects/one.md", WORKED);
    let named = "[...document.querySelectorAll('main nav')].some((at) => at.textContent.includes('Why it is'))";
    assert_eq!(client.eval(named), false, "one section needs no bar");
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac138c_a_sheet_holds_the_next_step_the_summary_and_the_sections_that_hold_something() {
    let s = store();
    let fields = [("next", "Call [[harbour]]"), ("summary", "The way there, by night")];
    let body = "\nOpening words.\n\n## How\n\nSlowly.\n\n## Nothing yet\n\n## Why\n\n### Because\n\n## Nothing at the end\n";
    s.write("projects/route.md", &(project("Route planner", &fields) + body));
    s.write("projects/harbour.md", &project("The harbour", &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", WORKED);
    in_order(
        &mut client,
        &[WORKED, "Next step", "Call", "The harbour", "The way there, by night", "Opening words.", "How", "Slowly.", "Why", "Because"],
    );
    assert_eq!(headings(&mut client)[..2], ["How", "Why"]);
    assert_eq!(bar(&mut client), ["How", "Why"]);
    assert!(!client.text().contains("Nothing"), "{}", client.text());

    for (text, times) in [
        ("The way there, by night. It is long.", 1),
        ("The way there,\nby night", 1),
        ("The way there, by nightfall.", 2),
        ("Not The way there, by night", 2),
        ("## The way there, by night\n\nSo.", 2),
    ] {
        s.write("projects/said.md", &(project("Said once", &fields) + "\n" + text + "\n"));
        at(&mut client, &web, "projects/said.md", WORKED);
        let shown = client.text();
        assert_eq!(shown.matches("The way there, by night").count(), times, "{text:?}: {shown}");
    }

    for (kind, status, next, band) in [
        ("project", "active", "", true),
        ("initiative", "planned", "", true),
        ("goal", "blocked", "", true),
        ("project", "done", "", false),
        ("goal", "archived", "", false),
        ("area", "active", "", false),
        ("resource", "active", "", false),
        ("area", "active", "Ask Sam", true),
    ] {
        let next_step = [("next", next)];
        let fields = if next.is_empty() { &[][..] } else { &next_step };
        s.write("projects/k.md", &(page("Of a kind", kind, status, "2026-12-01", fields) + "\nIn the text.\n"));
        at(&mut client, &web, "projects/k.md", "8 days ago");
        let text = client.text();
        assert_eq!(text.contains("No next step is set"), band && next.is_empty(), "{kind} {status}: {text}");
        assert_eq!(text.contains("Next step"), !next.is_empty(), "{kind} {status}: {text}");
        assert!(text.contains(next), "{text}");
    }
}

const STEPS: &str = "(() => {
    const named = (list) => document.getElementById(list.getAttribute('aria-labelledby'))?.textContent;
    const list = [...document.querySelectorAll('main ol')].find((at) => named(at) === 'Milestones');
    return [...list.children].map((at) => [at.ariaCurrent === 'step', at.querySelector('[aria-label=Reached]') !== null]);
})()";

#[test]
fn ac138d_milestones_are_a_line_of_steps_with_the_next_one_marked() {
    let s = store();
    let body = "
## Milestones

Set with the crew.

- [x] 2026-11-20 — Two ships in *one* berth
- [ ] 2027-01-12 — Tides in [[hub]]
- [ ] 2026-12-20 — The bell
- by the way, bring rope
- [ ] Without a date
- [ ] 2026-13-01 — No such day

And that is all.

## Later

- [ ] 2026-12-10 — not a milestone
";
    s.write("projects/route.md", &(project("Route planner", &[]) + body));
    s.write("projects/hub.md", &project("the plan", &[]));
    let many: String = (10..=24).map(|day| format!("- [ ] 2026-12-{day} — Step {day}\n")).collect();
    s.write("projects/many.md", &(project("Many steps", &[]) + "\n## Milestones\n\n" + &many));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", "1 of 5 reached");
    let steps: Vec<String> = client.items("Milestones").iter().map(|leaves| leaves.join(" ")).collect();
    assert_eq!(
        steps,
        [
            "Two ships in one berth 20 November",
            "Tides in the plan 12 January 2027",
            "The bell 20 December",
            "by the way, bring rope",
            "Without a date",
            "2026-13-01 — No such day",
        ]
    );
    let is = |next: bool, reached: bool| json!([next, reached]);
    let marked = [is(false, true), is(false, false), is(true, false), is(false, false), is(false, false), is(false, false)];
    assert_eq!(client.eval(STEPS), json!(marked));
    in_order(&mut client, &["Milestones", "1 of 5 reached", "Set with the crew.", "Two ships in", "And that is all.", "Later"]);
    assert_eq!(under(&mut client, "Later"), ["2026-12-10 — not a milestone"]);
    let right = "(() => {
        const at = (says) => [...document.querySelectorAll('main li *')].findLast((at) => at.textContent.trim() === says)
            .getBoundingClientRect();
        return at('20 December').left > at('The bell').right && at('20 December').right === at('12 January 2027').right;
    })()";
    assert_eq!(client.eval(right), true, "the dates stand at the right");

    at(&mut client, &web, "projects/many.md", "0 of 15 reached");
    assert_eq!(client.items("Milestones").len(), 12);
    client.click("Show 3 more");
    client.shows("Step 24");
    assert_eq!(client.items("Milestones").len(), 15);
}

const DECIDED: &str = "
## Decisions

Written as we go.

### Read a [[hub|table]] by hand — 2026-12-02

The rewrite should not wait.

- And a list

### ~~Patch the old solver~~ — 2026-11-11

The patch was small.

### Rewrite, do not patch — 2026-12-08

### Ask the port

It has no date.

### ~~Buy one — 2026-11-20~~

### Hire one — 2025-11-01
";

#[test]
fn ac138d_decisions_stand_newest_first_and_what_was_struck_after_them() {
    let s = store();
    s.write("projects/hub.md", &project("The hub", &[]));
    s.write("projects/route.md", &(project("Route planner", &[]) + DECIDED + "\n### Still ahead — 2026-12-31\n\n## Next one\n\nText.\n"));
    let few = DECIDED.replace("\n### Hire one — 2025-11-01\n", "");
    s.write("projects/few.md", &(project("Few", &[]) + &few));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/few.md", WORKED);
    let read = |ahead: &[&str], after: &[&str]| -> Vec<String> {
        let table = ["Read a", "table", "by hand", "2 December", "The rewrite should not wait.", "And a list"];
        let opening = ["Written as we go."];
        let whole = [&opening[..], ahead, &["Rewrite, do not patch", "8 December"], &table, after].concat();
        whole.into_iter().map(str::to_owned).collect()
    };
    let odd = ["Ask the port", "It has no date."];
    let buy = ["Buy one", "20 November"];
    let patch = ["Patch the old solver", "11 November", "The patch was small."];
    assert_eq!(under(&mut client, "Decisions"), read(&[], &[&buy[..], &odd, &patch].concat()), "as many before it as were");
    let struck = "[...document.querySelectorAll('main del')].map((at) => at.textContent)";
    assert_eq!(client.eval(struck), json!(["Buy one", "Patch the old solver"]));

    at(&mut client, &web, "projects/route.md", WORKED);
    let ahead = ["Still ahead", "31 December"];
    let hire = ["Hire one", "1 November 2025"];
    let five = read(&ahead, &[&odd[..], &hire, &buy].concat());
    assert_eq!(under(&mut client, "Decisions"), [&five[..], &["Show 1 more".to_owned()]].concat());
    client.click("Show 1 more");
    client.shows("Patch the old solver");
    assert_eq!(under(&mut client, "Decisions"), read(&ahead, &[&odd[..], &hire, &buy, &patch].concat()));
    assert_eq!(under(&mut client, "Next one"), ["Text."]);
}

#[test]
fn ac138d_a_heading_with_an_impossible_date_or_struck_in_part_is_no_struck_decision() {
    let s = store();
    let body = "\n## Decisions\n\n### Go by land — 2026-11-01\n\n### Go by air — 2026-13-01\n\nIt has no such month.\n\n\
                ### ~~Row~~ Sail — 2026-12-02\n\n### ~~Swim~~ — 2026-12-05\n";
    s.write("projects/route.md", &(project("Route planner", &[]) + body));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", "Go by land");
    let said = under(&mut client, "Decisions").join(" ");
    let order = "Row Sail 2 December Go by air — 2026-13-01 It has no such month. Go by land 1 November Swim 5 December";
    assert_eq!(said, order);
}

#[test]
fn ac138d_a_long_list_shows_twelve_items_and_the_date_verified_stands_beside_the_state() {
    let s = store();
    let bullets = |from: usize, to: usize| (from..=to).map(|n| format!("- Item {n}\n")).collect::<String>();
    let numbered: String = (3..=16).map(|n| format!("{n}. Turn {n}\n")).collect();
    let body = format!("\n## Current state\n\n{}\n\nThen\n\n{numbered}\n\n## Whole\n\n{}", bullets(1, 13), bullets(21, 32));
    s.write("projects/route.md", &(project("Route planner", &[("verified", "2026-12-02")]) + &body));
    s.write("projects/none.md", &(project("Not told", &[("verified", "2026-12-02")]) + "\n## Current state\n\n## Why\n\nSo.\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", WORKED);
    let state = under(&mut client, "Current state");
    assert_eq!(state[0], "Checked 2 December");
    let items = |of: &[String], named: &str| of.iter().filter(|text| text.starts_with(named)).count();
    assert_eq!((items(&state, "Item"), items(&state, "Turn")), (12, 12));
    let whole = under(&mut client, "Whole");
    assert_eq!((items(&whole, "Item"), items(&whole, "Show")), (12, 0));
    assert!(!fields(&mut client).to_string().contains("Verified"), "it is said once");
    client.click("Show 1 more");
    client.shows("Item 13");
    client.click("Show 2 more");
    client.shows("Turn 16");
    let state = under(&mut client, "Current state");
    assert_eq!((items(&state, "Item"), items(&state, "Turn"), items(&state, "Show")), (13, 14, 0));
    assert_eq!(client.eval("[...document.querySelectorAll('main ol')].map((at) => at.start)"), json!([3]));

    at(&mut client, &web, "projects/none.md", WORKED);
    assert!(!client.text().contains("Current state") && !client.text().contains("Checked"), "{}", client.text());
    assert!(fields(&mut client).as_array().expect("a list").contains(&json!(["Verified", "2 December"])));
}

#[test]
fn ac138e_history_has_the_log_lines_newest_first_five_then_the_rest() {
    let s = store();
    s.write("projects/p.md", &(project("The boat", &[]) + "\nIts text.\n"));
    s.write("projects/q.md", &project("Elsewhere", &[]));
    s.write(
        "log.md",
        "# Log\n\n- 2026-12-05 — [[projects/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n\
         - 2026-12-06 — [[p]] sailed by [[q|there]]\n- 2026-12-04 — caulked [[p]]\n",
    );
    s.write("log-archive/2025.md", "- 2025-03-01 — began [[p]]\n- 2025-02-01 — drew [[p]]\n- 2025-01-05 — thought of [[p]]\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/p.md", "Its text.");
    let mut history: Vec<String> = [
        "8 December moved The boat past Elsewhere",
        "6 December The boat sailed by there",
        "5 December The boat",
        "4 December caulked The boat",
        "1 March 2025 began The boat",
    ]
    .map(str::to_owned)
    .to_vec();
    let shown = |client: &mut Client| client.items(HISTORY).iter().map(|leaves| leaves.join(" ")).collect::<Vec<_>>();
    assert_eq!(shown(&mut client), history);
    client.click("Show 2 more");
    client.shows("thought of");
    history.extend(["1 February 2025 drew The boat", "5 January 2025 thought of The boat"].map(str::to_owned));
    assert_eq!(shown(&mut client), history);
    client.follow("Elsewhere");
    client.shows(WORKED);
    assert_eq!(path_of(&mut client), "/projects/q.md");
    assert_eq!(shown(&mut client), ["8 December moved The boat past Elsewhere"]);
}

const WORK: &str = "The work under it";

const OPEN: &str = "Open work";

#[test]
fn ac138f_a_goal_has_the_open_work_under_it_that_no_other_open_goal_or_initiative_holds() {
    let s = store();
    let under_sail = |fields: &[(&'static str, &'static str)]| [&[("parent", "[[sail]]")], fields].concat();
    s.write("goals/sail.md", &(page("Sail far", "goal", "active", "2026-12-01", &[("summary", "Out")]) + "\n## Why\n\nSo.\n\n## Milestones\n\n- [ ] 2026-12-20 — off\n\n## Then\n\nMore.\n"));
    s.write("goals/bare.md", &(page("No steps", "goal", "active", "2026-12-01", &[]) + "\nIts text.\n\n## Why\n\nSo.\n"));
    s.write("projects/bared.md", &project("Below", &[("parent", "[[bare]]"), ("next", "Go")]));
    let own = under_sail(&[("next", "Paint her"), ("due", "2026-12-20")]);
    s.write("projects/fleet.md", &page("The fleet", "initiative", "active", "2026-12-01", &own));
    s.write("projects/boat.md", &project("A boat of the fleet", &[("parent", "[[fleet]]")]));
    s.write("projects/oars.md", &project("The oars of that boat", &[("parent", "[[boat]]")]));
    s.write("projects/part.md", &page("A part done", "initiative", "done", "2026-12-01", &[("parent", "[[fleet]]")]));
    s.write("projects/rope.md", &project("Rope", &[("parent", "[[part]]")]));
    s.write("projects/late.md", &project("The mast", &under_sail(&[("next", "Buy tar"), ("due", "2026-12-04")])));
    s.write("projects/twin.md", &project("a second mast", &[("parent", "[[late]]")]));
    let blocked = under_sail(&[("next", "Ask the port"), ("due", "2026-12-20")]);
    s.write("projects/feed.md", &page("Berths", "project", "blocked", "2026-12-01", &blocked));
    let goal = page("Sail near", "goal", "active", "2026-12-01", &under_sail(&[]));
    s.write("goals/near.md", &(goal + "\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-30 — two\n"));
    s.write("projects/old.md", &page("The old one", "initiative", "done", "2026-12-01", &under_sail(&[])));
    s.write("projects/through.md", &project("Zinc", &[("parent", "[[old]]"), ("next", "Weigh it")]));
    s.write("projects/else.md", &project("Not hers", &[]));
    s.write("areas/shore.md", &page("The shore", "area", "active", "2026-12-01", &under_sail(&[])));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "goals/sail.md", WORKED);
    let rows = [
        vec!["The mast", "Next: Buy tar", "5 days late"],
        vec!["Berths", "Blocked", "Next: Ask the port", "Due 20 December"],
        vec!["The fleet", "Next: Paint her", "Due 20 December"],
        vec!["a second mast", "Under The mast"],
        vec!["Sail near", "1 of 2 milestones reached. Next: two"],
        vec!["Zinc", "Next: Weigh it"],
    ];
    assert_eq!(client.items(WORK), rows);
    assert_eq!(headings(&mut client)[..4], ["Why", "Milestones", WORK, "Then"]);
    assert_eq!(bar(&mut client), ["Why", "Milestones", WORK, "Then"]);
    assert!(!client.text().contains("finished"), "{}", client.text());
    client.eval("[...document.querySelectorAll('main a')].find((at) => at.pathname === '/projects/late.md').click()");
    client.shows("Buy tar");
    assert_eq!(path_of(&mut client), "/projects/late.md");
    assert_eq!(client.items(WORK), Vec::<Vec<String>>::new(), "a project has no such list");
    at(&mut client, &web, "goals/bare.md", WORKED);
    assert_eq!(headings(&mut client)[..2], [WORK, "Why"]);
    in_order(&mut client, &["Its text.", WORK, "Below", "Why"]);
    for n in 1..=9 {
        s.write(&format!("projects/m{n}.md"), &project(&format!("More {n}"), &[("parent", "[[bare]]")]));
    }
    at(&mut client, &web, "goals/bare.md", WORKED);
    client.click("Show 2 more");
    client.shows("More 9");
    assert_eq!(client.items(WORK).len(), 10);
}

#[test]
fn ac138f_work_not_started_is_open_work_and_what_is_planned_or_blocked_holds_its_own() {
    let s = store();
    for (kind, top) in [("goal", "goals/sail"), ("area", "areas/sea")] {
        let slug = &top[top.len() - 3..];
        s.write(&format!("{top}.md"), &page("The top", kind, "active", "2026-12-01", &[]));
        let top = format!("[[{}]]", top.split_once('/').expect("a folder").1);
        for (name, title, kind, status, parent) in [
            ("whim", "A whim", "project", "idea", top.clone()),
            ("plan", "Begun soon", "project", "planned", top.clone()),
            ("fleet", "One day", "initiative", "planned", top.clone()),
            ("stuck", "Stuck", "initiative", "blocked", top.clone()),
            ("held", "Held by the planned", "project", "idea", format!("[[fleet-{slug}]]")),
            ("kept", "Held by the blocked", "project", "active", format!("[[stuck-{slug}]]")),
        ] {
            let held = page(title, kind, status, "2026-12-01", &[("parent", &*parent)]);
            s.write(&format!("projects/{name}-{slug}.md"), &held);
        }
    }
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (path, list) in [("goals/sail.md", WORK), ("areas/sea.md", OPEN)] {
        at(&mut client, &web, path, list);
        assert_eq!(client.items(list), [vec!["A whim"], vec!["Begun soon"], vec!["One day"], vec!["Stuck", "Blocked"]]);
    }
}

#[test]
fn ac138f_an_area_has_its_open_work_first_eight_then_the_rest_then_the_finished() {
    let s = store();
    s.write("areas/sea.md", &(page("The sea", "area", "active", "2026-12-01", &[("summary", "Water")]) + "\n## The line\n\nHeld.\n"));
    s.write("areas/still.md", &(page("Still", "area", "active", "2026-12-01", &[]) + "\n## The line\n\nHeld.\n"));
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &[("parent", "[[sea]]")]));
    s.write("projects/held.md", &project("Held by the goal", &[("parent", "[[sail]]")]));
    for n in 10..=19 {
        s.write(&format!("projects/p{n}.md"), &project(&format!("Errand {n}"), &[("parent", "[[sea]]"), ("next", "Go")]));
    }
    for (slug, status, parent) in [("a", "done", "[[sea]]"), ("b", "archived", "[[sea]]"), ("c", "done", "[[sail]]")] {
        let title = format!("Past {slug}");
        s.write(&format!("projects/{slug}.md"), &page(&title, "project", status, "2026-11-01", &[("parent", parent)]));
    }
    s.write("resources/chart.md", &page("A chart", "resource", "archived", "2026-11-01", &[("parent", "[[sea]]")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "areas/sea.md", "Changed 8 days ago");
    assert_eq!(headings(&mut client)[..2], [OPEN, "The line"]);
    assert_eq!(bar(&mut client), [OPEN, "The line"]);
    in_order(&mut client, &["Water", OPEN, "Errand 10", "Show 3 more", "Show 3 finished", "The line", "Held."]);
    let titles = |client: &mut Client| client.items(OPEN).iter().map(|row| row[0].clone()).collect::<Vec<_>>();
    let errands = |to: usize| (10..=to).map(|n| format!("Errand {n}")).collect::<Vec<_>>();
    assert_eq!(titles(&mut client), errands(17));
    client.click("Show 3 more");
    client.shows("Sail far");
    assert_eq!(titles(&mut client), [errands(19), vec!["Sail far".to_owned()]].concat());
    let shown = titles(&mut client);
    assert!(!shown.iter().any(|title| title.starts_with("Past") || title == "Held by the goal"), "{shown:?}");
    client.click("Show 3 finished");
    client.gone("Show 3 finished");
    let shown = titles(&mut client);
    assert_eq!(shown[shown.len() - 3..], ["Past a", "Past b", "Past c"]);
    client.follow("Sail far");
    client.shows(WORK);
    at(&mut client, &web, "areas/still.md", "Changed 8 days ago");
    assert!(!client.text().contains(OPEN) && !client.text().contains("finished"), "{}", client.text());
}

#[test]
fn ac138f_an_area_s_rows_say_what_the_lists_do_and_its_finished_work_shows_alone() {
    let s = clean_store(NOW);
    let of = |title: &str, status: &str, fields: &[(&str, &str)]| {
        page(title, "project", status, "2026-10-01", &[&[("parent", "[[sea]]")], fields].concat())
    };
    for (slug, title) in [("sea", "The sea"), ("shore", "The shore")] {
        s.write(&format!("areas/{slug}.md"), &page(title, "area", "active", "2026-10-01", &[]));
    }
    s.write("projects/b.md", &of("B quiet", "active", &[("next", "Ask again")]));
    for (slug, title, status, finished) in [
        ("past", "A past one", "done", Some("2026-10-02")),
        ("later", "B past one", "done", Some("2026-10-05")),
        ("aside", "C past one", "archived", Some("2026-10-04")),
        ("undated", "D past one", "done", None),
    ] {
        let finished = finished.map(|on| ("finished", on));
        let fields: Vec<_> = [("parent", "[[shore]]")].into_iter().chain(finished).collect();
        s.write(&format!("projects/{slug}.md"), &page(title, "project", status, "2026-10-01", &fields));
    }
    s.commit_on("2026-10-01", "long ago");
    s.write("projects/a.md", &of("A calm one", "active", &[("next", "Go")]));
    s.write("projects/c.md", &of("C soon", "blocked", &[("next", "Wait"), ("due", "2026-12-20")]));
    s.write("projects/z.md", &of("Z late", "active", &[("next", "Hurry"), ("due", "2026-12-04")]));
    s.commit_on("2026-12-08", "lately");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "areas/sea.md", OPEN);
    let rows = [
        vec!["Z late", "Next: Hurry", "5 days late"],
        vec!["C soon", "Blocked", "Next: Wait", "Due 20 December"],
        vec!["A calm one", "Next: Go"],
        vec!["B quiet", "Next: Ask again", "Quiet for 69 days"],
    ];
    assert_eq!(client.items(OPEN), rows);
    at(&mut client, &web, "areas/shore.md", OPEN);
    client.click("Show 4 finished");
    client.gone("Show 4 finished");
    let finished = [
        ["B past one", "Done 5 October"],
        ["C past one", "Set aside"],
        ["A past one", "Done 2 October"],
        ["D past one", "Done"],
    ];
    assert_eq!(client.items(OPEN), finished);
}

#[test]
fn ac138g_details_hold_what_the_title_does_not_say_of_each_kind_and_people_whom_a_field_alone_names() {
    let s = store();
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\"]\n");
    s.person("pat-doe");
    let due = [("due", "2026-12-20")];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &due));
    s.write("resources/tides.md", &page("The tides", "resource", "active", "2026-12-01", &due));
    s.write("resources/chart.md", &page("The chart", "resource", "archived", "2026-12-01", &due));
    s.write("projects/keel.md", &page("The keel", "project", "done", "2026-12-01", &due));
    s.write("projects/boat.md", &project("The boat", &[("crew", "[[pat-doe]]")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let mut said = |path: &str, shows: &str| {
        at(&mut client, &web, path, shows);
        client.shows("Details");
        client.eval("[...document.querySelectorAll('main button')].filter((at) => /^Show/.test(at.textContent)).forEach((at) => at.click())");
        let fields = fields(&mut client);
        let of = |name: &str| fields.as_array().expect("a list").iter().find(|field| field[0] == name).map(|at| at[1].clone());
        (of("Status"), of("Due"))
    };
    let told = |status: &str, due: Option<&str>| (Some(json!(status)), due.map(|due| json!(due)));
    assert_eq!(said("areas/sea.md", "The sea"), told("Active", Some("20 December")));
    assert_eq!(said("resources/tides.md", "The tides"), told("Active", Some("20 December")));
    assert_eq!(said("resources/chart.md", "The chart"), told("Set aside", None));
    assert_eq!(said("projects/keel.md", "The keel"), (None, None), "a finished page shows no due date");
    at(&mut client, &web, "projects/boat.md", PEOPLE);
    assert_eq!(client.items(PEOPLE).len(), 1);
}

#[test]
fn ac138g_beside_the_sheet_are_the_other_fields_the_people_and_the_pages_that_mention_it() {
    let s = store();
    let held = [
        ("tags", "[sea, boats]"),
        ("mood", "sunny"),
        ("crew", "[[pat-doe]] and me"),
        ("progress", ""),
        ("summary", "The way there"),
        ("quiet_days", "9"),
        ("due", "2026-12-20"),
        ("next", "Call the harbour"),
        ("attention", "tracking"),
        ("parent", "[[sail]]"),
    ];
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\", \"port\"]\n");
    let about = |line: &str| format!("summary: {line}\n");
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], &about("Harbour master")));
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], ""));
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &[]));
    let body = "\nWith [[sam-roe]], [[pat-doe|Pat]] and [[harbour]]; itself: [[p]].\n";
    s.write("projects/p.md", &(project("The boat", &held) + body));
    let wrapped = "\nFirst a word. It needs\n[[p]] by **spring**, e.g. before [[n-abc124]]. Then more.\n\nAnd [[p]] again.\n";
    s.write("projects/harbour.md", &(project("Harbour", &[]) + wrapped));
    s.write("projects/below.md", &(project("Below", &[("parent", "[[p]]")]) + "\nAnd [[p]] in words.\n"));
    s.write("projects/drawn.md", &project("Drawn from it", &[("source", "[[p]]")]));
    s.write("projects/listed.md", &(project("Listed", &[]) + "\n```\n[[p]] in code\n```\n\n- [ ] ask [[p|her]] for the *key*. Soon.\n"));
    for (id, tag) in [("n-abc124", "perf-review"), ("n-abc125", "evidence")] {
        let secret = fm("Pat in private", "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
        s.write(&format!("resources/{id}.md"), &(secret + "\nSaid of [[p]] and of [[harbour]].\n"));
    }
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/p.md", WORKED);
    let held = [
        ["Attention", "Tracking"],
        ["Owner", "me"],
        ["Created", "1 December"],
        ["Updated", "1 December"],
        ["Verified", "1 December"],
        ["Started", "1 December"],
        ["Quiet days", "9"],
        ["Tags", "sea, boats"],
        ["Crew", "Pat Doe and me"],
    ];
    assert_eq!(fields(&mut client), json!(held[..6]));
    client.click("Show 3 more");
    client.gone("Show 3 more");
    assert_eq!(fields(&mut client), json!(held));
    assert_eq!(client.items(PEOPLE), [vec!["Pat Doe", "Harbour master"], vec!["Sam Roe"]]);
    let mentions = [
        vec!["Below", "Sits under this page"],
        vec!["Drawn from it"],
        vec!["Harbour", "It needs The boat by spring, e.g. before n-abc124."],
        vec!["Listed", "ask her for the key."],
    ];
    assert_eq!(client.items(MENTIONED), mentions);
    assert!(!client.text().contains("private"), "{}", client.text());
    client.follow("Sam Roe");
    client.shows("With Sam Roe, Pat");
    assert_eq!(path_of(&mut client), "/resources/sam-roe.md");

    for n in 1..=8 {
        let line = "\nSee [[harbour]] and [[pat-doe]].\n";
        s.write(&format!("projects/m{n}.md"), &(project(&format!("Mention {n}"), &[]) + line));
        s.person(&format!("friend-{n}"));
    }
    let friends: String = (1..=8).map(|n| format!("[[friend-{n}]] ")).collect();
    s.write("projects/harbour.md", &(project("Harbour", &[]) + "\nWith " + &friends + "\n"));
    s.write("projects/alone.md", "---\ntitle: Alone\nkind: project\n---\n\nIts text.\n");
    at(&mut client, &web, "projects/harbour.md", WORKED);
    for (list, more) in [(PEOPLE, "Show 2 more"), (MENTIONED, "Show 3 more")] {
        assert_eq!(client.items(list).len(), 6, "{list}");
        client.click(more);
        client.gone(more);
    }
    assert_eq!((client.items(PEOPLE).len(), client.items(MENTIONED).len()), (8, 9));
    at(&mut client, &web, "projects/alone.md", "Its text.");
    let headings = headings(&mut client);
    assert_eq!(headings, Vec::<String>::new(), "a block with nothing is not there");
}

#[test]
fn ac138h_a_link_to_a_review_or_evidence_keeps_its_name_and_its_title_is_never_sent() {
    let s = store();
    let secret = |tag: &str| fm("Pat in private", "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
    s.person("pat-doe");
    s.write("resources/n-abc124.md", &(secret("perf-review") + "\nOf [[route]].\n"));
    s.write("resources/kept.md", &(secret("evidence") + "\nOf [[route]].\n"));
    let fields = [("next", "Read [[n-abc124]]"), ("source", "[[kept]]"), ("summary", "After [[kept]]")];
    s.write("projects/route.md", &(project("Route planner", &fields) + "\nBy [[n-abc124]], [[kept#Part]] and [[pat-doe]].\n"));
    s.write("projects/hub.md", &(project("The hub", &[]) + "\nIn [[kept]], of [[route]].\n"));
    s.write("log.md", "# Log\n\n- 2026-12-08 — [[route]] after [[n-abc124]]\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", "By");
    let text = client.text();
    for words in ["Read n-abc124", "After kept", "By n-abc124, kept#Part and pat-doe.", "Route planner after n-abc124", "In kept, of Route planner."] {
        assert!(text.contains(words), "expected {words:?} in:\n{text}");
    }
    assert!(fields_of(&mut client).contains(&["Source".to_owned(), "kept".to_owned()]));
    s.write("projects/below.md", &(project("Below it", &[("parent", "[[kept]]")]) + "\nAfter it.\n"));
    at(&mut client, &web, "projects/below.md", "After it.");
    assert_eq!(above(&mut client), json!([["kept", "/resources/kept.md"]]));
    let heard = client.traffic();
    assert!(heard.iter().any(|answer| answer.body.contains("After ")), "no answer holds the page's own text");
    assert!(!heard.iter().any(|answer| answer.body.contains("in private")), "a title was sent");
}

fn fields_of(client: &mut Client) -> Vec<[String; 2]> {
    serde_json::from_value(fields(client)).expect("names and values")
}

#[test]
fn ac138h_a_template_s_comment_is_not_shown_and_any_other_is_shown_as_text() {
    let s = store();
    for (kind, slug) in [("project", "new-one"), ("goal", "new-goal"), ("area", "new-area"), ("moc", "new-map"), ("resource", "new-note")] {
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
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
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
    for path in work.iter().chain(&made).chain(&maps) {
        at(&mut client, &web, path, "Owner");
        let text = client.text();
        assert!(!text.contains("<!--") && !text.contains("-->"), "{path}: {text}");
        let sections = [
            "Why this exists", "Why this goal", "Current state", "Decisions", "Milestones", "Pages", "Takeaway", "Before",
            "What happened", "Not covered", "Why this order", "Not doing this quarter",
        ];
        assert!(!headings(&mut client).iter().any(|name| sections.contains(&name.as_str())), "{path}: {text}");
    }
    at(&mut client, &web, "projects/kept.md", "So that boats arrive.");
    assert_eq!(under(&mut client, "Why this exists"), ["So that boats arrive.", "<!-- Ask Sam:", "is it so? -->"]);
    assert_eq!(under(&mut client, "Open"), ["<!-- Questions, risks and blockers. -->", "<!-- in code -->"]);
    assert_eq!(under(&mut client, "Tracker"), [why]);
    assert_eq!(headings(&mut client)[..3], ["Why this exists", "Open", "Tracker"]);
}

#[test]
fn ac138d_nothing_of_a_page_is_lost_where_its_sections_steps_and_fields_are_not_the_usual_ones() {
    let s = store();
    let body = "\n# Part one\n\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-20 — two\n  - [ ] 2026-12-12 — nested\n\n\
                1. [ ] counted nowhere\n\n# Part two\n\n## Numbered\n\nText.\n";
    let fields = [("parent", "[[sail]]"), ("due", "soon")];
    s.write("goals/route.md", &(page("Route", "goal", "active", "2026-12-01", &fields) + body));
    s.write("goals/sail.md", &page("Sail", "goal", "active", "2026-12-01", &[]));
    s.write("projects/bare.md", "Only words.\n");
    s.write("projects/other.md", &(project("Other", &[]) + "\nIt waits for [[bare]].\n"));
    s.write("log.md", "# Log\n\n- 2026-12-08 — [[bare]]: begun with [[other]]\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "goals/route.md", "1 of 3 reached");
    assert_eq!(headings(&mut client)[..4], ["Part one", "Milestones", "Part two", "Numbered"]);
    assert_eq!(client.eval(STEPS), json!([[false, true], [true, false]]), "the step that holds the next is the next");
    client.shows("counted nowhere");
    assert!(self::fields(&mut client).as_array().expect("a list").contains(&json!(["Due", "soon"])));
    at(&mut client, &web, "goals/sail.md", "The work under it");
    assert_eq!(client.items(WORK), [["Route", "1 of 3 milestones reached. Next: nested"]], "the same count");
    at(&mut client, &web, "projects/bare.md", "Only words.");
    assert_eq!(client.items(HISTORY), [["8 December", "begun with", "Other"]]);
    assert_eq!(client.items(MENTIONED), [["Other", "It waits for bare."]]);
}

#[test]
fn ac138f_a_row_names_no_review_above_it_and_not_the_page_it_stands_on() {
    let s = store();
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &[]));
    let review = fm("Pat in private", "resource", "active", &["perf-review"], "parent: \"[[sail]]\"\n");
    s.write("resources/n-abc124.md", &review);
    s.write("projects/below.md", &project("Below it", &[("parent", "[[n-abc124]]")]));
    s.write("projects/own.md", &project("Own", &[("parent", "[[sail]]")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "goals/sail.md", WORK);
    assert_eq!(client.items(WORK), [["Below it"], ["Own"]]);
    at(&mut client, &web, "lists/projects", "Below it");
    assert!(!client.text().contains("private"), "{}", client.text());
}

#[test]
fn ac138b_no_name_in_the_bar_moves_when_another_section_is_read_and_a_long_one_is_cut_short() {
    let s = store();
    let long = "What was asked of the harbour master on the first morning of the winter crossing";
    s.write("projects/route.md", &(project("Route", &[]) + &chapters(&["First", long, "Third"])));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", "Line 1 of it.");
    let cut = "What was asked of the harbour master on the first morning of…";
    assert_eq!(bar(&mut client), ["First", cut, "Third"]);
    let whole = client.eval(&format!("{BAR}.map((at) => [at.title, at.ariaLabel])"));
    assert_eq!(whole, json!([["", null], [long, long], ["", null]]), "the whole of a name that is cut");
    assert_eq!(client.violations(), json!([]));
    let lefts = format!("{BAR}.map((at) => at.getBoundingClientRect().left)");
    let before = client.eval(&lefts);
    client.eval(&format!("{BAR}[1].click()"));
    being_read(&mut client, cut);
    assert_eq!(client.eval(&lefts), before);
    assert_eq!(headings(&mut client)[..3], ["First", long, "Third"]);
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
    let fields = [("parent", "[[hub]]"), ("attention", "focus"), ("due", "2026-12-04"), ("next", &next), ("summary", &summary)];
    s.person("pat-doe");
    let hub = page("The hub", "goal", "active", "2026-12-01", &[("parent", "[[sea]]")]);
    s.write("goals/hub.md", &(hub + "\nBack to [[route]].\n"));
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &[("summary", "All of the water")]));
    s.write("projects/adrift.md", &page(LONG, "project", "blocked", "2026-12-01", &[("parent", "[[sea]]"), ("due", "2026-12-01")]));
    s.write("projects/sunk.md", &page("Sunk", "project", "done", "2026-12-01", &[("parent", "[[sea]]")]));
    s.write("resources/tides.md", &(page("The tides", "resource", "active", "2026-12-01", &[]) + "\nIts text.\n\n7" + &zeros + " [[bare]]\n"));
    s.write("projects/bare.md", "Only words.\n");
    s.write("projects/noted.md", &format!("---\ntitle: 9{zeros}\nkind: project\nowner: 8{zeros}\n---\n\nIts text.\n"));
    s.write("projects/route.md", &(project(LONG, &fields) + &body + &decided));
    s.write("projects/feed.md", &page(LONG, "project", "blocked", "2026-12-01", &[("parent", "[[hub]]")]));
    s.write("log.md", &format!("# Log\n\n- 2026-12-08 — 6{zeros} [[route]]\n"));
    s
}

#[test]
fn ac138i_a_page_reads_in_light_and_dark_and_what_is_beside_it_falls_below_when_narrow() {
    let s = crowded();
    let mut client = s.client();
    let below = "(() => {
        const box = (at) => at.getBoundingClientRect();
        const of = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name);
        return [box(of('Details')).top > box(of('History')).bottom, box(of('Details')).left > box(of('History')).right];
    })()";
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    for (scheme, width) in [("light", 1440), ("dark", 1440), ("light", 760), ("dark", 760)] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (width, 900));
        client.shows("Wednesday 9 December");
        for (path, shows) in [
            ("areas/sea.md", OPEN),
            ("resources/tides.md", "Its text"),
            ("goals/hub.md", "Back to"),
            ("projects/route.md", "Opening words"),
        ] {
            at(&mut client, &web, path, shows);
            assert_eq!(client.violations(), json!([]), "{path} in {scheme} at {width}");
            assert_eq!(client.eval(overflow), 0, "{path} in {scheme} at {width}");
            assert_eq!(client.complaints(), Vec::<String>::new());
        }
        assert_eq!(headings(&mut client).iter().filter(|name| *name == "Details").count(), 1);
        assert_eq!(client.eval(below), json!([width == 760, width != 760]), "at {width}");
    }
}

#[test]
fn ac138i_no_line_of_a_page_or_beside_it_holds_more_than_eighty_characters() {
    let s = crowded();
    let mut client = s.client();
    for width in [1440, 1270, 760] {
        let web = s.serve(&[]);
        client.open_as(web.address(), "light", (width, 900));
        client.shows("Wednesday 9 December");
        for (path, shows, least, texts) in [
            ("projects/route.md", "Opening words", 40, &["", "1", "2", "3", "4", "5", "6"][..]),
            ("goals/hub.md", "Next: 1", 40, &["Next: 1"]),
            ("projects/bare.md", "Only words", 20, &["7"]),
            ("projects/noted.md", "Its text", 20, &["8"]),
            ("projects/noted.md", "Its text", 40, &["9"]),
        ] {
            at(&mut client, &web, path, shows);
            let lines = client.long_lines();
            for text in texts {
                let widest = lines.iter().find(|(found, _)| found == text).expect("the text is there").1;
                assert!((least..=80).contains(&widest), "a line of {text:?} on {path} holds {widest} at {width}");
            }
        }
    }
}

#[test]
fn ac138i_back_returns_to_a_page_where_it_was_left_with_what_was_opened_of_it() {
    let s = store();
    let items: String = (1..=30).map(|n| format!("- Item {n}\n")).collect();
    let body = format!("\n## All of them\n\n{items}\n{}\nThen [[hub]].\n", chapters(&["More"]));
    s.write("projects/route.md", &(project("Route planner", &[]) + &body));
    s.write("projects/hub.md", &(project("The hub", &[]) + "\nIts text.\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", WORKED);
    client.click("Show 18 more");
    client.shows("Item 30");
    let left = left_by_keyboard(&mut client, "The hub");
    client.shows("Its text.");
    client.back();
    client.shows("Item 30");
    assert_eq!(client.eval("[scrollY, document.activeElement.textContent]"), left);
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
    let s = s.with_dstask().counting_programs();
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
fn starts(s: &Sandbox, at_most: usize, what: &str, does: impl FnOnce()) -> (String, usize) {
    s.programs_started();
    does();
    let programs = s.programs_started();
    assert!(programs.len() <= at_most, "{what}: {} programs, at most {at_most}:\n{}", programs.len(), programs.join("\n"));
    (what.to_owned(), programs.len())
}

fn programs_of_the_app(pages: usize) -> Vec<(String, usize)> {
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
    assert_eq!(programs_of_the_app(10), programs_of_the_app(200), "ten pages, then two hundred");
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
    let s = Sandbox::new().at(NOW).with_dstask();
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
