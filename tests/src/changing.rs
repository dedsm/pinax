use std::collections::BTreeMap;

use serde_json::Value;

use crate::waiting::{Reading, page_text, script, text_of, texts};
use crate::{Client, Heard, Sandbox, TASKS};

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

pub fn beside_the_tasks(s: &Sandbox) -> State {
    let State { index, mut files, .. } = state(s);
    let is_a_task_s = |path: &str| path.split('/').next() == Some(TASKS);
    files.retain(|path, _| !is_a_task_s(path));
    let kept = index.lines().filter(|line| line.split_once('\t').is_none_or(|(_, path)| !is_a_task_s(path)));
    State { head: String::new(), index: kept.collect::<Vec<_>>().join("\n"), files }
}

pub const SAID: &str =
    "[...document.querySelectorAll('[role=status], [role=alert], [aria-live]')].map((at) => at.textContent).join(' ')";

#[track_caller]
pub fn answers(client: &mut Client, words: &str) {
    client.shows(words);
    client.until(&format!("{SAID}.includes({words:?})"));
}

pub fn said() -> Reading<String> {
    text_of(SAID)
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
    const isRed = red - green > 4 * Math.abs(green - blue);
    const isBrown = red - green > 30 && green - blue > 30;
    return isRed ? 'red' : isBrown ? 'brown' : green > red && green > blue ? 'green' : [red, green, blue].join(' ');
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

pub fn tint(words: &str) -> Reading<Value> {
    script(&format!("{TINT_OF}({LAST_THAT_SAYS}({words:?}))")).called(format!("the colour under {words:?}"))
}

pub fn is_written_in_red(words: &str) -> Reading<Value> {
    let red = format!("{IS_WRITTEN_IN_RED}({LAST_THAT_SAYS}({words:?}))");
    script(&red).called(format!("whether {words:?} is written in red"))
}

pub fn main_buttons() -> Reading<Vec<String>> {
    texts(&format!(
        "[...document.querySelectorAll('button')].filter((at) => at.checkVisibility() && {TINT_OF}(at) === 'brown')
            .map((at) => at.textContent.trim())"
    ))
}

#[track_caller]
pub fn stopped(client: &mut Client, words: &[&str]) {
    for word in words {
        answers(client, word);
    }
    client.has(tint(words[0]), "red");
    #[expect(clippy::disallowed_methods, reason = "the answer is there, and an undo would have come with it")]
    let leaves = client.leaves();
    assert!(!leaves.contains(&UNDO.to_owned()), "nothing was changed: {leaves:?}");
}

#[track_caller]
pub fn done(client: &mut Client, words: &str) {
    answers(client, words);
    client.has(tint(words), "green");
}

pub const FOCUSED: &str = "document.activeElement?.textContent?.trim()";

#[track_caller]
pub fn tab_to(client: &mut Client, js: &str) {
    for _ in 0..80 {
        #[expect(
            clippy::disallowed_methods,
            reason = "the Tab before it was answered, and has moved the focus by then"
        )]
        let is_there = client.eval(js) == true;
        if is_there {
            return;
        }
        #[expect(clippy::disallowed_methods, reason = "a walk of the keyboard: Tab goes from wherever the focus is")]
        client.press("Tab");
    }
    let had = client.waits_for(page_text(), "anything", |_| true);
    panic!("the keyboard does not come to {js}: {had}")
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
    client.hears(&format!("a change that says {says:?}"), is_it)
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
