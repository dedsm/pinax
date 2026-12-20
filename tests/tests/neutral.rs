//! Neutral ids kept: `pinax mv P --neutral`, `mv`'s refusals of a sensitive page, and the N1 and N2 rules in
//! `check` (E14 ST31; brain.py 4785–4892 and 4946–5048, `_refuse_neutral_again`, `_stem_is_neutral`, N2's
//! `_mv_n2_conflict` and `_print_mv_commit_plan`, `_mv_neutral`, `_meeting_path`, `_refuse_sensitive_move` and
//! `cmd_mv`'s neutral branch; 5898–5935 and 6019–6133, `_n2_pairs`, `_n2_message`, `_n1_message` and
//! `_v20_findings`' N1 and N2; test_fast_series' Rename and NeutralRuleN1, test_slow_series' N1, N2 and N2Renames,
//! renamed by the glossary).
//!
//! A sensitive page (a series, a meeting page under one, a review or evidence page about a person) is named by a
//! neutral id from its first commit on, since git never hides a path. `mv` never gives one a readable stem and never
//! renames one that has its id; `mv --neutral` gives a readable one its id (a series' meetings follow it into
//! `resources/<id>/<date>-<id>.md`, wherever they sat), every link rewritten, a link's form kept. N1 (`check`, and the
//! gate on the pages a commit writes) refuses a sensitive page away from its neutral path; N2 (the gate) refuses a
//! commit that stages a sensitive page with a person it names, a root commit exempt. A rename whose rewrite would
//! stage the two together prints the commits, in order, that each pass the gate, or refuses when the page cannot
//! stand beside its renamed copy for a commit, saying how to do it in three. With `contexts.meetings = off`, `mv
//! --neutral` is refused (ContextOff) and `check` says nothing of N1.

use pinax_spec::{Run, Sandbox, dated, fm, is_neutral, series_page, task};

/// The day the runs see.
const DAY: &str = "2026-12-16";

/// The series the stores below start with, with Pat.
const SID: &str = "n-0000a1";

/// A clean store at `DAY` with two people, an area, and a now page for index.md.
fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    s.write("now.md", "# Now\n");
    s.person("pat-doe");
    s.person("sam-roe");
    s.write("areas/example-area.md", &fm("Example area", "area", "active", &[], ""));
    s
}

/// A project page titled `title` whose body says `body`.
fn project(title: &str, body: &str) -> String {
    format!("{}{body}\n", fm(title, "project", "active", &[], ""))
}

/// A readable series, `sync-sam`, with Sam, under the area, its two meetings in its folder, and a project linking it
/// by stem and by path.
fn readable_series(s: &Sandbox) {
    s.write("resources/sync-sam.md", &series_page("Sync", &["sam-roe"], "parent: \"[[example-area]]\"\n"));
    for date in ["2026-12-02", "2026-12-09"] {
        s.write(&format!("resources/sync-sam/{date}-sync-sam.md"), &meeting("sync-sam", date, "done"));
    }
    s.write("projects/p1.md", &project("P1", "See [[sync-sam]] and [[resources/sync-sam]]."));
}

/// A meeting page of the series `sid` on `date`, of `status`, written wherever the test puts it.
fn meeting(sid: &str, date: &str, status: &str) -> String {
    let fields = format!("parent: \"[[{sid}]]\"\n");
    format!("{}\n## Topics\n", dated(&format!("Sync — {date}"), status, date, &["event"], &fields))
}

/// A page about `who` tagged `tag` (`perf-review` or `evidence`).
fn report(title: &str, tag: &str, who: &str) -> String {
    let due = if tag == "perf-review" { "due: 2027-01-08\n" } else { "" };
    fm(title, "resource", "planned", &[tag], &format!("subject: \"[[{who}]]\"\n{due}"))
}

