use crate::{Sandbox, fm};

pub fn is_neutral(stem: &str) -> bool {
    stem.strip_prefix("n-").is_some_and(|id| {
        id.len() == 6 && id.chars().all(|c| c.is_ascii_digit() || (c.is_ascii_lowercase() && !"ilou".contains(c)))
    })
}

pub fn dated(title: &str, status: &str, created: &str, tags: &[&str], extra: &str) -> String {
    fm(title, "resource", status, tags, extra)
        .replace("created: 2026-12-01", &format!("created: {created}"))
        .replace("updated: 2026-12-01", &format!("updated: {created}"))
}

pub fn series_page(title: &str, with: &[&str], extra: &str) -> String {
    let people: String = with.iter().map(|w| format!("  - \"[[{w}]]\"\n")).collect();
    fm(title, "resource", "active", &["series"], &format!("with:\n{people}cadence: 1w\n{extra}"))
}

pub fn meeting_page(sid: &str, date: &str) -> String {
    let fields = format!("parent: \"[[{sid}]]\"\n");
    format!(
        "{}\n## Topics\n\n## Notes\n\n## Decisions\n",
        dated(&format!("Sync — {date}"), "done", date, &["event"], &fields)
    )
}

pub fn meeting_with(sid: &str, date: &str, status: &str, topics: &[&str], decisions: &[&str]) -> String {
    let fields = format!("parent: \"[[{sid}]]\"\n");
    let topics: String = topics.iter().map(|t| format!("- [ ] {t}\n")).collect();
    let decisions: String = decisions.iter().map(|d| format!("- {d}\n")).collect();
    format!(
        "{}\n## Topics\n{topics}\n## Notes\n\n## Decisions\n{decisions}",
        dated(&format!("1:1 with Pat — {date}"), status, date, &["event"], &fields)
    )
}

pub fn path_of_meeting(sid: &str, date: &str) -> String {
    format!("resources/{sid}/{date}-{sid}.md")
}

pub fn evidence_page(subject: Option<&str>, lines: &[&str]) -> String {
    let extra = subject.map(|s| format!("subject: \"[[{s}]]\"\n")).unwrap_or_default();
    let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
    format!("{}\n## Evidence\n\n{body}", fm("Evidence", "resource", "active", &["evidence"], &extra))
}

pub fn review_page(due: &str, status: &str, subject: Option<&str>, created: &str, body: &str) -> String {
    let who = subject.map(|s| format!("subject: \"[[{s}]]\"\n")).unwrap_or_default();
    let extra = format!("due: {due}\nparent: \"[[example-area]]\"\n{who}");
    format!("{}{body}", dated("Review", status, created, &["perf-review"], &extra))
}

impl Sandbox {
    #[track_caller]
    pub fn person(&self, slug: &str) -> String {
        let rel = format!("resources/{slug}.md");
        self.write(&rel, &fm(slug, "resource", "active", &["person"], ""));
        rel
    }

    #[track_caller]
    pub fn series(&self, sid: &str, title: &str, with: &[&str]) -> String {
        for who in with {
            if !self.store().join(format!("resources/{who}.md")).exists() {
                self.person(who);
            }
        }
        let rel = format!("resources/{sid}.md");
        self.write(&rel, &series_page(title, with, ""));
        rel
    }

    #[track_caller]
    pub fn meeting(&self, sid: &str, date: &str) -> String {
        let rel = format!("resources/{sid}/{date}-{sid}.md");
        self.write(&rel, &meeting_page(sid, date));
        rel
    }
}
