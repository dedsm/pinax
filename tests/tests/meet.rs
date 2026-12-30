use pinax_spec::meeting_open::{ONE, of_series, with};
use pinax_spec::prepared::{
    BLANK, CREW, LEADS, MET, a_group_and_its_promises, finished, met, of_the_meeting, promised, work,
};
use pinax_spec::workload::page;
use pinax_spec::{Run, Sandbox, evidence_page, fm, meeting_with, path_of_meeting, review_page, series_page, task};
use serde_json::json;

const DAY: &str = "2026-12-09";

const SID: &str = "n-0000a1";

const OWED: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

const TOPICS_COMMENT: &str = "<!-- Checkboxes: tick a topic once it has been talked through. `pinax meet` copies every \
                              still-open\n     topic of the series here, marked with an arrow. Drop one on purpose by \
                              striking it: - [ ] ~~text~~ -->";

fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s
}

fn path(date: &str) -> String {
    format!("resources/{SID}/{date}-{SID}.md")
}

fn meet(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["meet"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

#[track_caller]
fn refused(s: &Sandbox, args: &[&str]) -> String {
    let before = s.tree();
    let run = meet(s, args).code(1);
    assert_eq!(run.stdout, "", "{args:?}");
    assert_eq!(s.tree(), before, "a refused meet {args:?} changed the store");
    run.said().join("\n")
}

fn meeting(s: &Sandbox, date: &str, status: &str, topics: &[&str], decisions: &[&str]) {
    s.write(&path(date), &meeting_with(SID, date, status, topics, decisions));
}

fn told(uuid: &str, tags: &[&str], created: &str, summary: &str) -> serde_json::Value {
    let mut t = task(uuid, 1, tags, "");
    t["created"] = json!(format!("{created}T10:00:00+01:00"));
    t["summary"] = json!(summary);
    t
}

#[test]
fn ac197f_a_meeting_page_by_person_and_by_series_in_a_store_that_sets_no_tag() {
    let s = store();
    let run = meet(&s, &["pat-doe"]).ok();
    assert_eq!(run.stdout, format!("{}\n", path(DAY)), "the page's path, alone");
    assert_eq!(
        s.read(&path(DAY)),
        format!(
            "---\ntitle: \"1:1 with Pat — 2026-12-09\"\nkind: resource\nstatus: planned\nowner: me\ncreated: \
             2026-12-09\nupdated: 2026-12-09\nparent: \"[[{SID}]]\"\ntags: [event]\n---\n\n# 1:1 with Pat — \
             2026-12-09\n\n## Topics\n{TOPICS_COMMENT}\n\n## Promises\n<!-- BEGIN generated: pinax meet — open \
             tasks for this series on 2026-12-09 -->\nI owe:\n- none\nThey owe:\n- none\n<!-- END generated -->\n\n## Notes\n\n## Decisions\n<!-- APPEND. `- \
             <what was decided>`. A decision that outlives the meeting also goes to the parent page's ## \
             Decisions. -->\n"
        )
    );
    let run = meet(&s, &[SID, "--date", "2026-12-16"]).ok();
    assert_eq!(run.stdout, format!("{}\n", path("2026-12-16")));
    assert_eq!(
        run.said(),
        [format!(
            "note: {} is still planned — delete it if the meeting moved, or `pinax done` it if it was held",
            path(DAY)
        )]
    );
    meet(&s, &["pat-doe", "--date", "2026-12-02"]).ok();
    let held = s.read(&path("2026-12-02"));
    assert!(held.contains("status: done\n") && held.contains("finished: 2026-12-02\n"), "a past date is held: {held}");
    let list = meet(&s, &["pat-doe", "--list"]).ok();
    assert_eq!(
        list.stdout,
        format!(
            "2026-12-16  planned  {}\n2026-12-09  planned  {}\n2026-12-02  held     {}\n",
            path("2026-12-16"),
            path(DAY),
            path("2026-12-02")
        ),
        "newest first"
    );
    s.pinax(&["check"]).ok();
}

#[test]
fn refusals_write_nothing() {
    let s = store();
    meeting(&s, "2026-12-02", "done", &[], &[]);
    s.person("sam-roe");
    s.series("n-0000a3", "Leads", &["pat-doe", "sam-roe"]);
    s.write("resources/n-0000a9.md", &fm("Old", "resource", "archived", &["series"], "with:\n  - \"[[pat-doe]]\"\n"));
    s.write("areas/example-area.md", &fm("Example area", "area", "active", &[], ""));
    let cases: Vec<(Vec<&str>, String)> = vec![
        (vec!["pat-doe", "--date", "next week"], "pinax: --date 'next week' is not YYYY-MM-DD (or 'today')".into()),
        (
            vec!["pat-doe", "--date", "2026-12-02"],
            format!("pinax: {} is done: a held meeting is not rewritten", path("2026-12-02")),
        ),
        (
            vec!["sam-roe"],
            "pinax: no active series with sam-roe (a 1:1 series has exactly that person in `with`; create one: pinax \
             new resource --series --with sam-roe --cadence 1w)"
                .into(),
        ),
        (
            vec!["n-0000a9"],
            "pinax: resources/n-0000a9.md is archived, not active: a series that ended gets no more meetings (pinax \
             set n-0000a9 status active to resume it)"
                .into(),
        ),
        (vec!["example-area"], "pinax: 'example-area' is neither a series nor a person page".into()),
        (vec!["nobody"], "pinax: no page matching 'nobody'".into()),
        (
            vec![],
            "pinax: name a series or the person it is with: pinax meet <series|person> [--prep | --list | --date D], \
             or pinax meet --series"
                .into(),
        ),
        (vec![SID, "--json"], "pinax: --json goes with --series, --prep or --list (the reads)".into()),
        (
            vec![SID, "--series"],
            "pinax: --series lists every series: it takes no series, no --date and no --topic".into(),
        ),
        (
            vec!["--series", "--topic", "x"],
            "pinax: --series lists every series: it takes no series, no --date and no --topic".into(),
        ),
        (
            vec![SID, "--list", "--topic", "x"],
            "pinax: --topic adds a topic: it does not go with --prep or --list".into(),
        ),
        (
            vec![SID, "--prep", "--topic", "x"],
            "pinax: --topic adds a topic: it does not go with --prep or --list".into(),
        ),
    ];
    for (args, says) in cases {
        assert_eq!(refused(&s, &args), says, "{args:?}");
    }
    s.series("n-0000a2", "Second with Pat", &["pat-doe"]);
    assert_eq!(
        refused(&s, &["pat-doe"]),
        "pinax: 2 active series with pat-doe: 1:1 with Pat (n-0000a1), Second with Pat (n-0000a2) — name one by its ID"
    );
    meet(&s, &["n-0000a3"]).ok();
    assert!(s.store().join("resources/n-0000a3/2026-12-09-n-0000a3.md").exists(), "a group series is met by its id");
    let before = s.tree();
    let run = meet(&s, &[SID, "--prep", "--list"]).code(2);
    assert_eq!(run.stdout, "");
    assert_eq!(s.tree(), before, "two reads together are a usage error");
}

#[test]
fn switched_off_meetings_refuse_meet() {
    let s = store();
    s.write("pinax.toml", "[contexts]\nmeetings = \"off\"\n");
    let said = refused(&s, &["pat-doe"]);
    assert_eq!(
        said,
        "pinax: meetings and reviews are switched off (contexts.meetings = off): set it to auto or on to use series, \
         meetings and neutral IDs"
    );
    let said = refused(&s, &["--series"]);
    assert!(said.starts_with("pinax: meetings and reviews are switched off"), "{said}");
}

#[test]
fn open_topics_carry_forward_by_identity() {
    let s = store();
    meeting(&s, "2026-12-02", "done", &["still open", "covered", "~~dropped~~", "old words", "q"], &[]);
    let first = s.read(&path("2026-12-02"));
    s.write(&path("2026-12-02"), &first.replace("- [ ] covered", "- [x] covered"));
    meet(&s, &["pat-doe", "--date", DAY]).ok();
    let second = s.read(&path(DAY));
    assert!(
        second.contains(&format!(
            "## Topics\n{TOPICS_COMMENT}\n- [ ] ↩ 2026-12-02#479cc7 — still open\n- [ ] ↩ 2026-12-02#c24a0b — old \
             words\n- [ ] ↩ 2026-12-02#22ea1c — q\n\n## Promises\n"
        )),
        "open topics are carried once, oldest first; ticked and struck ones are not:\n{second}"
    );
    assert!(!second.contains("covered") && !second.contains("dropped"), "{second}");
    s.write(
        &path(DAY),
        &second
            .replace("old words", "new words")
            .replacen("- [ ] ↩", "- [x] ↩", 1)
            .replace("status: planned", "status: done"),
    );
    meet(&s, &["pat-doe", "--date", "2026-12-16"]).ok();
    let third = s.read(&path("2026-12-16"));
    assert!(third.contains("- [ ] ↩ 2026-12-02#c24a0b — new words\n"), "a reworded topic keeps its identity: {third}");
    assert!(!third.contains("still open"), "a topic ticked on a later held meeting is closed: {third}");
    assert!(third.contains("- [ ] ↩ 2026-12-02#22ea1c — q\n"), "a topic left open stays carried: {third}");
}

#[test]
fn a_refresh_is_idempotent_and_restores_what_is_missing() {
    let s = store();
    meeting(&s, "2026-12-02", "done", &["keep me"], &[]);
    meet(&s, &["pat-doe", "--date", "2026-12-16"]).ok();
    let first = s.read(&path("2026-12-16"));
    let run = meet(&s, &["pat-doe", "--date", "2026-12-16"]).ok();
    assert_eq!(run.stdout, "", "nothing written");
    assert_eq!(run.said(), [format!("unchanged {}", path("2026-12-16"))]);
    assert_eq!(s.read(&path("2026-12-16")), first);
    let folder: Vec<String> = s.tree().into_keys().filter(|p| p.starts_with(&format!("resources/{SID}/"))).collect();
    assert_eq!(folder, [path("2026-12-02"), path("2026-12-16")], "no second page");
    let without: String = first.split_inclusive('\n').filter(|l| !l.contains('↩')).collect();
    s.write(&path("2026-12-16"), &without);
    meet(&s, &["pat-doe", "--date", "2026-12-16"]).ok();
    let restored = s.read(&path("2026-12-16"));
    assert_eq!(restored.matches('↩').count(), 1, "the missing carry is restored: {restored}");
    assert!(restored.contains("- [ ] ↩ 2026-12-02#8523fc — keep me\n"), "{restored}");
    s.write(
        &path("2026-12-23"),
        &format!(
            "{}\n## Notes\n\nhi\n",
            fm("1:1 with Pat — 2026-12-23", "resource", "planned", &["event"], &format!("parent: \"[[{SID}]]\"\n"))
        ),
    );
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let text = s.read(&path("2026-12-23"));
    assert!(
        text.contains(&format!(
            "# 1:1 with Pat — 2026-12-23\n\n## Topics\n{TOPICS_COMMENT}\n- [ ] ↩ 2026-12-02#8523fc — keep me\n"
        )),
        "## Topics goes after the title of a page without it: {text}"
    );
    assert!(text.contains("## Promises\n<!-- BEGIN generated: pinax meet"), "and the Promises region: {text}");
    assert!(text.contains("## Notes\n\nhi"), "{text}");
}

#[test]
fn the_promises_region_lists_both_directions_for_the_series_people() {
    let s = store();
    s.write("pinax.toml", OWED);
    s.person("sam-roe");
    s.write("resources/n-0000a3.md", &pinax_spec::series_page("Leads", &["sam-roe"], "task_tag: leads\n"));
    s.tasks(&json!([
        told("3f2a1c9e-0000-4000-8000-000000000001", &["owed", "pat-doe"], "2026-12-04", "port guarantees"),
        told("9b0e44d1-0000-4000-8000-000000000002", &["waiting", "pat-doe"], "2026-12-07", "phase-2 estimate"),
        told("aaaaaaaa-0000-4000-8000-000000000003", &["owed", "sam-roe"], "2026-12-04", "for sam only"),
        told("u4", &["owed", "leads"], "2026-12-04", "for the group"),
        told("u5", &["owed", "pat-doe"], "2026-12-05", "merged #12"),
    ]));
    meet(&s, &["pat-doe", "--date", "2026-12-16"]).ok();
    meet(&s, &["n-0000a3", "--date", "2026-12-16"]).ok();
    let text = s.read(&path("2026-12-16"));
    assert!(
        text.contains(
            "## Promises\n<!-- BEGIN generated: pinax meet — open tasks for this series on 2026-12-09 -->\nI \
             owe:\n- port guarantees (since 2026-12-04) — task:3f2a1c9e\n- merged #12 (since 2026-12-05) — \
             task:u5\nThey owe:\n- phase-2 estimate (since 2026-12-07) — task:9b0e44d1\n<!-- END generated \
             -->\n"
        ),
        "{text}"
    );
    assert!(!text.contains("for sam only") && !text.contains("for the group"), "{text}");
    let group = s.read("resources/n-0000a3/2026-12-16-n-0000a3.md");
    assert!(group.contains("I owe:\n- for the group (since 2026-12-04) — task:u4\nThey owe:\n- none\n"), "{group}");
    assert!(!group.contains("for sam only"), "a series' own tag stands for its people: {group}");
    let run = s.pinax(&["check"]).ok();
    assert!(!run.stderr.contains("state reading"), "a summary with a state word passes the state lint: {}", run.stderr);
}

#[test]
fn ac197f_a_store_that_sets_no_tag_has_its_promises_in_the_meeting_and_one_with_both_empty_says_so() {
    let s = store();
    s.tasks(&json!([
        told("3f2a1c9e-0000-4000-8000-000000000001", &["owed", "pat-doe"], "2026-12-04", "port guarantees"),
        told("9b0e44d1-0000-4000-8000-000000000002", &["waiting", "pat-doe"], "2026-12-07", "phase-2 estimate"),
    ]));
    meet(&s, &["pat-doe", "--date", "2026-12-16"]).ok();
    let listed = "open tasks for this series on 2026-12-09 -->\nI owe:\n- port guarantees (since 2026-12-04) — \
                  task:3f2a1c9e\nThey owe:\n- phase-2 estimate (since 2026-12-07) — task:9b0e44d1\n<!-- END generated -->\n";
    let text = s.read(&path("2026-12-16"));
    assert!(text.contains(listed), "{text}");
    s.write("pinax.toml", "[tasks]\nowed_tag = \"\"\nwaiting_tag = \"\"\n");
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let off = "on 2026-12-09 -->\nno task tags configured (tasks.owed_tag, tasks.waiting_tag in pinax.toml)\n<!-- END generated -->\n";
    let text = s.read(&path("2026-12-23"));
    assert!(text.contains(off), "{text}");
}

#[test]
fn an_empty_promises_region_says_why() {
    let s = store();
    s.write("pinax.toml", OWED);
    s.unreadable_task();
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let text = s.read(&path("2026-12-23"));
    assert!(
        text.contains("open tasks for this series on 2026-12-09 -->\ntasks unavailable (open/broken.toml: "),
        "that they are unavailable is said, never an empty list: {text}"
    );
    assert!(text.contains(") on 2026-12-09\n<!-- END generated -->"), "{text}");
    assert!(!text.contains("I owe:"), "{text}");
}

#[test]
fn ac261d_the_promises_of_a_meeting_wait_for_the_tasks_to_be_moved_and_say_so() {
    let s = store();
    s.write("pinax.toml", OWED);
    s.write(".pinax-version", "23\n");
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let text = s.read(&path("2026-12-23"));
    assert!(text.contains("tasks unavailable (") && text.contains("wait to be moved"), "{text}");
    assert!(text.contains("pinax sync") && !text.contains("I owe:"), "{text}");
}

#[test]
fn a_topic_goes_on_the_next_meeting() {
    let s = store();
    let run = meet(&s, &["pat-doe", "--topic", "  agree   the date "]).ok();
    assert_eq!(run.stdout, format!("{}\n", path(DAY)));
    let text = s.read(&path(DAY));
    assert!(text.contains(&format!("## Topics\n{TOPICS_COMMENT}\n- [ ] agree the date\n\n## Promises")), "{text}");
    assert_eq!(
        refused(&s, &["pat-doe", "--topic", "agree the date"]),
        "pinax: 'agree the date' is already a topic of this meeting"
    );
    let run = meet(&s, &["pat-doe", "--topic", "-1 on headcount"]).ok();
    assert_eq!(run.stdout, format!("{}\n", path(DAY)), "the earliest planned page");
    assert!(s.read(&path(DAY)).contains("- [ ] agree the date\n- [ ] -1 on headcount\n"));
    meet(&s, &[SID, "--date", "2026-12-14", "--topic", "ask about the plan"]).ok();
    assert!(s.read(&path("2026-12-14")).contains("- [ ] ask about the plan\n"));
    for (topic, says) in [
        ("↩ 2026-12-02#abc123 — x", "pinax: a topic cannot start with the carry arrow or be struck through"),
        ("~~gone~~", "pinax: a topic cannot start with the carry arrow or be struck through"),
        ("a <!-- b", "pinax: a topic cannot contain an HTML comment marker"),
        ("   ", "pinax: the topic is empty"),
    ] {
        assert_eq!(refused(&s, &["pat-doe", "--topic", topic]), says, "{topic:?}");
    }
    assert_eq!(
        refused(&s, &["pat-doe", "--date", "2026-12-01", "--topic", "late"]),
        "pinax: 2026-12-01 is before today and has no meeting page: a topic goes on a meeting that has not happened \
         yet (name a later --date, or start that meeting first)"
    );
    s.write("resources/n-0000a5.md", &fm("Ad hoc", "resource", "active", &["series"], "with:\n  - \"[[pat-doe]]\"\n"));
    assert_eq!(
        refused(&s, &["n-0000a5", "--topic", "x"]),
        "pinax: resources/n-0000a5.md has no planned meeting and no cadence to date the next one: name the date with \
         --date"
    );
}

#[test]
fn prep_is_read_only_and_lists_state_topics_promises_and_decisions() {
    let s = store();
    s.write("pinax.toml", OWED);
    s.tasks(&json!([told("u1", &["owed", "pat-doe"], "2026-12-04", "port guarantees")]));
    meeting(&s, "2026-12-02", "done", &["open one"], &[]);
    let latest = path("2026-12-05");
    s.write(
        &latest,
        &format!(
            "{}\n## Notes\n\n## Decisions\n- use the new API\n",
            pinax_spec::dated(
                "1:1 with Pat — 2026-12-05",
                "done",
                "2026-12-05",
                &["event"],
                &format!("parent: \"[[{SID}]]\"\n")
            )
        ),
    );
    let before = s.tree();
    let run = meet(&s, &["pat-doe", "--prep"]).ok();
    assert_eq!(s.tree(), before, "--prep writes nothing");
    assert_eq!(
        run.stdout,
        format!(
            "1:1 with Pat — prep (2026-12-09)\nlast 2026-12-05 · next 2026-12-12\n\nSince you last met \
             (2026-12-05)\n  nothing new\n\nOpen topics (1)\n  - ↩ \
             2026-12-02#6096e0 — open one\n\nPromises\n  I owe:\n  - port guarantees (since 2026-12-04) — \
             task:u1\n  They owe:\n  - none\n\nLast decisions (2026-12-05)\n  - use the new API\n\nno ## Topics \
             section on {latest}\n"
        )
    );
}

#[test]
fn series_lists_every_series_where_it_stands() {
    let s = store();
    meeting(&s, "2026-12-02", "done", &[], &[]);
    s.person("sam-roe");
    s.write("resources/n-0000b2.md", &pinax_spec::series_page("Standup", &["sam-roe"], ""));
    s.write(
        "resources/n-0000c3.md",
        &fm("Old sync", "resource", "archived", &["series"], "with:\n  - \"[[sam-roe]]\"\ncadence: 1w\n"),
    );
    s.write(
        "resources/n-0000d4.md",
        &fm("No cadence", "resource", "active", &["series"], "with:\n  - \"[[sam-roe]]\"\n"),
    );
    let run = meet(&s, &["--series"]).ok();
    assert_eq!(
        run.stdout,
        "n-0000b2  Standup  last — · next 2026-12-08 · overdue\nn-0000a1  1:1 with Pat  last 2026-12-02 · next \
         2026-12-09\nn-0000d4  No cadence  last — · next —\nn-0000c3  Old sync  last — · next 2026-12-08\n"
    );
    let empty = Sandbox::new().at(DAY);
    empty.clean_store();
    assert_eq!(empty.pinax(&["meet", "--series"]).ok().stdout, "(no series)\n");
}

fn carry_finding(date: &str) -> String {
    format!(
        "{}: missing open topic(s) from earlier meetings of [[{SID}]]: ↩ 2026-12-02#5e2a5d — carry me — `pinax meet \
         {SID} --date {date}` restores them; strike a topic (~~text~~) to drop it on purpose",
        path(date)
    )
}

#[test]
fn a_meeting_missing_an_open_topic_is_a_warning_in_check() {
    let s = store();
    meeting(&s, "2026-12-02", "done", &["carry me"], &[]);
    meeting(&s, "2026-12-09", "planned", &[], &[]);
    let run = s.pinax(&["check"]).ok();
    assert!(run.stderr.contains(&format!("warning: {}", carry_finding("2026-12-09"))), "{}", run.stderr);
}

fn staged_check(s: &Sandbox, dates: &[&str]) -> Run {
    let mut argv = vec!["add", "--"];
    let paths: Vec<String> = dates.iter().map(|d| path(d)).collect();
    argv.extend(paths.iter().map(String::as_str));
    s.git(&argv).set_up();
    let run = s.pinax(&["check", "--staged"]);
    s.git(&["reset", "-q"]).set_up();
    run
}

fn drop_carry(s: &Sandbox, date: &str) {
    let text = s.read(&path(date));
    let kept: Vec<&str> = text.lines().filter(|l| !l.contains("↩")).collect();
    s.write(&path(date), &format!("{}\n", kept.join("\n")));
}

#[test]
fn the_carry_rule_in_the_gate() {
    let s = Sandbox::new().at(DAY);
    s.hooked_store();
    s.person("pat-doe");
    s.commit_all_past_the_gate("resources: 1 file");
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    meeting(&s, "2026-12-02", "done", &["carry me", "covered"], &[]);
    s.write(&path("2026-12-02"), &s.read(&path("2026-12-02")).replace("- [ ] covered", "- [x] covered"));
    s.commit_all_past_the_gate("resources: 2 files");
    meet(&s, &["pat-doe", "--date", "2026-12-09"]).ok();
    drop_carry(&s, "2026-12-09");
    let run = staged_check(&s, &["2026-12-09"]).code(1);
    assert!(run.stderr.contains(&format!("error: {}", carry_finding("2026-12-09"))), "{}", run.stderr);
    assert!(!run.stderr.contains("covered"), "a ticked topic is not owed: {}", run.stderr);
    std::fs::remove_file(s.store().join(path("2026-12-09"))).expect("removing the page");
    meet(&s, &["pat-doe", "--date", "2026-12-09"]).ok();
    let text = s.read(&path("2026-12-09"));
    for variant in [text.clone(), text.replace("- [ ] ↩", "- [x] ↩"), text.replace("— carry me", "— ~~carry me~~")]
    {
        s.write(&path("2026-12-09"), &variant);
        let run = staged_check(&s, &["2026-12-09"]);
        assert_eq!(run.code, 0, "the carried line, ticked or struck, satisfies it: {}", run.stderr);
    }
    s.write(&path("2026-12-09"), &text.replace("status: planned", "status: done"));
    meeting(&s, "2026-12-05", "done", &[], &[]);
    let run = staged_check(&s, &["2026-12-09", "2026-12-05"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stderr.contains(&format!("warning: {}", carry_finding("2026-12-05"))), "{}", run.stderr);
    s.write(&path("2026-12-09"), &text);
    std::fs::remove_file(s.store().join(path("2026-12-05"))).expect("removing the page");
    meet(&s, &["pat-doe", "--date", "2026-12-16"]).ok();
    meet(&s, &["pat-doe", "--date", "2026-12-17"]).ok();
    drop_carry(&s, "2026-12-16");
    let run = staged_check(&s, &["2026-12-16", "2026-12-17"]).code(1);
    assert!(run.stderr.contains(&format!("error: {}", carry_finding("2026-12-16"))), "{}", run.stderr);
}

#[test]
fn a_topic_goes_to_the_date_the_cadence_gives_when_it_is_still_ahead() {
    let s = store();
    meeting(&s, "2026-12-07", "done", &[], &[]);
    let run = meet(&s, &["pat-doe", "--topic", "ask about the plan"]).ok();
    assert_eq!(run.stdout, format!("{}\n", path("2026-12-14")));
    let text = s.read(&path("2026-12-14"));
    assert!(text.contains("status: planned\n") && text.contains("- [ ] ask about the plan\n"), "{text}");
}

#[test]
fn grace_days_hold_off_overdue() {
    let s = store();
    let overdue = |s: &Sandbox| meet(s, &["--series"]).ok().stdout.contains("· overdue");
    assert!(overdue(&s), "no grace");
    s.write("pinax.toml", "[meetings]\ngrace_days = 1\n");
    assert!(!overdue(&s), "the store's meetings.grace_days");
    s.write("pinax.toml", "[meetings]\ngrace_days = 0\n");
    s.write("resources/n-0000a1.md", &pinax_spec::series_page("1:1 with Pat", &["pat-doe"], "grace_days: 2\n"));
    assert!(!overdue(&s), "the series' own grace_days");
}

#[test]
fn a_foreign_file_at_the_meeting_path_and_date_today() {
    let s = store();
    s.write(&path("2026-12-23"), &fm("Not a meeting", "resource", "planned", &[], ""));
    assert_eq!(
        refused(&s, &["pat-doe", "--date", "2026-12-23"]),
        format!("pinax: {} exists but is not a meeting of {SID}: its `parent` should be [[{SID}]]", path("2026-12-23"))
    );
    let run = meet(&s, &["pat-doe", "--date", "today"]).ok();
    assert_eq!(run.stdout, format!("{}\n", path(DAY)), "today is the clock's day");
}

#[test]
fn a_refresh_replaces_a_promises_region_written_on_another_day() {
    let s = store();
    s.write("pinax.toml", OWED);
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let fresh = s.read(&path("2026-12-23"));
    let stale = fresh.replace(
        "for this series on 2026-12-09 -->\nI owe:\n- none",
        "for this series on 2026-12-01 -->\nI owe:\n- an old line",
    );
    assert_ne!(stale, fresh, "the region as an earlier day wrote it");
    s.write(&path("2026-12-23"), &stale);
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let text = s.read(&path("2026-12-23"));
    assert!(!text.contains("an old line") && !text.contains("on 2026-12-01"), "{text}");
    assert_eq!(text.matches("<!-- BEGIN generated: pinax meet").count(), 1, "replaced in place: {text}");
    assert!(text.contains("for this series on 2026-12-09 -->\nI owe:\n- none\n"), "{text}");
}

#[test]
fn ac182c_a_refresh_replaces_a_promises_region_that_names_the_old_program() {
    let s = store();
    s.write("pinax.toml", OWED);
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let fresh = s.read(&path("2026-12-23"));
    let old = fresh
        .replace("— open tasks for this series on 2026-12-09", "— open dstask tasks for this series on 2026-12-01")
        .replacen("I owe:\n- none", "I owe:\n- An old promise — dstask:00000001", 1)
        .replace("<!-- END generated -->", "<!-- END generated -->\n\nMine to keep.");
    assert!(old.contains("open dstask tasks") && old.contains("- An old promise"), "{old}");
    s.write(&path("2026-12-23"), &old);
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    assert_eq!(
        s.read(&path("2026-12-23")),
        old.replace("open dstask tasks", "open tasks")
            .replace("2026-12-01", "2026-12-09")
            .replace("An old promise — dstask:00000001", "none")
    );
}

#[test]
fn ac182b_a_series_lists_no_task_by_what_its_dstask_tag_says() {
    let s = store();
    s.write("pinax.toml", OWED);
    s.write("resources/n-0000a3.md", &pinax_spec::series_page("Leads", &["pat-doe"], "dstask_tag: leads\n"));
    s.tasks(&json!([
        told("u1", &["owed", "pat-doe"], "2026-12-04", "for pat only"),
        told("u4", &["owed", "leads"], "2026-12-04", "for the group"),
    ]));
    let prep = meet(&s, &["n-0000a3", "--prep"]).ok().stdout;
    assert!(prep.contains("for pat only") && !prep.contains("for the group"), "{prep}");
}

const PREPARED_AT: &str = "2026-12-09T09:00:00Z";

fn told_since(text: &str) -> &str {
    let from = text.find("Since you last met").unwrap_or_else(|| panic!("no such part: {text}"));
    text[from..].split("\n\n").next().unwrap_or_default()
}

#[track_caller]
fn since(s: &Sandbox, of: &str) -> String {
    told_since(&meet(s, &[of, "--prep"]).ok().stdout).to_owned()
}

fn under<'t>(text: &'t str, heading: &str) -> &'t str {
    text.split("\n\n").find(|part| part.starts_with(heading)).unwrap_or_else(|| panic!("no {heading:?}: {text}"))
}

#[test]
fn ac220a_the_work_of_a_meeting_is_what_links_to_it_or_from_it_and_stands_blocked_first_and_finished_last() {
    let s = met(PREPARED_AT);
    let planned = path_of_meeting(ONE, "2026-12-16");
    let earlier = path_of_meeting(ONE, "2026-11-25");
    let links = |body: &str, to: &str| body.replace("## Notes\n", &format!("## Notes\n\nOf [[{to}]].\n"));
    s.write("resources/n-abc123.md", &(series_page("1:1 with Pat", &["pat-doe"], "") + "\nAbout [[port]].\n"));
    s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, "done", &links(BLANK, "yard")));
    s.write(&planned, &of_series(ONE, "2026-12-16", "planned", &links(BLANK, "quay")));
    s.write(&earlier, &of_series(ONE, "2026-11-25", "done", &links(BLANK, "mast")));
    let to = |to: &str| format!("\nFor [[{to}]].\n");
    let of = |title: &str, kind: &str, body: &str| work(title, kind, "active", "wait", body);
    for (path, text) in [
        ("projects/port.md", of("the port", "project", "")),
        ("goals/yard.md", of("a yard", "goal", "")),
        ("projects/quay.md", of("Quay", "initiative", "")),
        ("areas/sea.md", of("The sea", "area", &to("n-abc123"))),
        ("projects/crew.md", of("A crew", "project", &to("2026-11-25-n-abc123"))),
        ("projects/bell.md", of("A bell", "project", &to("2026-12-16-n-abc123"))),
        (
            "projects/hull.md",
            page("The hull", "project", "active", "2026-11-01", &[("next", "wait"), ("parent", "[[n-abc123]]")]),
        ),
        ("projects/keel.md", of("Keel", "project", &to("n-abc123"))),
        ("projects/dull.md", of("Dull", "project", &to("n-abc123"))),
        ("projects/mast.md", of("The mast, of an older meeting alone", "project", "")),
        ("projects/rope.md", of("Of the person alone", "project", &to("pat-doe"))),
        ("projects/leads.md", of("Of the leads", "project", &to("n-abc124"))),
        ("resources/tide.md", of("A page of another kind", "resource", &to("n-abc123"))),
    ] {
        s.write(path, &text);
    }
    s.commit_on("2026-11-26", "store: the work");
    for path in [
        "projects/port.md",
        "goals/yard.md",
        "projects/quay.md",
        "areas/sea.md",
        "projects/crew.md",
        "projects/bell.md",
        "projects/hull.md",
        "projects/keel.md",
        "projects/mast.md",
        "projects/rope.md",
        "projects/leads.md",
        "resources/tide.md",
    ] {
        s.says_next(path, "wait", "go");
    }
    let stands =
        |path: &str, status: &str| s.write(path, &s.read(path).replace("status: active", &format!("status: {status}")));
    stands("projects/port.md", "blocked");
    stands("projects/bell.md", "blocked");
    stands("projects/hull.md", "done");
    stands("projects/crew.md", "archived");
    s.commit_on("2026-12-05", "store: what moved");
    assert_eq!(
        since(&s, "pat-doe"),
        "Since you last met (2026-12-02)\n\
         \x20 [[bell]] A bell · blocked\n    now blocked\n    next: go\n\
         \x20 [[port]] the port · blocked\n    now blocked\n    next: go\n\
         \x20 [[yard]] a yard · active\n    next: go\n\
         \x20 [[keel]] Keel · active\n    next: go\n\
         \x20 [[quay]] Quay · active\n    next: go\n\
         \x20 [[sea]] The sea · active\n    next: go\n\
         \x20 [[crew]] A crew · archived\n    now archived\n    next: go\n\
         \x20 [[hull]] The hull · done\n    now done\n    next: go"
    );
}