/// `pinax mv <args>`.
fn mv(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["mv"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// `pinax mv <args>`, which must exit 1, print nothing on stdout and write nothing; what it said on stderr.
#[track_caller]
fn refused(s: &Sandbox, args: &[&str]) -> String {
    let before = s.tree();
    let run = mv(s, args).code(1);
    assert_eq!(run.stdout, "", "{args:?}");
    assert_eq!(s.tree(), before, "a refused {args:?} changed the store");
    run.said().join("\n")
}

/// The `renamed <old> → <new>` lines of a run.
fn renamed(run: &Run) -> Vec<&str> {
    run.stdout.lines().filter(|l| l.starts_with("renamed ")).collect()
}

/// The neutral id a `renamed … → resources/<id>.md` line gives.
fn new_id(line: &str) -> String {
    let id = line.rsplit_once("→ resources/").and_then(|(_, f)| f.strip_suffix(".md")).expect("a new path");
    assert!(is_neutral(id), "{line}");
    id.to_owned()
}

/// Whether the store holds anything at `rel`.
fn exists(s: &Sandbox, rel: &str) -> bool {
    s.store().join(rel).exists()
}

/// The errors `check` gives, which must fail.
fn errors(s: &Sandbox) -> String {
    s.pinax(&["check"]).code(1).said().join("\n")
}

// ------------------------------------------------------------------ mv's refusals

#[test]
fn mv_never_renames_a_neutral_page_and_never_gives_a_sensitive_one_a_readable_stem() {
    let s = store();
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.meeting(SID, "2026-12-09");
    readable_series(&s);
    s.write("resources/review-example.md", &fm("R", "resource", "planned", &["perf-review"], "due: 2027-01-08\n"));
    let never = |path: &str, slug: &str| {
        format!(
            "pinax: {path} is a sensitive page with a neutral ID: a neutral ID never needs renaming — change what it \
             says with `pinax set {slug} title …`"
        )
    };
    let again = |path: &str, slug: &str| {
        format!(
            "pinax: {path} already has its neutral ID: a neutral ID never needs renaming — change what it says with \
             `pinax set {slug} title …`"
        )
    };
    let meeting = format!("resources/{SID}/2026-12-09-{SID}.md");
    let not_sensitive = |path: &str| {
        format!(
            "pinax: {path} is not a sensitive page: only series, their meetings, and reviews or evidence about a \
             person get neutral IDs"
        )
    };
    let cases: Vec<(Vec<&str>, String)> = vec![
        (vec![SID, "resources/x"], never("resources/n-0000a1.md", SID)),
        (vec![SID, "--neutral"], again("resources/n-0000a1.md", SID)),
        (vec!["2026-12-09-n-0000a1", "resources/n-0000a1/x"], never(&meeting, "2026-12-09-n-0000a1")),
        (vec!["2026-12-09-n-0000a1", "--neutral"], again(&meeting, "2026-12-09-n-0000a1")),
        (
            vec!["sync-sam", "resources/sync-sam-2"],
            "pinax: resources/sync-sam.md: a sensitive page needs a neutral ID — `pinax mv sync-sam --neutral` (it \
             is never given a readable stem)"
                .to_owned(),
        ),
        (
            vec!["sync-sam", "resources/x", "--neutral"],
            "pinax: --neutral picks the new name itself: give either a destination or --neutral".to_owned(),
        ),
        (vec!["sync-sam"], "pinax: give a destination (<bucket>/<slug>), or --neutral for a sensitive page".to_owned()),
        (vec!["sync-sam", "--neutral", "--event"], "pinax: --event/--parent do not combine with --neutral".to_owned()),
        (
            vec!["2026-12-02-sync-sam", "--neutral"],
            "pinax: resources/sync-sam/2026-12-02-sync-sam.md is a meeting page: its series gets the neutral ID \
             (pinax mv sync-sam --neutral), and every meeting page follows it"
                .to_owned(),
        ),
        (vec!["example-area", "--neutral"], not_sensitive("areas/example-area.md")),
        (vec!["review-example", "--neutral"], not_sensitive("resources/review-example.md")),
    ];
    for (args, says) in cases {
        assert_eq!(refused(&s, &args), says, "{args:?}");
    }
}

// ------------------------------------------------------------------ mv --neutral

#[test]
fn neutral_moves_a_misplaced_meeting_page_to_its_series_path() {
    let s = store();
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.write("resources/2026-12-09-pat.md", &meeting(SID, "2026-12-09", "done"));
    s.write("projects/p1.md", &project("P1", "See [[2026-12-09-pat]]."));
    assert!(errors(&s).contains("`pinax mv 2026-12-09-pat --neutral` moves it there"));
    let said = refused(&s, &["2026-12-09-pat", "resources/n-0000a1/2026-12-09-n-0000a1"]);
    assert!(said.contains("--neutral"), "{said}");
    let run = mv(&s, &["2026-12-09-pat", "--neutral"]).ok();
    assert_eq!(renamed(&run), ["renamed resources/2026-12-09-pat.md → resources/n-0000a1/2026-12-09-n-0000a1.md"]);
    assert!(run.stdout.contains("1 link(s) rewritten in 1 file(s): projects/p1.md\n"), "{}", run.stdout);
    assert!(s.read("projects/p1.md").contains("See [[2026-12-09-n-0000a1]]."));
    assert!(s.read("resources/n-0000a1/2026-12-09-n-0000a1.md").contains("updated: 2026-12-16"));
    assert!(!exists(&s, "resources/2026-12-09-pat.md"));
    assert!(exists(&s, "resources/n-0000a1.md"), "the series keeps its id");
    s.pinax(&["check"]).ok();
}

#[test]
fn neutral_renames_the_series_its_folder_every_meeting_and_its_tasks() {
    let s = store().with_dstask();
    readable_series(&s);
    s.write("resources/2026-12-16-sync.md", &meeting("sync-sam", "2026-12-16", "planned"));
    s.tasks(&serde_json::json!([task("u1", 4, &["owed", "sync-sam"], "")]));
    let run = mv(&s, &["sync-sam", "--neutral"]).ok();
    let arrows = renamed(&run);
    assert_eq!(arrows.len(), 4, "{}", run.stdout);
    assert!(arrows[0].starts_with("renamed resources/sync-sam.md → resources/n-"), "{}", arrows[0]);
    let new = new_id(arrows[0]);
    assert!(!exists(&s, "resources/sync-sam.md") && !exists(&s, "resources/sync-sam"), "the series and its folder");
    for (old, date) in [
        ("sync-sam/2026-12-02-sync-sam", "2026-12-02"),
        ("sync-sam/2026-12-09-sync-sam", "2026-12-09"),
        ("2026-12-16-sync", "2026-12-16"),
    ] {
        let to = format!("resources/{new}/{date}-{new}.md");
        assert!(arrows.contains(&format!("renamed resources/{old}.md → {to}").as_str()), "{arrows:?}");
        assert!(s.read(&to).contains(&format!("parent: \"[[{new}]]\"")), "{to}: its parent rewritten");
    }
    assert!(s.read("projects/p1.md").contains(&format!("See [[{new}]] and [[resources/{new}]].")), "forms kept");
    let series = s.read(&format!("resources/{new}.md"));
    assert!(series.contains("with:\n  - \"[[sam-roe]]\"") && series.contains("updated: 2026-12-16"), "{series}");
    assert!(run.stdout.contains(&format!("dstask 4 modify -sync-sam +{new}\n")), "{}", run.stdout);
    s.pinax(&["check"]).ok();
}

#[test]
fn neutral_renames_a_readable_report_and_keeps_its_subject() {
    let s = store();
    s.write("resources/review-sam.md", &report("Review Sam", "perf-review", "sam-roe"));
    s.write("projects/p1.md", &project("P1", "See [[review-sam]]."));
    let run = mv(&s, &["review-sam", "--neutral"]).ok();
    let arrows = renamed(&run);
    assert_eq!(arrows.len(), 1, "{}", run.stdout);
    let new = new_id(arrows[0]);
    assert!(s.read("projects/p1.md").contains(&format!("See [[{new}]].")));
    assert!(s.read(&format!("resources/{new}.md")).contains("subject: \"[[sam-roe]]\""));
}

// ------------------------------------------------------------------ N1 in check

#[test]
fn check_finds_every_sensitive_page_away_from_its_neutral_path() {
    let s = store();
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.meeting(SID, "2026-12-09");
    s.pinax(&["check"]).ok();
    s.write("resources/sync-pat.md", &series_page("Sync", &["pat-doe"], ""));
    s.write("resources/sync-pat/2026-12-02-sync-pat.md", &meeting("sync-pat", "2026-12-02", "done"));
    s.write("resources/review-pat.md", &report("R", "perf-review", "pat-doe"));
    s.write("resources/evidence-pat.md", &report("E", "evidence", "pat-doe"));
    s.write(
        "resources/review-me.md",
        &fm("Rm", "resource", "planned", &["perf-review"], "due: 2027-01-08\nsubject: me\n"),
    );
    s.write("resources/evidence-me.md", &fm("Em", "resource", "active", &["evidence"], ""));
    let held = s.read(&format!("resources/{SID}/2026-12-09-{SID}.md"));
    std::fs::remove_file(s.store().join(format!("resources/{SID}/2026-12-09-{SID}.md"))).expect("removed");
    s.write(&format!("resources/{SID}/standup.md"), &held);
    let err = errors(&s);
    for says in [
        "error: resources/sync-pat.md: a sensitive page needs a neutral ID — `pinax mv sync-pat --neutral`\n",
        "error: resources/sync-pat/2026-12-02-sync-pat.md: a sensitive page needs a neutral ID — `pinax mv sync-pat \
         --neutral` renames its series and every meeting page\n",
        "error: resources/review-pat.md: a sensitive page needs a neutral ID — `pinax mv review-pat --neutral`\n",
        "error: resources/evidence-pat.md: a sensitive page needs a neutral ID — `pinax mv evidence-pat --neutral`\n",
        "error: resources/n-0000a1/standup.md: a sensitive page needs a neutral ID — a meeting page of [[n-0000a1]] \
         sits at resources/n-0000a1/<YYYY-MM-DD>-n-0000a1.md: `pinax mv standup --neutral` moves it there\n",
    ] {
        assert!(format!("{err}\n").contains(says), "{says:?} in\n{err}");
    }
    assert!(!err.contains("review-me.md") && !err.contains("evidence-me.md"), "your own pages keep readable slugs");
}

#[test]
fn switched_off_meetings_refuse_mv_neutral_and_check_says_nothing_of_n1() {
    let s = store();
    s.write("pinax.toml", "[contexts]\nmeetings = \"off\"\n");
    readable_series(&s);
    let said = refused(&s, &["sync-sam", "--neutral"]);
    assert!(said.starts_with("pinax: meetings and reviews are switched off (contexts.meetings = off)"), "{said}");
    let run = s.pinax(&["check"]).ok();
    assert!(!run.stderr.contains("neutral ID"), "{}", run.stderr);
}

#[test]
fn switched_off_meetings_judge_no_n2_in_the_gate() {
    let s = git_store();
    s.write("pinax.toml", "[contexts]\nmeetings = \"off\"\n");
    s.commit_all("store: 1 file");
    s.write("resources/n-0000a2.md", &series_page("Second", &["pat-doe"], ""));
    touch_person(&s, "pat-doe");
    staged_check(&s).ok();
}

// ------------------------------------------------------------------ N2 in the gate

/// A store whose hooks run the gate, with Pat, Sam and the series `SID` with Pat committed: the people first, then
/// the series, as N2 has them committed.
fn git_store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.hooked_store();
    s.person("pat-doe");
    s.person("sam-roe");
    s.commit_all("resources: 2 files");
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.commit_all("resources: 1 file");
    s
}

/// The store back at HEAD: the working tree, the index, and no untracked file.
fn reset(s: &Sandbox) {
    s.git(&["reset", "-q", "--hard"]).set_up();
    s.git(&["clean", "-qfd"]).set_up();
}

/// An edit of the committed person page `slug`, so a commit stages it.
fn touch_person(s: &Sandbox, slug: &str) {
    let rel = format!("resources/{slug}.md");
    s.write(&rel, &format!("{}\nA note.\n", s.read(&rel)));
}

/// `pinax check --staged` with every change under `resources` staged; the index reset after.
fn staged_check(s: &Sandbox) -> Run {
    s.git(&["add", "-A", "--", "resources"]).set_up();
    let run = s.pinax(&["check", "--staged"]);
    s.git(&["reset", "-q"]).set_up();
    run
}

#[test]
fn a_sensitive_page_and_the_person_it_names_are_committed_separately() {
    let s = git_store();
    s.write("resources/n-0000a2.md", &series_page("Second", &["pat-doe"], ""));
    s.write("resources/n-0000a3.md", &series_page("Sync", &["sam-roe"], ""));
    touch_person(&s, "pat-doe");
    touch_person(&s, "sam-roe");
    let err = staged_check(&s).code(1).stderr;
    assert!(
        err.contains(
            "error: resources/n-0000a2.md, resources/n-0000a3.md and resources/pat-doe.md, resources/sam-roe.md are \
             staged in one commit — commit them separately: together they tie the neutral ID to the person (after a \
             `pinax mv`, commit in the order it printed)\n"
        ),
        "{err}"
    );
    reset(&s);
    let meeting = s.meeting(SID, "2026-12-09");
    touch_person(&s, "pat-doe");
    let err = staged_check(&s).code(1).stderr;
    assert!(err.contains(&format!("{meeting} and resources/pat-doe.md are staged in one commit")), "{err}");
    reset(&s);
    s.write("resources/n-0000a2.md", &series_page("Second", &["pat-doe"], ""));
    s.person("lee-poe");
    staged_check(&s).ok();
}

#[test]
fn n1_judges_the_pages_a_commit_writes() {
    let s = git_store();
    s.write("resources/sync-pat.md", &series_page("Sync", &["pat-doe"], ""));
    let err = staged_check(&s).code(1).stderr;
    assert!(err.contains("resources/sync-pat.md: a sensitive page needs a neutral ID — `pinax mv sync-pat --neutral`"));
    reset(&s);
    s.git(&["mv", &format!("resources/{SID}.md"), "resources/sync-pat.md"]).set_up();
    let err = staged_check(&s).code(1).stderr;
    assert!(err.contains("resources/sync-pat.md: a sensitive page needs a neutral ID"), "{err}");
    reset(&s);
    s.write("resources/notes.md", &fm("Notes", "resource", "active", &[], ""));
    s.write("resources/evidence-me.md", &fm("Mine", "resource", "active", &["evidence"], ""));
    s.commit_all("resources: 2 files");
    s.write("resources/notes.md", &series_page("Notes", &["pat-doe"], ""));
    let err = staged_check(&s).code(1).stderr;
    assert!(err.contains("resources/notes.md: a sensitive page needs a neutral ID"), "an edit making a series: {err}");
    reset(&s);
    let mine = s.read("resources/evidence-me.md").replace("tags:", "subject: \"[[sam-roe]]\"\ntags:");
    s.write("resources/evidence-me.md", &mine);
    let err = staged_check(&s).code(1).stderr;
    assert!(err.contains("resources/evidence-me.md: a sensitive page needs a neutral ID"), "a subject added: {err}");
}

#[test]
fn n1_leaves_a_page_the_commit_does_not_write_alone() {
    let s = git_store();
    s.write("resources/sync-pat.md", &series_page("Sync", &["pat-doe"], ""));
    s.git(&["add", "--", "resources/sync-pat.md"]).set_up();
    s.commit_past_hooks("resources: 1 file");
    s.write("resources/notes.md", &fm("Notes", "resource", "active", &[], ""));
    staged_check(&s).ok();
}

#[test]
fn a_root_commit_is_exempt_from_n2() {
    let s = Sandbox::new().at(DAY);
    s.opted_in_store();
    s.git(&["update-ref", "-d", "HEAD"]).set_up();
    s.person("pat-doe");
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.git(&["add", "-A"]).set_up();
    s.pinax(&["check", "--staged"]).ok();
}

// ------------------------------------------------------------------ N2 and renames

/// The `pinax commit` lines a rename printed for N2, each its paths.
fn plan(run: &Run) -> Vec<Vec<&str>> {
    run.stdout.lines().filter_map(|l| l.strip_prefix("  pinax commit ")).map(|l| l.split(' ').collect()).collect()
}

/// The line that opens N2's commit plan.
const N2_PLAN: &str = "N2: these changes stage a sensitive page together with a person it names, so they cannot be \
                       one commit — commit them in this order (each one passes the gate):\n";

#[test]
fn renaming_a_person_a_series_names_prints_an_order_that_commits() {
    let s = git_store();
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]).ok();
    assert!(run.stdout.contains(N2_PLAN), "{}", run.stdout);
    let steps = plan(&run);
    assert_eq!(steps, [vec!["resources/pat-roe.md"], vec!["resources/n-0000a1.md"], vec!["resources/pat-doe.md"]]);
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let said = s.pinax(&["commit", "resources"]).code(1).stderr;
    assert!(said.contains("commit in the order it printed"), "all at once is refused: {said}");
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head, "no commit made");
    s.git(&["reset", "-q"]).set_up();
    for step in steps {
        let mut argv = vec!["commit"];
        argv.extend(step);
        s.pinax(&argv).ok();
    }
    assert_eq!(s.git(&["status", "--porcelain", "--", "resources"]).ok().stdout, "", "every change committed");
}

