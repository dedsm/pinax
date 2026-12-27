use crate::waiting::script;
use crate::{Client, Run, Serving};

pub const NOBODY_ANSWERS: &[&str] = &["ERR_CONNECTION", "ERR_EMPTY_RESPONSE"];

pub(crate) struct Named(pub(crate) String);

impl Drop for Named {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("in the step: {}", self.0);
        }
    }
}

const STANDS: &str = "(() => {
    const page = document.documentElement;
    if (page.scrollWidth > page.clientWidth) return 'the page overflows sideways';
    if (document.querySelector('[role=dialog]')) return '';
    const seen = (at) => at.checkVisibility() && at.getBoundingClientRect().height > 1;
    const lines = [...document.querySelectorAll('[data-line], [data-news], [data-since]')].filter(seen);
    if (lines.length === 0) return '';
    const was = page.scrollTop;
    page.scrollTop = page.scrollHeight;
    const boxes = lines.map((at) => at.getBoundingClientRect());
    const read = [...document.querySelectorAll('main :is(h1, h2, p, li, button, a)')].filter((at) => seen(at) && !lines.some((line) => line.contains(at)));
    const end = Math.max(...read.filter((at) => !at.closest('[aria-label=\"Agent sessions\"]')).map((at) => at.getBoundingClientRect().bottom));
    const session = document.querySelector('[aria-label=\"Agent sessions\"]')?.getBoundingClientRect();
    page.scrollTop = was;
    if (boxes.some((line) => line.top < end)) return `a line at the foot covers the end of the page: ${Math.min(...boxes.map((line) => line.top))} < ${end}`;
    if (session && boxes.some((line) => line.right > session.left)) return 'a line at the foot covers the session';
    if (boxes.some((line) => line.bottom > innerHeight)) return 'a line at the foot is cut';
    return '';
})()";

#[track_caller]
fn stands(client: &mut Client, walks: impl FnOnce(&mut Client)) -> Vec<String> {
    walks(client);
    client.stands_still();
    client.has(script(STANDS).called("after it"), "");
    client.complaints()
}

#[track_caller]
pub fn step(client: &mut Client, name: &'static str, walks: impl FnOnce(&mut Client)) {
    step_that_complains(client, name, &[], walks);
}

#[track_caller]
pub fn step_that_complains(client: &mut Client, name: &'static str, of: &[&str], walks: impl FnOnce(&mut Client)) {
    let _named = Named(name.to_owned());
    let mut others = stands(client, walks);
    others.retain(|said| !of.iter().any(|known| said.contains(known)));
    assert_eq!(others, Vec::<String>::new(), "after it");
}

#[track_caller]
pub fn interrupted(client: &mut Client, web: Serving<'_>) -> Run {
    assert_eq!(client.complaints(), Vec::<String>::new(), "before the run was interrupted");
    web.interrupt().ok()
}

#[track_caller]
pub fn step_to_nothing(client: &mut Client, name: &'static str, walks: impl FnOnce(&mut Client)) {
    let _named = Named(name.to_owned());
    let complaints = stands(client, walks);
    let is_of_nothing_there = |said: &String| said.contains("404");
    assert!(!complaints.is_empty() && complaints.iter().all(is_of_nothing_there), "after it: {complaints:?}");
}