#[test]
fn ac220a_a_meeting_with_nothing_new_says_so_and_one_never_held_has_no_such_part() {
    let s = met(PREPARED_AT);
    s.write("projects/port.md", &of_the_meeting("The port", "wait"));
    s.commit_on("2026-11-26", "store: the work");
    let text = meet(&s, &["pat-doe", "--prep"]).ok().stdout;
    assert!(
        text.contains(
            "last 2026-12-02 · next 2026-12-09\n\nSince you last met (2026-12-02)\n  nothing new\n\nOpen topics (0)\n"
        ),
        "{text}"
    );
    for status in ["planned", "archived"] {
        s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, status, BLANK));
        let text = meet(&s, &["pat-doe", "--prep"]).ok().stdout;
        assert!(!text.contains("Since you last met") && !text.contains("nothing new"), "{status}: {text}");
    }
    s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, "done", BLANK));
    s.write("resources/n-abc123.md", &series_page("1:1 with Pat", &["pat-doe"], "").replace("cadence: 1w\n", ""));
    let text = meet(&s, &["pat-doe", "--prep"]).ok().stdout;
    assert!(
        text.contains("last 2026-12-02 · next —\n\nSince you last met (2026-12-02)\n"),
        "with no next date: {text}"
    );
}

const PUT_IN_ORDER: &str = "
For [[n-abc123]].