#[test]
fn a_rename_with_no_such_pair_prints_no_order() {
    let s = git_store();
    s.write("resources/notes.md", &fm("Notes", "resource", "active", &[], ""));
    let run = mv(&s, &["notes", "resources/notes-2"]).ok();
    assert!(!run.stdout.contains("N2:"), "{}", run.stdout);
}

#[test]
fn mv_neutral_of_a_series_its_person_links_prints_the_order() {
    let s = git_store();
    s.write("resources/sync-sam.md", &series_page("Sync", &["sam-roe"], ""));
    s.write("resources/sam-roe.md", &format!("{}\nOur 1:1: [[sync-sam]]\n", s.read("resources/sam-roe.md")));
    let run = mv(&s, &["sync-sam", "--neutral"]).ok();
    let new = format!("resources/{}.md", new_id(renamed(&run)[0]));
    assert!(run.stdout.contains(N2_PLAN), "{}", run.stdout);
    assert_eq!(plan(&run), [vec![new.as_str()], vec!["resources/sam-roe.md"], vec!["resources/sync-sam.md"]]);
}

#[test]
fn mv_neutral_of_an_evidence_page_its_person_links_is_refused_with_three_commits() {
    let s = git_store();
    s.write("resources/ev-sam.md", &report("Evidence", "evidence", "sam-roe"));
    s.write("resources/sam-roe.md", &format!("{}\nEvidence: [[ev-sam]]\n", s.read("resources/sam-roe.md")));
    let said = refused(&s, &["ev-sam", "--neutral"]);
    assert_eq!(
        said,
        "pinax: resources/ev-sam.md: renaming it rewrites links in resources/sam-roe.md and in resources/ev-sam.md — \
         a sensitive page and a person it names, which N2 refuses in one commit — and it cannot stand beside its \
         renamed copy for a commit (one evidence page per subject). Do it in three commits:\n  1. remove the \
         [[ev-sam]] link(s) from resources/sam-roe.md, then `pinax commit resources/sam-roe.md`\n  2. `pinax mv \
         ev-sam --neutral` again, then `pinax commit` what it changed\n  3. link resources/sam-roe.md to the new name \
         again, then `pinax commit resources/sam-roe.md`"
    );
}

