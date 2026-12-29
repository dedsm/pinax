use crate::workload::{page, project};
use crate::{Asking, Sandbox, dated, evidence_page, fm, path_of_meeting, review_page, series_page};
use serde_json::json;

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const NOOR: &str = "resources/noor-haddad.md";

pub const INES: &str = "resources/ines-carvalho.md";

pub const ONE: &str = "n-abc123";

pub const GROUP: &str = "n-abc124";

pub const SERIES: &str = "resources/n-abc123.md";

pub const WEEKLY: &str = "resources/n-abc124.md";

pub const REVIEW: &str = "resources/n-abc125.md";

pub const EVIDENCE: &str = "resources/n-abc126.md";

pub const AGENDA: &str = "resources/agenda.md";

pub const TRAINING: &str = "projects/crane-training.md";

pub const ROUTE: &str = "projects/route.md";

pub const DRAFT: &str = "projects/draft.md";

pub const TIDES: &str = "resources/tides.md";

pub const SAIL: &str = "goals/sail.md";

pub const SEA: &str = "areas/example-area.md";

pub const WINCH: &str = "projects/winch-course.md";

pub const LETTER: &str = "raw/letters/harbour-letter.md";

pub const LAST: &str = "2026-12-02";

pub const TODAY: &str = "2026-12-09";

pub const AHEAD: &str = "2026-12-16";

pub const TOPICS: &str = "To talk about";

pub const BETWEEN: &str = "Between you";

pub const NOTES: &str = "Notes";

pub const DECIDED: &str = "What you decided";

