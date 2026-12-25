use std::collections::BTreeMap;

use serde_json::Value;

use crate::{Client, Sandbox};

pub const GENERATED: [&str; 3] = ["index.md", "mocs/people.md", "mocs/orgs.md"];

pub const UNDO: &str = "Undo";

pub fn commits(s: &Sandbox) -> usize {
    s.git(&["rev-list", "--count", "HEAD"]).ok().stdout.trim().parse().expect("a count")
}

pub fn message(s: &Sandbox) -> String {
    s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end().to_owned()
}

pub fn committed(s: &Sandbox, at: &str) -> String {
    s.git(&["show", "--textconv", at]).ok().stdout
}

pub fn touched(s: &Sandbox) -> Vec<String> {
    let names = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
    names.lines().filter(|name| !GENERATED.contains(name)).map(str::to_owned).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub head: String,
    pub index: String,
    pub files: BTreeMap<String, Vec<u8>>,
}

pub fn state(s: &Sandbox) -> State {
    State {
        head: s.git(&["rev-parse", "HEAD"]).ok().stdout,
        index: s.git(&["ls-files", "-s"]).ok().stdout,
        files: s.tree(),
    }
}

pub const SAID: &str =
    "[...document.querySelectorAll('[role=status], [role=alert], [aria-live]')].map((at) => at.textContent).join(' ')";

#[track_caller]
pub fn answers(client: &mut Client, words: &str) {
    client.shows(words);
    client.until(&format!("{SAID}.includes({words:?})"));
}

pub fn said(client: &mut Client) -> String {
    client.eval(SAID).as_str().expect("a text").to_owned()
}

const TINT: &str = "((words) => {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const found = [];
    while (walker.nextNode()) if (walker.currentNode.textContent.includes(words)) found.push(walker.currentNode.parentElement);
    let at = found.at(-1);
    while (getComputedStyle(at).backgroundColor === 'rgba(0, 0, 0, 0)') at = at.parentElement;
    const pen = new OffscreenCanvas(1, 1).getContext('2d');
    pen.fillStyle = getComputedStyle(at).backgroundColor;
    pen.fillRect(0, 0, 1, 1);
    const [red, green, blue] = pen.getImageData(0, 0, 1, 1).data;
    return red > green && red > blue ? 'red' : green > red && green > blue ? 'green' : [red, green, blue].join(' ');
})";

pub fn tint(client: &mut Client, words: &str) -> Value {
    client.eval(&format!("{TINT}({words:?})"))
}

#[track_caller]
pub fn stopped(client: &mut Client, words: &[&str]) {
    for word in words {
        answers(client, word);
    }
    assert_eq!(tint(client, words[0]), "red", "{words:?}");
    assert!(!client.leaves().contains(&UNDO.to_owned()), "nothing was changed: {}", client.text());
}