#[test]
fn mv_neutral_refuses_a_parent_a_dateless_meeting_two_meetings_on_one_day_and_a_taken_path() {
    // brain.py 4946–5010 `_mv_neutral`: its refusals of what it cannot place.
    let s = store();
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.write(&format!("resources/{SID}/2026-12-09-{SID}.md"), &meeting(SID, "2026-12-09", "done"));
    s.write("resources/2026-12-09-pat.md", &meeting(SID, "2026-12-09", "done"));
    s.write("resources/sync-sam.md", &series_page("Sync", &["sam-roe"], ""));
    s.write(
        "resources/notes-sam.md",
        "---\ntitle: Notes\nkind: resource\nstatus: done\ncreated: someday\nupdated: 2026-12-01\nparent: \
         \"[[sync-sam]]\"\n---\n",
    );
    s.write("resources/sync-team.md", &series_page("Team", &["pat-doe", "sam-roe"], ""));
    s.write("resources/sync-team/2026-12-02-sync-team.md", &meeting("sync-team", "2026-12-02", "done"));
    s.write("resources/team-notes.md", &dated("Notes", "done", "2026-12-02", &[], "parent: \"[[sync-team]]\"\n"));
    assert_eq!(
        refused(&s, &["sync-sam", "--neutral", "--parent", "example-area"]),
        "pinax: --event/--parent do not combine with --neutral"
    );
    assert_eq!(
        refused(&s, &["sync-sam", "--neutral"]),
        "pinax: resources/notes-sam.md is a meeting page with no date (none in its file name, no valid `created`): \
         set `created` to the meeting's date, then run this again"
    );
    let two = refused(&s, &["sync-team", "--neutral"]);
    let to = two
        .strip_prefix("pinax: two meeting pages would both move to resources/")
        .and_then(|rest| rest.strip_suffix(": one page per series per date — merge them first"))
        .unwrap_or_else(|| panic!("{two}"));
    let (id, file) = to.split_once('/').expect("a folder");
    assert!(is_neutral(id) && file == format!("2026-12-02-{id}.md"), "{two}");
    assert_eq!(
        refused(&s, &["2026-12-09-pat", "--neutral"]),
        format!("pinax: destination already exists: resources/{SID}/2026-12-09-{SID}.md")
    );
}

