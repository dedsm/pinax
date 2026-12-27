use std::os::unix::fs::symlink;

use pinax_spec::reading::{
    BAR, SHAPES, above, at, bar, breaks_no_rule, headings, in_order, long_lines, never_says, reads_well, under,
};
use pinax_spec::waiting::{self, Reading, history, items, page_text, script, text_of, texts};
use pinax_spec::walking::{step, step_to_nothing};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Sandbox, Serving, fm, meeting_page, meeting_with, series_page, task, words};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const TODAY: &str = "Wednesday 9 December";

const SECRET: &str = "Move the archive to Lisbon";

const HELD: &str = "Paint the hall";

const LINKED: &str = "Linked from";

const ABOVE: &str = "Above";

const LOG: &str = "Log";

const PEOPLE: &str = "People";

const MENTIONED: &str = "Mentioned in";

const HISTORY: &str = "History";

const WORK: &str = "The work under it";

const OPEN: &str = "Open work";

const WORKED: &str = "Worked on 8 days ago";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

#[track_caller]
fn the_day(client: &mut Client, web: &Serving<'_>) {
    client.open(web.address());
    client.shows(TODAY);
}

fn path_of() -> Reading<String> {
    text_of("decodeURIComponent(location.pathname) + location.hash")
}

fn heading() -> Reading<Value> {
    script("[...document.querySelectorAll('h1')].filter((at) => at.checkVisibility()).map((at) => at.textContent)")
}

fn body(selector: &str, tells: &str) -> Reading<Value> {
    script(&format!(
        "[...document.querySelectorAll('{selector}')].filter((at) => at.checkVisibility() && !at.closest(':is(ul, \
         ol):is([aria-label], [aria-labelledby]), nav')).map((at) => {tells})"
    ))
}

const BODY_CODE: &str = ":not(section) > p code";

fn said(selector: &str) -> Reading<Value> {
    body(selector, "at.textContent.trim()")
}

fn links() -> Reading<Value> {
    body("a", "[at.textContent, at.origin === location.origin ? decodeURIComponent(at.pathname) + at.hash : at.href]")
}

#[track_caller]
fn has_nothing_around(client: &mut Client) {
    for list in [PEOPLE, MENTIONED, HISTORY] {
        client.has(items(list), Vec::<Vec<String>>::new());
    }
}

#[track_caller]
fn tells(client: &mut Client, words: &[&str]) {
    for said in words {
        client.waits_for(page_text(), &format!("with {said:?}"), |text| text.contains(said));
    }
}

fn being_read(client: &mut Client, section: &str) {
    client.until(&format!(
        "JSON.stringify({BAR}.filter((at) => at.ariaCurrent).map((at) => at.textContent)) === '[\"{section}\"]'"
    ));
}

fn fields() -> Reading<Value> {
    body("dt", "[at.textContent, at.nextElementSibling.textContent]")
}

fn joined(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.iter().map(|leaves| leaves.join(" ")).collect())
}

fn count_of(list: &str) -> Reading<usize> {
    items(list).map(|rows| rows.len())
}

fn first_headings(count: usize) -> Reading<Vec<String>> {
    headings().map(move |names| names.into_iter().take(count).collect())
}

fn rows_of(of: &Value) -> &Vec<Value> {
    of.as_array().expect("a list")
}

fn said_of(of: &Value) -> String {
    words(of).join(" ")
}

fn named(fields: &Value) -> Vec<[String; 2]> {
    let text = |field: &Value| [field["name"].as_str().expect("a name").to_owned(), said_of(&field["value"])];
    rows_of(fields).iter().map(text).collect()
}

fn row(of: &Value) -> Vec<String> {
    let row = &of["row"];
    let said = [&row["title"], &row["blocked"], &row["line"], &row["at"]["said"]];
    said.into_iter().filter_map(Value::as_str).map(str::to_owned).collect()
}

fn under_it(work: &Value, rows: &str) -> Vec<Vec<String>> {
    rows_of(&work[rows]).iter().map(row).collect()
}

fn near(of: &Value) -> Vec<Vec<String>> {
    let said = |near: &Value| {
        [&near["page"]["title"], &near["said"]].into_iter().filter_map(Value::as_str).map(str::to_owned).collect()
    };
    rows_of(of).iter().map(said).collect()
}

fn told(history: &Value) -> Vec<String> {
    let line = |line: &Value| {
        let day = line["at"]["said"].as_str().unwrap_or_default();
        format!("{day} {}", said_of(&line["line"]))
    };
    rows_of(history).iter().map(line).collect()
}

fn heads(piece: &Value) -> bool {
    piece["is"] == "heading" && piece["level"].as_u64() < Some(3)
}

fn sections(body: &Value) -> Vec<String> {
    rows_of(body).iter().filter(|piece| heads(piece)).map(|head| said_of(&head["holds"])).collect()
}