## Milestones

- [x] 2026-11-20 — A crew
- [ ] 2026-12-20 — The first week
- [ ] A bell

## State

It floats. Slowly.

## Decisions

### By sea — 2026-11-20
";

#[test]
fn ac220b_the_news_of_a_page_is_where_it_stands_what_was_reached_what_was_decided_and_the_next_step() {
    let s = met(PREPARED_AT);
    let of = |title: &str, next: &str, body: &str| work(title, "project", "active", next, body);
    for (path, title) in [
        ("projects/a.md", "A feed"),
        ("projects/b.md", "B put in order"),
        ("projects/c.md", "C without a step"),
        ("projects/d.md", "D not committed"),
    ] {
        s.write(path, &of(title, "wait", PUT_IN_ORDER));
    }
    s.commit_on("2026-11-26", "store: the work");
    let all = PUT_IN_ORDER
        .replace("- [ ] 2026-12-20 — The first week", "- [x] 2026-12-20 — The first week")
        .replace("- [ ] A bell", "- [x] A **bell**")
        + "\nIt is cheaper.\n\n### Bo steers past [[port]] — 2026-12-05\n\n### ~~By air~~ — 2026-12-06\n\n### ~By foot~ — 2026-12-06\n\n\
           ### ~~By rail — 2026-12-07~~\n\n### The same day — 2026-12-02\n\n### No day\n";
    s.write("projects/a.md", &of("A feed", "ask the port", &all).replace("status: active", "status: blocked"));
    let ordered = "\n## State\n\nIt floats.\nSlowly.\n\n## Decisions\n\n### By sea — 2026-11-20\n\n## Milestones\n\n\
                   - [ ] A bell\n- [ ] 2026-12-24 — The first week\n- [x] 2026-11-20 — A crew aboard\n\nOf [[n-abc123]].\n";
    s.write(
        "projects/b.md",
        &of("B put in order", "wait", ordered).replace(
            "updated: 2026-11-01",
            "updated: 2026-12-05\nsummary: It floats\ndue: 2026-12-30\nattention: focus",
        ),
    );
    s.write("projects/c.md", &of("C without a step", "wait", PUT_IN_ORDER).replace("next: wait\n", ""));
    s.commit_on("2026-12-05", "store: what moved");
    s.says_next("projects/d.md", "wait", "go");
    assert_eq!(
        since(&s, "pat-doe"),
        "Since you last met (2026-12-02)\n\
         \x20 [[a]] A feed · blocked\n\
         \x20   now blocked\n\
         \x20   reached: The first week\n\
         \x20   reached: A **bell**\n\
         \x20   decided 2026-12-05: Bo steers past [[port]]\n\
         \x20   next: ask the port\n\
         \x20 [[d]] D not committed · active\n\
         \x20   next: go"
    );
}

