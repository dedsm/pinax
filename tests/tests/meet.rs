//! `pinax meet REF [--date --topic --prep --list --series]` (E14 ST32; brain.py 5332–5814: `_topic_id`, `_topics_of`,
//! `_series_state`, `_resolve_series`, the Promises region, `_meeting_body`, `_refresh_meeting_text`, `_meet_prep`,
//! `cmd_meet`, `_add_topic` and `_plan_meet`; 624–645, the cadence; test_fast_series' Topics, Meet and SeriesState,
//! test_fast_plan's meet --topic, renamed by the glossary).
//!
//! A meeting page of a series sits at `resources/<series id>/<date>-<series id>.md`. `meet` creates it (planned from
//! today on, held before) with four sections, every topic still open after the held meetings before it carried in
//! by its identity (`<origin date>#<sha1 of its text, 6 hex>`), and a generated Promises region from dstask; on a page
//! that exists it restores what is missing, and a held page is never rewritten. `--topic` adds a topic to the
//! series' next meeting. `--list`, `--prep` and `--series` only read.

use pinax_spec::{Run, Sandbox, fm, meeting_with, task};
use serde_json::json;

/// The day the runs see: brain's workload day.
const DAY: &str = "2026-12-09";

/// The 1:1 series with Pat the stores start with.
const SID: &str = "n-0000a1";

/// The task tags the promises are read by.
const OWED: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

/// The line every meeting page's Topics section opens with.
const TOPICS_COMMENT: &str = "<!-- Checkboxes: tick a topic once it has been talked through. `pinax meet` copies every \
                              still-open\n     topic of the series here, marked with an arrow. Drop one on purpose by \
                              striking it: - [ ] ~~text~~ -->";

/// A clean store at `DAY` with Pat and the weekly 1:1 series `SID` with Pat, created on 2026-12-01, and the stub
/// dstask holding no task.
fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY).with_dstask();
    s.clean_store();
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s
}

/// Where the meeting of `SID` on `date` sits.
fn path(date: &str) -> String {
    format!("resources/{SID}/{date}-{SID}.md")
}

