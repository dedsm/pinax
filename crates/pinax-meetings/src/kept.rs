use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_pages::resolve::ref_target;
use pinax_promises::task::ReadState;
use regex::Regex;

use crate::evidence::{Line, parse};

pub(crate) const EVIDENCE: &str = "Evidence";
pub(crate) const MEETINGS: &str = "Meetings held";
pub(crate) const PAGES: &str = "Pages that started or finished";
pub(crate) const LOG: &str = "Log entries";
pub(crate) const KEPT: &str = "Kept";
pub(crate) const LATE: &str = "Late";
pub(crate) const THEY_OWE: &str = "They owe";
pub(crate) const I_OWE: &str = "I owe";
pub(crate) const NONE: &str = "- none in the window";
pub(crate) const NOT_COLLECTED: &str = "promises not collected";

const LISTS: [&str; 8] = [EVIDENCE, MEETINGS, PAGES, LOG, KEPT, LATE, THEY_OWE, I_OWE];

pub(crate) static REGION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<!-- BEGIN generated: pinax perf[^\n]*?-->(.*?)<!-- END generated -->").expect("a valid pattern")
});
static DATED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^- (\d{4}-\d{2}-\d{2}) — \[\[([^\]]+)\]\]$").expect("a valid pattern"));
static WORK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^- \[\[([^\]]+)\]\] — (?:started (\d{4}-\d{2}-\d{2}))?(?:, )?(?:finished (\d{4}-\d{2}-\d{2}))?(?:, )?(?:milestones \d+/\d+)?$",
    )
    .expect("a valid pattern")
});
static PROMISE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^- (.*?)(?: \(since (\d{4}-\d{2}-\d{2})\))?(?: \(resolved (\d{4}-\d{2}-\d{2})\))?$")
        .expect("a valid pattern")
});
static UNREAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"^(?:dstask|tasks) (\S+) \((.*)\) on \d{{4}}-\d{{2}}-\d{{2}}: {NOT_COLLECTED}$"))
        .expect("a valid pattern")
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptWork {
    pub page: String,
    pub started: Option<Date>,
    pub finished: Option<Date>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptPromise {
    pub summary: String,
    pub since: Option<Date>,
    pub resolved: Option<Date>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uncollected {
    pub state: ReadState,
    pub why: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub evidence: Vec<Line>,
    pub meetings: Vec<(Date, String)>,
    pub pages: Vec<KeptWork>,
    pub log: Vec<(Date, String)>,
    pub kept: Vec<KeptPromise>,
    pub late: Vec<KeptPromise>,
    pub waiting: Vec<KeptPromise>,
    pub owed: Vec<KeptPromise>,
    pub uncollected: Option<Uncollected>,
}

fn date(found: Option<regex::Match<'_>>) -> Option<Date> {
    found?.as_str().parse().ok()
}

fn dated(line: &str) -> Option<(Date, String)> {
    let found = DATED.captures(line)?;
    Some((date(found.get(1))?, ref_target(&found[2]).to_owned()))
}

fn work(line: &str) -> Option<KeptWork> {
    let found = WORK.captures(line)?;
    let (started, finished) = (date(found.get(2)), date(found.get(3)));
    (started.is_some() || finished.is_some()).then(|| KeptWork {
        page: ref_target(&found[1]).to_owned(),
        started,
        finished,
    })
}

fn promise(line: &str) -> Option<KeptPromise> {
    let found = PROMISE.captures(line)?;
    Some(KeptPromise { summary: found[1].to_owned(), since: date(found.get(2)), resolved: date(found.get(3)) })
}

fn put<T>(into: &mut Vec<T>, read: Option<T>) -> bool {
    let is_read = read.is_some();
    into.extend(read);
    is_read
}

fn uncollected(line: &str) -> Option<Uncollected> {
    let read = UNREAD.captures(line)?;
    Some(Uncollected { state: read[1].parse().ok()?, why: read[2].to_owned() })
}

impl Kept {
    fn takes(&mut self, list: &str, line: &str) -> bool {
        match list {
            EVIDENCE => line == NONE || put(&mut self.evidence, parse(line)),
            MEETINGS => put(&mut self.meetings, dated(line)),
            PAGES => put(&mut self.pages, work(line)),
            LOG => put(&mut self.log, dated(line)),
            KEPT => put(&mut self.kept, promise(line)),
            LATE => put(&mut self.late, promise(line)),
            THEY_OWE => put(&mut self.waiting, promise(line)),
            I_OWE => put(&mut self.owed, promise(line)),
            _ => false,
        }
    }

    fn read(region: &str) -> (Kept, String) {
        let (mut kept, mut unread, mut list) = (Kept::default(), Vec::new(), None);
        for line in region.trim_matches('\n').lines() {
            let named = line.strip_suffix(':').and_then(|name| LISTS.into_iter().find(|list| *list == name));
            if named.is_some() {
                list = named;
            } else if let Some(read) = uncollected(line) {
                kept.uncollected = Some(read);
            } else if !list.is_some_and(|list| kept.takes(list, line)) {
                if !line.starts_with(['-', ' ']) {
                    list = None;
                }
                unread.push(line);
            }
        }
        (kept, unread.join("\n"))
    }
}

pub fn without_region(body: &str) -> String {
    REGION.replace(body, "").into_owned()
}

pub fn kept(body: &str) -> (Kept, String) {
    let Some(region) = REGION.captures(body).and_then(|found| found.get(1)) else {
        return (Kept::default(), body.to_owned());
    };
    let (kept, unread) = Kept::read(region.as_str());
    (kept, REGION.replace(body, regex::NoExpand(&unread)).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_region_is_read_list_by_list_and_what_cannot_be_stays_where_it_was() {
        let day = |text: &str| text.parse::<Date>().expect("a date");
        let body = "\n## Evidence\n\nBefore.\n\n<!-- BEGIN generated: pinax perf — from a to b, collected c -->\n\
                    Evidence:\n- none in the window\nMeetings held:\n- 2026-12-01 — [[resources/a/m]]\n- 2026-13-01 — [[x]]\n\
                    Pages that started or finished:\n- [[projects/a]] — finished 2026-12-02, milestones 1/2\n\
                    Late:\n- Send (it) (since 2026-11-01)\n- No date\nOther:\n- kept\nI owe:\n- c\n\
                    dstask lost (it) on 2026-12-09: promises not collected\n\
                    dstask unavailable (no (such) luck) on 2026-12-09: promises not collected\n<!-- END generated -->\n\nAfter.\n";
        let (read, rest) = kept(body);
        assert_eq!(
            rest,
            "\n## Evidence\n\nBefore.\n\n- 2026-13-01 — [[x]]\nOther:\n- kept\ndstask lost (it) on 2026-12-09: promises not collected\n\nAfter.\n"
        );
        assert_eq!(read.meetings, [(day("2026-12-01"), "resources/a/m".to_owned())]);
        let finished = KeptWork { page: "projects/a".to_owned(), started: None, finished: Some(day("2026-12-02")) };
        assert_eq!(read.pages, [finished]);
        let promise = |summary: &str, since: Option<&str>| KeptPromise {
            summary: summary.to_owned(),
            since: since.map(day),
            resolved: None,
        };
        assert_eq!(read.late, [promise("Send (it)", Some("2026-11-01")), promise("No date", None)]);
        assert_eq!(read.owed, [promise("c", None)]);
        let unavailable = Uncollected { state: ReadState::Unavailable, why: "no (such) luck".to_owned() };
        assert_eq!(read.uncollected, Some(unavailable));
        assert_eq!(without_region(body), "\n## Evidence\n\nBefore.\n\n\n\nAfter.\n");
        assert_eq!(kept("as it is"), (Kept::default(), "as it is".to_owned()));
    }
}