#[test]
fn ac234a_a_milestone_ticked_since_is_told_unless_one_ticked_that_day_with_its_date_is_gone() {
    let s = met(PREPARED_AT);
    let cases: [(&str, &str, &str, &[&str]); 14] = [
        (
            "an older one is tidied away",
            "[x] 2026-11-01 — A crew",
            "[x] 2026-12-20 — The first week",
            &["The first week"],
        ),
        (
            "an older one is tidied away, and it was open",
            "[x] 2026-11-01 — A crew\n- [ ] 2026-12-20 — The first week",
            "[x] 2026-12-20 — The first week",
            &["The first week"],
        ),
        (
            "an older one is reworded beside it",
            "[x] 2026-11-01 — A crew\n- [ ] 2026-12-20 — The first week",
            "[x] 2026-11-01 — A crew aboard\n- [x] 2026-12-20 — The first week afloat",
            &["The first week afloat"],
        ),
        (
            "several are tidied away",
            "[x] 2026-11-01 — A crew\n- [x] 2026-11-02 — A keel\n- [x] A mast",
            "[x] 2026-12-20 — The first week\n- [x] 2026-12-21 — A bell",
            &["The first week", "A bell"],
        ),
        ("it is reworded", "[x] 2026-11-01 — A crew", "[x] 2026-11-01 — A crew aboard", &[]),
        ("it is given another date", "[x] 2026-11-01 — A crew", "[x] 2026-11-03 — A crew", &[]),
        (
            "one of the same words and an older date is tidied away",
            "[x] 2026-11-01 — Report sent\n- [ ] 2026-12-20 — Report sent",
            "[x] 2026-12-20 — Report sent",
            &["Report sent"],
        ),
        ("one with no date is reworded", "[x] A crew", "[x] A crew aboard", &["A crew aboard"]),
        ("one with no date comes after one with a date", "[x] 2026-11-01 — A crew", "[x] A bell", &["A bell"]),
        ("one with a date comes after one with none", "[x] A crew", "[x] 2026-11-01 — A bell", &["A bell"]),
        (
            "of two with one date, the one tidied away hides the other",
            "[x] 2026-11-01 — A crew\n- [ ] 2026-11-01 — A keel",
            "[x] 2026-11-01 — A keel",
            &[],
        ),
        (
            "the other of that date is still there",
            "[x] 2026-11-01 — A crew\n- [ ] 2026-11-01 — A keel",
            "[x] 2026-11-01 — A crew\n- [x] 2026-11-01 — A keel",
            &["A keel"],
        ),
        (
            "one reworded hides one alone",
            "[x] 2026-11-01 — A crew",
            "[x] 2026-11-01 — A crew aboard\n- [x] 2026-11-01 — A keel",
            &["A keel"],
        ),
        ("one with no date was ticked already", "[x] A crew\n- [ ] A bell", "[x] A crew\n- [x] A bell", &["A bell"]),
    ];
    let of = |milestones: &str| format!("\nFor [[n-abc123]].\n\n## Milestones\n\n- {milestones}\n");
    let path = |n: usize| format!("projects/m{n}.md");
    let write = |n: usize, what: &str, body: &str| {
        s.write(&path(n), &work(&format!("{n:02}: {what}"), "project", "active", "wait", &of(body)));
    };
    for (n, (what, was, ..)) in cases.iter().enumerate() {
        write(n, what, was);
    }
    s.commit_on("2026-11-26", "store: the work");
    for (n, (what, _, now, _)) in cases.iter().enumerate() {
        write(n, what, now);
    }
    let told: String = cases
        .iter()
        .enumerate()
        .filter(|(_, (.., told))| !told.is_empty())
        .map(|(n, (what, .., told))| {
            let reached: String = told.iter().map(|of| format!("\n    reached: {of}")).collect();
            format!("\n  [[m{n}]] {n:02}: {what} · active{reached}")
        })
        .collect();
    assert_eq!(since(&s, "pat-doe"), format!("Since you last met (2026-12-02){told}"));
}