/// `pinax meet <args>`.
fn meet(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["meet"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// `pinax meet <args>`, which must exit 1, print nothing on stdout and write nothing; what it said on stderr.
#[track_caller]
fn refused(s: &Sandbox, args: &[&str]) -> String {
    let before = s.tree();
    let run = meet(s, args).code(1);
    assert_eq!(run.stdout, "", "{args:?}");
    assert_eq!(s.tree(), before, "a refused meet {args:?} changed the store");
    run.said().join("\n")
}

/// The meeting of `SID` on `date`, of `status`, with `topics` and `decisions`, at its path.
fn meeting(s: &Sandbox, date: &str, status: &str, topics: &[&str], decisions: &[&str]) {
    s.write(&path(date), &meeting_with(SID, date, status, topics, decisions));
}

/// A dstask task `uuid` tagged `tags`, created on `created`, saying `summary`.
fn told(uuid: &str, tags: &[&str], created: &str, summary: &str) -> serde_json::Value {
    let mut t = task(uuid, 1, tags, "");
    t["created"] = json!(format!("{created}T10:00:00+01:00"));
    t["summary"] = json!(summary);
    t
}

// ------------------------------------------------------------------ creating and refreshing

#[test]
fn a_meeting_page_by_person_and_by_series() {
    let s = store();
    let run = meet(&s, &["pat-doe"]).ok();
    assert_eq!(run.stdout, format!("{}\n", path(DAY)), "the page's path, alone");
    assert_eq!(
        s.read(&path(DAY)),
        format!(
            "---\ntitle: \"1:1 with Pat — 2026-12-09\"\nkind: resource\nstatus: planned\nowner: me\ncreated: \
             2026-12-09\nupdated: 2026-12-09\nparent: \"[[{SID}]]\"\ntags: [event]\n---\n\n# 1:1 with Pat — \
             2026-12-09\n\n## Topics\n{TOPICS_COMMENT}\n\n## Promises\n<!-- BEGIN generated: pinax meet — open \
             dstask tasks for this series on 2026-12-09 -->\nno task tags configured (tasks.owed_tag, \
             tasks.waiting_tag in pinax.toml)\n<!-- END generated -->\n\n## Notes\n\n## Decisions\n<!-- APPEND. `- \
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
    // brain's scenario over three meetings: what the second carries from the first, then what the third carries
    // once the second is held with edits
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
    s.write("resources/n-0000a3.md", &pinax_spec::series_page("Leads", &["sam-roe"], "dstask_tag: leads\n"));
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
            "## Promises\n<!-- BEGIN generated: pinax meet — open dstask tasks for this series on 2026-12-09 -->\nI \
             owe:\n- port guarantees (since 2026-12-04) — dstask:3f2a1c9e\n- merged #12 (since 2026-12-05) — \
             dstask:u5\nThey owe:\n- phase-2 estimate (since 2026-12-07) — dstask:9b0e44d1\n<!-- END generated \
             -->\n"
        ),
        "{text}"
    );
    assert!(!text.contains("for sam only") && !text.contains("for the group"), "{text}");
    let group = s.read("resources/n-0000a3/2026-12-16-n-0000a3.md");
    assert!(group.contains("I owe:\n- for the group (since 2026-12-04) — dstask:u4\nThey owe:\n- none\n"), "{group}");
    assert!(!group.contains("for sam only"), "a series' own tag stands for its people: {group}");
    let run = s.pinax(&["check"]).ok();
    assert!(!run.stderr.contains("state reading"), "a summary with a state word passes the state lint: {}", run.stderr);
}

#[test]
fn an_empty_promises_region_says_why() {
    let s = store();
    s.write("pinax.toml", OWED);
    s.dstask_mode("exit1");
    meet(&s, &["pat-doe", "--date", "2026-12-23"]).ok();
    let text = s.read(&path("2026-12-23"));
    assert!(
        text.contains("open dstask tasks for this series on 2026-12-09 -->\ndstask unavailable ("),
        "dstask unavailable is said, never an empty list: {text}"
    );
    assert!(text.contains(") on 2026-12-09\n<!-- END generated -->"), "{text}");
    assert!(!text.contains("I owe:"), "{text}");
}

// ------------------------------------------------------------------ --topic

#[test]
fn a_topic_goes_on_the_next_meeting() {
    let s = store();
    // created 2026-12-01, weekly, no meeting yet: the cadence's date (12-08) has passed, so the next one is today's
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

// ------------------------------------------------------------------ the reads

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
            "1:1 with Pat — prep (2026-12-09)\nlast 2026-12-05 · next 2026-12-12\n\nOpen topics (1)\n  - ↩ \
             2026-12-02#6096e0 — open one\n\nPromises\n  I owe:\n  - port guarantees (since 2026-12-04) — \
             dstask:u1\n  They owe:\n  - none\n\nLast decisions (2026-12-05)\n  - use the new API\n\nno ## Topics \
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
    // by next meeting (none last), the archived last: the standup's next (12-08) has passed, so it is overdue
    assert_eq!(
        run.stdout,
        "n-0000b2  Standup  last — · next 2026-12-08 · overdue\nn-0000a1  1:1 with Pat  last 2026-12-02 · next \
         2026-12-09\nn-0000d4  No cadence  last — · next —\nn-0000c3  Old sync  last — · next 2026-12-08\n"
    );
    let empty = Sandbox::new().at(DAY);
    empty.clean_store();
    assert_eq!(empty.pinax(&["meet", "--series"]).ok().stdout, "(no series)\n");
}

// ------------------------------------------------------------------ the carry rule

/// The carry finding of the meeting of `SID` on `date` that lacks the open topic "carry me" of 2026-12-02.
fn carry_finding(date: &str) -> String {
    format!(
        "{}: missing open topic(s) from earlier meetings of [[{SID}]]: ↩ 2026-12-02#5e2a5d — carry me — `pinax meet \
         {SID} --date {date}` restores them; strike a topic (~~text~~) to drop it on purpose",
        path(date)
    )
}

#[test]
fn a_meeting_missing_an_open_topic_is_a_warning_in_check() {
    // brain's CarryRule: outside the gate the carry is a warning, naming the topic and the remedy
    let s = store();
    meeting(&s, "2026-12-02", "done", &["carry me"], &[]);
    meeting(&s, "2026-12-09", "planned", &[], &[]);
    let run = s.pinax(&["check"]).ok();
    assert!(run.stderr.contains(&format!("warning: {}", carry_finding("2026-12-09"))), "{}", run.stderr);
}

/// `pinax check --staged` with the meeting pages `dates` staged, the index then put back.
fn staged_check(s: &Sandbox, dates: &[&str]) -> Run {
    let mut argv = vec!["add", "--"];
    let paths: Vec<String> = dates.iter().map(|d| path(d)).collect();
    argv.extend(paths.iter().map(String::as_str));
    s.git(&argv).set_up();
    let run = s.pinax(&["check", "--staged"]);
    s.git(&["reset", "-q"]).set_up();
    run
}

/// Drops the carried line from the meeting of `SID` on `date`.
fn drop_carry(s: &Sandbox, date: &str) {
    let text = s.read(&path(date));
    let kept: Vec<&str> = text.lines().filter(|l| !l.contains("↩")).collect();
    s.write(&path(date), &format!("{}\n", kept.join("\n")));
}

#[test]
fn the_carry_rule_in_the_gate() {
    // brain's Carry.test_the_carry_rule_in_the_gate: a meeting after the latest held one owes every open topic
    let s = Sandbox::new().at(DAY).with_dstask();
    s.hooked_store();
    // the person, then the series and its held meeting: N2 keeps them out of one commit
    s.person("pat-doe");
    s.commit_all("resources: 1 file");
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    meeting(&s, "2026-12-02", "done", &["carry me", "covered"], &[]);
    s.write(&path("2026-12-02"), &s.read(&path("2026-12-02")).replace("- [ ] covered", "- [x] covered"));
    s.commit_all("resources: 2 files");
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
    // a page older than the latest held one is only warned about
    s.write(&path("2026-12-09"), &text.replace("status: planned", "status: done"));
    meeting(&s, "2026-12-05", "done", &[], &[]);
    let run = staged_check(&s, &["2026-12-09", "2026-12-05"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stderr.contains(&format!("warning: {}", carry_finding("2026-12-05"))), "{}", run.stderr);
    // every page after the latest held one owes the carry, not only the next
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
    // brain's test_a_topic_without_a_date_goes_to_the_next_meeting: held 12-07, weekly, so the next is 12-14
    let s = store();
    meeting(&s, "2026-12-07", "done", &[], &[]);
    let run = meet(&s, &["pat-doe", "--topic", "ask about the plan"]).ok();
    assert_eq!(run.stdout, format!("{}\n", path("2026-12-14")));
    let text = s.read(&path("2026-12-14"));
    assert!(text.contains("status: planned\n") && text.contains("- [ ] ask about the plan\n"), "{text}");
}

#[test]
fn grace_days_hold_off_overdue() {
    // next 12-08 (created 12-01, weekly), today 12-09: overdue without grace, not with a day of it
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
