use serde_json::{Value, json};

use crate::meeting_open::{ONE, SAM, TAGS, of_series, person};
use crate::sheets::{Sheet, words};
use crate::work_changed::PAT;
use crate::workload::page;
use crate::{Sandbox, path_of_meeting, series_page, task};

pub const SINCE: &str = "Since you last met";

pub const PREPARE: &str = "Prepare with an agent";

pub fn prepares(series: &str) -> String {
    format!(
        "Prepare me for this meeting: run pinax meet {series} --prep and follow \"Prepare a meeting\" in \
         .agents/rules/meetings-and-reviews.md."
    )
}

pub const LEADS: &str = "n-abc124";

pub const CREW: &str = "n-abc125";

pub const BEGAN: &str = "2026-11-01";

pub const MET: &str = "2026-12-02";

pub const BLANK: &str = "\n## Topics\n\n## Notes\n\n## Decisions\n";

pub fn work(title: &str, kind: &str, status: &str, next: &str, body: &str) -> String {
    page(title, kind, status, BEGAN, &[("next", next)]) + body
}

pub fn of_the_meeting(title: &str, next: &str) -> String {
    work(title, "project", "active", next, "\nFor [[n-abc123]].\n")
}

pub fn promised(id: &str, text: &str, tags: &[&str], under: &str) -> Value {
    let mut task = task(&format!("{id}-1111-4111-8111-111111111111"), 1, tags, under);
    task["summary"] = json!(text);
    task["created"] = json!("2026-12-01T10:00:00Z");
    task
}

pub fn finished(id: &str, text: &str, tags: &[&str], under: &str, on: &str) -> Value {
    let mut task = promised(id, text, tags, under);
    task["status"] = json!("resolved");
    task["resolved"] = json!(format!("{on}T10:00:00Z"));
    task
}

impl Sandbox {
    #[track_caller]
    pub fn begins_on(&self, date: &str, pages: &[(&str, String)]) {
        self.crypt_store();
        self.clean_store();
        for (path, text) in pages {
            self.write(path, text);
        }
        self.git(&["update-ref", "-d", "HEAD"]).set_up();
        self.commit_on(date, "store: the pages");
    }

    #[track_caller]
    pub fn commit_at(&self, at: &str, message: &str) {
        self.git(&["add", "-A"]).set_up();
        let quietly = ["-c", "maintenance.auto=false", "-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", message];
        self.git_env(&[("GIT_AUTHOR_DATE", at), ("GIT_COMMITTER_DATE", at)], &quietly).set_up();
    }

    #[track_caller]
    pub fn says_next(&self, path: &str, was: &str, now: &str) {
        let text = self.read(path);
        assert!(text.contains(&format!("next: {was}\n")), "{path} says it next: {text}");
        self.write(path, &text.replace(&format!("next: {was}\n"), &format!("next: {now}\n")));
    }
}

pub fn met(now: &str) -> Sandbox {
    let s = Sandbox::new().at(now);
    s.begins_on(
        BEGAN,
        &[
            ("pinax.toml", TAGS.to_owned()),
            (PAT, person("Pat Doe")),
            (SAM, person("Sam Roe")),
            ("resources/n-abc123.md", series_page("1:1 with Pat", &["pat-doe"], "")),
            ("resources/n-abc124.md", series_page("The leads", &["pat-doe", "sam-roe"], "")),
            ("resources/n-abc125.md", series_page("The crew", &["pat-doe", "sam-roe"], "")),
            (&path_of_meeting(ONE, MET), of_series(ONE, MET, "done", BLANK)),
            (&path_of_meeting(LEADS, MET), of_series(LEADS, MET, "done", BLANK)),
            (&path_of_meeting(CREW, MET), of_series(CREW, MET, "done", BLANK)),
        ],
    );
    s
}