#[test]
fn ac220b_the_page_of_that_day_is_the_last_one_committed_by_its_midnight_and_one_moved_since_is_the_same() {
    let s = met(PREPARED_AT);
    for (path, title) in [
        ("projects/a.md", "A of that evening"),
        ("projects/b.md", "B after midnight"),
        ("projects/c.md", "C moved"),
        ("projects/d.md", "D moved, then changed"),
        ("projects/e.md", "E moved, not committed"),
        ("projects/f.md", "F changed twice"),
        ("projects/g.md", "G moved twice and dated"),
    ] {
        s.write(path, &of_the_meeting(title, "wait"));
    }
    s.commit_on("2026-11-26", "store: the work");
    s.says_next("projects/a.md", "wait", "go");
    s.commit_at("2026-12-02T23:59:00+00:00", "projects: 1 file");
    s.says_next("projects/b.md", "wait", "go");
    s.commit_at("2026-12-03T00:01:00+00:00", "projects: 1 file");
    std::fs::create_dir_all(s.store().join("archive")).expect("the archive");
    for (from, to) in [("c", "archive/c-moved.md"), ("d", "projects/d-moved.md"), ("g", "projects/g-moved.md")] {
        s.git(&["mv", &format!("projects/{from}.md"), to]).ok();
    }
    s.commit_on("2026-12-04", "store: 3 files");
    s.says_next("projects/d-moved.md", "wait", "go");
    s.says_next("projects/f.md", "wait", "soon");
    s.commit_on("2026-12-05", "projects: 2 files");
    s.says_next("projects/f.md", "soon", "wait");
    s.write("projects/h.md", &(of_the_meeting("H made since", "begin") + "\n## Milestones\n\n- [x] Begun\n\n## Decisions\n\n### By sea — 2026-12-06\n\n### By land — 2026-11-20\n"));
    s.git(&["mv", "projects/g-moved.md", "archive/g.md"]).ok();
    s.write("archive/g.md", &s.read("archive/g.md").replace("updated: 2026-11-01", "updated: 2026-12-06"));
    s.commit_on("2026-12-06", "projects: 3 files");
    s.pinax(&["mv", "projects/e.md", "projects/e-moved"]).ok();
    s.write("projects/i.md", &of_the_meeting("I made today", "").replace("next: \n", ""));
    assert_eq!(
        since(&s, "pat-doe"),
        "Since you last met (2026-12-02)\n\
         \x20 [[b]] B after midnight · active\n    next: go\n\
         \x20 [[d-moved]] D moved, then changed · active\n    next: go\n\
         \x20 [[h]] H made since · active\n    new\n    decided 2026-12-06: By sea\n    next: begin\n\
         \x20 [[i]] I made today · active\n    new"
    );
}