fn section(body: &Value, name: &str) -> Vec<Value> {
    let of = rows_of(body).iter().skip_while(|piece| !heads(piece) || said_of(&piece["holds"]) != name);
    of.skip(1).take_while(|piece| !heads(piece)).cloned().collect()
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
fn ac121b_ac138g_beside_a_page_are_those_that_link_to_it_those_above_it_its_people_and_its_other_fields() {
    let s = store();
    let above = |parent| [("parent", parent)];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &[]));
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &above("[[sea]]")));
    s.write("resources/walks.md", &series_page("Walks", &[], "parent: \"[[sail]]\"\n"));
    let boat = fm("The boat", "resource", "active", &["event"], "parent: \"[[walks]]\"\n");
    s.write("resources/p.md", &(boat + "\nItself: [[p]]\n"));
    let first = "\nFirst [[p]], and again [[p|it]].\n\n```\n[[p]] in code\n```\n\n- [ ] then [[resources/p#part]]\n";
    s.write("projects/z.md", &(project("Harbour", &above("[[p]]")) + first));
    let twice = "---\ntitle: Twice\nkind: project\nstatus: active\nlinks:\n  - \"[[q]]\"\n  - \"[[p]]\"\nparent: p\n---\n\
                 `é` one line, [[p]]\nanother\none line, [[p]]\n`é` one line, [[p]]\n";
    s.write("areas/twice.md", twice);
    s.write("projects/q.md", &(project("Elsewhere", &[]) + "\n[[z]] and `[[p]]`\n"));
    s.write("index.md", "[[p]]\n");
    s.write("raw/n.md", "[[p]]\n");
    let log = "# Log\n\n- 2026-12-05 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n";
    s.write("log.md", log);
    let older = "- 2025-03-01 — began [[p]]\n- 2025-02-01 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n";
    s.write("log-archive/2025.md", older);
    s.write("log-archive/2024.md", "- 2025-04-01 — [[p]] again\n");

    let held = [
        ("tags", "[sea, boats]"),
        ("mood", "sunny"),
        ("crew", "[[pat-doe]] and me"),
        ("port", "North"),
        ("flag", "Red"),
        ("progress", ""),
        ("summary", "The way there"),
        ("quiet_days", "9"),
        ("due", "2026-12-20"),
        ("next", "Call the harbour"),
        ("attention", "tracking"),
        ("parent", "[[sail]]"),
    ];
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\", \"port\", \"flag\"]\n");
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], "summary: Harbour master\n"));
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], ""));
    let body = "\nWith [[sam-roe]], [[pat-doe|Pat]] and [[pier]]; itself: [[ship]].\n";
    s.write("projects/ship.md", &(project("The ship", &held) + body));
    let friends: String = (1..=8).map(|n| format!("[[friend-{n}]] ")).collect();
    let wrapped = "\nFirst a word. It needs\n[[ship]] by **spring**, e.g. before [[n-abc124]]. Then more.\n\nAnd [[ship]] again.\n";
    s.write("projects/pier.md", &(project("Pier", &[]) + wrapped + "\nWith " + &friends + "\n"));
    s.write("projects/below.md", &(project("Below", &[("parent", "[[ship]]")]) + "\nAnd [[ship]] in words.\n"));
    s.write("projects/drawn.md", &project("Drawn from it", &[("source", "[[ship]]")]));
    let listed = "\n```\n[[ship]] in code\n```\n\n- [ ] ask [[ship|her]] for the *key*. Soon.\n";
    s.write("projects/listed.md", &(project("Listed", &[]) + listed));
    for (id, tag) in [("n-abc124", "perf-review"), ("n-abc125", "evidence")] {
        let secret = fm("Pat in private", "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
        s.write(&format!("resources/{id}.md"), &(secret + "\nSaid of [[ship]] and of [[pier]].\n"));
    }
    for n in 1..=8 {
        let line = "\nSee [[pier]] and [[pat-doe]].\n";
        s.write(&format!("projects/m{n}.md"), &(project(&format!("Mention {n}"), &[]) + line));
        s.person(&format!("friend-{n}"));
    }
    s.write("projects/alone.md", "---\ntitle: Alone\nkind: project\n---\n\nIts text.\n");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(
        client,
        "a page of a meeting: its fields, and the pages that link to it, those above it and its log",
        |client| {
            at(client, &web, "resources/p.md", "Itself");
            let every = [
                ["kind", "resource"],
                ["status", "active"],
                ["owner", "me"],
                ["created", "2026-12-01"],
                ["updated", "2026-12-01"],
                ["started", "2026-12-01"],
                ["parent", "walks"],
                ["tags", "event"],
            ];
            client.has(fields(), json!(every));
            let doc = s.pinax(&["links", "--to", "p", "--json"]).ok().json();
            let titles: Vec<&str> =
                rows_of(&doc["from"]).iter().map(|from| from["title"].as_str().expect("a title")).collect();
            let linked =
                client.waits_for(items(LINKED), &format!("the pages the command names, {titles:?}"), |linked| {
                    linked.iter().filter_map(|from| from.first()).eq(&titles) && linked.len() == titles.len()
                });
            assert_eq!(
                linked,
                [
                    vec!["Twice", "links", "parent", "`é` one line, [[p]]", "one line, [[p]]", "`é` one line, [[p]]"],
                    vec!["Harbour", "parent", "First [[p]], and again [[p|it]].", "- [ ] then [[resources/p#part]]"],
                ]
            );
            client.has(items(ABOVE), [["Walks"], ["Sail far"], ["The sea"]]);
            let log = s.pinax(&["log", "--for", "p"]).ok().stdout;
            let unlinked = |line: &str| line.trim_start_matches("- ").replace("[[", "").replace("]]", "");
            let logged: Vec<String> = log.lines().map(unlinked).collect();
            let shown = client
                .waits_for(joined(LOG), &format!("the lines of the command, {logged:?}"), |shown| *shown == logged);
            let lines = [
                "2026-12-08 — moved p past q",
                "2026-12-05 — resources/p",
                "2025-04-01 — p again",
                "2025-03-01 — began p",
            ];
            assert_eq!(shown, lines);
        },
    );
    step(client, "each of them is gone to", |client| {
        client.follow("Harbour");
        client.shows("and again");
        client.has(path_of(), "/projects/z.md");
        client.back();
        client.shows("Itself");
        client.follow("The sea");
        client.shows(OPEN);
        client.has(path_of(), "/areas/sea.md");
    });
    step(
        client,
        "beside a sheet: six of its other fields then the rest, its people, and the pages that mention it",
        |client| {
            at(client, &web, "projects/ship.md", WORKED);
            let held = [
                ["Attention", "Tracking"],
                ["Last checked", "1 December"],
                ["Started", "1 December"],
                ["Quiet days", "9"],
                ["Tags", "sea, boats"],
                ["Crew", "Pat Doe and me"],
                ["Port", "North"],
                ["Flag", "Red"],
            ];
            client.has(fields(), json!(held[..6]));
            client.click("Show 2 more");
            client.gone("Show 2 more");
            client.has(fields(), json!(held));
            client.has(items(PEOPLE), [vec!["Pat Doe", "Harbour master"], vec!["Sam Roe"]]);
            let mentions = [
                vec!["Below", "Sits under this page"],
                vec!["Drawn from it"],
                vec!["Listed", "ask her for the key."],
                vec!["Pier", "It needs The ship by spring, e.g. before n-abc124."],
            ];
            client.has(items(MENTIONED), mentions);
            never_says(client, "Sits under this page", &["private"]);
            let heard = client.traffic();
            assert!(
                heard.iter().any(|answer| answer.body.contains("Sits under")),
                "no answer holds what is beside the page"
            );
            assert!(!heard.iter().any(|answer| answer.body.contains("in private")), "a title was sent");
        },
    );
    step(client, "a person beside it is gone to", |client| {
        client.follow("Sam Roe");
        client.shows("With Sam Roe, Pat");
        client.has(path_of(), "/resources/sam-roe.md");
    });
    step(client, "six people and six mentions, then the rest", |client| {
        at(client, &web, "projects/pier.md", WORKED);
        for (list, more) in [(PEOPLE, "Show 2 more"), (MENTIONED, "Show 3 more")] {
            client.has(count_of(list), 6);
            client.click(more);
            client.gone(more);
        }
        client.has(count_of(PEOPLE), 8);
        client.has(count_of(MENTIONED), 9);
    });
    step(client, "a block with nothing is not there", |client| {
        at(client, &web, "projects/alone.md", "Its text.");
        client.has(headings(), Vec::<String>::new());
    });
}