pub const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\n\
    [limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[limits.tracking]\nmax = 3\n";

pub const PRIVATE: [&str; 26] = [
    "Noor",
    "Ines",
    "noor-haddad",
    "ines-carvalho",
    "n-abc12",
    "Harbour weekly",
    "raft of worries",
    "salt in the tea",
    "quiet words",
    "Go by sea",
    "far pier",
    "too slow",
    "steered well",
    "Agenda kept apart",
    "agenda.md",
    "Crane training",
    "crane-training",
    "Winch course",
    "winch-course",
    "Otto",
    "Mast weekly",
    "said it plainly",
    "sealed letter",
    "harbour-letter",
    "Buy a rope",
    "Tell nobody",
];

pub fn person(name: &str, body: &str) -> String {
    fm(name, "resource", "active", &["person"], "") + body
}

pub fn meeting(sid: &str, titled: &str, date: &str, status: &str, body: &str) -> String {
    let parent = format!("parent: \"[[{sid}]]\"\n");
    dated(&format!("{titled} — {date}"), status, date, &["event"], &parent) + body
}

pub fn of_ines(date: &str, status: &str, topics: &[&str], notes: &str, decisions: &[&str]) -> String {
    let lines = |of: &[&str], mark: &str| of.iter().map(|line| format!("- {mark}{line}\n")).collect::<String>();
    let (topics, decisions) = (lines(topics, "[ ] "), lines(decisions, ""));
    let body = format!("\n## Topics\n{topics}\n## Notes\n\n{notes}\n\n## Decisions\n{decisions}");
    meeting(ONE, "1:1 with Ines Carvalho", date, status, &body)
}

pub const OF_TODAY: [&str; 4] =
    ["The rota", "What Noor said about [[n-abc124]]", "Read [[route]] with Ines", "↩ 2026-12-02#f11ae7 — The talk"];

pub fn write_the_store(s: &Sandbox) {
    let route = project(
        "Route planner",
        &[
            ("next", "ask Noor to read the draft"),
            ("due", "2026-12-08"),
            ("attention", "focus"),
            ("parent", "[[sail]]"),
        ],
    );
    let sail = page(
        "Sail with Noor",
        "goal",
        "active",
        "2026-12-01",
        &[("parent", "[[example-area]]"), ("horizon", "quarter")],
    ) + "\n## Milestones\n\n- [ ] 2026-12-20 — Show Noor the map\n";
    let draft = project("The draft for Noor", &[("next", "print it"), ("due", "2026-12-11")]);
    let training =
        project("Crane training", &[("parent", "[[noor-haddad]]"), ("due", "2026-12-10"), ("next", "climb")]);
    let pages = [
        (
            NOOR,
            person("Noor Haddad", "\nA raft of worries.\n").replace("owner: me\n", "owner: me\nparent: example-area\n"),
        ),
        ("resources/otto-berg.md", person("Otto Berg", "").replace("status: active", "status: archived")),
        (
            "resources/n-abc127.md",
            series_page("Mast weekly", &["otto-berg"], "").replace("status: active", "status: done"),
        ),
        (
            "resources/n-abc128.md",
            review_page("2026-06-01", "done", Some("otto-berg"), "2026-05-01", "\nOtto said it plainly.\n"),
        ),
        (WINCH, project("Winch course", &[("parent", "[[crane-training]]"), ("due", "2026-12-09"), ("next", "climb")])),
        (INES, person("Ines Carvalho", "\nTakes salt in the tea.\n")),
        (SERIES, series_page("1:1 with Ines Carvalho", &["ines-carvalho"], "")),
        (WEEKLY, series_page("Harbour weekly", &["noor-haddad"], "")),
        (
            REVIEW,
            review_page(
                "2026-12-10",
                "planned",
                Some("noor-haddad"),
                "2026-12-01",
                "\n## Draft\n\nToo often too slow.\n",
            ),
        ),
        (EVIDENCE, evidence_page(Some("noor-haddad"), &["- 2026-12-02 — steered well"])),
        (AGENDA, fm("Agenda kept apart", "resource", "active", &[], "parent: \"[[n-abc123]]\"\n")),
        (TRAINING, training),
        (
            ROUTE,
            route
                + "\n## State\n\nNoor will read it, says [[noor-haddad]]. It is about [[sail]].\n\n## Decisions\n\n- By sea\n",
        ),
        (SAIL, sail),
        (DRAFT, draft),
        (TIDES, fm("Tide tables", "resource", "active", &[], "") + "\nHigh at noon.\n"),
        (SEA, fm("The sea", "area", "active", &[], "")),
        (LETTER, "# A letter\n\nA sealed letter.\n".to_owned()),
    ];
    for (path, text) in &pages {
        s.write(path, text);
    }
    let last = of_ines(LAST, "done", &["The talk"], "", &["Go by sea"]);
    let today = of_ines(
        TODAY,
        "planned",
        &OF_TODAY,
        "Ines is tired of quiet words. Noor is worse.",
        &["Ines steers", "Noor rests"],
    );
    for (date, text) in [(LAST, last), (TODAY, today), (AHEAD, of_ines(AHEAD, "planned", &["The far pier"], "", &[]))] {
        s.write(&path_of_meeting(ONE, date), &text);
    }
    let theirs = "\n## Topics\n- [ ] The buoys\n\n## Notes\n\nAll is calm.\n\n## Decisions\n";
    s.write(&path_of_meeting(GROUP, TODAY), &meeting(GROUP, "Harbour weekly", TODAY, "planned", theirs));
    s.write("pinax.toml", TAGS);
    s.write("log.md", "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-12-08 — [[route]]: Tell nobody\n");
}

pub fn store_of(s: Sandbox) -> Sandbox {
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    write_the_store(&s);
    s.pinax(&["capture", "Buy a rope"]).ok();
    s.pinax(&["reindex"]).ok();
    s.commit_all_past_the_gate("store: the pages");
    s
}

pub fn store() -> Sandbox {
    store_of(Sandbox::new().at(NOW))
}

pub fn owes(s: &Sandbox, words: &str) -> String {
    s.keeps_task(words, &["they-wait", "ines-carvalho"], "2026-12-08")
}

#[track_caller]
pub fn hides(app: &mut Asking, is_hidden: bool) {
    let answer = app.post("/api/privacy", &json!({ "hidden": is_hidden }));
    assert_eq!(answer["hidden"], is_hidden, "{answer}");
}

pub fn files(s: &Sandbox) -> Vec<String> {
    s.tree().into_keys().collect()
}

pub fn told_in<'a>(answers: &'a [(String, String)], word: &str) -> Vec<&'a str> {
    answers.iter().filter(|(_, body)| body.contains(word)).map(|(at, _)| at.as_str()).collect()
}

#[track_caller]
pub fn holds_nothing_private(answers: &[(String, String)]) {
    for word in PRIVATE {
        assert_eq!(told_in(answers, word), Vec::<&str>::new(), "{word:?} is told");
    }
}
