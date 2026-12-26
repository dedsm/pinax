use serde_json::{Value, json};

use crate::{Client, Sandbox, Serving, broken, undecided};

#[track_caller]
pub fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.shows("Wednesday 9 December");
    client
}

#[track_caller]
pub fn at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
}

pub fn above(client: &mut Client) -> Value {
    client.eval(
        "(() => {
            const title = [...document.querySelectorAll('h1')].find((at) => at.checkVisibility());
            const before = (at) => at.compareDocumentPosition(title) & Node.DOCUMENT_POSITION_FOLLOWING;
            return [...document.querySelectorAll('main a')]
                .filter((at) => at.checkVisibility() && before(at))
                .map((at) => [at.textContent, decodeURIComponent(at.pathname)]);
        })()",
    )
}

const UNDER: &str = "(name) => {
    const main = [...document.querySelectorAll('main')].find((at) => at.checkVisibility());
    const walker = document.createTreeWalker(main, NodeFilter.SHOW_TEXT);
    const found = [];
    let inside = false;
    while (walker.nextNode()) {
        const at = walker.currentNode.parentElement;
        const text = walker.currentNode.textContent.trim();
        const heading = at.closest('h1, h2');
        if (heading) inside = heading.textContent === name;
        else if (inside && text && at.checkVisibility()) found.push(text);
    }
    return found;
}";

fn texts(found: &Value) -> Vec<String> {
    found.as_array().expect("a list").iter().map(|text| text.as_str().expect("a text").to_owned()).collect()
}

pub fn under(client: &mut Client, heading: &str) -> Vec<String> {
    texts(&client.eval(&format!("({UNDER})({heading:?})")))
}

pub const SESSIONS_OFF: &str = "Agent sessions are off";

pub fn headings(client: &mut Client) -> Vec<String> {
    let mut found = texts(&client.eval(
        "[...document.querySelectorAll('main h2')].filter((at) => at.checkVisibility() && at.clientWidth > 1)
            .map((at) => at.textContent)",
    ));
    found.pop_if(|last| last == SESSIONS_OFF);
    found
}

pub const BAR: &str = "[...document.querySelectorAll('main nav')]
    .filter((at) => at.checkVisibility() && at.querySelector('a[aria-current]'))
    .flatMap((at) => [...at.querySelectorAll('a')])";

pub fn bar(client: &mut Client) -> Vec<String> {
    texts(&client.eval(&format!("{BAR}.map((at) => at.textContent)")))
}

#[track_caller]
pub fn in_order(client: &mut Client, texts: &[&str]) {
    let leaves = client.leaves();
    let mut from = 0;
    for text in texts {
        let found = leaves[from..].iter().position(|leaf| leaf == text);
        from += found.unwrap_or_else(|| panic!("no {text:?} after {:?} in {leaves:?}", &leaves[..from])) + 1;
    }
}

const BLOCKS: &str = "(says) => {
    const leaves = (at) => {
        const walker = document.createTreeWalker(at, NodeFilter.SHOW_TEXT);
        const found = [];
        while (walker.nextNode()) {
            const text = walker.currentNode.textContent.trim();
            if (text && walker.currentNode.parentElement.checkVisibility()) found.push([walker.currentNode, text]);
        }
        return found;
    };
    const offers = 'What it said before';
    return leaves(document.body).filter(([, text]) => text === says).map(([mark]) => {
        let block = mark.parentElement.closest('li, tr') ?? mark.parentElement;
        const words = () => leaves(block).filter(([node, text]) => node !== mark && text !== offers).map(([, text]) => text).join(' ');
        while (!words() && block !== document.body) block = block.parentElement;
        return words();
    });
}";

#[track_caller]
pub fn shows_a_block(client: &mut Client, says: &str) {
    client.until(&format!("({BLOCKS})({says:?}).length > 0"));
}

pub fn blocks(client: &mut Client, says: &str) -> Vec<String> {
    let found = client.eval(&format!("({BLOCKS})({says:?})"));
    found.as_array().expect("a list").iter().map(|text| text.as_str().expect("a text").to_owned()).collect()
}

pub const SHAPES: [(&str, u32); 2] = [("light", 1440), ("dark", 760)];

#[track_caller]
pub fn reads_well(client: &mut Client, what: &str, shape: (&str, u32)) {
    let audit = client.audit();
    assert_eq!(undecided(&audit), json!([]), "{what}, in {} at {}", shape.0, shape.1);
    is_whole(client, &audit, what, shape);
}

#[track_caller]
pub fn breaks_no_rule(client: &mut Client, what: &str, shape: (&str, u32)) {
    let audit = client.audit();
    is_whole(client, &audit, what, shape);
    assert_eq!(client.complaints(), Vec::<String>::new(), "{what}, in {} at {}", shape.0, shape.1);
}

#[track_caller]
fn is_whole(client: &mut Client, audit: &Value, what: &str, (scheme, width): (&str, u32)) {
    assert_eq!(broken(audit), json!([]), "{what}, in {scheme} at {width}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    assert_eq!(client.eval(overflow), 0, "{what}, in {scheme} at {width}");
    let read_out =
        "[...document.querySelectorAll('live-region')].every((at) => at.getBoundingClientRect().height <= 1)";
    assert_eq!(client.eval(read_out), true, "{what}, in {scheme} at {width}: what is read out alone is not shown");
}