#[test]
fn ac220b_the_day_ends_at_midnight_where_the_person_is() {
    let s = met(PREPARED_AT).in_zone("<-05>5");
    for (path, title) in [("projects/a.md", "A of that evening"), ("projects/b.md", "B after midnight")] {
        s.write(path, &of_the_meeting(title, "wait"));
    }
    s.commit_on("2026-11-26", "store: the work");
    s.says_next("projects/a.md", "wait", "go");
    s.commit_at("2026-12-03T04:59:00+00:00", "projects: 1 file");
    s.says_next("projects/b.md", "wait", "go");
    s.commit_at("2026-12-03T05:01:00+00:00", "projects: 1 file");
    assert_eq!(
        since(&s, "pat-doe"),
        "Since you last met (2026-12-02)\n  [[b]] B after midnight · active\n    next: go"
    );
}

#[test]
fn ac220b_when_the_history_does_not_reach_that_day_only_decisions_are_told() {
    let decided = "\n## Milestones\n\n- [x] Begun\n\n## Decisions\n\n### By sea — 2026-12-06\n";
    let told = "Since you last met (2026-12-02)\n  [[a]] A · active\n    decided 2026-12-06: By sea";
    let begins_late = |s: &Sandbox| {
        s.git(&["update-ref", "-d", "HEAD"]).ok();
        s.commit_on("2026-12-03", "store: the pages");
    };
    let nothing: fn(&Sandbox) = |_| {};
    for (what, on) in [("a history that begins later", begins_late as fn(&Sandbox)), ("no commit at all", nothing)] {
        let s = Sandbox::new().at(PREPARED_AT);
        if what == "no commit at all" {
            s.clean_store();
        } else {
            s.crypt_store();
            s.clean_store();
        }
        s.series(ONE, "1:1 with Pat", &["pat-doe"]);
        s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, "done", BLANK));
        s.write("projects/a.md", &(of_the_meeting("A", "go") + decided));
        s.write("projects/b.md", &of_the_meeting("B", "go"));
        on(&s);
        assert_eq!(since(&s, "pat-doe"), told, "{what}");
        s.write("projects/b.md", &of_the_meeting("B", "stop"));
        assert_eq!(since(&s, "pat-doe"), told, "{what}, a page changed");
    }
}

#[test]
fn ac220c_what_was_done_between_them_since_is_told_the_latest_first() {
    let s = met(PREPARED_AT);
    let (mine, theirs) = (["they-wait", "pat-doe"], ["i-wait", "pat-doe"]);
    s.tasks(&json!([promised("aaaaaaaa", "Still open", &mine, "")]));
    s.resolved(&json!([
        finished("11111111", "Found who\n signs", &theirs, "", "2026-12-05"),
        finished("22222222", "Sent the plan", &mine, "", "2026-12-08"),
        finished("33333333", "On the day itself", &mine, "", "2026-12-02"),
        finished("44444444", "With Sam alone", &["they-wait", "sam-roe"], "", "2026-12-08"),
        finished("55555555", "Owed by nobody", &["pat-doe"], "", "2026-12-08"),
        finished("66666666", "Both ways", &["they-wait", "i-wait", "pat-doe"], "", "2026-12-07"),
    ]));
    let done = "  Done between you\n    I: Sent the plan (2026-12-08)\n    I: Both ways (2026-12-07)\n    \
                They: Found who signs (2026-12-05)";
    assert_eq!(since(&s, "pat-doe"), format!("Since you last met (2026-12-02)\n{done}"));
    s.write("projects/a.md", &of_the_meeting("A", "go"));
    assert_eq!(
        since(&s, "pat-doe"),
        format!("Since you last met (2026-12-02)\n  [[a]] A · active\n    new\n    next: go\n{done}"),
        "after the pages"
    );
    s.unreadable_task();
    let text = since(&s, "pat-doe");
    assert!(text.contains("[[a]]") && !text.contains("Done between you"), "{text}");
}

