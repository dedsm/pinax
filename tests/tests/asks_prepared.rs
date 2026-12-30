use pinax_spec::meeting_open::{
    BETWEEN, DECIDED, GROUP, NOTES, ONE, TOPICS, between, joined, of_series, read_alone, with, write,
};
use pinax_spec::prepared::{
    BLANK, LEADS, MET, SINCE, a_group_and_its_promises, finished, met, of_the_meeting, promised, since_of, work,
};
use pinax_spec::sheets::Sheet;
use pinax_spec::{Sandbox, path_of_meeting, series_page};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const SERIES: &str = "resources/n-abc123.md";

const THE_LEADS: &str = "resources/n-abc124.md";

fn others(sheet: &Sheet) -> (Value, Vec<(String, Vec<String>)>) {
    let others = &sheet.0["talking"]["others"];
    let sides = Sheet(json!({"talking": {"between": others["between"]}}));
    (others["label"].clone(), between(&sides))
}

fn what_moved(s: &Sandbox) {
    let body = "\nFor [[n-abc123]].\n\n## Milestones\n\n- [ ] 2026-12-20 — The first *week*\n";
    s.write("goals/yard.md", &work("The yard", "goal", "active", "wait", body));
    s.write("projects/port.md", &of_the_meeting("The port", "wait"));
    s.write("areas/sea.md", &work("The sea", "area", "active", "wait", "\nFor [[n-abc123]].\n"));
    s.commit_on("2026-11-26", "store: the work");
    s.write(
        "goals/yard.md",
        &(work("The yard", "goal", "active", "ask [[port]]", &body.replace("[ ]", "[x]"))
            + "\n## Decisions\n\n### Steer past [[port]] — 2026-12-05\n"),
    );
    s.write("projects/port.md", &of_the_meeting("The port", "wait").replace("status: active", "status: blocked"));
    s.write("projects/new.md", &of_the_meeting("A new one", "begin"));
    let (mine, theirs) = (["they-wait", "pat-doe"], ["i-wait", "pat-doe"]);
    s.resolved(&json!([
        finished("11111111", "Found who signs", &theirs, "", "2026-12-05"),
        finished("22222222", "Sent the plan", &mine, "", "2026-12-08"),
    ]));
}

#[test]
fn ac220g_a_page_of_the_work_says_how_it_stands_and_its_news_and_what_was_done_says_by_whom() {
    let s = met(NOW);
    what_moved(&s);
    let ahead = path_of_meeting(ONE, "2026-12-16");
    s.write(&ahead, &of_series(ONE, "2026-12-16", "planned", &with(&["The rota"], &[])));
    let told = [
        "The port | Blocked | Was active",
        "A new one | Active | New | Next: begin",
        "The yard | Active | Reached: The first week | Decided 5 December: Steer past The port | Next: ask The port",
        "You: Sent the plan | 8 December",
        "Pat: Found who signs | 5 December",
    ];
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for path in [SERIES, &ahead] {
        let sheet = Sheet(app.sheet(path));
        assert_eq!(since_of(&sheet), told, "{path}");
        let since = &sheet.0["talking"]["since"];
        assert_eq!((&since["day"]["said"], &since["day"]["on"]), (&json!("2 December"), &json!(MET)), "{path}");
        let first = &since["pages"][0];
        assert_eq!((&first["page"]["path"], &first["kind"]), (&json!("projects/port.md"), &json!("project")), "{path}");
    }
    let nobody = Sheet(app.sheet(&path_of_meeting(LEADS, MET)));
    assert_eq!(nobody.0["talking"]["since"], Value::Null);
    s.write("resources/n-abc126.md", &series_page("Open hour", &[], "task_tag: hour\n"));
    s.write(&path_of_meeting("n-abc126", MET), &of_series("n-abc126", MET, "done", BLANK));
    s.resolved(&json!([finished("33333333", "Brought the lamp", &["i-wait", "hour"], "", "2026-12-08")]));
    assert_eq!(since_of(&Sheet(app.sheet("resources/n-abc126.md"))), ["They: Brought the lamp | 8 December"]);
}

