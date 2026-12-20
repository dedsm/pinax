//! Series, meetings and the people they are with, as brain's tests write them (workload.py's `person`, `series` and
//! `meeting`, a meeting with its topics and decisions too), and the shape of a neutral id (`n-` and six characters of Crockford's base32, in lower case).

use crate::{Sandbox, fm};

/// Whether `stem` has a neutral id's shape: `n-` then six of `0-9a-hjkmnp-tv-z` (Crockford's base32, no i, l, o, u).
pub fn is_neutral(stem: &str) -> bool {
    stem.strip_prefix("n-").is_some_and(|id| {
        id.len() == 6 && id.chars().all(|c| c.is_ascii_digit() || (c.is_ascii_lowercase() && !"ilou".contains(c)))
    })
}

/// A page as `fm` writes it, created (and updated) on `created` in place of fm's 2026-12-01.
pub fn dated(title: &str, status: &str, created: &str, tags: &[&str], extra: &str) -> String {
    fm(title, "resource", status, tags, extra)
        .replace("created: 2026-12-01", &format!("created: {created}"))
        .replace("updated: 2026-12-01", &format!("updated: {created}"))
}

/// A series titled `title` with the people `with`, a weekly cadence, created on 2026-12-01, `extra` frontmatter lines
/// after its own.
pub fn series_page(title: &str, with: &[&str], extra: &str) -> String {
    let people: String = with.iter().map(|w| format!("  - \"[[{w}]]\"\n")).collect();
    fm(title, "resource", "active", &["series"], &format!("with:\n{people}cadence: 1w\n{extra}"))
}

/// A meeting page of the series `sid` on `date`, held (`done`), as `meet` writes one.
pub fn meeting_page(sid: &str, date: &str) -> String {
    let fields = format!("parent: \"[[{sid}]]\"\n");
    format!(
        "{}\n## Topics\n\n## Notes\n\n## Decisions\n",
        dated(&format!("Sync — {date}"), "done", date, &["event"], &fields)
    )
}

/// A meeting page of the series `sid` on `date` as brain's workload `meeting` writes one: titled `1:1 with Pat —
/// <date>`, of `status`, an unticked line under `## Topics` for each of `topics`, then `## Notes`, and `## Decisions`
/// with a line for each of `decisions`.
pub fn meeting_with(sid: &str, date: &str, status: &str, topics: &[&str], decisions: &[&str]) -> String {
    let fields = format!("parent: \"[[{sid}]]\"\n");
    let topics: String = topics.iter().map(|t| format!("- [ ] {t}\n")).collect();
    let decisions: String = decisions.iter().map(|d| format!("- {d}\n")).collect();
    format!(
        "{}\n## Topics\n{topics}\n## Notes\n\n## Decisions\n{decisions}",
        dated(&format!("1:1 with Pat — {date}"), status, date, &["event"], &fields)
    )
}

/// An evidence page titled Evidence (brain's `evidence_page`), created on 2026-12-01: about `subject` when one is
/// given, its `## Evidence` section holding `lines`.
pub fn evidence_page(subject: Option<&str>, lines: &[&str]) -> String {
    let extra = subject.map(|s| format!("subject: \"[[{s}]]\"\n")).unwrap_or_default();
    let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
    format!("{}\n## Evidence\n\n{body}", fm("Evidence", "resource", "active", &["evidence"], &extra))
}

/// A review page titled Review (brain's `review`), of `status`, created on `created`, due on `due`, under the example
/// area, about `subject` (you when none), with `body`.
pub fn review_page(due: &str, status: &str, subject: Option<&str>, created: &str, body: &str) -> String {
    let who = subject.map(|s| format!("subject: \"[[{s}]]\"\n")).unwrap_or_default();
    let extra = format!("due: {due}\nparent: \"[[example-area]]\"\n{who}");
    format!("{}{body}", dated("Review", status, created, &["perf-review"], &extra))
}

impl Sandbox {
    /// Writes a person page at `resources/<slug>.md`; its path.
    #[track_caller]
    pub fn person(&self, slug: &str) -> String {
        let rel = format!("resources/{slug}.md");
        self.write(&rel, &fm(slug, "resource", "active", &["person"], ""));
        rel
    }

    /// Writes the series `sid` titled `title` with the people `with` (`series_page`) at `resources/<sid>.md`, and a
    /// person page for each of them the store has none for yet; its path.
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

    /// Writes a meeting page of the series `sid` on `date` at its series path, `resources/<sid>/<date>-<sid>.md`; its
    /// path.
    #[track_caller]
    pub fn meeting(&self, sid: &str, date: &str) -> String {
        let rel = format!("resources/{sid}/{date}-{sid}.md");
        self.write(&rel, &meeting_page(sid, date));
        rel
    }
}
