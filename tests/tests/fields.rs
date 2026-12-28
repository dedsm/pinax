use pinax_spec::{Run, Sandbox, bucket, fm};

const WITH_PAT: &str = "with:\n  - \"[[pat-doe]]\"\n";

const CADENCE: &str = r"[1-9]\d*[dwm]";

fn store(pages: &[(String, String)]) -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    for (rel, text) in pages {
        s.write(rel, text);
    }
    s
}

fn check_paths(s: &Sandbox, paths: &[&str]) -> Run {
    let mut argv = vec!["check"];
    argv.extend_from_slice(paths);
    s.pinax_in(&s.store(), &argv)
}

fn check(s: &Sandbox) -> Run {
    s.pinax(&["check"])
}

fn on<'a>(lines: &[&'a str], rel: &str) -> Vec<&'a str> {
    let prefix = format!("{rel}: ");
    lines.iter().filter_map(|l| l.strip_prefix(prefix.as_str())).collect()
}

fn pages(stem: &str, rows: &[(String, &str, &[&str])]) -> Vec<(String, String)> {
    rows.iter()
        .enumerate()
        .map(|(i, (extra, kind, tags))| {
            (format!("{}/{stem}{i:02}.md", bucket(kind)), fm("T", kind, "active", tags, extra))
        })
        .collect()
}

#[test]
fn each_field_on_its_shape_is_accepted() {
    let rows: Vec<(String, &str, &[&str])> = vec![
        ("quiet_days: 5\n".into(), "project", &[]),
        ("lead_days: 7\n".into(), "project", &[]),
        ("horizon: half\n".into(), "goal", &[]),
        ("owed_alert_days: 2\n".into(), "resource", &["person"]),
        ("task_tag: leads\n".into(), "resource", &["person"]),
        ("review_cycle: 6m\n".into(), "resource", &["person"]),
        ("review_anchor: 2026-01-05\n".into(), "resource", &["person"]),
        (format!("{WITH_PAT}cadence: 1w\n"), "resource", &["series"]),
        (format!("{WITH_PAT}grace_days: 2\n"), "resource", &["series"]),
        ("due: 2027-01-08\nsubject: me\n".into(), "resource", &["perf-review"]),
        ("subject: me\n".into(), "resource", &["evidence"]),
        (format!("{WITH_PAT}task_tag: leads\n"), "resource", &["series"]),
        ("quiet_days: 5\n".into(), "area", &[]),
        ("quiet_days: 5\n".into(), "initiative", &[]),
    ];
    let pages = pages("n-0000b", &rows);
    let s = store(&pages);
    let paths: Vec<&str> = pages.iter().map(|(rel, _)| rel.as_str()).collect();
    let run = check_paths(&s, &paths).ok();
    assert_eq!(run.errors(), Vec::<&str>::new());
}

#[test]
fn a_shape_field_off_its_shape_or_badly_written_names_the_page() {
    let rows: Vec<(&str, &str, &[&str], &str)> = vec![
        ("quiet_days: 5\n", "resource", &[], "'quiet_days' is allowed only on project, initiative or area pages"),
        ("horizon: half\n", "project", &[], "'horizon' is allowed only on goal pages"),
        ("owed_alert_days: 2\n", "project", &[], "'owed_alert_days' is allowed only on person pages"),
        ("task_tag: leads\n", "project", &[], "'task_tag' is allowed only on person or series pages"),
        ("review_cycle: 6m\n", "resource", &["series"], "'review_cycle' is allowed only on person pages"),
        ("cadence: 1w\n", "resource", &["person"], "'cadence' is allowed only on series pages"),
        ("grace_days: 2\n", "project", &[], "'grace_days' is allowed only on series pages"),
        ("subject: me\n", "resource", &["person"], "'subject' is allowed only on perf-review or evidence pages"),
        (WITH_PAT, "project", &[], "'with' is allowed only on series pages"),
        ("quiet_days: soon\nlead_days: 999\n", "project", &[], "quiet_days 'soon' is not an integer 0–365"),
        ("quiet_days: soon\nlead_days: 999\n", "project", &[], "lead_days '999' is not an integer 0–180"),
        ("with:\n  - pat-doe\n", "resource", &["series"], "with item 'pat-doe' is not a [[wikilink]]"),
    ];
    let pages: Vec<(String, String)> = rows
        .iter()
        .enumerate()
        .map(|(i, (extra, kind, tags, _))| {
            (format!("{}/n-0000c{i:x}.md", bucket(kind)), fm("T", kind, "active", tags, extra))
        })
        .collect();
    let s = store(&pages);
    let paths: Vec<&str> = pages.iter().map(|(rel, _)| rel.as_str()).collect();
    let run = check_paths(&s, &paths).code(1);
    let errors = run.errors();
    for ((rel, _), (_, _, _, want)) in pages.iter().zip(&rows) {
        assert!(on(&errors, rel).contains(want), "{rel}: expected {want:?} among\n{errors:#?}");
    }
}