#[test]
fn mv_neutral_of_a_meeting_page_its_person_links_is_refused_with_three_commits() {
    let s = git_store();
    s.write("resources/2026-12-09-pat.md", &meeting(SID, "2026-12-09", "done"));
    s.write("resources/pat-doe.md", &format!("{}\nLast 1:1: [[2026-12-09-pat]]\n", s.read("resources/pat-doe.md")));
    let said = refused(&s, &["2026-12-09-pat", "--neutral"]);
    assert!(
        said.starts_with(
            "pinax: resources/2026-12-09-pat.md: renaming it rewrites links in resources/pat-doe.md and in \
             resources/2026-12-09-pat.md — "
        ) && said.contains("(one meeting page per series and date). Do it in three commits:"),
        "{said}"
    );
}

#[test]
fn renaming_a_live_workspace_claim_a_series_and_its_person_link_is_refused_and_a_done_one_is_not() {
    // brain.py 4840–4845: a page that claims a workspace (`_claims`: live, a list of repos) cannot stand beside its
    // copy; a done project claims nothing, so its rename gets the commit order.
    let s = git_store();
    let repos = "repos:\n  - github.com/example/tool\n";
    s.write("projects/tool.md", &fm("Tool", "project", "active", &[], repos));
    s.write("projects/old-tool.md", &dated("Old tool", "done", "2026-11-01", &[], repos));
    let series = format!("resources/{SID}.md");
    s.write(&series, &format!("{}\nWe talk of [[tool]] and [[old-tool]].\n", s.read(&series)));
    let person = "resources/pat-doe.md";
    s.write(person, &format!("{}\nWorks on [[tool]] and [[old-tool]].\n", s.read(person)));
    let said = refused(&s, &["tool", "projects/tool-2"]);
    assert!(
        said.starts_with("pinax: projects/tool.md: renaming it rewrites links in resources/pat-doe.md and in ")
            && said.contains("(one page per workspace claim). Do it in three commits:"),
        "{said}"
    );
    let run = mv(&s, &["old-tool", "projects/old-tool-2"]).ok();
    assert!(run.stdout.contains(N2_PLAN), "{}", run.stdout);
}