#[test]
fn ac220d_a_group_s_promises_are_those_of_its_meetings_and_their_work_and_the_others_a_count() {
    let s = met(PREPARED_AT);
    a_group_and_its_promises(&s);
    s.commit_on("2026-11-26", "store: the work");
    let text = meet(&s, &[LEADS, "--prep"]).ok().stdout;
    assert_eq!(
        under(&text, "Promises"),
        "Promises\n  I owe:\n\
         \x20 - Under the port (since 2026-12-01) — task:22222222\n\
         \x20 - Named by both (since 2026-12-01) — task:99999999\n\
         \x20 - Named by the leads (since 2026-12-01) — task:aaaaaaaa\n\
         \x20 - Named by the leads long ago (since 2026-12-01) — task:abababab\n\
         \x20 - Under the leads (since 2026-12-01) — task:bbbbbbbb\n\
         \x20 They owe:\n\
         \x20 - Under a meeting of the leads (since 2026-12-01) — task:11111111\n\
         \x20 - Named ahead (since 2026-12-01) — task:dddddddd\n\
         \x20 2 more with them, not of this meeting: pinax task list --with <person>"
    );
    assert_eq!(
        told_since(&text),
        "Since you last met (2026-12-02)\n  Done between you\n    I: Drew the plan (2026-12-08)\n    They: Signed \
         for the port (2026-12-07)",
        "a page with no news keeps its promises among them"
    );
    let of_pat = meet(&s, &["pat-doe", "--prep"]).ok().stdout;
    for all in [
        "Under the port",
        "The spare anchor",
        "Quiet words with Pat",
        "Quiet words of long ago",
        "Under the talks with Pat",
        "Under a talk with Pat",
        "Named by the crew",
    ] {
        assert!(under(&of_pat, "Promises").contains(all), "with one person all are there, {all:?}: {of_pat}");
    }
    assert!(!of_pat.contains("more with them") && told_since(&of_pat).contains("I: Settled with Pat"), "{of_pat}");
    let ended = series_page("1:1 with Pat", &["pat-doe"], "").replace("status: active", "status: archived");
    s.write("resources/n-abc123.md", &ended);
    assert_eq!(meet(&s, &[LEADS, "--prep"]).ok().stdout, text, "what a 1:1 that ended promised is told no more");
    s.write("projects/port.md", &s.read("projects/port.md").replace("[[n-abc124]]", "[[n-abc125]]"));
    let of_the_crew = meet(&s, &[CREW, "--prep"]).ok().stdout;
    assert!(under(&of_the_crew, "Promises").contains("Named by the crew"), "{of_the_crew}");
    assert!(!of_the_crew.contains("Named by the leads"), "nor is one of the leads told to the crew: {of_the_crew}");
}

#[test]
fn ac220d_a_group_with_no_promise_of_its_own_still_says_how_many_others_are_open() {
    let s = met(PREPARED_AT);
    s.tasks(&json!([
        promised("cccccccc", "The spare anchor", &["they-wait", "pat-doe"], ""),
        promised("44444444", "Between Sam and me", &["i-wait", "sam-roe"], ""),
    ]));
    let text = meet(&s, &[LEADS, "--prep"]).ok().stdout;
    assert_eq!(
        under(&text, "Promises"),
        "Promises\n  I owe:\n  - none\n  They owe:\n  - none\n  2 more with them, not of this meeting: pinax task list \
         --with <person>"
    );
}

#[test]
fn ac220d_what_pinax_meet_writes_on_the_page_of_a_group_s_meeting_is_everything_open_with_them_as_before() {
    let s = met(PREPARED_AT);
    a_group_and_its_promises(&s);
    meet(&s, &[LEADS, "--date", "2026-12-16"]).ok();
    let text = s.read(&path_of_meeting(LEADS, "2026-12-16"));
    for all in ["Under the port", "The spare anchor", "Between Sam and me", "Quiet words with Pat", "Named by the crew"]
    {
        assert!(text.contains(all), "{all:?}: {text}");
    }
    assert!(!text.contains("more with them"), "{text}");
}

const REVIEW: &str = "resources/n-abc126.md";

const EVIDENCE: &str = "resources/n-abc127.md";

#[test]
fn ac220f_nothing_of_a_review_or_of_evidence_is_in_a_preparation_nor_counted() {
    let s = met(PREPARED_AT);
    let decided = |link: &str| format!("\n## Decisions\n\n### As [[{link}]] says — 2026-12-06\n");
    s.write(
        REVIEW,
        &review_page("2026-12-20", "active", Some("pat-doe"), "2026-12-05", "\nOf [[n-abc123]] and [[n-abc124]].\n"),
    );
    let evidence = "- 2026-12-04 — steered well (task:eeeeeeee), (task:ffffffff)";
    s.write(EVIDENCE, &evidence_page(Some("pat-doe"), &[evidence]));
    s.write(
        "projects/judged.md",
        &page(
            "A review kept as work",
            "project",
            "active",
            "2026-12-05",
            &[("tags", "[perf-review]"), ("next", "judge")],
        )
        .replace("# A review", "Of [[n-abc123]] and [[n-abc124]].\n\n# A review"),
    );
    let of_it = [(ONE, "projects/a.md"), (LEADS, "projects/b.md")];
    let body = |sid: &str| format!("\nFor [[{sid}]].\n\n## Milestones\n\n- [ ] Read [[n-abc127]]\n- [ ] Sail\n");
    for (sid, path) in of_it {
        s.write(path, &work("Told", "project", "active", "wait", &body(sid)));
    }
    s.commit_on("2026-11-26", "store: the work");
    for (sid, path) in of_it {
        let body = body(sid).replace("[ ]", "[x]") + &decided("n-abc126");
        s.write(path, &work("Told", "project", "active", "finish [[n-abc126|it]]", &body));
        s.write(
            &path_of_meeting(sid, MET),
            &of_series(
                sid,
                MET,
                "done",
                &with(&["Read [[n-abc127]]", "Tides"], &["As [[n-abc126]] says", "Go by sea"]),
            ),
        );
    }
    let of = |sid: &str| {
        let mine = ["they-wait", "pat-doe"];
        json!([
            promised("aaaaaaaa", "Finish [[n-abc126]]", &mine, sid),
            promised("bbbbbbbb", "Under the review", &mine, "n-abc126"),
            promised("eeeeeeee", "Told as evidence", &mine, sid),
            promised("cccccccc", "Send the plan", &mine, sid),
        ])
    };
    for (named, sid) in [("pat-doe", ONE), (LEADS, LEADS)] {
        s.tasks(&of(sid));
        let done =
            |id: &str, text: &str, under: &str| finished(id, text, &["they-wait", "pat-doe"], under, "2026-12-08");
        s.resolved(&json!([
            done("dddddddd", "Wrote the review", "n-abc126"),
            done("99999999", "Finished [[n-abc126]]", sid),
            done("ffffffff", "Done as evidence", sid),
        ]));
        let text = meet(&s, &[named, "--prep"]).ok().stdout;
        assert_eq!(
            told_since(&text),
            format!(
                "Since you last met (2026-12-02)\n  [[{}]] Told · active\n    reached: Sail",
                if sid == ONE { "a" } else { "b" }
            )
        );
        assert!(text.contains("Open topics (1)\n") && text.contains("— Tides\n"), "{text}");
        assert_eq!(
            under(&text, "Promises"),
            "Promises\n  I owe:\n  - Send the plan (since 2026-12-01) — task:cccccccc\n  They owe:\n  - none"
        );
        assert_eq!(under(&text, "Last decisions"), "Last decisions (2026-12-02)\n  - Go by sea\n");
        let doc = meet(&s, &[named, "--prep", "--json"]).ok();
        for word in [
            "n-abc126",
            "n-abc127",
            "A review kept",
            "Finish",
            "Under the review",
            "Told as evidence",
            "Wrote the review",
            "Done as evidence",
        ] {
            assert!(!text.contains(word) && !doc.stdout.contains(word), "{word:?} is told: {text}\n{}", doc.stdout);
        }
        let entry = &doc.json()["series"];
        assert_eq!((&entry["owe"], &entry["open_topics"]), (&json!(1), &json!(1)), "nor is one counted: {entry}");
    }
}

