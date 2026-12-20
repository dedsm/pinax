//! Evidence: `pinax new resource [<slug>] --evidence [--subject P]`, `pinax evidence [<person>] "<text>" [--page REF]
//! [--from PERSON] [--date D|today]`, `pinax evidence [<person>] --list [--json]` (pinax.evidence/1), and the rules
//! that keep the lines: their form in `check` and the gate, one evidence page per subject, and prepend-only in the
//! gate (E14 ST33; brain.py 4206–4367 `cmd_new`'s evidence branch, 5822–6042 the line's form and prepend-only,
//! 6043–6105 `_v20_findings`' evidence part, 6196–6306 `cmd_evidence`, 10795–10838 pinax.evidence/1;
//! test_fast_reviews' EvidenceFormat and EvidenceVerb, test_fast_contracts' evidence golden, renamed by the glossary).
//!
//! An evidence page collects dated lines about one subject: you (no `subject`, or `me`), or a person (`subject` a
//! person page, and then the page is sensitive and takes a neutral id). `pinax evidence` prepends one line,
//! `- <date> — <text>[ — [[page]]][ (from [[person]])]`, under the page's `## Evidence` heading, and a line once
//! committed is never taken back: the gate refuses a commit that edits, removes or moves one, deletes the page or
//! drops its `evidence` tag, and accepts the lines carried, unchanged and last, to the page's new path or to the
//! subject's one new page.

use std::fs;

use pinax_spec::{Run, Sandbox, fm, golden, is_neutral};

/// The day the runs see.
const DAY: &str = "2026-12-20";

/// Pat's evidence page: a neutral id.
const PAT: &str = "resources/n-0000e1.md";

/// Your own evidence page.
const OWN: &str = "resources/evidence-self.md";

/// The line form every refusal and finding names.
const FORM: &str = "- YYYY-MM-DD — <what happened, impact>[ — [[page]]][ (from [[person]])]";

/// An evidence page titled Evidence (brain's `evidence_page`): about `subject` when one is given, its `## Evidence`
/// section holding `lines`.
fn evidence_page(subject: Option<&str>, lines: &[&str]) -> String {
    let extra = subject.map(|s| format!("subject: \"[[{s}]]\"\n")).unwrap_or_default();
    let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
    format!("{}\n## Evidence\n\n{body}", fm("Evidence", "resource", "active", &["evidence"], &extra))
}

/// A clean store at `DAY` with Pat and Sam, an area, and no evidence page.
fn bare_store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    s.write("now.md", "# Now\n");
    s.person("pat-doe");
    s.person("sam-roe");
    s.write("areas/example-area.md", &fm("Example area", "area", "active", &[], ""));
    s
}

/// The bare store with your own evidence page and Pat's, both empty.
fn store() -> Sandbox {
    let s = bare_store();
    s.write(OWN, &evidence_page(None, &[]));
    s.write(PAT, &evidence_page(Some("pat-doe"), &[]));
    s
}