/// `git <args>`'s stdout, trimmed: an id the test goes on with.
fn git_id(s: &Sandbox, args: &[&str]) -> String {
    s.git(args).set_up().stdout.trim().to_owned()
}

#[test]
fn n1_judges_a_page_that_was_a_link_at_head() {
    // brain.py 6054: the pages N1 judges are the commit's A, C, M and T changes, a type change among them.
    let s = git_store();
    let blob = git_id(&s, &["rev-parse", "HEAD:resources/pat-doe.md"]);
    s.git(&["update-index", "--add", "--cacheinfo", &format!("120000,{blob},resources/sync-pat.md")]).set_up();
    let tree = git_id(&s, &["write-tree"]);
    let commit = git_id(&s, &["commit-tree", &tree, "-p", "HEAD", "-m", "resources: 1 file"]);
    s.git(&["update-ref", "HEAD", &commit]).set_up();
    s.write("resources/sync-pat.md", &series_page("Sync", &["pat-doe"], ""));
    let err = staged_check(&s).code(1).stderr;
    assert!(err.contains("resources/sync-pat.md: a sensitive page needs a neutral ID"), "{err}");
}

#[test]
fn a_commit_after_an_empty_root_commit_is_judged_by_n2() {
    // brain exempts a commit from N2 only when there is no HEAD; an empty root commit is a HEAD.
    let s = Sandbox::new().at(DAY);
    s.opted_in_store();
    s.git(&["update-ref", "-d", "HEAD"]).set_up();
    s.git(&["read-tree", "--empty"]).set_up();
    let tree = git_id(&s, &["write-tree"]);
    let commit = git_id(&s, &["commit-tree", &tree, "-m", "store: 0 files"]);
    s.git(&["update-ref", "HEAD", &commit]).set_up();
    s.person("pat-doe");
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s.git(&["add", "-A"]).set_up();
    let err = s.pinax(&["check", "--staged"]).code(1).stderr;
    assert!(err.contains("are staged in one commit — commit them separately"), "{err}");
}