#[test]
fn a_series_names_the_people_it_is_with_and_a_review_its_date() {
    let pages = vec![
        ("resources/n-0000a1.md".to_owned(), fm("T", "resource", "active", &["series"], "")),
        ("resources/n-0000a2.md".to_owned(), fm("T", "resource", "active", &["series"], "with: []\n")),
        ("resources/n-0000d1.md".to_owned(), fm("T", "resource", "active", &["perf-review"], "subject: me\n")),
    ];
    let s = store(&pages);
    let run = check_paths(&s, &["resources/n-0000a1.md", "resources/n-0000a2.md", "resources/n-0000d1.md"]).code(1);
    assert_eq!(
        run.errors(),
        [
            "resources/n-0000a1.md: series without 'with' — a series names the people it is with (pinax set \
             n-0000a1 with <person>)",
            "resources/n-0000a2.md: series without 'with' — a series names the people it is with (pinax set \
             n-0000a2 with <person>)",
            "resources/n-0000d1.md: perf-review without 'due' — a review page is one per review date (pinax set \
             n-0000d1 due YYYY-MM-DD)",
        ]
    );
    assert_eq!(run.said().last(), Some(&"pinax check: 3 error(s)"));
}

type ValueCase = (&'static str, String, &'static str, &'static [&'static str], Option<String>);

#[test]
fn each_value_is_judged_by_its_field() {
    let mut rows: Vec<ValueCase> = Vec::new();
    for (name, lo, hi, kind, tags) in [
        ("quiet_days", 0, 365, "project", &[][..]),
        ("lead_days", 0, 180, "project", &[]),
        ("owed_alert_days", 0, 90, "resource", &["person"]),
        ("grace_days", 0, 30, "resource", &["series"]),
    ] {
        rows.push((name, lo.to_string(), kind, tags, None));
        rows.push((name, hi.to_string(), kind, tags, None));
        for bad in [(hi + 1).to_string(), "-1".into(), "x".into(), "1.5".into()] {
            let why = format!("{name} '{bad}' is not an integer {lo}–{hi}");
            rows.push((name, bad, kind, tags, Some(why)));
        }
        rows.push((name, "[1]".into(), kind, tags, Some(format!("{name} must be a single value, not a list"))));
    }
    let quoted = |v: &str| format!("\"{v}\"");
    rows.extend([
        ("horizon", "half".into(), "goal", &[][..], None),
        (
            "horizon",
            "decade".into(),
            "goal",
            &[],
            Some("horizon 'decade' is not one of ['quarter', 'half', 'year']".into()),
        ),
        ("cadence", "2w".into(), "resource", &["series"], None),
        ("cadence", "w2".into(), "resource", &["series"], Some(format!("cadence 'w2' does not match {CADENCE}"))),
        ("cadence", "1 w".into(), "resource", &["series"], Some(format!("cadence '1 w' does not match {CADENCE}"))),
        ("review_anchor", "2026-02-28".into(), "resource", &["person"], None),
        (
            "review_anchor",
            "2026-02-30".into(),
            "resource",
            &["person"],
            Some("review_anchor '2026-02-30' is not an ISO YYYY-MM-DD date".into()),
        ),
        ("subject", "me".into(), "resource", &["perf-review"], None),
        ("subject", quoted("[[pat-doe]]"), "resource", &["perf-review"], None),
        (
            "subject",
            "pat-doe".into(),
            "resource",
            &["perf-review"],
            Some("subject 'pat-doe' is neither `me` nor a [[wikilink]]".into()),
        ),
        ("task_tag", "leads.team_1".into(), "resource", &["person"], None),
        (
            "task_tag",
            "two words".into(),
            "resource",
            &["person"],
            Some("task_tag 'two words' does not match [A-Za-z0-9_.-]+".into()),
        ),
        ("with", "\n  - \"[[pat-doe]]\"\n  - \"[[sam-roe]]\"".into(), "resource", &["series"], None),
        ("with", quoted("[[pat-doe]]"), "resource", &["series"], Some("with must be a list of [[page]] links".into())),
        (
            "with",
            "\n  - pat-doe".into(),
            "resource",
            &["series"],
            Some("with item 'pat-doe' is not a [[wikilink]]".into()),
        ),
    ]);
    let pages: Vec<(String, String)> = rows
        .iter()
        .enumerate()
        .map(|(i, (name, value, kind, tags, _))| {
            let mut extra = match *tags {
                ["series"] if *name != "with" => WITH_PAT.to_owned(),
                ["perf-review"] => "due: 2027-01-08\n".to_owned(),
                _ => String::new(),
            };
            let sep = if value.starts_with('\n') { "" } else { " " };
            extra.push_str(&format!("{name}:{sep}{value}\n"));
            (format!("{}/n-{i:06}.md", bucket(kind)), fm("T", kind, "active", tags, &extra))
        })
        .collect();
    let s = store(&pages);
    let paths: Vec<&str> = pages.iter().map(|(rel, _)| rel.as_str()).collect();
    let run = check_paths(&s, &paths).code(1);
    let errors = run.errors();
    for ((rel, text), (_, _, _, _, want)) in pages.iter().zip(&rows) {
        match want {
            None => assert_eq!(on(&errors, rel), Vec::<&str>::new(), "{text}"),
            Some(want) => assert_eq!(on(&errors, rel), [want.as_str()], "{text}"),
        }
    }
}

