use pinax_spec::page_read::{
    FIRST, LISTS, NOW, OPENED, OTHER, PAGE_AT, SHEETS, counted_store, rewritten, said_of, section, sections, starts,
    store,
};
use pinax_spec::workload::{page, project};
use pinax_spec::{Sandbox, words};
use serde_json::Value;

const SAID_ONCE: [(&str, usize); 5] = [
    ("The way there, by night. It is long.", 1),
    ("The way there,\nby night", 1),
    ("The way there, by nightfall.", 2),
    ("Not The way there, by night", 2),
    ("## The way there, by night\n\nSo.", 2),
];

const NEXT_STEPS: [(&str, &str, &str, Option<&str>); 8] = [
    ("project", "active", "", Some("No next step is set")),
    ("initiative", "planned", "", Some("No next step is set")),
    ("goal", "blocked", "", Some("No next step is set")),
    ("project", "done", "", None),
    ("goal", "archived", "", None),
    ("area", "active", "", None),
    ("resource", "active", "", None),
    ("area", "active", "Ask Sam", Some("Ask Sam")),
];

#[test]
fn ac138c_a_summary_the_text_says_is_said_once_and_which_page_has_a_next_step() {
    let s = store();
    for (nth, (text, _)) in SAID_ONCE.iter().enumerate() {
        let said = project("Said once", &[("summary", "The way there, by night")]);
        s.write(&format!("projects/said-{nth}.md"), &(said + "\n" + text + "\n"));
    }
    for (nth, (kind, status, next, _)) in NEXT_STEPS.iter().enumerate() {
        let step = [("next", *next)];
        let fields = if next.is_empty() { &[][..] } else { &step };
        s.write(
            &format!("projects/k-{nth}.md"),
            &(page("Of a kind", kind, status, "2026-12-01", fields) + "\nIn the text.\n"),
        );
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, (text, times)) in SAID_ONCE.iter().enumerate() {
        let sheet = app.sheet(&format!("projects/said-{nth}.md"));
        let shown = format!("{}\n{}", said_of(&sheet["summary"]["said"]), said_of(&sheet["body"]));
        assert_eq!(shown.matches("The way there, by night").count(), *times, "{text:?}: {shown}");
    }
    for (nth, (kind, status, next, band)) in NEXT_STEPS.iter().enumerate() {
        let sheet = app.sheet(&format!("projects/k-{nth}.md"));
        let said = sheet["next"].is_object().then(|| said_of(&sheet["next"]["said"]));
        assert_eq!(said.as_deref(), *band, "{kind} {status}");
        assert_eq!(sheet["next"]["is_set"].as_bool(), band.map(|_| !next.is_empty()), "{kind} {status}");
        let body = said_of(&sheet["body"]);
        assert_eq!(body.split(" Milestones").next(), Some(SHEETS), "{body}");
    }
}

