use std::collections::BTreeMap;

use serde_json::Value;

use crate::{Client, Heard, Sandbox};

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

pub const LISTS_WHAT_IS_ASKED: &str = "void (() => {
    globalThis.asked = [];
    const real = globalThis.fetch;
    globalThis.fetch = (at, given) => {
        globalThis.asked.push(at);
        return real(at, given);
    };
})()";

const TINT_OF: &str = "((of) => {
    let at = of;
    while (getComputedStyle(at).backgroundColor === 'rgba(0, 0, 0, 0)') at = at.parentElement;
    const pen = new OffscreenCanvas(1, 1).getContext('2d');
    pen.fillStyle = getComputedStyle(at).backgroundColor;
    pen.fillRect(0, 0, 1, 1);
    const [red, green, blue] = pen.getImageData(0, 0, 1, 1).data;
    return red > green && red > blue ? 'red' : green > red && green > blue ? 'green' : [red, green, blue].join(' ');
})";

const IS_WRITTEN_IN_RED: &str = "((of) => {
    const [red, green, blue] = getComputedStyle(of).color.match(/[\\d.]+/g).map(Number);
    return red > 2 * green && red > 2 * blue;
})";

const LAST_THAT_SAYS: &str = "((words) => {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const found = [];
    while (walker.nextNode()) if (walker.currentNode.textContent.includes(words)) found.push(walker.currentNode.parentElement);
    return found.at(-1);
})";

pub fn tint(client: &mut Client, words: &str) -> Value {
    client.eval(&format!("{TINT_OF}({LAST_THAT_SAYS}({words:?}))"))
}

pub fn is_written_in_red(client: &mut Client, words: &str) -> bool {
    client.eval(&format!("{IS_WRITTEN_IN_RED}({LAST_THAT_SAYS}({words:?}))")) == true
}

pub fn green_buttons(client: &mut Client) -> Vec<String> {
    let green = client.eval(&format!(
        "[...document.querySelectorAll('button')].filter((at) => at.checkVisibility() && {TINT_OF}(at) === 'green')
            .map((at) => at.textContent.trim())"
    ));
    green.as_array().expect("a list").iter().filter_map(|name| name.as_str()).map(str::to_owned).collect()
}

#[track_caller]
pub fn stopped(client: &mut Client, words: &[&str]) {
    for word in words {
        answers(client, word);
    }
    assert_eq!(tint(client, words[0]), "red", "{words:?}");
    assert!(!client.leaves().contains(&UNDO.to_owned()), "nothing was changed: {}", client.text());
}

#[track_caller]
pub fn done(client: &mut Client, words: &str) {
    answers(client, words);
    assert_eq!(tint(client, words), "green", "{words}");
}

pub const FOCUSED: &str = "document.activeElement?.textContent?.trim()";

#[track_caller]
pub fn tab_to(client: &mut Client, js: &str) {
    for _ in 0..80 {
        if client.eval(js) == true {
            return;
        }
        client.press("Tab");
    }
    panic!("the keyboard does not come to {js}: {}", client.text());
}

#[track_caller]
pub fn press_in(client: &mut Client, scope: &str, button: &str) {
    client.until(&format!(
        "[...document.querySelectorAll({scope:?} + ' button')].filter((at) => at.checkVisibility() && at.textContent.trim() === {button:?}
            && !at.matches(':disabled, [aria-disabled=true]')).map((at) => at.click()).length === 1"
    ));
}

pub fn asked(client: &mut Client, says: &str) -> Heard {
    let is_it = |heard: &Heard| {
        heard.method == "POST"
            && heard.posted.contains(says)
            && !["/api/page", "/api/find"].iter().any(|other| heard.url.contains(other))
    };
    client.traffic().into_iter().rfind(is_it).expect("the request that asked for it")
}

pub fn sent(heard: &Heard) -> Vec<(String, String)> {
    let kept = heard.sent.iter().filter(|(name, _)| !name.starts_with(':') && name != "content-length");
    kept.cloned().collect()
}

pub const FROM_ELSEWHERE: [(&str, &str); 3] =
    [("authorization", "Bearer 0000"), ("origin", "http://evil.example"), ("sec-fetch-site", "cross-site")];

#[track_caller]
pub fn refused(client: &mut Client, s: &Sandbox, heard: &Heard, bodies: &[(&str, &str)]) {
    let before = state(s);
    for (from, to) in bodies {
        let body = heard.posted.replacen(from, to, 1);
        assert_ne!(body, heard.posted, "the request holds {from}");
        let said = client.request_with(&heard.method, &heard.url, &sent(heard), &body).expect("an answer");
        assert!((400..500).contains(&said.status), "{body}: {} {}", said.status, said.body);
        assert_eq!(state(s), before, "{body}");
    }
    for (name, value) in FROM_ELSEWHERE {
        let mut headers: Vec<_> = sent(heard).into_iter().filter(|(k, _)| k != name).collect();
        headers.push((name.to_owned(), value.to_owned()));
        let said = client.request_with(&heard.method, &heard.url, &headers, &heard.posted).expect("an answer");
        assert_eq!((said.status, state(s)), (403, before.clone()), "{name}");
    }
}