/// `pinax evidence <args>`.
fn evidence(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["evidence"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// The lines of the page at `rel` that start `- `, in order.
fn lines(s: &Sandbox, rel: &str) -> Vec<String> {
    s.read(rel).lines().filter(|l| l.starts_with("- ")).map(str::to_owned).collect()
}

/// `pinax new resource <args>`.
fn new(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["new", "resource"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// The path `new` printed, its last line.
fn printed(run: &Run) -> String {
    run.stdout.lines().last().expect("a path").to_owned()
}

/// What `args` said on stderr when refused with `code`, the store left as it was.
#[track_caller]
fn refused(s: &Sandbox, argv: &[&str], code: i32) -> String {
    let before = s.tree();
    let said = s.pinax(argv).code(code).said().join("\n");
    assert_eq!(s.tree(), before, "{argv:?} wrote nothing");
    said
}

// ------------------------------------------------------------------ AC4a: new --evidence

#[test]
fn ac4a_new_evidence_makes_your_own_page_by_its_slug() {
    let s = bare_store();
    let run = new(&s, &["my-wins", "--evidence"]).ok();
    assert_eq!(run.stdout, "resources/my-wins.md\n");
    let text = s.read("resources/my-wins.md");
    for line in [
        "title: My Wins\n",
        "kind: resource\n",
        "status: active\n",
        "created: 2026-12-20\n",
        "tags: [evidence]\n",
        "# My Wins\n",
        "\n## Evidence\n",
        "<!-- One line per item, newest first, prepended with `pinax evidence \"<text>\"`:\n     - YYYY-MM-DD — what \
         happened and its impact[ — [[page]]][ (from [[person]])]\n     Existing lines are never edited. -->\n",
    ] {
        assert!(text.contains(line), "{line:?} in\n{text}");
    }
    assert!(!text.contains("subject:"), "your own page names no subject:\n{text}");
    assert!(!text.contains("started:"), "an evidence page is no work started:\n{text}");
    s.pinax(&["check"]).ok();
}

#[test]
fn ac4a_new_evidence_about_a_person_takes_a_neutral_id() {
    let s = bare_store();
    let path = printed(&new(&s, &["--evidence", "--subject", "pat-doe"]).ok());
    let stem = path.strip_prefix("resources/").and_then(|p| p.strip_suffix(".md")).expect("a resource");
    assert!(is_neutral(stem), "{path}");
    let text = s.read(&path);
    for line in ["title: Evidence\n", "status: active\n", "subject: \"[[pat-doe]]\"\n", "tags: [evidence]\n"] {
        assert!(text.contains(line), "{line:?} in\n{text}");
    }
    s.pinax(&["check"]).ok();
    let links = s.pinax(&["links", "--to", stem, "--json"]).ok().json();
    assert_eq!(links["to"]["sensitive"], true, "a page about a person is sensitive: {links}");
}

#[test]
fn ac4a_new_evidence_refusals() {
    let s = bare_store();
    for (argv, code, says) in [
        (
            &["new", "resource", "my-wins", "--subject", "pat-doe"][..],
            1,
            "pinax: --subject applies to --perf-review and --evidence",
        ),
        (&["new", "project", "my-wins", "--evidence"], 1, "pinax: --evidence applies to `new resource`"),
        (
            &["new", "resource", "--evidence"],
            1,
            "pinax: --evidence for yourself needs a slug (a page about a person takes a neutral ID)",
        ),
        (
            &["new", "resource", "--evidence", "--subject", "me"],
            1,
            "pinax: --evidence for yourself needs a slug (a page about a person takes a neutral ID)",
        ),
        (
            &["new", "resource", "pat-wins", "--evidence", "--subject", "pat-doe"],
            1,
            "pinax: a sensitive page gets a neutral ID: omit the slug",
        ),
    ] {
        assert_eq!(refused(&s, argv, code), says, "{argv:?}");
    }
    let said = refused(&s, &["new", "resource", "--series", "--with", "pat-doe", "--evidence"], 2);
    assert!(said.contains("cannot be used with"), "two shapes are a usage error: {said}");
    let said = refused(&s, &["new", "resource", "--evidence", "--subject", "example-area"], 1);
    assert!(said.starts_with("pinax: refusing to write invalid page:"), "{said}");
    assert!(said.contains("'subject' names [[example-area]], which is not a person page (tag person)"), "{said}");
}

// ------------------------------------------------------------------ AC4b: a line prepended

#[test]
fn ac4b_a_line_goes_on_top_of_your_own_page_dated_today() {
    let s = store();
    let run = evidence(&s, &["shipped the memo"]).ok();
    assert_eq!(run.stdout, format!("{OWN}\n"), "the page's path alone");
    s.write(OWN, &s.read(OWN).replace("updated: 2026-12-20", "updated: 2026-12-01"));
    s.pinax_with_env(&["evidence", "second"], "PINAX_NOW", "2026-12-21T09:00:00Z").ok();
    assert_eq!(lines(&s, OWN), ["- 2026-12-21 — second", "- 2026-12-20 — shipped the memo"]);
    assert!(s.read(OWN).contains("updated: 2026-12-21\n"), "updated is today:\n{}", s.read(OWN));
    assert!(lines(&s, PAT).is_empty(), "Pat's page is not yours");
    s.pinax(&["check"]).ok();
}

#[test]
fn ac4b_page_from_and_date_complete_the_line() {
    let s = store();
    evidence(&s, &["ran the incident review", "--page", "example-area", "--from", "pat-doe", "--date", "2026-12-15"])
        .ok();
    assert_eq!(lines(&s, OWN), ["- 2026-12-15 — ran the incident review — [[example-area]] (from [[pat-doe]])"]);
    evidence(&s, &["kept the notes", "--date", "today", "--from", "sam-roe"]).ok();
    evidence(&s, &["wrote the plan", "--page", "example-area"]).ok();
    assert_eq!(
        lines(&s, OWN)[..2],
        ["- 2026-12-20 — wrote the plan — [[example-area]]", "- 2026-12-20 — kept the notes (from [[sam-roe]])"]
    );
    s.pinax(&["check"]).ok();
}

#[test]
fn ac4b_a_first_word_naming_a_person_is_the_subject() {
    let s = store();
    let run = evidence(&s, &["pat-doe", "owned the migration"]).ok();
    assert_eq!(run.stdout, format!("{PAT}\n"), "a person's page is found by its subject, never its name");
    assert_eq!(lines(&s, PAT), ["- 2026-12-20 — owned the migration"]);
    assert!(lines(&s, OWN).is_empty());
    evidence(&s, &["pat-doe", "led", "the", "retro"]).ok();
    assert_eq!(lines(&s, PAT)[0], "- 2026-12-20 — led the retro", "the words after the subject are the text");
}

#[test]
fn ac4b_a_first_word_naming_no_person_is_part_of_your_own_text() {
    let s = store();
    evidence(&s, &["alice", "did", "X"]).ok();
    evidence(&s, &["example-area", "grew"]).ok();
    evidence(&s, &["pat-doe"]).ok();
    assert_eq!(
        lines(&s, OWN),
        ["- 2026-12-20 — pat-doe", "- 2026-12-20 — example-area grew", "- 2026-12-20 — alice did X"],
        "a person named alone is the text, never the subject"
    );
    assert!(lines(&s, PAT).is_empty());
}

#[test]
fn ac4b_the_line_goes_under_the_heading_and_its_comment() {
    let s = bare_store();
    let path = printed(&new(&s, &["my-wins", "--evidence"]).ok());
    evidence(&s, &["first"]).ok();
    evidence(&s, &["second"]).ok();
    let text = s.read(&path);
    assert!(
        text.ends_with("Existing lines are never edited. -->\n\n- 2026-12-20 — second\n- 2026-12-20 — first\n"),
        "the lines follow the section's comment, newest first:\n{text}"
    );
    s.pinax(&["check"]).ok();
}

#[test]
fn ac4b_a_page_without_the_heading_gets_it_under_its_title() {
    let s = bare_store();
    s.write(OWN, &format!("{}\nSome intro.\n", fm("E", "resource", "active", &["evidence"], "")));
    evidence(&s, &["first"]).ok();
    let text = s.read(OWN);
    assert!(text.contains("# E\n\n## Evidence\n\n- 2026-12-20 — first\n\nSome intro.\n"), "{text}");
}

// ------------------------------------------------------------------ AC4c: refusals

#[test]
fn ac4c_evidence_refusals_leave_the_page_unchanged() {
    let s = store();
    s.write("resources/sam-evidence.md", &evidence_page(Some("sam-roe"), &[]));
    s.write("resources/n-0000e2.md", &evidence_page(Some("sam-roe"), &[]));
    let text = "pinax: evidence needs some text: pinax evidence [<person>] \"<what happened, impact>\"";
    let one_line = "pinax: the text is one line without [[links]] (point at a page with --page, a person with --from)";
    for (argv, says) in [
        (&["evidence"][..], text),
        (&["evidence", "   "], text),
        (&["evidence", "pat-doe", " "], text),
        (&["evidence", "line one\nline two"], one_line),
        (&["evidence", "see [[example-area]]"], one_line),
        (&["evidence", "a", "--date", "yesterday"], "pinax: --date 'yesterday' is not YYYY-MM-DD"),
        (&["evidence", "a", "--date", "2026-02-30"], "pinax: --date '2026-02-30' is not YYYY-MM-DD"),
        (&["evidence", "a", "--from", "example-area"], "pinax: --from 'example-area' is not a person page"),
        (&["evidence", "a", "--from", "nobody"], "pinax: --from 'nobody' is not a person page"),
        (
            &["evidence", "sam-roe", "x"],
            "pinax: two evidence pages for the same subject: resources/n-0000e2.md, resources/sam-evidence.md",
        ),
    ] {
        assert_eq!(refused(&s, argv, 1), says, "{argv:?}");
    }
    assert_eq!(refused(&s, &["evidence", "a", "--page", "no-such-page"], 1), "pinax: no page matching 'no-such-page'");
    s.write("resources/plain-note.md", "# A note without frontmatter\n");
    assert_eq!(
        refused(&s, &["evidence", "a", "--page", "plain-note"], 1),
        "pinax: --page 'plain-note' is not a page with frontmatter"
    );
}

#[test]
fn ac4c_a_subject_with_no_page_is_told_how_to_make_one() {
    let s = bare_store();
    assert_eq!(
        refused(&s, &["evidence", "pat-doe", "x"], 1),
        "pinax: no evidence page for pat-doe: create one — pinax new resource --evidence --subject pat-doe"
    );
    assert_eq!(
        refused(&s, &["evidence", "x"], 1),
        "pinax: no evidence page for you: create one — pinax new resource <slug> --evidence"
    );
}

// ------------------------------------------------------------------ AC4d: --list

#[test]
fn ac4d_list_prints_the_lines_newest_first() {
    let s = bare_store();
    s.write(
        OWN,
        &evidence_page(
            None,
            &[
                "- 2026-12-18 — wrote the plan — [[example-area]] (from [[pat-doe]])",
                "- not a line",
                "- 2026-12-10 — shipped the memo",
            ],
        ),
    );
    s.write(PAT, &evidence_page(Some("pat-doe"), &[]));
    let run = evidence(&s, &["--list"]).ok();
    assert_eq!(run.stdout, "2026-12-18  wrote the plan\n2026-12-10  shipped the memo\n");
    assert_eq!(evidence(&s, &["pat-doe", "--list"]).ok().stdout, "(no evidence)\n");
    assert_eq!(evidence(&s, &["sam-roe", "--list"]).ok().stdout, "(no evidence)\n", "no page: no evidence");
    let doc = evidence(&s, &["--list", "--json"]).ok().json();
    assert_eq!(doc["schema"], "pinax.evidence/1");
    assert_eq!(doc["subject"], serde_json::Value::Null);
    assert_eq!(doc["page"]["path"], OWN);
    let first = &doc["lines"][0];
    assert_eq!(first["date"], "2026-12-18");
    assert_eq!(first["text"], "wrote the plan");
    assert_eq!(first["page"]["path"], "areas/example-area.md");
    assert_eq!(first["from"]["stem"], "pat-doe");
    assert_eq!(doc["lines"][1]["page"], serde_json::Value::Null);
    assert_eq!(doc["lines"].as_array().map(Vec::len), Some(2));
    let none = evidence(&s, &["sam-roe", "--list", "--json"]).ok().json();
    assert_eq!(none["subject"]["stem"], "sam-roe", "{none}");
    assert_eq!(none["page"], serde_json::Value::Null, "{none}");
    assert_eq!(none["lines"], serde_json::json!([]), "{none}");
}

#[test]
fn ac4d_a_person_s_list_names_the_subject_and_its_sensitive_page() {
    let s = store();
    evidence(&s, &["pat-doe", "owned the migration"]).ok();
    let doc = evidence(&s, &["pat-doe", "--list", "--json"]).ok().json();
    assert_eq!(doc["subject"]["path"], "resources/pat-doe.md");
    assert_eq!(doc["subject"]["sensitive"], false);
    assert_eq!(doc["page"]["path"], PAT);
    assert_eq!(doc["page"]["sensitive"], true);
    assert_eq!(doc["lines"][0]["text"], "owned the migration");
    assert_eq!(refused(&s, &["evidence", "example-area", "--list"], 1), "pinax: 'example-area' is not a person page");
}

/// The golden's day.
const NOW: &str = "2026-12-09T09:00:00Z";

#[test]
fn ac4d_the_document_matches_its_golden() {
    // brain's `full` seed profile as far as evidence reads it: your own page with two lines
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(
        OWN,
        &evidence_page(None, &["- 2026-11-20 — shipped the kickoff notes", "- 2026-11-10 — reviewed the plan"]),
    );
    let run = evidence(&s, &["--list", "--json"]).ok();
    let store = fs::canonicalize(s.store()).expect("the store exists");
    let doc = run
        .stdout
        .replace(store.to_str().expect("UTF-8"), "<store>")
        .replace("2026-12-09T09:00:00+00:00", "<generated_at>");
    golden("evidence", &doc);
}

#[test]
fn ac4d_usage_errors() {
    let s = store();
    let json = "pinax: --json goes with --list: pinax evidence [<person>] --list --json";
    let list = "pinax: --list reads one subject's evidence: pinax evidence [<person>] --list [--json]";
    for (argv, says) in [
        (&["evidence", "x", "--json"][..], json),
        (&["evidence", "--json"], json),
        (&["evidence", "--list", "--page", "example-area"], list),
        (&["evidence", "--list", "--from", "pat-doe"], list),
        (&["evidence", "--list", "--date", "2026-12-01"], list),
        (&["evidence", "pat-doe", "some text", "--list"], list),
    ] {
        assert_eq!(refused(&s, argv, 1), says, "{argv:?}");
    }
}

// ------------------------------------------------------------------ AC4e: check

/// The `error: ` lines `pinax check` printed, which must fail.
fn check_errors(s: &Sandbox) -> Vec<String> {
    s.pinax(&["check"]).code(1).errors().into_iter().map(str::to_owned).collect()
}

#[test]
fn ac4e_check_finds_a_line_not_of_the_form_and_reads_no_comment() {
    let s = store();
    s.write(
        OWN,
        &format!(
            "{}\n## Evidence\n\n<!-- - 2026-01-01 — a form example -->\n<!-- - yesterday — a commented bad line -->\n\
             - 2026-12-20 — fine\n- yesterday — not a date\n",
            fm("E", "resource", "active", &["evidence"], "")
        ),
    );
    let at = s.read(OWN).lines().position(|l| l == "- yesterday — not a date").expect("the line") + 1;
    assert_eq!(check_errors(&s), [format!("{OWN}:{at}: evidence line is not `{FORM}`: '- yesterday — not a date'")]);
}

#[test]
fn ac4e_check_judges_each_line_by_the_whole_form() {
    // brain's EvidenceFormat: each well-formed line passes, each near miss is one finding
    let s = store();
    for line in [
        "- 2026-12-20 — shipped the memo",
        "- 2026-12-20 — shipped the memo, saved a week — [[example-area]]",
        "- 2026-12-20 — ran the incident review (from [[pat-doe]])",
        "- 2026-12-20 — a thing — [[example-area]] (from [[pat-doe]])",
    ] {
        s.write(OWN, &evidence_page(None, &[line]));
        s.pinax(&["check"]).ok();
    }
    for line in [
        "2026-12-20 — no dash",
        "- 2026-12-20 - hyphen",
        "- 12-20 — short date",
        "- 2026-12-20 — ",
        "- 2026-13-40 — impossible date",
        "* 2026-12-20 — star",
        "- 2026-12-20 — a — [[example-area]] — [[pat-doe]]",
        "- 2026-12-20 — see [[example-area]] here",
    ] {
        s.write(OWN, &evidence_page(None, &[line]));
        let errors = check_errors(&s);
        assert_eq!(errors.len(), 1, "{line:?}: {errors:?}");
        assert!(errors[0].contains(&format!("evidence line is not `{FORM}`: ")), "{line:?}: {errors:?}");
    }
}

#[test]
fn ac4e_check_finds_two_evidence_pages_for_one_subject() {
    let s = bare_store();
    s.write(OWN, &evidence_page(None, &[]));
    s.write(
        "resources/more-evidence.md",
        &format!("{}\n## Evidence\n", fm("E", "resource", "active", &["evidence"], "subject: me\n")),
    );
    s.write(PAT, &evidence_page(Some("pat-doe"), &[]));
    s.write("resources/n-0000e2.md", &evidence_page(Some("sam-roe"), &[]));
    assert_eq!(
        check_errors(&s),
        [format!(
            "two evidence pages for the same subject: {OWN}, resources/more-evidence.md — keep one and move the \
             lines of the other into it"
        )],
        "no subject and `me` are the same one; one page each for Pat and Sam is fine"
    );
}

// ------------------------------------------------------------------ AC4e: the gate

/// Your own committed lines.
const COMMITTED: [&str; 2] = ["- 2026-12-10 — reviewed the plan", "- 2026-12-01 — shipped the memo"];

/// A store whose hooks run the gate, with Pat and Sam committed, then your own evidence page holding `COMMITTED` and
/// Pat's holding one line.
fn git_store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.hooked_store();
    s.person("pat-doe");
    s.person("sam-roe");
    s.commit_all("resources: 2 files");
    s.write(OWN, &evidence_page(None, &COMMITTED));
    s.write(PAT, &evidence_page(Some("pat-doe"), &["- 2026-12-05 — owned the migration"]));
    s.commit_all("resources: 2 files");
    s
}

/// `pinax check --staged` with every change under `resources` staged, and index.md as `pinax reindex` writes it (a
/// page removed or renamed leaves it a link to rewrite); the index reset after.
fn staged_check(s: &Sandbox) -> Run {
    s.pinax(&["reindex"]).set_up();
    s.git(&["add", "-A", "--", "resources", "index.md"]).set_up();
    let run = s.pinax(&["check", "--staged"]);
    s.git(&["reset", "-q"]).set_up();
    run
}

/// The gate's errors on every change under `resources`, which it must refuse.
fn gate_errors(s: &Sandbox) -> Vec<String> {
    staged_check(s).code(1).errors().into_iter().map(str::to_owned).collect()
}

/// The store back at HEAD: the working tree, the index, and no untracked file.
fn reset(s: &Sandbox) {
    s.git(&["reset", "-q", "--hard"]).set_up();
    s.git(&["clean", "-qfd"]).set_up();
}

const PREPEND_ONLY: &str = "evidence is prepend-only — an existing line was edited, removed or moved; new lines go \
                            on top (`pinax evidence \"…\"`)";

#[test]
fn ac4e_the_gate_accepts_a_line_on_top() {
    let s = git_store();
    evidence(&s, &["kept the notes"]).ok();
    evidence(&s, &["pat-doe", "led the retro"]).ok();
    staged_check(&s).ok();
    s.commit_all("resources: 2 files");
    assert_eq!(lines(&s, OWN)[1..], COMMITTED);
}

#[test]
fn ac4e_the_gate_refuses_a_committed_line_edited_removed_or_moved() {
    let s = git_store();
    let original = s.read(OWN);
    for (what, text) in [
        ("edited", original.replace("reviewed the plan", "reviewed the whole plan")),
        ("removed", original.replace("- 2026-12-01 — shipped the memo\n", "")),
        (
            "moved",
            original.replace(
                "- 2026-12-10 — reviewed the plan\n- 2026-12-01 — shipped the memo\n",
                "- 2026-12-01 — shipped the memo\n- 2026-12-10 — reviewed the plan\n",
            ),
        ),
        ("added below", format!("{original}- 2026-12-20 — a line under the others\n")),
    ] {
        s.write(OWN, &text);
        assert_eq!(gate_errors(&s), [format!("{OWN}: {PREPEND_ONLY}")], "{what}");
        reset(&s);
    }
}

#[test]
fn ac4e_the_gate_refuses_deleting_a_page_with_committed_lines() {
    let s = git_store();
    fs::remove_file(s.store().join(OWN)).expect("removed");
    assert_eq!(
        gate_errors(&s),
        [format!(
            "{OWN}: an evidence page with committed lines is deleted (or is no longer a page) — evidence is \
             prepend-only: restore it (`git restore --staged --worktree {OWN}`), or move its lines into the subject's \
             other evidence page"
        )]
    );
}

#[test]
fn ac4e_the_gate_refuses_dropping_the_evidence_tag() {
    let s = git_store();
    s.write(OWN, &s.read(OWN).replace("tags: [evidence]\n", ""));
    assert_eq!(
        gate_errors(&s),
        [format!(
            "{OWN}: the `evidence` tag is dropped from a page with committed evidence lines — evidence is \
             prepend-only: put the tag back"
        )]
    );
}

#[test]
fn ac4e_the_gate_accepts_the_page_renamed() {
    let s = git_store();
    s.git(&["mv", OWN, "resources/my-evidence.md"]).set_up();
    staged_check(&s).ok();
    let moved = s.read("resources/my-evidence.md").replace("## Evidence\n\n", "## Evidence\n\n- 2026-12-20 — new\n");
    s.write("resources/my-evidence.md", &moved);
    staged_check(&s).ok();
    s.write("resources/my-evidence.md", &moved.replace("reviewed the plan", "reviewed the whole plan"));
    assert_eq!(
        gate_errors(&s),
        [format!(
            "resources/my-evidence.md: evidence is prepend-only — an existing line (from {OWN}) was edited, removed \
             or moved; new lines go on top (`pinax evidence \"…\"`)"
        )],
        "the renamed page still answers for its committed lines"
    );
}

#[test]
fn ac4e_the_gate_accepts_two_pages_merged_with_every_line_kept() {
    let s = git_store();
    let more = "resources/more-evidence.md";
    s.write(more, &evidence_page(None, &["- 2026-12-12 — ran the demo"]));
    s.git(&["add", "--", more]).set_up();
    s.commit_past_hooks("resources: 1 file");
    fs::remove_file(s.store().join(more)).expect("removed");
    assert_eq!(
        gate_errors(&s),
        [format!(
            "{more}: evidence is prepend-only — 1 committed line(s) are in none of {OWN}: move every line, unchanged"
        )],
        "a merge that loses a committed line"
    );
    let mut merged = vec!["- 2026-12-12 — ran the demo"];
    merged.extend(COMMITTED);
    s.write(OWN, &evidence_page(None, &merged));
    staged_check(&s).ok();
}

#[test]
fn ac4e_the_gate_accepts_the_lines_moved_last_to_the_subject_s_one_new_page() {
    let s = git_store();
    fs::remove_file(s.store().join(OWN)).expect("removed");
    let mut carried = vec!["- 2026-12-20 — a new line on top"];
    carried.extend(COMMITTED);
    s.write("resources/wins.md", &evidence_page(None, &carried));
    staged_check(&s).ok();
    let mut below = COMMITTED.to_vec();
    below.push("- 2026-12-20 — a new line below");
    s.write("resources/wins.md", &evidence_page(None, &below));
    assert_eq!(
        gate_errors(&s),
        [format!(
            "resources/wins.md: evidence is prepend-only — an existing line (from {OWN}) was edited, removed or \
             moved; new lines go on top (`pinax evidence \"…\"`)"
        )]
    );
}

#[test]
fn ac4e_the_gate_judges_the_form_of_new_lines_alone() {
    let s = git_store();
    s.write(OWN, &evidence_page(None, &["- not a line", COMMITTED[0], COMMITTED[1]]));
    let errors = gate_errors(&s);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with(&format!("{OWN}:")), "{errors:?}");
    assert!(errors[0].ends_with(&format!("evidence line is not `{FORM}`: '- not a line'")), "{errors:?}");
    reset(&s);
    // a malformed line already committed cannot be fixed in place: the gate leaves it to `check`
    s.write(OWN, &evidence_page(None, &["- not a line", COMMITTED[0], COMMITTED[1]]));
    s.git(&["add", "--", OWN]).set_up();
    s.commit_past_hooks("resources: 1 file");
    evidence(&s, &["kept the notes"]).ok();
    staged_check(&s).ok();
    assert_eq!(check_errors(&s).len(), 1, "check judges every line");
}

#[test]
fn ac4e_the_gate_refuses_a_second_evidence_page_for_one_subject() {
    let s = git_store();
    s.write("resources/n-0000e3.md", &evidence_page(Some("pat-doe"), &[]));
    assert_eq!(
        gate_errors(&s),
        [format!(
            "two evidence pages for the same subject: {PAT}, resources/n-0000e3.md — keep one and move the lines of \
             the other into it"
        )]
    );
}

#[test]
fn ac4e_evidence_commits_through_the_gate() {
    let s = git_store();
    evidence(&s, &["kept the notes"]).ok();
    s.pinax(&["commit", OWN]).ok();
    assert_eq!(s.git(&["status", "--porcelain", "--", "resources"]).ok().stdout, "", "the line is committed");
    let last = s.git(&["log", "-1", "--name-only", "--format="]).ok().stdout;
    assert_eq!(last, format!("{OWN}\n"), "the last commit holds the page");
}