#[test]
fn ac264g_a_milestone_s_code_is_in_no_news_of_a_meeting_s_page() {
    let s = met(NOW);
    let body = "\nFor [[n-abc123]].\n\n## Milestones\n\n- [ ] 2026-12-20 — The first week ^maaaa\n";
    s.write("goals/yard.md", &work("The yard", "goal", "active", "wait", body));
    s.commit_on("2026-11-26", "store: the work");
    s.write("goals/yard.md", &work("The yard", "goal", "active", "wait", &body.replace("[ ]", "[x]")));
    let ahead = path_of_meeting(ONE, "2026-12-16");
    s.write(&ahead, &of_series(ONE, "2026-12-16", "planned", &with(&["The rota"], &[])));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for path in [SERIES, &ahead] {
        let sheet = app.sheet(path);
        assert!(!sheet.to_string().contains("maaaa"), "{path}: {sheet}");
        assert_eq!(since_of(&Sheet(sheet)), ["The yard | Active | Reached: The first week"], "{path}");
    }
}

#[test]
fn ac234c_a_page_planned_since_or_an_idea_again_says_so_as_the_preparation_does() {
    let s = met(NOW);
    let cases = [
        ("a", "idea", "planned", "Not started | Now planned"),
        ("b", "planned", "idea", "Not started | Now an idea"),
        ("c", "planned", "active", "Active | Was not started"),
        ("d", "active", "planned", "Not started | Was active"),
        ("e", "active", "idea", "Not started | Was active"),
        ("f", "idea", "done", "Done | Was not started"),
    ];
    let stands = |name: &str, status: &str| {
        let text = of_the_meeting(name, "wait").replace("status: active", &format!("status: {status}"));
        s.write(&format!("projects/{name}.md"), &text);
    };
    for (name, was, ..) in cases {
        stands(name, was);
    }
    s.commit_on("2026-11-26", "store: the work");
    for (name, _, now, _) in cases {
        stands(name, now);
    }
    let web = s.serve(&[]);
    let told = since_of(&Sheet(web.asked_by(&s).sheet(SERIES)));
    assert_eq!(told, cases.map(|(name, _, _, says)| format!("{name} | {says}")));
    let text = s.pinax(&["meet", "pat-doe", "--prep"]).ok().stdout;
    for (name, _, now, _) in cases {
        assert!(text.contains(&format!("[[{name}]] {name} · {now}\n    now {now}\n")), "{name}: {text}");
    }
}