#[test]
fn ac121a_ac138g_ac138h_each_kind_s_fields_and_people_and_a_review_s_name_are_told_by_the_server() {
    let s = store();
    s.series("n-abc123", "Pat and me", &["pat-doe", "sam-roe"]);
    s.write("resources/n-abc123/plan.md", &meeting_page("n-abc123", "2026-12-01"));
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\"]\n");
    s.person("pat-doe");
    let due = [("due", "2026-12-20")];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &due));
    s.write("resources/tides.md", &page("The tides", "resource", "active", "2026-12-01", &due));
    s.write("resources/chart.md", &page("The chart", "resource", "archived", "2026-12-01", &due));
    s.write("projects/keel.md", &page("The keel", "project", "done", "2026-12-01", &due));
    s.write("projects/boat.md", &project("The boat", &[("crew", "[[pat-doe]]")]));
    let secret = |tag: &str| fm("Pat in private", "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
    s.write("resources/n-abc124.md", &(secret("perf-review") + "\nOf [[route]].\n"));
    s.write("resources/kept.md", &(secret("evidence") + "\nOf [[route]].\n"));
    let fields = [("next", "Read [[n-abc124]]"), ("source", "[[kept]]"), ("summary", "After [[kept]]")];
    let route = project("Route planner", &fields) + "\nBy [[n-abc124]], [[kept#Part]] and [[pat-doe]].\n";
    s.write("projects/route.md", &route);
    s.write("projects/hub.md", &(project("The hub", &[]) + "\nIn [[kept]], of [[route]].\n"));
    s.write("projects/below.md", &(project("Below it", &[("parent", "[[kept]]")]) + "\nAfter it.\n"));
    s.write("log.md", "# Log\n\n- 2026-12-08 — [[route]] after [[n-abc124]]\n");
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &[]));
    let above_it = fm("Pat in private", "resource", "active", &["perf-review"], "parent: \"[[sail]]\"\n");
    s.write("resources/n-abc126.md", &above_it);
    s.write("projects/under.md", &project("Under it", &[("parent", "[[n-abc126]]")]));
    s.write("projects/own.md", &project("Own", &[("parent", "[[sail]]")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);

    let plan = app.page("resources/n-abc123/plan.md");
    let every = [
        ["kind", "resource"],
        ["status", "done"],
        ["owner", "me"],
        ["created", "2026-12-01"],
        ["updated", "2026-12-01"],
        ["parent", "n-abc123"],
        ["tags", "event"],
    ];
    assert_eq!(named(&plan["page"]["laid"]["plain"]["fields"]), every, "one kept with a meeting that is none");
    for (path, status, due) in [
        ("areas/sea.md", Some("Active"), Some("20 December")),
        ("resources/tides.md", Some("Active"), Some("20 December")),
        ("resources/chart.md", Some("Set aside"), None),
        ("projects/keel.md", None, None),
    ] {
        let details = named(&app.sheet(path)["details"]);
        assert!(!details.is_empty(), "{path}");
        let of = |name: &str| details.iter().find(|field| field[0] == name).map(|field| field[1].as_str());
        assert_eq!((of("Status"), of("Due")), (status, due), "{path}: {details:?}");
    }
    assert_eq!(near(&app.sheet("projects/boat.md")["people"]), [["pat-doe"]], "whom a field alone names");

    let route = app.sheet("projects/route.md");
    assert_eq!(said_of(&route["next"]["said"]), "Read n-abc124");
    assert_eq!(said_of(&route["summary"]["said"]), "After kept");
    assert_eq!(said_of(&route["body"]), "By n-abc124 , kept#Part and pat-doe .");
    assert_eq!(told(&route["history"]), ["8 December Route planner after n-abc124"]);
    assert_eq!(near(&route["mentions"]), [["The hub", "In kept, of Route planner."]]);
    assert!(named(&route["details"]).contains(&["Source".to_owned(), "kept".to_owned()]));
    let below = app.sheet("projects/below.md");
    assert_eq!(below["above"]["pages"], json!([{"path": "resources/kept.md", "title": "kept"}]));
    let sail = app.sheet("goals/sail.md");
    assert_eq!(
        under_it(&sail["work"], "rows"),
        [["Own"], ["Under it"]],
        "no review above it is named, nor the page it stands on"
    );
    for at in [
        "/api/page?path=projects/route.md",
        "/api/page?path=projects/below.md",
        "/api/page?path=goals/sail.md",
        "/api/list?of=projects",
        "/api/side",
        "/api/changes",
        "/api/day",
    ] {
        let answer = app.answer("GET", at, "");
        assert!(answer.status == 200 && !answer.body.contains("in private"), "{at}: {} {}", answer.status, answer.body);
    }
    assert!(app.get("/api/list?of=projects").to_string().contains("Under it"));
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

const PLACE: &str = "[scrollY, document.activeElement.textContent]";

#[track_caller]
fn left_by_keyboard(client: &mut Client, link: &str) -> Value {
    let of_the_link = waiting::named("link", link);
    client.focuses(&of_the_link);
    client.does("scrollBy(0, 40)");
    let left = client.waits_for(PLACE, &format!("below the top, on {link:?}"), |left| {
        left[0].as_f64().is_some_and(|y| y > 40.0) && left[1] == link
    });
    client.press_on(&of_the_link, "Enter");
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

const SHEETS: &str = "In the text.";

fn of(title: &str, kind: &str, status: &str, fields: &[(&str, &str)]) -> String {
    page(title, kind, status, "2026-11-01", fields) + "\nIn the text.\n"
}

#[test]
fn ac138a_what_to_know_of_each_page_and_the_pages_above_it_are_told_by_the_server() {
    let s = clean_store(NOW);
    let done = [("due", "2026-12-04"), ("finished", "2026-12-03"), ("parent", "[[sail]]")];
    s.write("areas/sea.md", &of("The sea", "area", "active", &[]));
    s.write("goals/sail.md", &of("Sail far", "goal", "blocked", &[("parent", "[[sea]]"), ("due", "2027-01-29")]));
    let fleet = [("parent", "[[sail]]"), ("due", "2026-12-04"), ("attention", "focus")];
    s.write("projects/fleet.md", &of("The fleet", "initiative", "planned", &fleet));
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
    let mut app = web.asked_by(&s);
    let sea = ("areas/sea.md", "The sea");
    let sail = ("goals/sail.md", "Sail far");
    let fleet = ("projects/fleet.md", "The fleet");
    let boat = ("projects/boat.md", "The boat");
    let old = WORKED;
    let (is_in, is_out) = (Some(true), Some(false));
    for (path, title, icon, over, facts, focus) in [
        (
            boat.0,
            boat.1,
            "Project",
            &[sea, sail, fleet][..],
            &["Active", "Due 20 December", "In focus", "Worked on yesterday"][..],
            is_in,
        ),
        (
            "projects/late.md",
            "The mast",
            "Project",
            &[sea, sail, fleet, boat],
            &["Active", "5 days late", "Worked on today"],
            is_out,
        ),
        (fleet.0, fleet.1, "Initiative", &[sea, sail], &["Not started", "5 days late", "In focus", old], is_in),
        ("goals/ebb.md", "The ebb", "Goal", &[], &["Active", "1 day late", "In focus", old], None),
        (sail.0, sail.1, "Goal", &[sea], &["Blocked", "Due 29 January 2027", old], None),
        ("projects/done.md", "The keel", "Project", &[sea, sail], &["Done", old], None),
        ("archive/aside.md", "The sloop", "Project", &[sea, sail], &["Set aside", old], None),
        (
            "projects/idea.md",
            "The jib",
            "Project",
            &[],
            &["Not started", "Due 9 December", "Worked on yesterday"],
            is_out,
        ),
        (sea.0, sea.1, "Area", &[], &["Changed today"], None),
        ("resources/tides.md", "The tides", "Reference", &[], &["Reference", "Changed 3 days ago"], None),
        ("mocs/ports.md", "The ports", "Map", &[], &["Changed 8 days ago"], None),
        ("resources/yard.md", "The yard", "Organisation", &[], &["Changed 8 days ago"], None),
        ("resources/fair.md", "The fair", "Event", &[], &["Changed 8 days ago"], None),
        ("raw/notes.md", "notes", "File", &[], &[], None),
    ] {
        assert_eq!(app.page(path)["page"]["title"], title, "{path}");
        let sheet = app.sheet(path);
        let over: Vec<_> = over.iter().map(|(path, title)| json!({"path": path, "title": title})).collect();
        assert_eq!(sheet["above"]["pages"], json!(over), "{path}");
        let told: Vec<String> = rows_of(&sheet["facts"]).iter().map(|fact| said_of(&fact["said"])).collect();
        assert_eq!(told, facts, "{path}");
        assert_eq!(sheet["named"], icon, "{path}");
        assert_eq!(sheet["change"]["open"]["focus"].as_bool(), focus, "whether {path} is offered the focus");
    }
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

fn plain_facts(title: &str) -> Reading<Vec<String>> {
    under(title).map(|mut said| {
        let sheet = said.iter().position(|text| text.contains("ext step") || text == SHEETS);
        said.truncate(sheet.unwrap_or(said.len()));
        said
    })
}

#[test]
fn ac138a_ac138c_a_sheet_has_what_to_know_of_its_page_then_the_next_step_the_summary_and_its_sections() {
    let s = store();
    s.write("areas/sea.md", &of("The sea", "area", "active", &[]));
    s.write("goals/sail.md", &of("Sail far", "goal", "blocked", &[("parent", "[[sea]]"), ("due", "2027-01-29")]));
    s.write("projects/fleet.md", &of("The fleet", "initiative", "planned", &[("parent", "[[sail]]")]));
    let boat = [("parent", "[[fleet]]"), ("due", "2026-12-20"), ("attention", "focus")];
    s.write("projects/boat.md", &of("The boat", "project", "active", &boat));
    s.write("projects/late.md", &of("The mast", "project", "active", &[("due", "2026-12-04"), ("parent", "[[boat]]")]));
    s.write("projects/done.md", &of("The keel", "project", "done", &[("parent", "[[sail]]")]));
    s.write("resources/tides.md", &of("The tides", "resource", "active", &[]));
    s.write("raw/notes.md", "In the text.\n");
    let fields = [("next", "Call [[harbour]]"), ("summary", "The way there, by night")];
    let body =
        "\nOpening words.\n\n## How\n\nSlowly.\n\n## Nothing yet\n\n## Why\n\n### Because\n\n## Nothing at the end\n";
    s.write("projects/route.md", &(project("Route planner", &fields) + body));
    s.write("projects/harbour.md", &project("The harbour", &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let worked = "Worked on 38 days ago";
    let (sea, sail) = (["The sea", "/areas/sea.md"], ["Sail far", "/goals/sail.md"]);
    let (fleet, boat) = (["The fleet", "/projects/fleet.md"], ["The boat", "/projects/boat.md"]);
    let is_headed = |client: &mut Client, title: &str, icon: &str, over: &[[&str; 2]], facts: &[&str]| {
        client.has(heading(), json!([title]));
        client.has(above().called(title), json!(over));
        client.has(plain_facts(title), facts);
        let named = format!(
            "[...document.querySelectorAll('main [role=img][aria-label=\"{icon}\"]')].filter((at) => at.checkVisibility()).length"
        );
        client.has(script(&named).called(format!("the icon of {title}")), 1);
    };

    step(client, "the day", |client| the_day(client, &web));
    step(client, "a project in focus with a due date, under three pages", |client| {
        at(client, &web, "projects/boat.md", worked);
        is_headed(
            client,
            "The boat",
            "Project",
            &[sea, sail, fleet],
            &["Active", "Due 20 December", "In focus", worked],
        );
    });
    step(client, "to one of the pages above it: blocked, with no focus to give", |client| {
        client.follow("Sail far");
        client.shows("Due 29 January 2027");
        client.has(path_of(), "/goals/sail.md");
        is_headed(client, "Sail far", "Goal", &[sea], &["Blocked", "Due 29 January 2027", worked]);
    });
    step(client, "a late one that can be put in focus, with no next step", |client| {
        at(client, &web, "projects/late.md", worked);
        is_headed(
            client,
            "The mast",
            "Project",
            &[sea, sail, fleet, boat],
            &["Active", "5 days late", "Put in focus", worked],
        );
        tells(client, &["No next step is set"]);
        never_says(client, "No next step is set", &["Next step"]);
    });
    step(client, "a finished one, which has none", |client| {
        at(client, &web, "projects/done.md", worked);
        is_headed(client, "The keel", "Project", &[sea, sail], &["Done", worked]);
        never_says(client, "The keel", &["ext step"]);
    });
    step(client, "a page that is no work, and a file that is no page", |client| {
        at(client, &web, "resources/tides.md", "Changed 38 days ago");
        is_headed(client, "The tides", "Reference", &[], &["Reference", "Changed 38 days ago"]);
        at(client, &web, "raw/notes.md", SHEETS);
        is_headed(client, "notes", "File", &[], &[]);
    });
    step(
        client,
        "the next step, the summary, the text and the sections that hold something, in this order",
        |client| {
            at(client, &web, "projects/route.md", WORKED);
            in_order(
                client,
                &[
                    WORKED,
                    "Next step",
                    "Call",
                    "The harbour",
                    "The way there, by night",
                    "Opening words.",
                    "How",
                    "Slowly.",
                    "Why",
                    "Because",
                ],
            );
            client.has(first_headings(2), ["How", "Why"]);
            client.has(bar(), ["How", "Why"]);
            never_says(client, "Slowly.", &["Nothing"]);
        },
    );
}

fn chapters(names: &[&str]) -> String {
    let words: String = (1..=30).map(|n| format!("Line {n} of it.\n\n")).collect();
    names.iter().map(|name| format!("\n## {name}\n\n{words}")).collect()
}

const TOP_OF: &str = "(name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
    .getBoundingClientRect().top";

#[test]
fn ac138b_ac138i_a_bar_goes_to_each_section_and_marks_the_one_being_read_and_back_returns_where_it_was_left() {
    let s = store();
    let route = project("Route planner", &[]);
    let names = ["Why it is", "How it goes", "What is left"];
    s.write("projects/route.md", &(route + &chapters(&names)));
    s.write("projects/one.md", &(project("One section", &[]) + "\nOpening words.\n\n## Why it is\n\nBecause.\n"));
    s.write("projects/two.md", &(project("Two sections", &[]) + "\n## Why it is\n\nBecause.\n"));
    s.write("log.md", "# Log\n\n- 2026-12-08 — began [[two]]\n");
    let long = "What was asked of the harbour master on the first morning of the winter crossing";
    s.write("projects/long.md", &(project("Route", &[]) + &chapters(&["First", long, "Third"])));
    let items: String = (1..=30).map(|n| format!("- Item {n}\n")).collect();
    let body = format!("\n## All of them\n\n{items}\n{}\nThen [[hub]].\n", chapters(&["More"]));
    s.write("projects/left.md", &(project("Left below", &[]) + &body));
    s.write("projects/hub.md", &(project("The hub", &[]) + "\nIts text.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(client, "a name for each section, the first being read", |client| {
        at(client, &web, "projects/route.md", WORKED);
        client.does("globalThis.neverReloaded = true");
        client.has(first_headings(3), names);
        client.has(bar(), names);
        being_read(client, "Why it is");
    });
    step(client, "each is gone to on the page itself", |client| {
        for name in ["What is left", "How it goes"] {
            client.follow(name);
            being_read(client, name);
            client.until(&format!("(({TOP_OF})({name:?}) >= 48) && (({TOP_OF})({name:?}) < innerHeight / 2)"));
            client.has(path_of(), "/projects/route.md");
        }
    });
    step(client, "what is scrolled to is marked", |client| {
        client.does(&format!("scrollBy(0, ({TOP_OF})('What is left') - 100)"));
        being_read(client, "What is left");
        client.does("scrollTo(0, 0)");
        being_read(client, "Why it is");
        client.has("globalThis.neverReloaded === true", true);
    });
    step(client, "a long name is cut short, and none moves when another is read", |client| {
        at(client, &web, "projects/long.md", "Line 1 of it.");
        let cut = "What was asked of the harbour master on the first morning of…";
        client.has(bar(), ["First", cut, "Third"]);
        let whole =
            script(&format!("{BAR}.map((at) => [at.title, at.ariaLabel])")).called("the whole of a name that is cut");
        client.has(whole, json!([["", null], [long, long], ["", null]]));
        assert_eq!(client.violations(), json!([]));
        let lefts = format!("{BAR}.map((at) => at.getBoundingClientRect().left)");
        being_read(client, "First");
        let before = client.waits_for(&lefts, "three places, each past the one before", |lefts| {
            let lefts: Vec<_> = rows_of(lefts).iter().filter_map(Value::as_f64).collect();
            lefts.len() == 3 && lefts.is_sorted_by(|one, next| one < next)
        });
        client.does(&format!("{BAR}[1].click()"));
        being_read(client, cut);
        #[expect(
            clippy::disallowed_methods,
            reason = "the other is told as the one read, and none may have moved as it was"
        )]
        let after = client.eval(&lefts);
        assert_eq!(after, before);
        client.has(first_headings(3), ["First", long, "Third"]);
    });
    step(client, "the history is a section of the bar", |client| {
        at(client, &web, "projects/two.md", WORKED);
        client.has(bar(), ["Why it is", HISTORY]);
        client.follow(HISTORY);
        being_read(client, HISTORY);
    });
    step(client, "one section needs no bar", |client| {
        at(client, &web, "projects/one.md", WORKED);
        let named = "[...document.querySelectorAll('main nav')].some((at) => at.textContent.includes('Why it is'))";
        client.has(named, false);
    });
    step(client, "back returns to a page where it was left, with what was opened of it", |client| {
        at(client, &web, "projects/left.md", WORKED);
        client.click("Show 18 more");
        client.shows("Item 30");
        let left = left_by_keyboard(client, "The hub");
        client.shows("Its text.");
        client.back();
        client.shows("Item 30");
        client.has(PLACE, left);
    });
}

const NAMED: &str = "nav[aria-label=\"Sections\"]";

const STANDING: &str = "[...document.querySelectorAll('nav[aria-label=\"Sections\"] a')].filter((at) => {
    if (!at.checkVisibility({ visibilityProperty: true })) return false;
    const [link, bar] = [at, at.closest('nav')].map((one) => one.getBoundingClientRect());
    return link.left >= bar.left - 1 && link.right <= bar.right + 1 && link.top >= bar.top && link.bottom <= bar.bottom;
})";

const ROOM_LEFT: &str = "(() => {
    const bar = document.querySelector('nav[aria-label=\"Sections\"]');
    const box = (at) => at.getBoundingClientRect();
    const links = [...bar.querySelectorAll('a')];
    const standing = links.filter((at) => at.checkVisibility({ visibilityProperty: true }));
    const next = links[standing.length];
    return box(bar.querySelector('button')).left - box(standing.at(-1)).right - box(next).width;
})()";