pub fn a_group_and_its_promises(s: &Sandbox) {
    let named = |body: &str, ids: &[&str]| {
        let lines: String = ids.iter().map(|id| format!("- Asked for it (task:{id})\n")).collect();
        body.replace("## Notes\n", &format!("## Notes\n\n{lines}"))
    };
    let kept = "## Promises\n<!-- BEGIN generated: pinax meet — open tasks for this series on 2026-12-01 -->\nI owe:\n\
                - The spare anchor (since 2026-12-01) — task:cccccccc\n<!-- END generated -->\n\n## Notes\n";
    let of_the_leads = named(BLANK, &["aaaaaaaa", "99999999", "eeeeeeee"]).replace("## Notes\n", kept);
    s.write("projects/port.md", &work("The port", "project", "active", "wait", "\nFor [[n-abc124]].\n"));
    s.write(&path_of_meeting(LEADS, MET), &of_series(LEADS, MET, "done", &of_the_leads));
    s.write(
        &path_of_meeting(LEADS, "2026-12-16"),
        &of_series(LEADS, "2026-12-16", "planned", &named(BLANK, &["dddddddd"])),
    );
    s.write(
        &path_of_meeting(ONE, MET),
        &of_series(ONE, MET, "done", &named(BLANK, &["77777777", "99999999", "ffffffff"])),
    );
    s.write(&path_of_meeting(CREW, MET), &of_series(CREW, MET, "done", &named(BLANK, &["66666666"])));
    for (sid, id) in [(LEADS, "abababab"), (ONE, "cdcdcdcd")] {
        s.write(&path_of_meeting(sid, "2026-11-25"), &of_series(sid, "2026-11-25", "done", &named(BLANK, &[id])));
    }
    let (mine, theirs) = (["they-wait", "pat-doe"], ["i-wait", "sam-roe"]);
    s.tasks(&json!([
        promised("aaaaaaaa", "Named by the leads", &mine, ""),
        promised("bbbbbbbb", "Under the leads", &mine, "n-abc124"),
        promised("11111111", "Under a meeting of the leads", &theirs, "2026-12-02-n-abc124"),
        promised("22222222", "Under the port", &mine, "port"),
        promised("dddddddd", "Named ahead", &theirs, ""),
        promised("99999999", "Named by both", &mine, "port"),
        promised("cccccccc", "The spare anchor", &mine, ""),
        promised("44444444", "Between Sam and me", &theirs, ""),
        promised("77777777", "Quiet words with Pat", &mine, "port"),
        promised("88888888", "Under the talks with Pat", &mine, "n-abc123"),
        promised("66666666", "Named by the crew", &mine, "port"),
        promised("abababab", "Named by the leads long ago", &mine, ""),
        promised("cdcdcdcd", "Quiet words of long ago", &mine, "port"),
        promised("efefefef", "Under a talk with Pat", &mine, "2026-12-02-n-abc123"),
    ]));
    s.resolved(&json!([
        finished("eeeeeeee", "Drew the plan", &mine, "", "2026-12-08"),
        finished("33333333", "Signed for the port", &theirs, "port", "2026-12-07"),
        finished("ffffffff", "Settled with Pat", &mine, "port", "2026-12-08"),
        finished("55555555", "Of no meeting", &theirs, "", "2026-12-08"),
    ]));
}

pub fn since_of(sheet: &Sheet) -> Vec<String> {
    let since = &sheet.0["talking"]["since"];
    let each = |of: &Value| of.as_array().cloned().unwrap_or_default();
    let text = |of: &Value| of.as_str().unwrap_or_default().to_owned();
    let page = |of: &Value| {
        let stands = [text(&of["page"]["title"]), text(&of["stands"]["said"])];
        stands.into_iter().chain(each(&of["news"]).iter().map(words)).collect::<Vec<_>>().join(" | ")
    };
    let done = |of: &Value| [text(&of["said"]), text(&of["day"]["said"])].join(" | ");
    each(&since["pages"]).iter().map(page).chain(each(&since["done"]).iter().map(done)).collect()
}