#[test]
fn ac220g_the_part_stands_before_between_you_of_a_meeting_not_held_and_of_no_other() {
    let s = met(NOW);
    s.tasks(&json!([promised("aaaaaaaa", "Send the plan", &["they-wait", "pat-doe"], "")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (date, status, parts) in [
        ("2026-12-16", "planned", &[TOPICS, SINCE, BETWEEN, DECIDED][..]),
        ("2026-12-09", "planned", &[TOPICS, SINCE, BETWEEN, NOTES, DECIDED]),
        ("2026-12-05", "active", &[TOPICS, SINCE, BETWEEN, NOTES, DECIDED]),
        ("2026-12-08", "done", &["What you talked about", BETWEEN]),
        ("2026-12-08", "archived", &[TOPICS, BETWEEN]),
    ] {
        let path = path_of_meeting(ONE, date);
        s.write(&path, &of_series(ONE, date, status, &with(&["The rota"], &[])));
        let sheet = Sheet(app.sheet(&path));
        let mut named = sheet.names();
        if parts.len() == 2 {
            named.retain(|name| name != DECIDED);
        }
        assert_eq!(named, parts, "{date} {status}");
        assert_eq!(since_of(&sheet), Vec::<String>::new(), "{date} {status}: with nothing to tell");
        std::fs::remove_file(s.store().join(&path)).expect("a meeting removed");
    }
    assert_eq!(Sheet(app.sheet(SERIES)).names(), [SINCE, BETWEEN], "a regular meeting's");
    for status in ["archived", "done"] {
        s.write(
            SERIES,
            &series_page("1:1 with Pat", &["pat-doe"], "").replace("status: active", &format!("status: {status}")),
        );
        assert_eq!(Sheet(app.sheet(SERIES)).0["talking"]["since"], Value::Null, "one that ended has no such part");
    }
    let s = read_alone();
    let ahead = write(&s, "2026-12-16", "planned", BLANK);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for path in [SERIES, &ahead] {
        let sheet = Sheet(app.sheet(path));
        assert!(!sheet.names().contains(&SINCE.to_owned()), "never held: {path}");
    }
}

#[test]
fn ac220g_a_regular_meeting_with_no_next_date_says_so_and_when_it_was_last_held() {
    let s = read_alone();
    let no_date = series_page("Pat and me", &["pat-doe"], "").replace("cadence: 1w\n", "");
    let band = |sheet: &Sheet| joined(&[&sheet.0["undated"]["label"], &sheet.0["undated"]["said"]]);
    s.write(SERIES, &no_date);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(Sheet(app.sheet(SERIES)).0["undated"], Value::Null, "never held");
    for (date, says) in [
        ("2025-12-30", "Last met 30 December 2025, 344 days ago No next date"),
        ("2026-12-02", "Last met 2 December, 7 days ago No next date"),
        ("2026-12-08", "Last met 8 December, 1 day ago No next date"),
        ("2026-12-09", "Last met 9 December, today No next date"),
    ] {
        write(&s, date, "done", BLANK);
        assert_eq!(band(&Sheet(app.sheet(SERIES))), says);
    }
    s.write(SERIES, &no_date.replace("status: active", "status: archived"));
    assert_eq!(band(&Sheet(app.sheet(SERIES))), "", "one that ended");
    s.write(SERIES, &no_date);
    write(&s, "2026-12-16", "planned", BLANK);
    assert_eq!(band(&Sheet(app.sheet(SERIES))), "", "one is planned");
    s.write(SERIES, &series_page("Pat and me", &["pat-doe"], ""));
    std::fs::remove_file(s.store().join(path_of_meeting(ONE, "2026-12-16"))).expect("a meeting removed");
    assert_eq!(band(&Sheet(app.sheet(SERIES))), "", "it has a next date, and no page yet");
}

#[test]
fn ac220h_between_you_of_a_group_has_its_own_tasks_and_counts_the_others_by_first_name() {
    let s = met(NOW);
    a_group_and_its_promises(&s);
    s.commit_on("2026-11-26", "store: the work");
    let side = |name: &str, promises: &[&str]| {
        (name.to_owned(), promises.iter().map(|of| (*of).to_owned()).collect::<Vec<_>>())
    };
    let own = [
        side(
            "You owe them",
            &[
                "Pat: Under the port 8 days, too long Sent",
                "Pat: Named by both 8 days, too long Sent",
                "Pat: Named by the leads 8 days, too long Sent",
                "Pat: Named by the leads long ago 8 days, too long Sent",
                "Pat: Under the leads 8 days, too long Sent",
            ],
        ),
        side("They owe you", &["Sam: Under a meeting of the leads 8 days Got it", "Sam: Named ahead 8 days Got it"]),
    ];
    let rest = [
        side("You owe them", &["Pat: The spare anchor 8 days, too long Sent"]),
        side("They owe you", &["Sam: Between Sam and me 8 days Got it"]),
    ];
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for path in [THE_LEADS, &path_of_meeting(LEADS, "2026-12-16")] {
        let answer = app.page(path);
        let sheet = Sheet(answer["page"]["laid"]["sheet"].clone());
        assert_eq!(between(&sheet), own, "{path}");
        assert_eq!(sheet.0["talking"]["caption"], "From this meeting and its work", "{path}");
        assert_eq!(others(&sheet), (json!("Show 2 more with Pat and Sam"), rest.to_vec()), "{path}");
        assert_eq!(
            since_of(&sheet),
            ["You: Drew the plan | 8 December", "Sam: Signed for the port | 7 December"],
            "{path}: and those done"
        );
        let told = answer.to_string();
        for of_another in
            ["Quiet words", "Under the talks", "Under a talk", "Named by the crew", "Settled with Pat", "Of no meeting"]
        {
            assert!(!told.contains(of_another), "{path} tells {of_another:?}: {told}");
        }
    }
    let of_pat = Sheet(app.sheet(SERIES));
    assert_eq!((&of_pat.0["talking"]["caption"], &of_pat.0["talking"]["others"]), (&Value::Null, &Value::Null));
    assert_eq!(between(&of_pat)[0].1.len(), 11, "with one person all are there");
    let who = &of_pat.0["talking"]["between"][0]["promises"][0]["who"];
    assert_eq!(who, &Value::Null, "and the heading names whose they are");
    let both = promised("13131313", "Ask them both", &["they-wait", "pat-doe", "sam-roe"], "n-abc124");
    s.tasks(&json!([both, promised("14141414", "Ask the port", &["they-wait"], "n-abc124")]));
    s.write(THE_LEADS, &series_page("The leads", &["pat-doe", "sam-roe"], "task_tag: they-wait\n"));
    let told = between(&Sheet(app.sheet(THE_LEADS)))[0].1.clone();
    assert_eq!(
        told,
        ["Pat and Sam: Ask them both 8 days, too long Sent", "Pat and Sam: Ask the port 8 days, too long Sent"]
    );
    s.write(THE_LEADS, &series_page("The leads", &["pat-doe", "sam-roe"], ""));
    let both = finished("12121212", "With them both", &["i-wait", "pat-doe", "sam-roe"], "n-abc124", "2026-12-08");
    s.resolved(&json!([both]));
    assert!(since_of(&Sheet(app.sheet(THE_LEADS))).contains(&"They: With them both | 8 December".to_owned()));
    s.tasks(&json!([
        promised("cccccccc", "The spare anchor", &["they-wait", "pat-doe"], ""),
        promised("44444444", "Between Sam and me", &["i-wait", "sam-roe"], ""),
    ]));
    for path in [THE_LEADS, &path_of_meeting(LEADS, "2026-12-16")] {
        let sheet = Sheet(app.sheet(path));
        assert_eq!(others(&sheet), (json!("Show 2 more with Pat and Sam"), rest.to_vec()), "{path}: with none its own");
        assert!(sheet.names().contains(&BETWEEN.to_owned()), "{path}: {:?}", sheet.names());
    }
}

#[test]
fn ac220f_ac220h_the_screens_of_a_group_tell_nothing_of_a_1_1_nor_of_a_review() {
    let s = met(NOW);
    s.write("projects/port.md", &work("The port", "project", "active", "wait", "\nFor [[n-abc124]].\n"));
    let quiet = with(&["Quiet topic"], &["Quiet decision"])
        .replace("## Notes\n", "## Notes\n\nQuiet notes (task:aaaaaaaa), (task:bbbbbbbb).\n");
    s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, "done", &quiet));
    let ahead = path_of_meeting(GROUP, "2026-12-16");
    s.write(&ahead, &of_series(GROUP, "2026-12-16", "planned", BLANK));
    let mine = ["they-wait", "pat-doe"];
    s.tasks(&json!([
        promised("aaaaaaaa", "Quiet promise", &mine, "port"),
        promised("cccccccc", "Finish [[n-abc126]]", &mine, "n-abc124"),
    ]));
    s.resolved(&json!([
        finished("bbbbbbbb", "Quiet, and done", &mine, "port", "2026-12-08"),
        finished("dddddddd", "Finished [[n-abc126]]", &mine, "n-abc124", "2026-12-08"),
    ]));
    s.write(
        "resources/n-abc126.md",
        &pinax_spec::review_page("2026-12-20", "active", Some("pat-doe"), "2026-12-05", "\nOf [[n-abc124]].\n"),
    );
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for path in [THE_LEADS, &ahead] {
        let sheet = app.sheet(path);
        let told = json!([sheet["talking"], sheet["body"], sheet["undated"], sheet["to_come"]]).to_string();
        for word in ["Quiet", "Finish", "n-abc126", "n-abc123", "more with"] {
            assert!(!told.contains(word), "{path} tells {word:?}: {told}");
        }
    }
    assert!(Sheet(app.sheet(SERIES)).0["talking"].to_string().contains("Quiet promise"));
}

fn programs_of(pages: usize) -> [usize; 3] {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.write("resources/pat-doe.md", &pinax_spec::meeting_open::person("Pat Doe"));
    s.write(SERIES, &series_page("1:1 with Pat", &["pat-doe"], ""));
    s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, "done", BLANK));
    let ahead = path_of_meeting(ONE, "2026-12-16");
    s.write(&ahead, &of_series(ONE, "2026-12-16", "planned", BLANK));
    let page = |n: usize| format!("projects/w{n}.md");
    for n in 1..=pages {
        s.write(&page(n), &of_the_meeting(&format!("Work {n}"), "wait"));
    }
    s.pinax(&["reindex"]).ok();
    s.commit_on("2026-11-26", "store: the pages");
    for n in 1..=pages {
        s.says_next(&page(n), "wait", "go");
    }
    s.commit_on("2026-12-05", "projects: what moved");
    let s = s.counting_programs();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let gits = || s.programs_started().iter().filter(|program| !program.contains("git-crypt")).count();
    gits();
    let opened = app.sheet(&ahead);
    let first = gits();
    assert_eq!(opened["talking"]["since"]["pages"].as_array().map(Vec::len), Some(pages), "all have news");
    app.sheet(SERIES);
    let second = gits();
    let text = s.pinax(&["meet", "pat-doe", "--prep"]).ok().stdout;
    let told = gits();
    assert_eq!(text.matches("    next: go\n").count(), pages, "{text}");
    [first, second, told]
}

#[test]
fn ac220j_a_meeting_whose_work_is_thirty_pages_runs_as_many_programs_as_one_whose_work_is_one() {
    assert_eq!(programs_of(30), programs_of(1));
}