#[test]
fn ac220f_nothing_of_a_1_1_is_in_the_preparation_of_a_group_and_what_is_named_on_both_is() {
    let s = met(PREPARED_AT);
    s.write("projects/port.md", &work("The port", "project", "active", "wait", "\nFor [[n-abc124]] and [[n-abc123]].\n\n## Decisions\n\n### Pay Pat more, from [[2026-12-02-n-abc123]] — 2026-12-05\n\n### By sea — 2026-12-05\n"));
    let quiet =
        with(&["Quiet topic"], &["Quiet decision"]).replace("## Notes\n", "## Notes\n\nQuiet notes (task:aaaaaaaa).\n");
    s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, "done", &quiet));
    let mine = ["they-wait", "pat-doe"];
    s.tasks(&json!([
        promised("aaaaaaaa", "Quiet promise", &mine, "port"),
        promised("cccccccc", "Do as [[2026-12-02-n-abc123]] settled", &mine, "n-abc124"),
        promised("dddddddd", "Do as [[n-abc123]] settled", &mine, ""),
    ]));
    s.resolved(&json!([
        finished("bbbbbbbb", "Quiet, and done", &mine, "n-abc123", "2026-12-08"),
        finished("eeeeeeee", "Did as [[2026-12-02-n-abc123|that]] settled", &mine, "port", "2026-12-08"),
    ]));
    let (text, doc) = (meet(&s, &[LEADS, "--prep"]).ok().stdout, meet(&s, &[LEADS, "--prep", "--json"]).ok());
    for word in ["Quiet", "quiet", "n-abc123", "aaaaaaaa", "Pay Pat", "settled", "more with them"] {
        assert!(!text.contains(word) && !doc.stdout.contains(word), "{word:?} is told: {text}\n{}", doc.stdout);
    }
    assert!(text.contains("    decided 2026-12-05: By sea\n"), "{text}");
    let entry = &doc.json()["series"];
    assert_eq!((&entry["owe"], &entry["owed"]), (&json!(0), &json!(0)), "no count tells of one: {entry}");
    let of_pat = meet(&s, &["pat-doe", "--prep"]).ok().stdout;
    for told in [
        "Quiet promise",
        "I: Quiet, and done",
        "Quiet topic",
        "Quiet decision",
        "Pay Pat more",
        "Do as [[n-abc123]] settled",
        "I: Did as",
    ] {
        assert!(of_pat.contains(told), "{told:?}: {of_pat}");
    }
    let named = BLANK.replace("## Notes\n", "## Notes\n\nPat brings it (task:aaaaaaaa).\n");
    s.write(&path_of_meeting(LEADS, MET), &of_series(LEADS, MET, "done", &named));
    let text = meet(&s, &[LEADS, "--prep"]).ok().stdout;
    assert!(under(&text, "Promises").contains("- Quiet promise"), "those present made it: {text}");
}

#[test]
fn ac264f_ac264g_what_moved_tells_a_milestone_by_its_code_and_never_says_it() {
    let s = met(PREPARED_AT);
    let cases: [(&str, &str, &str, &[&str]); 13] = [
        (
            "its words and its date were changed",
            "[x] 2026-11-01 — A crew ^maaaa",
            "[x] 2026-12-01 — Everyone aboard ^maaaa",
            &[],
        ),
        ("one with no date is reworded", "[x] A crew ^maaaa", "[x] Everyone aboard ^maaaa", &[]),
        (
            "it is reached and reworded",
            "[ ] 2026-12-20 — The first week ^maaaa",
            "[x] 2026-12-24 — Week one ^maaaa",
            &["Week one"],
        ),
        (
            "a new one has the words of another",
            "[x] 2026-11-01 — Report sent ^maaaa",
            "[x] 2026-11-01 — Report sent ^maaaa\n- [x] 2026-12-01 — Report sent ^mbbbb",
            &["Report sent"],
        ),
        (
            "a new one has the words of one tidied away",
            "[x] 2026-11-01 — Report sent ^maaaa",
            "[x] 2026-12-01 — Report sent ^mbbbb",
            &["Report sent"],
        ),
        (
            "a new one has the date of one tidied away",
            "[x] 2026-11-01 — A crew ^maaaa",
            "[x] 2026-11-01 — A keel ^mbbbb",
            &["A keel"],
        ),
        (
            "two took each other's words",
            "[x] 2026-11-01 — A crew ^maaaa\n- [ ] 2026-12-01 — A keel ^mbbbb",
            "[x] 2026-12-01 — A keel ^maaaa\n- [ ] 2026-11-01 — A crew ^mbbbb",
            &[],
        ),
        (
            "the other of two is reached",
            "[x] 2026-11-01 — Report sent ^maaaa\n- [ ] 2026-12-01 — Report sent ^mbbbb",
            "[x] 2026-11-01 — Report sent ^maaaa\n- [x] 2026-12-01 — Report sent ^mbbbb",
            &["Report sent"],
        ),
        ("it had no code that day", "[x] 2026-11-01 — A crew", "[x] 2026-11-01 — A crew ^maaaa", &[]),
        (
            "it had no code that day and is reworded",
            "[x] 2026-11-01 — A crew",
            "[x] 2026-11-01 — Everyone aboard ^maaaa",
            &[],
        ),
        (
            "neither had a code that day and one is reached",
            "[x] 2026-11-01 — Report sent\n- [ ] 2026-12-01 — Report sent",
            "[x] 2026-11-01 — Report sent ^maaaa\n- [x] 2026-12-01 — Report sent ^mbbbb",
            &["Report sent"],
        ),
        (
            "one typed by hand has no code yet",
            "[x] 2026-11-01 — Report sent ^maaaa",
            "[x] 2026-12-01 — Report is sent ^maaaa\n- [x] 2026-11-01 — Report sent",
            &["Report sent"],
        ),
        ("it was open that day and is still", "[ ] 2026-12-20 — A bell ^maaaa", "[ ] 2026-12-21 — A bell ^maaaa", &[]),
    ];
    let write = |n: usize, what: &str, milestones: &str| {
        let body = format!("\nFor [[n-abc123]].\n\n## Milestones\n\n- {milestones}\n");
        s.write(&format!("projects/m{n}.md"), &work(&format!("{n:02}: {what}"), "project", "active", "wait", &body));
    };
    for (n, (what, was, ..)) in cases.iter().enumerate() {
        write(n, what, was);
    }
    s.commit_on("2026-11-26", "store: the work");
    for (n, (what, _, now, _)) in cases.iter().enumerate() {
        write(n, what, now);
    }
    let told = cases.iter().enumerate().filter(|(_, (.., told))| !told.is_empty());
    let told: String = told
        .map(|(n, (what, .., told))| {
            let reached: String = told.iter().map(|of| format!("\n    reached: {of}")).collect();
            format!("\n  [[m{n}]] {n:02}: {what} · active{reached}")
        })
        .collect();
    assert_eq!(since(&s, "pat-doe"), format!("Since you last met (2026-12-02){told}"));
    let doc = meet(&s, &["pat-doe", "--prep", "--json"]).ok().stdout;
    assert!(doc.contains("Week one") && !doc.contains("^m"), "{doc}");
}