fn unknown(rel: &str, key: &str) -> String {
    format!("{rel}: unknown key '{key}' — declare it under [schema] extra_fields in pinax.toml, or remove it")
}

#[test]
fn an_unknown_key_is_a_warning_unless_the_store_declares_it() {
    let s = store(&[("projects/u.md".into(), fm("T", "project", "active", &[], "mood: fine\n"))]);
    let run = check(&s).ok();
    assert_eq!(run.warnings(), [unknown("projects/u.md", "mood")]);
    assert_eq!(run.errors(), Vec::<&str>::new());
    let run = s.pinax(&["check", "--strict"]).code(1);
    assert_eq!(run.said().last(), Some(&"pinax check: 1 error(s)"));
    s.write("pinax.toml", "[schema]\nextra_fields = [\"mood\"]\n");
    let run = check(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn a_near_miss_is_an_error_not_a_warning() {
    let cases = [
        ("quiet-days", "quiet_days"),
        ("lead-days", "lead_days"),
        ("quiet_day", "quiet_days"),
        ("titel", "title"),
        ("link", "links"),
        ("tag", "tags"),
        ("updatd", "updated"),
        ("review-cycle", "review_cycle"),
        ("owed-alert-days", "owed_alert_days"),
        ("task-tag", "task_tag"),
        ("grace-days", "grace_days"),
        ("kept-long", "kept_long"),
    ];
    let pages: Vec<(String, String)> = cases
        .iter()
        .enumerate()
        .map(|(i, (key, _))| {
            (format!("projects/n{i:02}.md"), fm("T", "project", "active", &[], &format!("{key}: 5\n")))
        })
        .collect();
    let s = store(&pages);
    let paths: Vec<&str> = pages.iter().map(|(rel, _)| rel.as_str()).collect();
    let run = check_paths(&s, &paths).code(1);
    assert_eq!(run.warnings(), Vec::<&str>::new());
    let errors = run.errors();
    for ((rel, _), (key, want)) in pages.iter().zip(cases) {
        let error = format!(
            "key '{key}' looks like the field '{want}' — did you mean '{want}'? (rename it; a genuinely different \
             field is declared under schema.extra_fields in pinax.toml)"
        );
        assert_eq!(on(&errors, rel), [error.as_str()]);
    }
}

#[test]
fn a_declared_field_is_never_a_near_miss_and_a_distant_key_is_unknown() {
    let s = store(&[
        ("projects/n.md".into(), fm("T", "project", "active", &[], "tag: x\n")),
        (
            "projects/d.md".into(),
            fm("T", "project", "active", &[], "aliases: x\ncssclasses: x\npublish: x\nteam: x\ntagz: x\n"),
        ),
    ]);
    s.write("pinax.toml", "[schema]\nextra_fields = [\"tag\"]\n");
    let run = check(&s).ok();
    let keys = ["aliases", "cssclasses", "publish", "team", "tagz"];
    assert_eq!(run.warnings(), keys.map(|k| unknown("projects/d.md", k)));
}

fn unreadable(rel: &str, line: usize, repr: &str) -> String {
    format!(
        "{rel}:{line}: frontmatter line not understood: {repr} (a `key: value` pair, a `- item` under a list key, or \
         a comment)"
    )
}

#[test]
fn a_frontmatter_line_nothing_could_read_is_a_warning() {
    let s = store(&[
        ("projects/c.md".into(), fm("T", "project", "active", &[], "next: [a,\n  b]\n")),
        ("projects/r.md".into(), fm("T", "project", "active", &[], "stray line\n  - orphan item\nit's: odd\n")),
        (
            "projects/ok.md".into(),
            fm("T", "project", "active", &[], "# a comment\n\nlinks:\n  - a\n  - b\nnext: \"do: it\"\n"),
        ),
    ]);
    let run = check(&s).ok();
    assert_eq!(
        run.warnings(),
        [
            unreadable("projects/c.md", 10, "'b]'"),
            unreadable("projects/r.md", 9, "'stray line'"),
            unreadable("projects/r.md", 10, "'- orphan item'"),
            unreadable("projects/r.md", 11, "\"it's: odd\""),
        ]
    );
    s.pinax(&["check", "--strict"]).code(1);
}

#[test]
fn a_bucket_page_needs_its_frontmatter_and_its_required_fields() {
    let s = store(&[
        ("projects/bare.md".into(), "# no frontmatter\n".into()),
        ("resources/bare.md".into(), "# reference material needs none\n".into()),
        ("projects/sub/bare.md".into(), "# nested material needs none\n".into()),
        ("projects/sub/judged.md".into(), "---\ntitle: T\n---\n".into()),
        ("projects/thin.md".into(), "---\ntitle: T\nkind: project\n---\n".into()),
        ("projects/untitled.md".into(), fm("T", "project", "active", &[], "").replace("title: T\n", "")),
        ("projects/blank.md".into(), fm("T", "project", "active", &[], "").replace("title: T", "title: \"\"")),
    ]);
    let run = check(&s).code(1);
    assert_eq!(
        run.errors(),
        [
            "projects/bare.md: missing YAML frontmatter block",
            "projects/blank.md: missing required field 'title'",
            "projects/sub/judged.md: missing required field 'kind'",
            "projects/sub/judged.md: missing required field 'status'",
            "projects/sub/judged.md: missing required field 'created'",
            "projects/sub/judged.md: missing required field 'updated'",
            "projects/thin.md: missing required field 'status'",
            "projects/thin.md: missing required field 'created'",
            "projects/thin.md: missing required field 'updated'",
            "projects/untitled.md: missing required field 'title'",
        ]
    );
    assert_eq!(run.said().last(), Some(&"pinax check: 10 error(s)"));
}

#[test]
fn kinds_statuses_attentions_dates_and_lists_are_the_schemas() {
    let s = store(&[(
        "projects/v.md".into(),
        "---\ntitle: T\nkind: adr\nstatus: wip\nattention: high\nowner: me\ncreated: 2026-12-01\nupdated: \
         2026-13-01\ndue: soon\ntags: x\nlinks: y\n---\n"
            .into(),
    )]);
    let run = check(&s).code(1);
    assert_eq!(
        run.errors(),
        [
            "projects/v.md: kind 'adr' not in ['goal', 'initiative', 'project', 'area', 'resource', 'moc']",
            "projects/v.md: status 'wip' not in ['idea', 'planned', 'active', 'blocked', 'done', 'archived']",
            "projects/v.md: attention 'high' not in ['focus', 'tracking']",
            "projects/v.md: updated '2026-13-01' is not an ISO YYYY-MM-DD date",
            "projects/v.md: due 'soon' is not an ISO YYYY-MM-DD date",
            "projects/v.md: tags must be a list",
            "projects/v.md: links must be a list",
        ]
    );
}

#[test]
fn progress_on_a_tracker_linked_page_is_an_error() {
    let linked = |links: &str| fm("T", "project", "active", &[], &format!("progress: 3/5\nlinks:\n  - {links}\n"));
    let s = store(&[
        ("projects/t1.md".into(), linked("https://acme.atlassian.net/browse/X-1")),
        ("projects/t2.md".into(), linked("https://github.com/o/r/issues/7")),
        ("projects/t3.md".into(), linked("ABC-12 https://tracker.example/x")),
        ("projects/f1.md".into(), linked("https://github.com/o/r")),
        ("projects/f2.md".into(), linked("https://example.com/issues/7")),
        ("projects/f3.md".into(), fm("T", "project", "active", &[], "progress: 3/5\n")),
    ]);
    let run = check(&s).code(1);
    let error = |slug: &str| {
        format!(
            "projects/{slug}.md: 'progress' on a tracker-linked page — the tracker holds the standings. Lift \
             anything that is judgment rather than a reading into the body or `next`, then `pinax unset {slug} \
             progress`"
        )
    };
    assert_eq!(run.errors(), [error("t1"), error("t2"), error("t3")]);
}

#[test]
fn a_page_missing_what_its_state_implies_is_warned() {
    let summary = "s".repeat(201);
    let s = store(&[
        ("projects/d.md".into(), fm("T", "project", "done", &[], "")),
        (
            "projects/a.md".into(),
            "---\ntitle: T\nkind: project\nstatus: active\ncreated: 2026-12-01\nupdated: 2026-12-01\n---\n".into(),
        ),
        (
            "areas/a.md".into(),
            "---\ntitle: T\nkind: area\nstatus: active\ncreated: 2026-12-01\nupdated: 2026-12-01\n---\n".into(),
        ),
        ("goals/g.md".into(), fm("T", "goal", "blocked", &[], "")),
        ("goals/ok.md".into(), fm("T", "goal", "active", &[], "due: 2027-03-31\nparent: \"[[areas/a]]\"\n")),
        ("projects/s.md".into(), fm("T", "project", "planned", &[], &format!("summary: {summary}\n"))),
        (
            "projects/u.md".into(),
            fm("T", "project", "planned", &[], "").replace("updated: 2026-12-01", "updated: 2026-11-30"),
        ),
    ]);
    let run = check(&s).ok();
    assert_eq!(
        run.warnings(),
        [
            "goals/g.md: live goal with no 'due' — due is the end of its horizon (the quarter, half or year)",
            "goals/g.md: live goal with no 'parent' — name the area it serves (pinax set g parent <area>)",
            "projects/a.md: status active but no 'started' date",
            "projects/d.md: status done but no 'finished' date",
            "projects/s.md: summary is 201 chars (>200) — it has become a changelog; move detail to the body, the \
             next move to 'next', and progress to 'progress'",
            "projects/u.md: updated 2026-11-30 precedes created 2026-12-01",
        ]
    );
}

#[test]
fn a_digest_is_pinned_to_its_raw_file() {
    let sha = "0".repeat(64);
    let real = RAW_SHA256;
    let digest = |extra: &str| fm("T", "resource", "active", &["digest"], &format!("parent: \"[[a]]\"\n{extra}"));
    let s = store(&[
        ("areas/a.md".into(), fm("A", "area", "active", &[], "")),
        ("resources/d1.md".into(), digest(&format!("source: \"[[raw/2026-01-01-x]]\"\nsha256: {real}\n"))),
        ("resources/d2.md".into(), digest(&format!("source: \"[[2026-01-01-x]]\"\nsha256: {real}\n"))),
        ("resources/d3.md".into(), digest(&format!("sha256: {real}\n"))),
        ("resources/d4.md".into(), digest(&format!("source: \"[[areas/a]]\"\nsha256: {real}\n"))),
        ("resources/d5.md".into(), digest("source: \"[[raw/2026-01-01-x]]\"\nsha256: nope\n")),
        ("resources/d6.md".into(), digest(&format!("source: \"[[raw/2026-01-01-x]]\"\nsha256: {sha}\n"))),
        ("resources/e1.md".into(), fm("T", "resource", "active", &["event"], "")),
        (
            "resources/e2.md".into(),
            fm("T", "resource", "active", &["digest"], &format!("source: \"[[raw/2026-01-01-x]]\"\nsha256: {real}\n")),
        ),
        ("raw/2026-01-01-x.md".into(), "raw text\n".into()),
    ]);
    let run = check(&s).code(1);
    assert_eq!(
        run.errors(),
        [
            "resources/d3.md: digest without 'source' — the raw/ file it compiles",
            "resources/d4.md: digest source [[areas/a]] is not a raw/ markdown file",
            "resources/d5.md: digest without a valid 'sha256' of its source",
        ]
    );
    assert_eq!(
        run.warnings(),
        [
            "resources/d6.md: raw/2026-01-01-x.md changed since it was digested — raw/ is immutable: restore it from \
             git, or capture the new version as its own raw file and digest that",
            "resources/e1.md: event with no 'parent' — it is out of index.md, so its parent is the only way to reach \
             it",
            "resources/e2.md: digest with no 'parent' — it is out of index.md, so its parent is the only way to reach \
             it",
        ]
    );
}

const RAW_SHA256: &str = "72cb45cc2e6f9cdb33f51b8871e80e4eed2e29655e2bac0002f7f58470871382";

#[test]
fn with_and_subject_must_name_person_pages() {
    let s = store(&[
        ("resources/pat-doe.md".into(), fm("pat-doe", "resource", "active", &["person"], "")),
        ("resources/x-page.md".into(), fm("x-page", "resource", "active", &[], "")),
        ("resources/n-0000a1.md".into(), fm("T", "resource", "active", &["series"], WITH_PAT)),
        (
            "resources/n-0000d1.md".into(),
            fm("T", "resource", "active", &["perf-review"], "due: 2027-01-08\nsubject: me\n"),
        ),
        ("resources/n-0000d2.md".into(), fm("T", "resource", "active", &["evidence"], "subject: \"[[pat-doe]]\"\n")),
    ]);
    check(&s).ok();
    s.write("resources/n-0000a1.md", &fm("T", "resource", "active", &["series"], "with:\n  - \"[[x-page]]\"\n"));
    s.write("resources/n-0000d2.md", &fm("T", "resource", "active", &["evidence"], "subject: \"[[x-page|X]]\"\n"));
    let run = check(&s).code(1);
    assert_eq!(
        run.errors(),
        [
            "resources/n-0000a1.md: 'with' names [[x-page]], which is not a person page (tag person)",
            "resources/n-0000d2.md: 'subject' names [[x-page]], which is not a person page (tag person)",
        ]
    );
    s.write("resources/n-0000a1.md", &fm("T", "resource", "active", &["series"], WITH_PAT));
    s.write("resources/n-0000d2.md", &fm("T", "resource", "active", &["evidence"], "subject: me\n"));
    std::fs::remove_file(s.store().join("resources/pat-doe.md")).expect("the person deleted");
    let run = check(&s).code(1);
    assert_eq!(run.errors(), ["resources/n-0000a1.md: broken link [[pat-doe]] — no such page"]);
}

#[test]
fn ac211b_a_page_of_any_kind_is_kept_long_with_true_alone_until_it_is_unset() {
    for (kind, tags) in [("goal", &[][..]), ("project", &[]), ("area", &[]), ("moc", &[]), ("resource", &["event"])] {
        let path = format!("{}/p.md", bucket(kind));
        let s = store(&[(path.clone(), fm("P", kind, "active", tags, ""))]);
        s.pinax(&["set", "p", "kept_long", "true"]).ok();
        assert!(s.read(&path).contains("\nkept_long: true\n"), "{}", s.read(&path));
        assert_eq!(check_paths(&s, &[&path]).ok().errors(), Vec::<&str>::new(), "{kind}");
        for other in ["false", "yes", "True", "1"] {
            let run = s.pinax(&["set", "p", "kept_long", other]).code(1);
            assert_eq!(run.said(), [format!("pinax: kept_long '{other}' is not one of ['true']")]);
        }
        s.pinax(&["unset", "p", "kept_long"]).ok();
        assert!(!s.read(&path).contains("kept_long"), "{kind}");
        s.write(&path, &fm("P", kind, "active", tags, "kept_long: false\n"));
        let run = check_paths(&s, &[&path]).code(1);
        assert_eq!(on(&run.errors(), &path), ["kept_long 'false' is not one of ['true']"], "{kind}");
    }
}
