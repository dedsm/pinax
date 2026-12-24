use std::os::unix::fs::symlink;

use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Sandbox, Serving, fm, meeting_with, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const SECRET: &str = "Move the archive to Lisbon";

const HELD: &str = "Paint the hall";

const LINKED: &str = "Linked from";

const ABOVE: &str = "Above";

const LOG: &str = "Log";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.shows("Wednesday 9 December");
    client
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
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

fn beside(client: &mut Client) -> Vec<Vec<Vec<String>>> {
    [LINKED, ABOVE, LOG].iter().map(|list| client.items(list)).collect()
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
fn ac121a_a_page_shows_its_title_its_kind_s_fields_and_its_body_rendered_at_its_store_path() {
    let s = store();
    let held = [
        ("tags", "[sea, boats]"),
        ("horizon", "year"),
        ("cadence", "1w"),
        ("mood", "sunny"),
        ("crew", "[[pat-doe]] and me"),
        ("progress", ""),
        ("summary", "The way there"),
        ("quiet_days", "9"),
        ("due", "2026-12-20"),
        ("next", "Call the harbour"),
        ("attention", "tracking"),
    ];
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\", \"port\"]\n");
    s.write("projects/route.md", &(project("Route planner", &held) + BODY));
    s.write("projects/bare.md", "# Plain\n\nNo fields at all.\n");
    s.series("n-abc123", "Pat and me", &["pat-doe", "sam-roe"]);
    let told = fm("Told of Pat", "resource", "active", &["evidence"], "subject: \"[[pat-doe]]\"\n");
    s.write("resources/told.md", &told);
    let reviewed = "review_cycle: 6m\nreview_anchor: 2026-06-01\n";
    s.write("resources/sam.md", &fm("Sam", "resource", "active", &["person"], reviewed));
    s.write("goals/far.md", &page("Sail far", "goal", "active", "2026-12-01", &[("horizon", "year")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/route.md", "Opening words");
    for _ in 0..2 {
        assert_eq!(path_of(&mut client), "/projects/route.md");
        assert_eq!(heading(&mut client), json!(["Route planner"]));
        assert_eq!(client.eval("document.title"), "Route planner");
        assert_eq!(
            fields(&mut client),
            json!([
                ["kind", "project"],
                ["status", "active"],
                ["attention", "tracking"],
                ["next", "Call the harbour"],
                ["owner", "me"],
                ["created", "2026-12-01"],
                ["updated", "2026-12-01"],
                ["verified", "2026-12-01"],
                ["started", "2026-12-01"],
                ["due", "2026-12-20"],
                ["quiet_days", "9"],
                ["summary", "The way there"],
                ["tags", "sea, boats"],
                ["crew", "pat-doe and me"],
            ])
        );
        for (selector, texts) in [
            ("em", json!(["stress"])),
            ("strong", json!(["weight"])),
            ("del", json!(["a slip"])),
            ("p code", json!(["a_name"])),
            ("h2", json!(["The plan"])),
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
    for (path, own) in [
        ("resources/n-abc123.md", vec![["with", "pat-doe, sam-roe"], ["cadence", "1w"], ["tags", "series"]]),
        ("resources/told.md", vec![["subject", "pat-doe"], ["tags", "evidence"]]),
        ("resources/sam.md", vec![["review_cycle", "6m"], ["review_anchor", "2026-06-01"], ["tags", "person"]]),
    ] {
        at(&mut client, &web, path, "started");
        let every = [
            ["kind", "resource"],
            ["status", "active"],
            ["owner", "me"],
            ["created", "2026-12-01"],
            ["updated", "2026-12-01"],
            ["started", "2026-12-01"],
        ];
        assert_eq!(fields(&mut client), json!([&every[..], &own].concat()), "{path}");
    }
    at(&mut client, &web, "goals/far.md", "Sail far");
    assert_eq!(
        fields(&mut client),
        json!([
            ["kind", "goal"],
            ["status", "active"],
            ["owner", "me"],
            ["created", "2026-12-01"],
            ["updated", "2026-12-01"],
            ["verified", "2026-12-01"],
            ["started", "2026-12-01"],
            ["horizon", "year"],
        ])
    );
    at(&mut client, &web, "projects/bare.md", "No fields at all.");
    assert_eq!((heading(&mut client), fields(&mut client)), (json!(["bare"]), json!([])));
    assert_eq!(client.eval("document.title"), "bare");
    assert_eq!(said(&mut client, "h2"), json!(["Plain"]));
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac121a_a_wikilink_goes_to_its_page_or_its_file_and_an_unresolved_one_nowhere() {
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
            ["hub", hub],
            ["hub", hub],
            ["the `hub`", hub],
            ["hub#The plan", hub],
            ["log", "/log.md"],
            ["raw/Böse Notiz 100%", "/raw/Böse Notiz 100%.md"],
            ["areas/dup", "/areas/dup.md"],
            ["after code", hub],
            ["The hub", hub],
        ])
    );
    let source = json!(["source", "nowhere (no such page)"]);
    assert!(fields(&mut client).as_array().expect("a list").contains(&source));
    let text = client.text();
    let unresolved = "Gone nowhere (no such page), twice (more than one page) and areas/dup.";
    assert!(text.contains(unresolved), "expected {unresolved:?} in:\n{text}");
    assert_eq!(said(&mut client, "td"), json!(["The hub", "x"]));
    assert_eq!(said(&mut client, "pre"), json!(["[[hub]]", "[[hub]] indented"]));
    assert_eq!(said(&mut client, "p code"), json!(["é [[hub]]"]));

    client.follow("raw/Böse Notiz 100%");
    client.shows("Its text");
    assert_eq!(path_of(&mut client), "/raw/Böse Notiz 100%.md");
    assert_eq!(said(&mut client, "em"), json!(["text"]));
    assert_eq!((heading(&mut client), client.eval("document.title")), (json!(["A note"]), json!("A note")));
    assert_eq!(fields(&mut client), json!([]));
    assert_eq!(beside(&mut client), vec![Vec::<Vec<String>>::new(); 3]);
    client.reload();
    client.shows("Its text");
    client.follow("hub");
    client.shows("The hub");
    assert_eq!(path_of(&mut client), hub);
    client.back();
    client.shows("Its text");
    at(&mut client, &web, "projects/from.md", "Gone");
    client.follow("log");
    client.shows("moved");
    assert_eq!(path_of(&mut client), "/log.md");
    assert_eq!((heading(&mut client), client.eval("document.title")), (json!(["log"]), json!("log")));
    assert_eq!(beside(&mut client), vec![Vec::<Vec<String>>::new(); 3]);
    at(&mut client, &web, "projects/child.md", "Child");
    assert_eq!(links(&mut client), json!([["hub", hub]]));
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
            ["hub", "/projects/hub.md"],
            ["far", "https://example.com/a?b=c"],
            ["a map", "https://example.com/map.png"]
        ])
    );
    assert_eq!(client.eval("[typeof ran, document.querySelectorAll('img, #root script, b, div[onmouseover]').length]"), json!(["undefined", 0]));
    assert_eq!(client.complaints(), Vec::<String>::new());
    at(&mut client, &web, "projects/deep.md", "bottom");
}