fn in_the_bar() -> Reading<Vec<String>> {
    texts(&format!("({STANDING}).map((at) => at.textContent)")).called("the names in the bar")
}

#[track_caller]
fn all_stand_in_the_bar(client: &mut Client, names: &[&str], when: &str) {
    client.stands_still();
    client.has(in_the_bar().called(when), names);
    let more = format!("[...document.querySelectorAll('{NAMED} button')].some((at) => at.checkVisibility())");
    client.has(script(&more).called(format!("{when}: no More")), false);
}

#[track_caller]
fn the_rest_are_in_more(client: &mut Client, names: &[&str], when: &str) {
    client.stands_still();
    let filled = script(&format!("[({STANDING}).map((at) => at.textContent), {ROOM_LEFT}]"))
        .map(|read| serde_json::from_value::<(Vec<String>, f64)>(read).expect("the names in the bar and the room left"))
        .called(format!("{when}: the names in the bar, and the room beside the last"));
    let (stand, _) =
        client.waits_for(filled, "some of them, with no room for the first link in More", |(stand, left)| {
            !stand.is_empty() && stand.len() < names.len() && *left < 24.0
        });
    client.does(&format!("document.querySelector('{NAMED} button').click()"));
    let rest =
        texts("[...document.querySelectorAll('[role=menu] [role=menuitem]')].map((at) => at.textContent.trim())");
    client
        .has(rest.map(move |rest| [stand.clone(), rest].concat()).called(format!("{when}: the bar, then More")), names);
    client.press_on(&waiting::at("[role=menu]"), "Escape");
    client.until("document.querySelector('[role=menu]') === null");
}

#[test]
fn ac197a_section_links_that_fit_all_stand_in_their_bar_and_the_rest_are_in_more() {
    let s = store();
    let names = ["Why it is", "How it goes", "What is left", "Milestones", "Decisions", "Current state", "Costs"];
    let more = [&names[..], &["What the harbour asked"]].concat();
    s.write("projects/route.md", &(project("Route planner", &[]) + &chapters(&names)));
    s.write("projects/long.md", &(project("Long planner", &[]) + &chapters(&more)));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "wide, they all stand in it", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows(TODAY);
        at(client, &web, "projects/route.md", WORKED);
        all_stand_in_the_bar(client, &names, "at 1440");
    });
    step(client, "and once the window went to 760 px, where they fit", |client| {
        client.resize(760, 900);
        all_stand_in_the_bar(client, &names, "from 1440 to 760");
    });
    step(client, "narrower they do not fit, and the rest are in More until they do", |client| {
        client.resize(560, 900);
        the_rest_are_in_more(client, &names, "at 560");
        client.focuses(&waiting::named("link", names[0]));
        client.resize(760, 900);
        all_stand_in_the_bar(client, &names, "from 560 to 760");
        client.is_focused(&waiting::named("link", names[0]));
    });
    step(client, "with one that does not fit at 760 px the rest are in More, until it is taken out", |client| {
        at(client, &web, "projects/long.md", WORKED);
        the_rest_are_in_more(client, &more, "one too many");
        s.write("projects/long.md", &(project("Long planner", &[]) + &chapters(&names)));
        client.until(&format!("document.querySelectorAll('{NAMED} a').length === {}", names.len()));
        all_stand_in_the_bar(client, &names, "with one fewer");
    });
}

