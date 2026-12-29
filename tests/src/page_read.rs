use crate::reading::headings;
use crate::waiting::{self, Reading, items, page_text, script, text_of};
use crate::workload::page;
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
         ol):is([aria-label], [aria-labelledby]), nav')).map((at) => {tells})"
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
