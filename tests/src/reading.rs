use serde_json::{Value, json};

use crate::waiting::{Reading, leaves, read_as, script, texts};
use crate::{Client, Sandbox, Serving, broken, undecided, waiting};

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

pub fn above() -> Reading<Value> {
    script(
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

pub fn under(heading: &str) -> Reading<Vec<String>> {
    texts(&format!("({UNDER})({heading:?})")).called(format!("under {heading:?}"))
}

pub const SESSIONS_OFF: &str = "Agent sessions are off";

pub fn headings() -> Reading<Vec<String>> {
    texts(
        "[...document.querySelectorAll('main h2')].filter((at) => at.checkVisibility() && at.clientWidth > 1)
            .map((at) => at.textContent)",
    )
    .map(|mut found| {
        found.pop_if(|last| last == SESSIONS_OFF);
        found
    })
}

pub const BAR: &str = "[...document.querySelectorAll('main nav')]
    .filter((at) => at.checkVisibility() && at.querySelector('a[aria-current]'))
    .flatMap((at) => [...at.querySelectorAll('a')])";

pub fn bar() -> Reading<Vec<String>> {
    texts(&format!("{BAR}.map((at) => at.textContent)"))
}

#[track_caller]
pub fn in_order(client: &mut Client, texts: &[&str]) {
    client.waits_for(leaves(), &format!("with {texts:?} in that order"), |leaves| {
        let mut rest = leaves.iter();
        texts.iter().all(|text| rest.any(|leaf| leaf == text))
    });
}

#[track_caller]
pub fn never_says(client: &mut Client, after: &str, words: &[&str]) {
    client.shows(after);
    #[expect(
        clippy::disallowed_methods,
        reason = "what each caller names is shown, and would have brought the words with it"
    )]
    let text = client.text();
    for word in words {
        assert!(!text.contains(word), "{word:?} in {text}");
    }
}

#[track_caller]
pub fn shuts_the_menu(client: &mut Client) {
    client.press_on(&waiting::at("[role=menu]"), "Escape");
    client.until("document.querySelector('[role=menu]') === null");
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

pub fn blocks(says: &str) -> Reading<Vec<String>> {
    texts(&format!("({BLOCKS})({says:?})"))
}

const LONG_LINES: &str = "(() => {
    const widest = (text) => {
        const lines = new Map();
        for (let at = 0; at < text.length; at++) {
            const range = document.createRange();
            range.setStart(text, at);
            range.setEnd(text, at + 1);
            const box = range.getBoundingClientRect();
            lines.set(box.top, (lines.get(box.top) ?? 0) + 1);
        }
        return Math.max(...lines.values());
    };
    const walk = document.createTreeWalker([...document.querySelectorAll('main')].find((at) => at.checkVisibility()), NodeFilter.SHOW_TEXT);
    const texts = [];
    while (walk.nextNode()) if (walk.currentNode.length > 80) texts.push(walk.currentNode);
    return texts.map((text) => [text.data.replace(/0{9,}.*$/s, ''), widest(text)]);
})()";

pub fn long_lines() -> Reading<Vec<(String, u64)>> {
    script(LONG_LINES).called("the long texts and their widest lines").map(read_as)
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
pub fn reads_well_but_for_its_segmented_control(client: &mut Client, what: &str, shape: (&str, u32)) {
    let audit = client.audit();
    let is_a_label_of_it =
        |at: &Value| at.as_str().is_some_and(|html| html.contains(" segmentedControl-text\" data-text="));
    let is_only_its_contrast = |rule: &&Value| {
        rule["id"] == "color-contrast" && rule["at"].as_array().expect("its places").iter().all(is_a_label_of_it)
    };
    let left = undecided(&audit);
    let left: Vec<_> = left.as_array().expect("a list").iter().filter(|rule| !is_only_its_contrast(rule)).collect();
    assert_eq!(left, Vec::<&Value>::new(), "{what}, in {} at {}", shape.0, shape.1);
    is_whole(client, &audit, what, shape);
    assert_eq!(client.complaints(), Vec::<String>::new(), "{what}, in {} at {}", shape.0, shape.1);
}

#[track_caller]
fn is_whole(client: &mut Client, audit: &Value, what: &str, (scheme, width): (&str, u32)) {
    assert_eq!(broken(audit), json!([]), "{what}, in {scheme} at {width}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    let seen = format!("{what}, in {scheme} at {width}");
    client.has(script(overflow).called(seen.as_str()), 0);
    let read_out =
        "[...document.querySelectorAll('live-region')].every((at) => at.getBoundingClientRect().height <= 1)";
    client.has(script(read_out).called(format!("{seen}: what is read out alone is not shown")), true);
}