const STEPS: &str = "(() => {
    const named = (list) => document.getElementById(list.getAttribute('aria-labelledby'))?.textContent;
    const list = [...document.querySelectorAll('main ol')].find((at) => named(at) === 'Milestones');
    return [...list.children].map((at) => [at.ariaCurrent === 'step', at.querySelector('[aria-label=Reached]') !== null]);
})()";

const MILESTONES: &str = "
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

const PARTED: &str = "\n# Part one\n\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-20 — two\n  - [ ] 2026-12-12 — nested\n\n\
                      1. [ ] counted nowhere\n\n# Part two\n\n## Numbered\n\nText.\n";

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

const LOGGED: &str = "# Log\n\n- 2026-12-05 — [[projects/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n\
                      - 2026-12-06 — [[p]] sailed by [[q|there]]\n- 2026-12-04 — caulked [[p]]\n\
                      - 2026-12-03 — [[bare]]: begun with [[other]]\n";

#[test]
fn ac138d_ac138e_milestones_decisions_long_lists_and_the_history_are_drawn_a_few_at_first_then_the_rest() {
    let s = store();
    s.write("projects/steps.md", &(project("Route planner", &[]) + MILESTONES));
    s.write("projects/hub.md", &project("the plan", &[]));
    let many: String = (10..=24).map(|day| format!("- [ ] 2026-12-{day} — Step {day}\n")).collect();
    s.write("projects/many.md", &(project("Many steps", &[]) + "\n## Milestones\n\n" + &many));
    s.write("goals/parted.md", &(page("Route", "goal", "active", "2026-12-01", &[("due", "soon")]) + PARTED));
    let few = DECIDED.replace("\n### Hire one — 2025-11-01\n", "");
    s.write("projects/few.md", &(project("Few", &[]) + &few));
    let ahead = "\n### Still ahead — 2026-12-31\n\n## Next one\n\nText.\n";
    s.write("projects/decided.md", &(project("Decided", &[]) + DECIDED + ahead));
    let bullets = |from: usize, to: usize| (from..=to).map(|n| format!("- Item {n}\n")).collect::<String>();
    let numbered: String = (3..=16).map(|n| format!("{n}. Turn {n}\n")).collect();
    let body =
        format!("\n## Current state\n\n{}\n\nThen\n\n{numbered}\n\n## Whole\n\n{}", bullets(1, 13), bullets(21, 32));
    s.write("projects/state.md", &(project("The state", &[("verified", "2026-12-02")]) + &body));
    s.write("projects/p.md", &(project("The boat", &[]) + "\nIts text.\n"));
    s.write("projects/q.md", &project("Elsewhere", &[]));
    s.write("log.md", LOGGED);
    s.write(
        "log-archive/2025.md",
        "- 2025-03-01 — began [[p]]\n- 2025-02-01 — drew [[p]]\n- 2025-01-05 — thought of [[p]]\n",
    );
    let web = s.serve(&[]);
    let client = &mut s.client();
    let read = |ahead: &[&str], after: &[&str]| -> Vec<String> {
        let table = ["Read a", "table", "by hand", "2 December", "The rewrite should not wait.", "And a list"];
        let whole =
            [&["Written as we go."][..], ahead, &["Rewrite, do not patch", "8 December"], &table, after].concat();
        whole.into_iter().map(str::to_owned).collect()
    };
    let (odd, buy, hire) =
        (["Ask the port", "It has no date."], ["Buy one", "20 November"], ["Hire one", "1 November 2025"]);
    let patch = ["Patch the old solver", "11 November", "The patch was small."];

    step(client, "the day", |client| the_day(client, &web));
    step(client, "milestones are a line of steps with the next one marked and their dates at the right", |client| {
        at(client, &web, "projects/steps.md", "1 of 5 reached");
        client.has(
            joined("Milestones"),
            [
                "Two ships in one berth 20 November",
                "Tides in the plan 12 January 2027",
                "The bell 20 December",
                "by the way, bring rope",
                "Without a date",
                "2026-13-01 — No such day",
            ],
        );
        let is = |next: bool, reached: bool| json!([next, reached]);
        let marked =
            [is(false, true), is(false, false), is(true, false), is(false, false), is(false, false), is(false, false)];
        client.has(STEPS, json!(marked));
        in_order(
            client,
            &["Milestones", "1 of 5 reached", "Set with the crew.", "Two ships in", "And that is all.", "Later"],
        );
        client.has(under("Later"), ["2026-12-10 — not a milestone"]);
        let right = "(() => {
            const at = (says) => [...document.querySelectorAll('main li *')].findLast((at) => at.textContent.trim() === says)
                .getBoundingClientRect();
            return at('20 December').left > at('The bell').right && at('20 December').right === at('12 January 2027').right;
        })()";
        client.has(script(right).called("the dates stand at the right"), true);
    });
    step(client, "twelve steps, then the rest", |client| {
        at(client, &web, "projects/many.md", "0 of 15 reached");
        client.has(count_of("Milestones"), 12);
        client.click("Show 3 more");
        client.shows("Step 24");
        client.has(count_of("Milestones"), 15);
    });
    step(client, "nothing is lost where the sections and the steps are not the usual ones", |client| {
        at(client, &web, "goals/parted.md", "1 of 3 reached");
        client.has(first_headings(4), ["Part one", "Milestones", "Part two", "Numbered"]);
        client.has(
            script(STEPS).called("the step that holds the next is the next"),
            json!([[false, true], [true, false]]),
        );
        client.shows("counted nowhere");
        client.waits_for(fields(), "with a date that is none as it is", |fields| {
            rows_of(fields).contains(&json!(["Due", "soon"]))
        });
    });
    step(client, "decisions stand newest first, and what was struck after as many as were before it", |client| {
        at(client, &web, "projects/few.md", WORKED);
        client.has(under("Decisions"), read(&[], &[&buy[..], &odd, &patch].concat()));
        let struck = "[...document.querySelectorAll('main del')].map((at) => at.textContent)";
        client.has(struck, json!(["Buy one", "Patch the old solver"]));
    });
    step(client, "five decisions, then the rest", |client| {
        at(client, &web, "projects/decided.md", WORKED);
        let ahead = ["Still ahead", "31 December"];
        let five = read(&ahead, &[&odd[..], &hire, &buy].concat());
        client.has(under("Decisions"), [&five[..], &["Show 1 more".to_owned()]].concat());
        client.click("Show 1 more");
        client.shows("Patch the old solver");
        client.has(under("Decisions"), read(&ahead, &[&odd[..], &hire, &buy, &patch].concat()));
        client.has(under("Next one"), ["Text."]);
    });
    step(client, "twelve items of each list, then the rest, and the date it was verified beside the state", |client| {
        at(client, &web, "projects/state.md", WORKED);
        let so_many = |of: &[String], named: &str| of.iter().filter(|text| text.starts_with(named)).count();
        client.waits_for(under("Current state"), "its date, then 12 items and 12 turns", |state| {
            state.first().is_some_and(|first| first == "Checked 2 December")
                && (so_many(state, "Item"), so_many(state, "Turn")) == (12, 12)
        });
        client.waits_for(under("Whole"), "12 items, and no more to show", |whole| {
            (so_many(whole, "Item"), so_many(whole, "Show")) == (12, 0)
        });
        client.waits_for(fields(), "some, without the date that is said once", |fields| {
            !rows_of(fields).is_empty() && !fields.to_string().contains("Last checked")
        });
        client.click("Show 1 more");
        client.shows("Item 13");
        client.click("Show 2 more");
        client.shows("Turn 16");
        client.waits_for(under("Current state"), "13 items, 14 turns, and no more to show", |state| {
            (so_many(state, "Item"), so_many(state, "Turn"), so_many(state, "Show")) == (13, 14, 0)
        });
        client.has("[...document.querySelectorAll('main ol')].map((at) => at.start)", json!([3]));
    });
    step(client, "the lines of the log, newest first, five then the rest", |client| {
        at(client, &web, "projects/p.md", "Its text.");
        let mut history = [
            "8 December moved The boat past Elsewhere",
            "6 December The boat sailed by there",
            "5 December The boat",
            "4 December caulked The boat",
            "1 March 2025 began The boat",
        ]
        .to_vec();
        client.has(joined(HISTORY), history.clone());
        client.click("Show 2 more");
        client.shows("thought of");
        history.extend(["1 February 2025 drew The boat", "5 January 2025 thought of The boat"]);
        client.has(joined(HISTORY), history);
    });
    step(client, "to a page a line of it names", |client| {
        client.follow("Elsewhere");
        client.shows(WORKED);
        client.has(path_of(), "/projects/q.md");
        client.has(joined(HISTORY), ["8 December moved The boat past Elsewhere"]);
    });
}