#[test]
fn ac138h_a_template_s_comment_is_not_told_and_any_other_is_told_as_text() {
    let s = store();
    for (kind, slug) in [
        ("project", "new-one"),
        ("goal", "new-goal"),
        ("area", "new-area"),
        ("moc", "new-map"),
        ("resource", "new-note"),
    ] {
        s.pinax(&["new", kind, slug, "--status", "active"]).ok();
    }
    for (shape, slug) in [("--org", "new-org"), ("--event", "2026-12-09-new-event")] {
        s.pinax(&["new", "resource", slug, shape]).ok();
    }
    s.write("raw/2026-01-10-contract.md", "As it came.\n");
    s.pinax(&["new", "resource", "new-digest", "--digest-of", "raw/2026-01-10-contract.md"]).ok();
    let written = s.read("projects/new-one.md");
    let why = "<!-- The rationale, written once so it isn't re-litigated. Touch only if the premise changes. -->";
    let open = "<!-- Questions, risks, blockers. Delete lines as they close — this section should SHRINK. -->";
    assert!(written.contains(why) && written.contains(open), "{written}");
    let kept = written
        .replace(why, &format!("{why}\n\nSo that boats arrive.\n\n<!-- Ask Sam:\n     is it so? -->"))
        .replace(open, "<!-- Questions, risks and blockers. -->\n\n`<!-- in code -->`")
        .replace("## Tracker\n", &format!("## Tracker\n\n    {why}\n"));
    s.write("projects/kept.md", &kept);
    let new_store = s.root().join("made");
    s.pinax(&["init", new_store.to_str().expect("UTF-8"), "--no-gpg"]).ok();
    let maps = ["goals", "now", "people", "orgs", "meetings"].map(|name| format!("mocs/{name}.md"));
    for map in &maps {
        s.write(map, &std::fs::read_to_string(new_store.join(map)).expect("a map of a new store"));
    }
    let made = ["org", "event", "digest", "note"].map(|name| match name {
        "event" => "resources/2026-12-09-new-event.md".to_owned(),
        name => format!("resources/new-{name}.md"),
    });
    let work = ["projects/new-one.md", "goals/new-goal.md", "areas/new-area.md", "mocs/new-map.md"].map(str::to_owned);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for path in work.iter().chain(&made).chain(&maps) {
        let answer = app.page(path);
        let (sheet, told) = (&answer["page"]["laid"]["sheet"], answer.to_string());
        assert!(sheet["body"].is_array(), "{path}: {told}");
        assert!(!told.contains("<!--") && !told.contains("-->"), "{path}: {told}");
        let empty = [
            "Why this exists",
            "Why this goal",
            "Current state",
            "Decisions",
            "Pages",
            "Takeaway",
            "Before",
            "What happened",
            "Not covered",
            "Why this order",
            "Not doing this quarter",
        ];
        let named = sections(&sheet["body"]);
        assert!(!named.iter().any(|name| empty.contains(&name.as_str())), "{path}: {told}");
        let takes_milestones = ["projects/new-one.md", "goals/new-goal.md"].contains(&path.as_str());
        assert_eq!(named.iter().any(|name| name == "Milestones"), takes_milestones, "{path}: {told}");
    }
    let body = app.sheet("projects/kept.md")["body"].clone();
    assert_eq!(sections(&body)[..4], ["Why this exists", "Milestones", "Open", "Tracker"]);
    for (name, told) in [
        ("Why this exists", &["So that boats arrive.", "<!-- Ask Sam:", "is it so? -->"][..]),
        ("Open", &["<!-- Questions, risks and blockers. -->", "<!-- in code -->"]),
        ("Tracker", &[why]),
    ] {
        assert_eq!(words(&Value::from(section(&body, name))), told, "{name}");
    }
}

#[test]
fn ac162a_what_a_commit_made_beside_the_app_costs_its_next_answer_is_as_little() {
    let s = counted_store(10);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, (at, at_most)) in OPENED.into_iter().enumerate() {
        app.get(at);
        rewritten(&s, OTHER, &format!("Committed{}.", " again".repeat(nth)));
        app.is_told_of(OTHER);
        app.get(at);
        starts(&s, at_most, &format!("{at} after another program committed a page"), || {
            s.commit_uncounted("projects: 1 file");
            app.is_told();
            app.get(at);
        });
    }
}