#[test]
fn ac121b_beside_a_page_are_the_pages_that_link_to_it_those_above_it_and_its_log() {
    let s = store();
    let above = |parent| [("parent", parent)];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &[]));
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &above("[[sea]]")));
    s.write("projects/p.md", &(project("The boat", &above("[[sail]]")) + "\nItself: [[p]]\n"));
    s.write(
        "projects/z.md",
        &(project("Harbour", &above("[[p]]"))
            + "\nFirst [[p]], and again [[p|it]].\n\n```\n[[p]] in code\n```\n\n- [ ] then [[projects/p#part]]\n"),
    );
    let twice = "---\ntitle: Twice\nkind: project\nstatus: active\nlinks:\n  - \"[[q]]\"\n  - \"[[p]]\"\nparent: p\n---\n\
                 `é` one line, [[p]]\nanother\none line, [[p]]\n`é` one line, [[p]]\n";
    s.write("areas/twice.md", twice);
    s.write("projects/q.md", &(project("Elsewhere", &[]) + "\n[[z]] and `[[p]]`\n"));
    s.write("index.md", "[[p]]\n");
    s.write("raw/n.md", "[[p]]\n");
    s.write(
        "log.md",
        "# Log\n\n- 2026-12-05 — [[projects/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n",
    );
    s.write(
        "log-archive/2025.md",
        "- 2025-03-01 — began [[p]]\n- 2025-02-01 — [[projects/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n",
    );
    s.write("log-archive/2024.md", "- 2025-04-01 — [[p]] again\n");
    s.series("n-abc123", "Talks", &["pat-doe"]);
    s.write("resources/n-abc124.md", &fm("Review", "resource", "active", &["evidence"], "subject: \"[[pat-doe]]\"\n"));
    s.write("projects/told.md", &project("Told", &[("source", "[[pat-doe]]")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "projects/p.md", "Itself");

    let linked = client.items(LINKED);
    let doc = s.pinax(&["links", "--to", "p", "--json"]).ok().json();
    let titles: Vec<&str> = doc["from"].as_array().expect("a list").iter().map(|from| from["title"].as_str().expect("a title")).collect();
    assert_eq!(linked.iter().map(|from| from[0].as_str()).collect::<Vec<_>>(), titles);
    assert_eq!(
        linked,
        [
            vec!["Twice", "links", "parent", "`é` one line, [[p]]", "one line, [[p]]", "`é` one line, [[p]]"],
            vec!["Harbour", "parent", "First [[p]], and again [[p|it]].", "- [ ] then [[projects/p#part]]"],
        ]
    );

    assert_eq!(client.items(ABOVE), [["Sail far"], ["The sea"]]);

    let log = s.pinax(&["log", "--for", "p"]).ok().stdout;
    let unlinked = |line: &str| line.trim_start_matches("- ").replace("[[", "").replace("]]", "");
    let shown: Vec<String> = client.items(LOG).iter().map(|leaves| leaves.join(" ")).collect();
    assert_eq!(shown, log.lines().map(unlinked).collect::<Vec<_>>());
    assert_eq!(shown, [
        "2026-12-08 — moved p past q",
        "2026-12-05 — projects/p",
        "2025-04-01 — p again",
        "2025-03-01 — began p"
    ]);

    client.follow("Harbour");
    client.shows("and again");
    assert_eq!(path_of(&mut client), "/projects/z.md");
    client.back();
    client.shows("Itself");
    client.follow("The sea");
    client.shows("The sea");
    assert_eq!(path_of(&mut client), "/areas/sea.md");
    client.reload();
    client.follow("Sail far");
    client.shows("The boat");
    assert_eq!(beside(&mut client)[0], [["The boat", "parent"]]);
    at(&mut client, &web, "resources/pat-doe.md", "Talks");
    assert_eq!(client.items(LINKED), [["Told", "source"], ["Talks", "with"], ["Review", "subject"]]);
}

#[test]
fn ac121c_a_sensitive_page_is_read_like_any_other_and_the_browser_keeps_its_neutral_id_alone() {
    let s = store();
    s.series("n-abc123", "Pat and me", &["pat-doe"]);
    let day = "2026-12-09";
    let met = meeting_with("n-abc123", day, "planned", &[], &["Pat gets a raise"]);
    s.write(&format!("resources/n-abc123/{day}-n-abc123.md"), &met);
    let about = |title: &str, tag: &str| fm(title, "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
    s.write("resources/n-abc124.md", &about("Review of Pat", "perf-review"));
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
    assert_eq!(heading(&mut client), json!([format!("1:1 with Pat — {day}")]));
    client.follow("Pat and me");
    client.shows("cadence");
    assert_eq!(heading(&mut client), json!(["Pat and me"]));
    client.reload();
    client.shows("cadence");
    client.follow("Raises");
    client.shows("Talk in");
    client.follow("the talks");
    client.shows("cadence");
    for (link, title) in [("n-abc124", "Review of Pat"), ("n-abc125", "What Pat did"), ("kept", "More on Pat")] {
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
    assert!(told == without_token("projects/none.md", "othing here"), "a page that is not there is told apart");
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
        client.shows("othing here");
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
    client.shows("2026-12-07");
    assert_eq!((path_of(&mut client), client.eval("scrollY")), ("/projects/o7.md".to_owned(), json!(0)));
    client.back();
    client.shows("Wednesday 9 December");
    assert_eq!((path_of(&mut client), client.eval(place)), ("/".to_owned(), left));

    client.shows("Show 4 more");
    client.click("Show 4 more");
    let left = left_by_keyboard(&mut client, "Going 7");
    client.shows("started");
    assert_eq!((path_of(&mut client), client.eval("scrollY")), ("/projects/u7.md".to_owned(), json!(0)));
    client.follow("Day");
    client.shows("Wednesday 9 December");
    assert_eq!(path_of(&mut client), "/");
    client.back();
    client.shows("started");
    client.back();
    client.shows("Wednesday 9 December");
    assert_eq!((path_of(&mut client), client.eval(place)), ("/".to_owned(), left));
    client.follow("Going 7");
    client.shows("started");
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
    client.shows("2026-12-09 — Port sign-off");
    assert_eq!(heading(&mut client), json!(["Route planner"]));
}

#[test]
fn ac121a_a_page_reads_in_light_and_dark_at_700_pixels() {
    let s = store();
    let long = "Unbroken".repeat(20);
    let body = format!("{BODY}\nSee [[hub]], [[nowhere]] and {long}.\n\n    {long}\n\n| {long} | x |\n| - | - |\n| y | {long} |\n");
    s.write("projects/hub.md", &(project("The hub", &[("parent", "[[route]]")]) + "\nBack to [[route]].\n"));
    s.write("projects/route.md", &(project("Route planner", &[("parent", "[[hub]]")]) + &body));
    s.write("log.md", "# Log\n\n- 2026-12-08 — moved [[route]]\n");
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (700, 800));
        client.shows("Wednesday 9 December");
        at(&mut client, &web, "projects/route.md", "Opening words");
        assert_eq!(client.items(LINKED).len(), 1);
        let audit = client.audit();
        assert_eq!((&audit["violations"], &audit["incomplete"]), (&json!([]), &json!([])), "in {scheme}");
        let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
        assert_eq!(client.eval(overflow), 0, "in {scheme}");
        assert_eq!(client.complaints(), Vec::<String>::new());
    }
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
    client.shows("Locked store");
    at(&mut client, &web, "projects/open.md", "Locked store");
    assert!(client.text().contains("pinax encrypt --unlock"), "{}", client.text());
    assert!(!client.traffic().iter().any(|heard| heard.body.contains(SECRET) || heard.body.contains("GITCRYPT")));
    let key = s.origin_key();
    s.pinax(&["encrypt", "--unlock", "--key-file", key.to_str().expect("UTF-8")]).ok();
    client.reload();
    client.shows(SECRET);
}
