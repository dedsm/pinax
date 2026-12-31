use crate::reading::headings;
use crate::waiting::{self, Reading, items, page_text, script, text_of};
use crate::workload::{page, project};
use crate::{Client, Sandbox, Serving, words};
use serde_json::Value;

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const TODAY: &str = "Wednesday 9 December";

pub const PEOPLE: &str = "People";

pub const MENTIONED: &str = "Mentioned in";

pub const HISTORY: &str = "History";

pub const OPEN: &str = "Open work";

pub const WORKED: &str = "Worked on 8 days ago";

pub fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

#[track_caller]
pub fn the_day(client: &mut Client, web: &Serving<'_>) {
    client.open(web.address());
    client.shows(TODAY);
}

pub fn path_of() -> Reading<String> {
    text_of("decodeURIComponent(location.pathname) + location.hash")
}

pub fn heading() -> Reading<Value> {
    script("[...document.querySelectorAll('h1')].filter((at) => at.checkVisibility()).map((at) => at.textContent)")
}

pub fn body(selector: &str, tells: &str) -> Reading<Value> {
    script(&format!(
        "[...document.querySelectorAll('{selector}')].filter((at) => at.checkVisibility() && !at.closest(':is(ul, \
         ol):is([aria-label], [aria-labelledby]), nav, header:not(main *) [href=\"/computer\"]')).map((at) => {tells})"
    ))
}

pub fn said(selector: &str) -> Reading<Value> {
    body(selector, "at.textContent.trim()")
}

#[track_caller]
pub fn tells(client: &mut Client, words: &[&str]) {
    for said in words {
        client.waits_for(page_text(), &format!("with {said:?}"), |text| text.contains(said));
    }
}

pub fn fields() -> Reading<Value> {
    body("dt", "[at.textContent, at.nextElementSibling.textContent]")
}

pub fn joined(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.iter().map(|leaves| leaves.join(" ")).collect())
}

pub fn count_of(list: &str) -> Reading<usize> {
    items(list).map(|rows| rows.len())
}

pub fn first_headings(count: usize) -> Reading<Vec<String>> {
    headings().map(move |names| names.into_iter().take(count).collect())
}

pub fn rows_of(of: &Value) -> &Vec<Value> {
    of.as_array().expect("a list")
}

pub fn said_of(of: &Value) -> String {
    words(of).join(" ")
}

pub fn named(fields: &Value) -> Vec<[String; 2]> {
    let text = |field: &Value| [field["name"].as_str().expect("a name").to_owned(), said_of(&field["value"])];
    rows_of(fields).iter().map(text).collect()
}

pub fn row(of: &Value) -> Vec<String> {
    let row = &of["row"];
    let said = [&row["title"], &row["blocked"], &row["line"], &row["at"]["said"]];
    said.into_iter().filter_map(Value::as_str).map(str::to_owned).collect()
}

pub fn under_it(work: &Value, rows: &str) -> Vec<Vec<String>> {
    rows_of(&work[rows]).iter().map(row).collect()
}

pub fn near(of: &Value) -> Vec<Vec<String>> {
    let said = |near: &Value| {
        [&near["page"]["title"], &near["said"]].into_iter().filter_map(Value::as_str).map(str::to_owned).collect()
    };
    rows_of(of).iter().map(said).collect()
}

pub fn told(history: &Value) -> Vec<String> {
    let line = |line: &Value| {
        let day = line["at"]["said"].as_str().unwrap_or_default();
        format!("{day} {}", said_of(&line["line"]))
    };
    rows_of(history).iter().map(line).collect()
}

fn heads(piece: &Value) -> bool {
    piece["is"] == "heading" && piece["level"].as_u64() < Some(3)
}

pub fn sections(body: &Value) -> Vec<String> {
    rows_of(body).iter().filter(|piece| heads(piece)).map(|head| said_of(&head["holds"])).collect()
}

pub fn section(body: &Value, name: &str) -> Vec<Value> {
    let of = rows_of(body).iter().skip_while(|piece| !heads(piece) || said_of(&piece["holds"]) != name);
    of.skip(1).take_while(|piece| !heads(piece)).cloned().collect()
}

pub const PLACE: &str = "[scrollY, document.activeElement.textContent]";

#[track_caller]
pub fn left_by_keyboard(client: &mut Client, link: &str) -> Value {
    let of_the_link = waiting::named("link", link);
    client.focuses(&of_the_link);
    client.does("scrollBy(0, 40)");
    let left = client.waits_for(PLACE, &format!("below the top, on {link:?}"), |left| {
        left[0].as_f64().is_some_and(|y| y > 40.0) && left[1] == link
    });
    client.press_on(&of_the_link, "Enter");
    left
}

pub const SHEETS: &str = "In the text.";

pub fn of(title: &str, kind: &str, status: &str, fields: &[(&str, &str)]) -> String {
    page(title, kind, status, "2026-11-01", fields) + "\nIn the text.\n"
}

pub fn chapters(names: &[&str]) -> String {
    let words: String = (1..=30).map(|n| format!("Line {n} of it.\n\n")).collect();
    names.iter().map(|name| format!("\n## {name}\n\n{words}")).collect()
}

pub const DECIDED: &str = "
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

pub const FIRST: &str = "projects/p1.md";

pub const OTHER: &str = "projects/p2.md";

pub fn counted_store(pages: usize) -> Sandbox {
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

pub fn rewritten(s: &Sandbox, path: &str, says: &str) {
    let text = s.read(path);
    let (head, _) = text.split_once("\n## One\n").expect("its section");
    s.write(path, &format!("{head}\n## One\n\n{says}\n"));
}

pub const PAGE_AT: &str = "/api/page?path=projects/p1.md";

pub const OTHER_AT: &str = "/api/page?path=projects/p2.md";

pub const LISTS: [&str; 2] = ["/api/list?of=projects", "/api/list?of=changed"];

pub const OPENED: [(&str, usize); 4] = [(PAGE_AT, 6), (OTHER_AT, 6), (LISTS[0], 4), (LISTS[1], 4)];

#[track_caller]
pub fn starts(s: &Sandbox, at_most: usize, what: &str, does: impl FnOnce()) -> (String, Vec<String>) {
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

pub const WORK: &str = "The work under it";

pub fn parent(of: &str) -> (&str, &str) {
    ("parent", of)
}

pub const ONE_HELD: &str = "1 more is under the work above.";

pub const SIX_HELD: &str = "6 more are under the work above.";

pub fn holding() -> Sandbox {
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

pub const PARTED: &str = "\n# Part one\n\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-20 — two\n  - [ ] 2026-12-12 — nested\n\n\
                      1. [ ] counted nowhere\n\n# Part two\n\n## Numbered\n\nText.\n";

pub const LOGGED: &str = "# Log\n\n- 2026-12-05 — [[projects/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n\
                      - 2026-12-06 — [[p]] sailed by [[q|there]]\n- 2026-12-04 — caulked [[p]]\n\
                      - 2026-12-03 — [[bare]]: begun with [[other]]\n";