#[test]
fn ac162b_what_another_program_does_shows_in_the_next_answer_and_a_locked_store_shows_nothing() {
    let s = Sandbox::new().at(NOW);
    let page = |says: &str| project("Page 1", &[("due", "2026-12-08")]) + "\n## One\n\n" + says + "\n";
    s.clone_unlocked(&[(FIRST, &page("First.")), (OTHER, &project("Page 2", &[]))]);
    let s = s.counting_programs();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let projects = |app: &mut pinax_spec::Asking| app.get(LISTS[0]).to_string();
    app.page(FIRST);
    projects(&mut app);
    s.programs_started();
    assert!(app.page(FIRST).to_string().contains("First."));
    projects(&mut app);
    assert_eq!(s.programs_started(), Vec::<String>::new(), "nothing changed, and it is known");

    s.write(FIRST, &page("Second."));
    let shown = app.page(FIRST).to_string();
    assert!(shown.contains("Second.") && !shown.contains("First."), "written: {shown}");
    let was = s.store().join(FIRST);
    let modified = std::fs::metadata(&was).and_then(|held| held.modified()).expect("when it was written");
    s.write(FIRST, &page("Thirds."));
    std::fs::File::options().write(true).open(&was).and_then(|at| at.set_modified(modified)).expect("its time kept");
    assert!(app.page(FIRST).to_string().contains("Thirds."), "written in the same moment, as long as it was");
    std::fs::rename(&was, s.store().join("projects/renamed.md")).expect("renamed");
    assert_eq!(app.answer("GET", PAGE_AT, "").status, 404, "renamed");
    assert!(app.page("projects/renamed.md").to_string().contains("Thirds."));
    for at in [LISTS[0], LISTS[1], "/api/day"] {
        let answer = app.get(at).to_string();
        assert!(answer.contains("projects/renamed.md") && !answer.contains(FIRST), "{at}, renamed: {answer}");
    }
    std::fs::remove_file(s.store().join("projects/renamed.md")).expect("removed");
    for at in [LISTS[0], LISTS[1], "/api/day", "/api/side"] {
        assert!(!app.get(at).to_string().contains("renamed.md"), "{at}, removed");
    }
    s.git(&["checkout", "-q", "--", FIRST]).ok();
    assert!(app.page(FIRST).to_string().contains("First."), "written back by git");

    s.pinax(&["encrypt", "--lock"]).ok();
    for at in [PAGE_AT, "/api/side", LISTS[0], LISTS[1], "/api/day"] {
        let heard = app.answer("GET", at, "");
        let says_so = at == "/api/side" || heard.body.contains("Your store is locked");
        assert!(heard.status == 200 && says_so, "{at}, locked: {} {}", heard.status, heard.body);
        let answer = heard.body;
        assert!(!["First.", "Page 1", "Page 2"].iter().any(|word| answer.contains(word)), "{at}, locked: {answer}");
    }
}

#[test]
fn ac264g_a_milestone_s_code_is_in_no_page_of_the_app_and_a_search_that_quotes_its_line_shows_it() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.person("pat");
    let coded = "\nThe way there.\n\n## Milestones\n\n- [x] 2026-12-01 — Shipped to [[pat]] ^maaaa\n- [ ] 2026-12-20 — A letter, ^mbbbb\n  sent \
                 to many\n- [ ] 2026-12-22 — A bell, ^mcccc\n  rung twice\n  - [ ] Nested ^mdddd\n\n1. [ ] Counted nowhere\n";
    s.write("goals/g.md", &(page("Aim", "goal", "active", "2026-12-01", &[]) + coded));
    s.commit_all("store: 2 files");
    let found = s.pinax(&["find", "shipped"]).ok().stdout;
    assert!(found.contains("2026-12-01 — Shipped to [[pat]] ^maaaa"), "a line as it is written: {found}");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let body = said_of(&app.sheet("goals/g.md")["body"]);
    assert!(body.contains("A bell,") && body.contains("rung twice") && body.contains("Nested"), "{body}");
    let at = ["/api/page?path=goals/g.md", "/api/page?path=resources/pat.md", "/api/day", "/api/list?of=goals"];
    let shown = at.map(|at| app.get(at).to_string());
    assert!(shown[1].contains("Shipped to "), "the line that names a person is told on their page: {}", shown[1]);
    assert!(shown[2].contains("A letter,"), "the day tells the next one: {}", shown[2]);
    assert!(shown[3].contains("\"goals/g.md\""), "the goal is listed: {}", shown[3]);
    for (at, said) in at.iter().zip(&shown) {
        assert!(!["^m", "maaaa", "mbbbb", "mcccc", "mdddd"].iter().any(|code| said.contains(code)), "{at}: {said}");
    }
}