fn decisions(of: &[Value]) -> Vec<(bool, String)> {
    let told = |piece: &Value| {
        let held = rows_of(&piece["holds"]);
        let day = piece["at"]["said"].as_str().map(str::to_owned);
        let title = words(&held[0]).into_iter().chain(day).chain(held[1..].iter().flat_map(words));
        (piece["struck"] == true, title.collect::<Vec<_>>().join(" "))
    };
    of.iter().map(told).collect()
}

#[test]
fn ac138d_ac138e_what_is_not_the_usual_in_decisions_steps_fields_and_the_log_is_kept_by_the_server() {
    let s = store();
    let body = "\n## Decisions\n\n### Go by land — 2026-11-01\n\n### Go by air — 2026-13-01\n\nIt has no such month.\n\n\
                ### ~~Row~~ Sail — 2026-12-02\n\n### ~~Swim~~ — 2026-12-05\n";
    s.write("projects/odd.md", &(project("Route planner", &[]) + body));
    let none = project("Not told", &[("verified", "2026-12-02")]) + "\n## Current state\n\n## Why\n\nSo.\n";
    s.write("projects/none.md", &none);
    let parted = page("Route", "goal", "active", "2026-12-01", &[("parent", "[[sail]]"), ("due", "soon")]) + PARTED;
    s.write("goals/parted.md", &parted);
    s.write("goals/sail.md", &page("Sail", "goal", "active", "2026-12-01", &[]));
    s.write("projects/bare.md", "Only words.\n");
    s.write("projects/other.md", &(project("Other", &[]) + "\nIt waits for [[bare]].\n"));
    s.write("log.md", LOGGED);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);

    let odd = decisions(&section(&app.sheet("projects/odd.md")["body"], "Decisions"));
    let order = [
        (false, "Row Sail 2 December"),
        (false, "Go by air — 2026-13-01"),
        (false, "It has no such month."),
        (false, "Go by land 1 November"),
        (true, "Swim 5 December"),
    ];
    assert_eq!(odd, order.map(|(struck, told)| (struck, told.to_owned())));
    let none = app.sheet("projects/none.md");
    assert_eq!(sections(&none["body"]), ["Why"]);
    assert!(!none.to_string().contains("Checked"), "{none}");
    assert!(named(&none["details"]).contains(&["Last checked".to_owned(), "2 December".to_owned()]));
    let sail = app.sheet("goals/sail.md");
    assert_eq!(
        under_it(&sail["work"], "rows"),
        [["Route", "1 of 3 milestones reached. Next: nested"]],
        "the same count"
    );
    let bare = app.sheet("projects/bare.md");
    assert_eq!(told(&bare["history"]), ["3 December begun with Other"]);
    assert_eq!(near(&bare["mentions"]), [["Other", "It waits for bare."]]);
}

fn parent(of: &str) -> (&str, &str) {
    ("parent", of)
}

#[test]
fn ac138f_the_work_under_a_goal_and_an_area_is_drawn_eight_rows_then_the_rest_then_the_finished() {
    let s = store();
    let under_sail = |fields: &[(&'static str, &'static str)]| [&[("parent", "[[sail]]")], fields].concat();
    let sail = page("Sail far", "goal", "active", "2026-12-01", &[("summary", "Out")]);
    s.write(
        "goals/sail.md",
        &(sail + "\n## Why\n\nSo.\n\n## Milestones\n\n- [ ] 2026-12-20 — off\n\n## Then\n\nMore.\n"),
    );
    let own = under_sail(&[("next", "Paint her"), ("due", "2026-12-20")]);
    s.write("projects/fleet.md", &page("The fleet", "initiative", "active", "2026-12-01", &own));
    s.write("projects/boat.md", &project("A boat of the fleet", &[parent("[[fleet]]")]));
    s.write("projects/oars.md", &project("The oars of that boat", &[parent("[[boat]]")]));
    s.write("projects/part.md", &page("A part done", "initiative", "done", "2026-12-01", &[parent("[[fleet]]")]));
    s.write("projects/rope.md", &project("Rope", &[parent("[[part]]")]));
    s.write("projects/late.md", &project("The mast", &under_sail(&[("next", "Buy tar"), ("due", "2026-12-04")])));
    s.write("projects/twin.md", &project("a second mast", &[parent("[[late]]")]));
    let blocked = under_sail(&[("next", "Ask the port"), ("due", "2026-12-20")]);
    s.write("projects/feed.md", &page("Berths", "project", "blocked", "2026-12-01", &blocked));
    let goal = page("Sail near", "goal", "active", "2026-12-01", &under_sail(&[]));
    s.write("goals/near.md", &(goal + "\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-30 — two\n"));
    s.write("projects/old.md", &page("The old one", "initiative", "done", "2026-12-01", &under_sail(&[])));
    s.write("projects/through.md", &project("Zinc", &[parent("[[old]]"), ("next", "Weigh it")]));
    s.write("projects/else.md", &project("Not hers", &[]));
    s.write("areas/coast.md", &page("The coast", "area", "active", "2026-12-01", &under_sail(&[])));

    s.write(
        "goals/bare.md",
        &(page("No steps", "goal", "active", "2026-12-01", &[]) + "\nIts text.\n\n## Why\n\nSo.\n"),
    );
    s.write("projects/bared.md", &project("Below", &[parent("[[bare]]"), ("next", "Go")]));
    for n in 1..=9 {
        s.write(&format!("projects/m{n}.md"), &project(&format!("More {n}"), &[parent("[[bare]]")]));
    }

    let line = "\n## The line\n\nHeld.\n";
    s.write("areas/sea.md", &(page("The sea", "area", "active", "2026-12-01", &[("summary", "Water")]) + line));
    s.write("areas/still.md", &(page("Still", "area", "active", "2026-12-01", &[]) + line));
    s.write("goals/tide.md", &page("Turn the tide", "goal", "active", "2026-12-01", &[parent("[[sea]]")]));
    s.write("projects/held.md", &project("Held by the goal", &[parent("[[tide]]")]));
    for n in 10..=19 {
        s.write(&format!("projects/p{n}.md"), &project(&format!("Errand {n}"), &[parent("[[sea]]"), ("next", "Go")]));
    }
    for (slug, status, over) in [("a", "done", "[[sea]]"), ("b", "archived", "[[sea]]"), ("c", "done", "[[tide]]")] {
        let title = format!("Past {slug}");
        s.write(&format!("projects/{slug}.md"), &page(&title, "project", status, "2026-11-01", &[parent(over)]));
    }
    s.write("resources/chart.md", &page("A chart", "resource", "archived", "2026-11-01", &[parent("[[sea]]")]));
    s.write("areas/shore.md", &page("The shore", "area", "active", "2026-10-01", &[]));
    for (slug, title, status, finished) in [
        ("past", "A past one", "done", Some("2026-10-02")),
        ("later", "B past one", "done", Some("2026-10-05")),
        ("aside", "C past one", "archived", Some("2026-10-04")),
        ("undated", "D past one", "done", None),
    ] {
        let finished = finished.map(|on| ("finished", on));
        let fields: Vec<_> = [parent("[[shore]]")].into_iter().chain(finished).collect();
        s.write(&format!("projects/{slug}.md"), &page(title, "project", status, "2026-10-01", &fields));
    }
    let web = s.serve(&[]);
    let client = &mut s.client();
    let titles = || items(OPEN).map(|rows| rows.iter().map(|row| row[0].clone()).collect::<Vec<_>>());
    let errands = |to: usize| (10..=to).map(|n| format!("Errand {n}")).collect::<Vec<_>>();

    step(client, "the day", |client| the_day(client, &web));
    step(
        client,
        "a goal has the open work under it that no other open goal or initiative holds, after its milestones",
        |client| {
            at(client, &web, "goals/sail.md", WORKED);
            let rows = [
                vec!["The mast", "Next: Buy tar", "5 days late"],
                vec!["Berths", "Blocked", "Next: Ask the port", "Due 20 December"],
                vec!["The fleet", "Next: Paint her", "Due 20 December"],
                vec!["a second mast", "Under The mast"],
                vec!["Sail near", "1 of 2 milestones reached. Next: two"],
                vec!["Zinc", "Next: Weigh it"],
            ];
            client.has(items(WORK), rows);
            client.has(first_headings(4), ["Why", "Milestones", WORK, "Then"]);
            client.has(bar(), ["Why", "Milestones", WORK, "Then"]);
            never_says(client, "Weigh it", &["finished"]);
        },
    );
    step(client, "a row opens its page, and a project has no such list", |client| {
        client
            .does("[...document.querySelectorAll('main a')].find((at) => at.pathname === '/projects/late.md').click()");
        client.shows("Buy tar");
        client.has(path_of(), "/projects/late.md");
        client.has(heading(), json!(["The mast"]));
        client.has(items(WORK), Vec::<Vec<String>>::new());
    });
    step(client, "with no milestones the work stands before the sections, eight rows then the rest", |client| {
        at(client, &web, "goals/bare.md", WORKED);
        client.has(first_headings(2), [WORK, "Why"]);
        in_order(client, &["Its text.", WORK, "Below", "Why"]);
        client.click("Show 2 more");
        client.shows("More 9");
        client.has(count_of(WORK), 10);
    });
    step(client, "an area has its open work first, eight rows then the rest", |client| {
        at(client, &web, "areas/sea.md", "Changed 8 days ago");
        client.has(first_headings(2), [OPEN, "The line"]);
        client.has(bar(), [OPEN, "The line"]);
        in_order(client, &["Water", OPEN, "Errand 10", "Show 3 more", "Show 3 finished", "The line", "Held."]);
        client.has(titles(), errands(17));
        client.click("Show 3 more");
        client.shows("Turn the tide");
        client.has(titles(), [errands(19), vec!["Turn the tide".to_owned()]].concat());
    });
    step(client, "then the finished", |client| {
        client.click("Show 3 finished");
        client.gone("Show 3 finished");
        client.has(
            titles().map(|titles| titles.into_iter().skip(11).collect::<Vec<_>>()),
            ["Past a", "Past b", "Past c"],
        );
    });
    step(client, "to a goal in it", |client| {
        client.follow("Turn the tide");
        client.shows(WORK);
    });
    step(client, "finished work shows alone, and says when it was done", |client| {
        at(client, &web, "areas/shore.md", OPEN);
        client.click("Show 4 finished");
        client.gone("Show 4 finished");
        let finished = [
            ["B past one", "Done 5 October"],
            ["C past one", "Set aside"],
            ["A past one", "Done 2 October"],
            ["D past one", "Done"],
        ];
        client.has(items(OPEN), finished);
    });
    step(client, "an area with none has no such list", |client| {
        at(client, &web, "areas/still.md", "Changed 8 days ago");
        never_says(client, "Changed 8 days ago", &[OPEN, "finished"]);
    });
}