// ------------------------------------------------------------------ N1 on the whole path (ST32's fix of ST31)

#[test]
fn a_neutral_id_in_a_folder_that_names_the_person_is_an_n1_error() {
    // git-crypt leaves every folder name in plaintext: N1 judges a sensitive page's whole path under its bucket, never
    // its stem alone (brain judged the stem, a bug here)
    let s = store();
    s.write("resources/jane-doe/n-7k3q9x.md", &series_page("Sync", &["pat-doe"], ""));
    s.write("resources/sam-roe/n-7k3q9y.md", &report("R", "perf-review", "sam-roe"));
    s.write("resources/n-0000a2.md", &series_page("Placed", &["sam-roe"], ""));
    let err = errors(&s);
    for says in [
        "error: resources/jane-doe/n-7k3q9x.md: a sensitive page needs a neutral ID — `pinax mv n-7k3q9x --neutral`\n",
        "error: resources/sam-roe/n-7k3q9y.md: a sensitive page needs a neutral ID — `pinax mv n-7k3q9y --neutral`\n",
    ] {
        assert!(format!("{err}\n").contains(says), "{says:?} in\n{err}");
    }
    assert!(!err.contains("n-0000a2"), "a neutral id directly under its bucket is at its neutral path: {err}");
    assert_eq!(
        refused(&s, &["n-7k3q9x", "resources/x"]),
        "pinax: resources/jane-doe/n-7k3q9x.md: a sensitive page needs a neutral ID — `pinax mv n-7k3q9x --neutral` \
         (it is never given a readable stem)",
        "plain mv judges the path as N1 does"
    );
}