#[test]
fn ac138f_which_work_is_under_a_page_and_what_its_rows_say_is_told_by_the_server() {
    let s = clean_store(NOW);
    let of = |title: &str, status: &str, fields: &[(&str, &str)]| {
        page(title, "project", status, "2026-10-01", &[&[("parent", "[[shore]]")], fields].concat())
    };
    s.write("areas/shore.md", &page("The shore", "area", "active", "2026-10-01", &[]));
    s.write("projects/b.md", &of("B quiet", "active", &[("next", "Ask again")]));
    s.commit_on("2026-10-01", "long ago");
    s.write("projects/a.md", &of("A calm one", "active", &[("next", "Go")]));
    s.write("projects/c.md", &of("C soon", "blocked", &[("next", "Wait"), ("due", "2026-12-20")]));
    s.write("projects/z.md", &of("Z late", "active", &[("next", "Hurry"), ("due", "2026-12-04")]));
    s.commit_on("2026-12-08", "lately");
    for (top, kind) in [("goals/sail.md", "goal"), ("areas/sea.md", "area")] {
        s.write(top, &page("The top", kind, "active", "2026-12-01", &[]));
        let top = if kind == "goal" { "sail" } else { "sea" };
        let (in_top, in_fleet, in_stuck) =
            (format!("[[{top}]]"), format!("[[fleet-{top}]]"), format!("[[stuck-{top}]]"));
        for (name, title, kind, status, over) in [
            ("whim", "A whim", "project", "idea", &in_top),
            ("plan", "Begun soon", "project", "planned", &in_top),
            ("fleet", "One day", "initiative", "planned", &in_top),
            ("stuck", "Stuck", "initiative", "blocked", &in_top),
            ("held", "Held by the planned", "project", "idea", &in_fleet),
            ("kept", "Held by the blocked", "project", "active", &in_stuck),
        ] {
            s.write(&format!("projects/{name}-{top}.md"), &page(title, kind, status, "2026-12-01", &[parent(over)]));
        }
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows = [
        vec!["Z late", "Next: Hurry", "5 days late"],
        vec!["C soon", "Blocked", "Next: Wait", "Due 20 December"],
        vec!["A calm one", "Next: Go"],
        vec!["B quiet", "Next: Ask again", "Quiet for 69 days"],
    ];
    assert_eq!(under_it(&app.sheet("areas/shore.md")["work"], "rows"), rows);
    for (path, list) in [("goals/sail.md", WORK), ("areas/sea.md", OPEN)] {
        let work = &app.sheet(path)["work"];
        assert_eq!(work["name"], list);
        assert_eq!(
            under_it(work, "rows"),
            [vec!["A whim"], vec!["Begun soon"], vec!["One day"], vec!["Stuck", "Blocked"]]
        );
        assert_eq!(under_it(work, "finished"), Vec::<Vec<String>>::new());
    }
}

const ONE_HELD: &str = "1 more is under the work above.";

const SIX_HELD: &str = "6 more are under the work above.";

fn holding() -> Sandbox {
    let s = store();
    for (top, path, kind) in [("sail", "goals/sail.md", "goal"), ("sea", "areas/sea.md", "area")] {
        s.write(path, &page(&format!("The {top}"), kind, "active", "2026-12-01", &[]));
        let [over, fleet, old, squad, wreck] =
            ["", "-fleet", "-old", "-squad", "-wreck"].map(|under| format!("[[{top}{under}]]"));
        for (slug, title, kind, status, over) in [
            ("fleet", "The fleet", "initiative", "planned", &over),
            ("boat", "A boat", "project", "active", &fleet),
            ("crew", "A crew", "project", "blocked", &fleet),
            ("whim", "A whim", "project", "idea", &fleet),
            ("squad", "A squadron", "initiative", "active", &fleet),
            ("dory", "A dory", "project", "active", &squad),
            ("wreck", "A wreck", "project", "done", &fleet),
            ("keel", "A keel", "project", "active", &wreck),
            ("old", "The old fleet", "initiative", "done", &over),
            ("raft", "A raft", "project", "active", &old),
        ] {
            s.write(&format!("projects/{top}-{slug}.md"), &page(title, kind, status, "2026-12-01", &[parent(over)]));
        }
        for n in 10..=17 {
            s.write(&format!("projects/{top}-{n}.md"), &project(&format!("Errand {n}"), &[parent(&over)]));
        }
    }
    for (path, kind) in [("goals/calm.md", "goal"), ("areas/bay.md", "area")] {
        s.write(path, &page("Calm water", kind, "active", "2026-12-01", &[]));
        let top = if kind == "goal" { "[[calm]]" } else { "[[bay]]" };
        s.write(&format!("projects/{kind}-flat.md"), &project("Flat", &[parent(top)]));
    }
    for (path, kind) in [("goals/lone.md", "goal"), ("areas/pond.md", "area")] {
        s.write(path, &page("One held", kind, "active", "2026-12-01", &[]));
        let (top, held_by) = if kind == "goal" { ("[[lone]]", "[[near-goal]]") } else { ("[[pond]]", "[[near-area]]") };
        s.write(&format!("goals/near-{kind}.md"), &page("Near", "goal", "active", "2026-12-01", &[parent(top)]));
        s.write(&format!("projects/{kind}-held.md"), &project("Held", &[parent(held_by)]));
    }
    s.write("areas/dry.md", &page("Dry land", "area", "active", "2026-12-01", &[]));
    s.write("projects/dug.md", &page("A well", "project", "done", "2026-12-01", &[parent("[[dry]]")]));
    s
}

#[test]
fn ac202a_the_work_under_a_page_is_counted_whole_as_the_list_of_areas_counts_it_and_says_how_many_it_does_not_list() {
    let s = holding();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (path, count, listed, held) in [
        ("goals/sail.md", 16, 10, json!(SIX_HELD)),
        ("areas/sea.md", 16, 10, json!(SIX_HELD)),
        ("goals/lone.md", 2, 1, json!(ONE_HELD)),
        ("areas/pond.md", 2, 1, json!(ONE_HELD)),
        ("goals/calm.md", 1, 1, Value::Null),
        ("areas/bay.md", 1, 1, Value::Null),
        ("areas/dry.md", 0, 0, Value::Null),
    ] {
        let work = &app.sheet(path)["work"];
        assert_eq!((&work["count"], &work["held"]), (&json!(count), &held), "{path}");
        assert_eq!(under_it(work, "rows").len(), listed, "{path}: the rows stay as they are");
    }
    let areas = app.get("/api/list?of=areas");
    let said: Vec<Vec<String>> =
        rows_of(&areas["list"]["groups"][0]["rows"]).iter().map(|of| row(&json!({"row": of}))).collect();
    assert_eq!(
        said,
        [["Calm water", "1 open"], ["Dry land", "0 open"], ["One held", "2 open"], ["The sea", "16 open"]]
    );
}

#[test]
fn ac202a_the_count_stands_beside_the_name_and_the_work_not_listed_is_told_between_the_open_rows_and_the_finished() {
    let s = holding();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(client, "an area's count is the one its list gave", |client| {
        at(client, &web, "lists/areas", "16 open");
        client.until(
            "[...document.querySelectorAll('main a')].filter((at) => at.checkVisibility() && at.pathname === '/areas/sea.md').map((at) => at.click()).length === 1",
        );
        client.shows(OPEN);
        in_order(client, &[OPEN, "16", "A raft", "Errand 16", "Show 2 more", SIX_HELD, "Show 2 finished"]);
    });
    step(client, "it stays between the open rows and the finished when these show", |client| {
        client.click("Show 2 finished");
        client.shows("A wreck");
        in_order(client, &[OPEN, "16", "Errand 16", "Show 2 more", SIX_HELD, "A wreck", "The old fleet"]);
        client.click("Show 2 more");
        client.shows("Errand 17");
        in_order(client, &[OPEN, "16", "Errand 17", "The fleet", SIX_HELD, "A wreck", "The old fleet"]);
    });
    step(client, "work written since is counted with no reload", |client| {
        s.write("projects/sea-dinghy.md", &project("A dinghy", &[parent("[[sea-fleet]]")]));
        client.shows("7 more are under the work above.");
        in_order(client, &[OPEN, "17"]);
    });
    step(client, "a goal says it after its rows", |client| {
        at(client, &web, "goals/lone.md", WORK);
        in_order(client, &[WORK, "2", "Near", ONE_HELD]);
    });
    step(client, "and nothing when every one is listed", |client| {
        at(client, &web, "goals/calm.md", WORK);
        in_order(client, &[WORK, "1", "Flat"]);
        never_says(client, "Flat", &["under the work above"]);
    });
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

#[test]
fn ac180b_ac197b_details_have_their_names_in_words_and_leave_out_what_is_said_above_them_and_an_owner_that_is_me() {
    let s = clean_store(NOW);
    let begun = "created: 2026-11-01\nupdated: 2026-12-01\n";
    let of =
        |kind: &str, fields: &str| format!("---\ntitle: One\nkind: {kind}\nstatus: active\n{fields}---\n\nIts text.\n");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows: [(&str, &str, &[[&str; 2]]); 7] = [
        ("project", "owner: me\n", &[["Created", "1 November"]]),
        ("project", "owner: me\nstarted: 2026-11-08\n", &[["Started", "8 November"]]),
        ("project", "owner: you\nstarted: 2026-11-08\n", &[["Owner", "you"], ["Started", "8 November"]]),
        ("area", "owner: me\n", &[["Status", "Active"], ["Created", "1 November"]]),
        ("project", "started:\n", &[["Created", "1 November"]]),
        (
            "project",
            "tags: [sea]\nverified: 2026-12-02\nstarted: 2026-11-08\n",
            &[["Last checked", "2 December"], ["Started", "8 November"], ["Tags", "sea"]],
        ),
        (
            "goal",
            "verified: 2026-12-01\nhorizon: year\n",
            &[["Created", "1 November"], ["Last checked", "1 December"], ["Time frame", "Year"]],
        ),
    ];
    for (kind, fields, details) in rows {
        s.write("projects/one.md", &of(kind, &format!("{begun}{fields}")));
        assert_eq!(named(&app.sheet("projects/one.md")["details"]), details, "{kind}: {fields}");
    }
    s.write("projects/one.md", &of("project", "owner: me\nupdated: 2026-12-01\n"));
    s.commit_on("2026-12-02", "one");
    let sheet = app.sheet("projects/one.md");
    assert_eq!(named(&sheet["details"]), Vec::<[String; 2]>::new());
    let facts: Vec<_> = rows_of(&sheet["facts"]).iter().map(|fact| said_of(&fact["said"])).collect();
    assert_eq!(facts, ["Active", "Worked on 7 days ago"], "what `updated` would say");
}

#[test]
fn ac180c_a_page_that_the_lists_of_work_show_is_not_among_those_that_mention_it() {
    let s = store();
    let says =
        |title: &str, fields: &[(&str, &str)], top: &str| project(title, fields) + &format!("\nPart of [[{top}]].\n");
    for (path, kind, top) in [("goals/sail.md", "goal", "sail"), ("areas/sea.md", "area", "sea")] {
        s.write(path, &page("The top", kind, "active", "2026-12-01", &[]));
        let link = format!("[[{top}]]");
        s.write(&format!("projects/{top}-a.md"), &says("Shown", &[("parent", &link)], top));
        s.write(&format!("projects/{top}-b.md"), &project("Shown and silent", &[("parent", &link)]));
        s.write(
            &format!("projects/{top}-c.md"),
            &says("Held by the shown", &[("parent", &format!("[[{top}-d]]"))], top),
        );
        s.write(
            &format!("projects/{top}-d.md"),
            &page("The fleet", "initiative", "active", "2026-12-01", &[("parent", &link)]),
        );
        let done = page("Finished", "project", "done", "2026-12-01", &[("parent", &link)]);
        s.write(&format!("projects/{top}-e.md"), &(done + &format!("\nPart of [[{top}]].\n")));
        s.write(&format!("projects/{top}-f.md"), &says("Elsewhere", &[], top));
        s.write(
            &format!("resources/{top}-g.md"),
            &page("A chart", "resource", "active", "2026-12-01", &[("parent", &link)]),
        );
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let part = "Part of The top.";
    let [chart, elsewhere, held] =
        [["A chart", "Sits under this page"], ["Elsewhere", part], ["Held by the shown", part]];
    for (path, mentions) in [
        ("areas/sea.md", &[chart, elsewhere, held][..]),
        ("goals/sail.md", &[chart, elsewhere, ["Finished", "Sits under this page"], held]),
    ] {
        let sheet = app.sheet(path);
        assert_eq!(under_it(&sheet["work"], "rows").len(), 3, "{path}");
        let mut told = near(&sheet["mentions"]);
        told.sort();
        assert_eq!(told, mentions, "{path}");
    }
}

const BAND_AND_SHEET: &str = "((says) => {
    const all = [...document.querySelectorAll('main *')].filter((at) => at.checkVisibility());
    let at = all.findLast((at) => at.textContent.trim() === says);
    const grounds = [];
    for (; grounds.length < 2; at = at.parentElement)
        if (getComputedStyle(at).backgroundColor !== 'rgba(0, 0, 0, 0)') grounds.push(at.getBoundingClientRect());
    const [band, sheet] = grounds;
    return [band.top - sheet.top, sheet.bottom - band.bottom].map(Math.round);
})";

#[test]
fn ac180d_a_sheet_with_nothing_but_its_band_ends_where_the_band_does() {
    let s = store();
    s.write("projects/bare.md", &project("Bare", &[]));
    s.write("projects/empty.md", &(project("Empty", &[("next", "Call the bank")]) + "\n## Why this exists\n"));
    s.write("resources/weekly.md", &series_page("Harbour weekly", &[], ""));
    s.write("resources/weekly/2026-12-20-weekly.md", &meeting_with("weekly", "2026-12-20", "planned", &[], &[]));
    s.write("projects/full.md", &(project("Full", &[("next", "Call the port")]) + "\nIts text.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(client, "nothing but that it has no next step", |client| {
        at(client, &web, "projects/bare.md", "No next step is set");
        client
            .has(script(&format!("{BAND_AND_SHEET}('No next step is set')")).called("its border alone"), json!([1, 1]));
    });
    step(client, "nothing but its next step, over a section with nothing in it", |client| {
        at(client, &web, "projects/empty.md", "Call the bank");
        client.has(script(&format!("{BAND_AND_SHEET}('Call the bank')")).called("its border alone"), json!([1, 1]));
    });
    step(client, "nothing but the next one of a regular meeting", |client| {
        at(client, &web, "resources/weekly.md", "Next meeting, in 11 days");
        client.has(
            script(&format!("{BAND_AND_SHEET}('Next meeting, in 11 days')")).called("its border alone"),
            json!([1, 1]),
        );
    });
    step(client, "with a text the sheet goes on under the band", |client| {
        at(client, &web, "projects/full.md", "Its text.");
        client.waits_for(
            &format!("{BAND_AND_SHEET}('Call the port')"),
            "the sheet's border above, and its text below",
            |lies| lies[0] == 1 && lies[1].as_i64() > Some(48),
        );
    });
}