#[test]
fn neutral_moves_a_page_out_of_a_named_folder_under_a_fresh_id() {
    let s = store();
    s.write("resources/jane-doe/n-7k3q9x.md", &series_page("Sync", &["pat-doe"], ""));
    s.write("resources/n-7k3q9x/2026-12-02-n-7k3q9x.md", &meeting("n-7k3q9x", "2026-12-02", "done"));
    s.write("projects/p1.md", &project("P1", "See [[n-7k3q9x]] and [[resources/jane-doe/n-7k3q9x]]."));
    let run = mv(&s, &["n-7k3q9x", "--neutral"]).ok();
    let arrows = renamed(&run);
    assert_eq!(arrows.len(), 2, "{}", run.stdout);
    assert!(arrows[0].starts_with("renamed resources/jane-doe/n-7k3q9x.md → resources/n-"), "{}", arrows[0]);
    let new = new_id(arrows[0]);
    assert_ne!(new, "n-7k3q9x", "never the id the folder's path tied to the name in history");
    assert_eq!(
        arrows[1],
        format!("renamed resources/n-7k3q9x/2026-12-02-n-7k3q9x.md → resources/{new}/2026-12-02-{new}.md")
    );
    assert!(!exists(&s, "resources/jane-doe/n-7k3q9x.md") && !exists(&s, "resources/n-7k3q9x"), "the old paths");
    assert!(s.read("projects/p1.md").contains(&format!("See [[{new}]] and [[resources/{new}]].")), "forms kept");
    s.pinax(&["check"]).ok();
}

#[test]
fn the_gate_judges_a_neutral_id_in_a_named_folder_by_its_whole_path() {
    let s = git_store();
    s.write("resources/jane-doe/n-7k3q9x.md", &series_page("Sync", &["pat-doe"], ""));
    let run = staged_check(&s).code(1);
    assert!(
        run.stderr.contains(
            "error: resources/jane-doe/n-7k3q9x.md: a sensitive page needs a neutral ID — `pinax mv n-7k3q9x --neutral`"
        ),
        "a commit never records a neutral id under a folder that names the person: {}",
        run.stderr
    );
}

#[test]
fn neutral_moves_a_report_out_of_a_named_folder_under_a_fresh_id() {
    let s = store();
    s.write("resources/sam-roe/n-7k3q9y.md", &report("Review", "perf-review", "sam-roe"));
    let run = mv(&s, &["n-7k3q9y", "--neutral"]).ok();
    let arrows = renamed(&run);
    assert_eq!(arrows.len(), 1, "{}", run.stdout);
    assert!(arrows[0].starts_with("renamed resources/sam-roe/n-7k3q9y.md → resources/n-"), "{}", arrows[0]);
    let new = new_id(arrows[0]);
    assert_ne!(new, "n-7k3q9y", "never the id the folder's path tied to the name in history");
    assert!(s.read(&format!("resources/{new}.md")).contains("subject: \"[[sam-roe]]\""), "its subject kept");
    assert!(!exists(&s, "resources/sam-roe/n-7k3q9y.md"));
    s.pinax(&["check"]).ok();
}
