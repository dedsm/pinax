//! `pinax check --staged`, the commit gate on the staged tree (ST16; brain.py's `cmd_check` with `--staged`,
//! `_snapshot`, `_staged_texts`, `_staged_added_lines`, `_staged_universe`, `_staged_raw_modifications`,
//! `_staged_pages`, `_visible_store_version`, `_stamp_drop_error` and `_skew_error`; the staged cases of
//! test_fast_clock's GateRefusesTestClock, test_slow_config's StagedConfig, StagedFields and StagedPersonal,
//! test_slow_crypt_gate's FailsClosed (its non-crypt rules), test_slow_day's horizon and milestone rules on the staged
//! tree, and test_slow_commit's VersionSkew).
//!
//! The gate judges what the commit records: each page the commit adds, copies or modifies, read from the index (its
//! ciphertext decrypted), with the configuration the index holds, and the whole store as the index holds it for the
//! links, the parent cycles, horizon nesting and PERSONAL.md. An unknown key, a frontmatter line nothing could read, a
//! state reading and a near-miss milestone are errors on a line the commit adds and stay what they are on the working
//! tree (a warning, or nothing for a state reading) on a line it does not. A raw/ file is never modified. A store
//! stamped newer than the binary, or a commit that would leave a stamped store with no stamp it can read, is refused.
//! A read of the staged tree that fails is an error, never an empty answer. Under the fixed clock the gate refuses to
//! run unless the store opts in to fixed-clock commits.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::{PAGE, Run, STAMP, Sandbox, bin, fm};

/// The refusal of a commit verb under the fixed clock, in a store that has not opted in.
const FIXED_CLOCK: &str = "pinax: test clock set: refusing to commit (PINAX_NOW set; unset it — only a test store opts \
                           in, with `git config pinax.fixedClockCommits true`)";

/// What follows each state reading's evidence.
const REMEDY: &str = "The tracker holds the standings; this page holds the design. Cite the id without the status, \
                      move it under `## Tracker`, or mark a genuine citation with <!-- state-ok -->";

/// The refusal of a store newer than the binary.
const NEWER: &str = "store v99 is newer than this CLI (v23): rebuild before committing";

/// The form a dated milestone takes.
const FORM: &str = "- [ ] YYYY-MM-DD — <text>";

/// A store the gate finds clean, opted in to fixed-clock commits, everything committed.
fn store() -> Sandbox {
    let s = Sandbox::new();
    s.opted_in_store();
    s
}

/// `pinax check --staged`.
fn gate(s: &Sandbox) -> Run {
    s.pinax(&["check", "--staged"])
}

/// A project page with nothing to report, its body followed by `body`.
fn project(title: &str, body: &str) -> String {
    format!("{}{body}", fm(title, "project", "active", &[], ""))
}

/// The 1-based line of `text` that holds `needle`.
fn line_of(text: &str, needle: &str) -> usize {
    text.lines().position(|l| l.contains(needle)).expect("the line is in the text") + 1
}

/// How many of `lines` hold `needle`.
fn holding(lines: &[&str], needle: &str) -> usize {
    lines.iter().filter(|l| l.contains(needle)).count()
}

/// The store's path as a remedy names it.
fn store_arg(s: &Sandbox) -> String {
    s.store().display().to_string()
}

// ------------------------------------------------------------------ the fixed clock

#[test]
fn the_fixed_clock_refuses_the_gate_unless_the_store_opts_in() {
    let s = Sandbox::new();
    s.crypt_store();
    s.clean_store();
    s.commit_all("store: 2 files");
    let run = gate(&s).code(1);
    assert_eq!(run.said(), [FIXED_CLOCK]);
    assert_eq!(run.stdout, "");
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let run = gate(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    s.git(&["config", "pinax.fixedClockCommits", "false"]).ok();
    gate(&s).code(1);
}

#[test]
fn a_locked_store_stops_the_gate_before_the_clock_is_asked() {
    let s = Sandbox::new();
    s.locked_store();
    let run = gate(&s).code(1);
    assert!(run.said()[0].starts_with("error: store is locked (git-crypt)"), "{:?}", run.said());
    assert!(!run.stderr.contains("test clock set"), "{}", run.stderr);
}

// ------------------------------------------------------------------ pages read from the index

#[test]
fn a_clean_staged_tree_passes_in_silence() {
    let s = store();
    s.stage("projects/q.md", &project("Q", ""));
    let run = gate(&s).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![]));
    gate(&s).ok();
    s.pinax(&["check", "--staged", "--strict"]).ok();
}

#[test]
fn the_staged_copy_is_judged_not_the_working_file() {
    let s = store();
    s.stage("projects/q.md", &project("Q", ""));
    s.write("projects/q.md", &project("Q", "\nsee [[nope]]\n"));
    gate(&s).ok();
    s.stage("projects/q.md", &format!("{}\nsee [[nope]]\n", fm("Q", "project", "nonsense", &[], "")));
    s.write("projects/q.md", &project("Q", ""));
    let run = gate(&s).code(1);
    let errors = run.errors();
    assert_eq!(holding(&errors, "projects/q.md: status 'nonsense' not in"), 1, "{errors:?}");
    assert_eq!(holding(&errors, "projects/q.md: broken link [[nope]] — no such page"), 1, "{errors:?}");
    assert_eq!(run.said().last(), Some(&"pinax check: 2 error(s)"));
}

#[test]
fn a_page_the_index_holds_in_ciphertext_is_decrypted() {
    let s = store();
    s.stage("projects/q.md", &project("Q", "\nsee [[nope]]\n"));
    let blob = s.git(&["cat-file", "-p", ":projects/q.md"]).ok();
    assert!(blob.stdout.starts_with("\0GITCRYPT\0"), "the index holds ciphertext");
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), ["projects/q.md: broken link [[nope]] — no such page"]);
}

// ------------------------------------------------------------------ the configuration

#[test]
fn the_configuration_is_the_one_the_index_holds() {
    let s = store();
    s.stage("pinax.toml", "[quiet]\nordinary = 10\n");
    s.write("pinax.toml", "oops = [\n");
    gate(&s).ok();
    s.stage("pinax.toml", "[quiet.focus]\nx = 1\n");
    s.write("pinax.toml", "");
    let run = gate(&s).code(1);
    assert_eq!(holding(&run.errors(), "quiet.focus: expected integer, got table"), 1, "{:?}", run.said());
    s.git(&["rm", "-q", "--cached", "-f", "pinax.toml"]).ok();
    s.write("pinax.toml", "oops = [\n");
    let run = gate(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "a staged deletion is no configuration, and no untracked warning");
}

// ------------------------------------------------------------------ added lines

#[test]
fn an_added_line_is_an_error_where_an_old_one_is_a_warning() {
    let s = store();
    let with_pat = "with:\n  - \"[[pat-doe]]\"\n";
    s.write("projects/u.md", &fm("T", "project", "active", &[], "mood: fine\n"));
    s.write("projects/q.md", &fm("T", "project", "active", &[], "quiet-days: 5\n"));
    s.write("projects/s.md", &fm("T", "project", "active", &[], "stray line\n"));
    s.commit_all("projects: 3 files");

    let u = s.read("projects/u.md").replace("# T", "# T\n\nmore");
    s.stage("projects/u.md", &u);
    let run = gate(&s).ok();
    assert_eq!(
        run.warnings(),
        ["projects/u.md: unknown key 'mood' — declare it under [schema] extra_fields in pinax.toml, or remove it"]
    );

    let q = format!("{}\nmore\n", s.read("projects/q.md"));
    s.stage("projects/q.md", &q);
    let st = s.read("projects/s.md").replace("owner: me\n", "owner: me\nanother stray\n");
    s.stage("projects/s.md", &st);
    s.stage("projects/n.md", &fm("T", "project", "active", &[], "mood: fine\n"));
    s.stage("projects/w1.md", &fm("T", "project", "active", &[], with_pat));
    s.stage("resources/n-0000a1.md", &fm("T", "resource", "active", &["series"], ""));
    s.stage("areas/c1.md", &fm("T", "area", "active", &[], "parent: \"[[c2]]\"\n"));
    s.stage("areas/c2.md", &fm("T", "area", "active", &[], "parent: \"[[c1]]\"\n"));
    s.write("resources/pat-doe.md", &fm("T", "resource", "active", &["person"], ""));
    s.stage("resources/n-0000a2.md", &fm("T", "resource", "active", &["series"], with_pat));
    let run = gate(&s).code(1);
    let (errors, warnings) = (run.errors(), run.warnings());
    for (why, lines, needle) in [
        ("a newly added unknown key is an error", &errors, "projects/n.md: unknown key 'mood'"),
        ("a near miss is an error on an old line too", &errors, "did you mean 'quiet_days'"),
        ("an added unreadable line is an error", &errors, "'another stray'"),
        ("an old unreadable line is a warning", &warnings, "'stray line'"),
        ("a shape field is an error", &errors, "projects/w1.md: 'with' is allowed only on"),
        ("a series without with is an error", &errors, "resources/n-0000a1.md: series without 'with'"),
        ("a staged parent cycle is an error", &errors, "parent cycle"),
        ("a link to a page the index lacks is broken", &errors, "resources/n-0000a2.md: broken link [[pat-doe]]"),
        ("an old unknown key is a warning", &warnings, "projects/u.md: unknown key 'mood'"),
    ] {
        assert_eq!(holding(lines, needle), 1, "{why}: {:?}", run.said());
    }
    let at = line_of(&st, "another stray");
    assert_eq!(
        holding(&errors, &format!("projects/s.md:{at}: frontmatter line not understood: 'another stray'")),
        1,
        "{errors:?}"
    );

    s.stage("pinax.toml", "[schema]\nextra_fields = [\"mood\"]\n");
    s.write("pinax.toml", "");
    let run = gate(&s).code(1);
    assert!(!run.stderr.contains("unknown key 'mood'"), "the index's extra fields: {}", run.stderr);
    assert!(run.stderr.contains("parent cycle"), "{}", run.stderr);
}

#[test]
fn a_state_reading_the_commit_adds_is_an_error_and_one_it_keeps_is_not_read() {
    let s = store();
    let old = project("P", "\nSTO-1 is In Progress\n");
    s.write(PAGE, &old);
    s.write("projects/été.md", &project("Summer", ""));
    s.commit_all("projects: 2 files");
    s.stage(PAGE, &format!("{old}\nA line about it.\n"));
    let run = gate(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "a reading already committed is not the gate's");
    let added = project("Summer", "\nPR #12 merged yesterday\n");
    s.stage("projects/été.md", &added);
    let run = gate(&s).code(1);
    let at = line_of(&added, "PR #12");
    assert_eq!(
        run.errors(),
        [format!(
            "projects/été.md:{at}: state reading [pr-ledger] — a PR number next to a PR state: '#12 … merged'. {REMEDY}"
        )]
    );
    s.pinax(&["check"]).ok();
}

#[test]
fn a_near_miss_milestone_the_commit_adds_is_an_error_and_one_committed_a_warning() {
    let s = store();
    s.stage("projects/p2.md", &project("P2", "\n## Milestones\n\n- [ ] 2026-12-30 — fine\n"));
    gate(&s).ok();
    let p3 = project("P3", "\n## Milestones\n\n- [ ] 2026-12-3 — early\n");
    s.stage("projects/p3.md", &p3);
    let at = line_of(&p3, "2026-12-3 ");
    let finding = format!(
        "projects/p3.md:{at}: milestone line not understood: '- [ ] 2026-12-3 — early' — a dated milestone reads \
         `{FORM}`: a real date, an em dash, then the text (or drop the date)"
    );
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), [finding.as_str()]);
    s.commit_past_hooks("store: 1 file");
    s.stage("projects/p3.md", &format!("{p3}\nA line about it.\n"));
    let run = gate(&s).ok();
    assert_eq!(run.warnings(), [finding.as_str()]);
}

#[test]
fn horizon_nesting_is_judged_over_the_index_whatever_is_staged() {
    let s = store();
    s.write("goals/g1.md", &fm("G1", "goal", "active", &[], "due: 2026-12-31\n"));
    s.write("goals/g2.md", &fm("G2", "goal", "active", &[], "due: 2026-12-31\nparent: \"[[g1]]\"\n"));
    s.commit_all("goals: 2 files");
    s.stage("projects/p1.md", &project("P1", ""));
    let run = gate(&s).code(1);
    assert_eq!(holding(&run.errors(), "goals/g2.md: horizon nesting"), 1, "{:?}", run.said());
    s.write("goals/g1.md", &fm("G1", "goal", "active", &[], "due: 2026-12-31\nhorizon: half\n"));
    let run = gate(&s).code(1);
    assert_eq!(holding(&run.errors(), "goals/g2.md: horizon nesting"), 1, "a repair in the working tree alone");
    s.git(&["add", "goals/g1.md"]).ok();
    s.write("goals/g1.md", &fm("G1", "goal", "active", &[], "due: 2026-12-31\n"));
    gate(&s).ok();
}

#[test]
fn parent_cycles_are_judged_over_the_index() {
    let s = store();
    s.stage("areas/c1.md", &fm("T", "area", "active", &[], "parent: \"[[c2]]\"\n"));
    s.stage("areas/c2.md", &fm("T", "area", "active", &[], "parent: \"[[c1]]\"\n"));
    s.write("areas/c2.md", &fm("T", "area", "active", &[], ""));
    let run = gate(&s).code(1);
    assert_eq!(holding(&run.errors(), "parent cycle"), 1, "{:?}", run.said());
    s.pinax(&["check"]).ok();
    s.git(&["add", "areas/c2.md"]).ok();
    s.write("areas/c2.md", &fm("T", "area", "active", &[], "parent: \"[[c1]]\"\n"));
    gate(&s).ok();
}

// ------------------------------------------------------------------ the store as the index holds it

#[test]
fn links_resolve_against_the_index() {
    let s = store();
    s.stage("projects/l.md", &project("L", "\nsee [[draft]]\n"));
    s.write("projects/draft.md", &project("Draft", ""));
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), ["projects/l.md: broken link [[draft]] — no such page"]);
    s.pinax(&["check"]).ok();
    s.git(&["add", "projects/draft.md"]).ok();
    gate(&s).ok();
}

#[test]
fn personal_md_is_read_from_the_index() {
    let s = store();
    s.write("PERSONAL.md", "---\ntitle: x\n---\n");
    gate(&s).ok();
    s.pinax(&["check"]).code(1);
    s.stage("PERSONAL.md", "---\ntitle: x\n---\nbody\n");
    let run = gate(&s).code(1);
    assert_eq!(holding(&run.errors(), "PERSONAL.md: has YAML frontmatter"), 1, "{:?}", run.said());
    s.write("areas/example-area.md", &fm("A", "area", "active", &[], ""));
    s.stage("PERSONAL.md", "Read [[example-area]].\n");
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), ["PERSONAL.md: broken link [[example-area]] — no such page"]);
    s.git(&["add", "areas/example-area.md"]).ok();
    gate(&s).ok();
    s.git(&["rm", "-q", "-f", "PERSONAL.md"]).ok();
    let run = gate(&s).ok();
    assert_eq!(holding(&run.warnings(), "PERSONAL.md: missing"), 1, "{:?}", run.said());
}

#[test]
fn a_reading_the_commit_adds_to_a_committed_page_is_named_at_its_line_in_the_new_text() {
    let s = store();
    let old = project("P", "\nSTO-1 is In Progress\nmore\n");
    s.write(PAGE, &old);
    s.commit_all("projects: p");
    let new = format!("{}PR #9 merged too\n", old.replace("\nSTO-1", "\nPR #7 merged today\nSTO-1"));
    s.stage(PAGE, &new);
    let run = gate(&s).code(1);
    let reading = |n: &str| {
        format!(
            "{PAGE}:{}: state reading [pr-ledger] — a PR number next to a PR state: '#{n} … merged'. {REMEDY}",
            line_of(&new, &format!("PR #{n}"))
        )
    };
    assert_eq!(run.errors(), [reading("7"), reading("9")], "the moved line STO-1 is not one the commit adds");
}

#[test]
fn a_renamed_page_is_not_judged_again() {
    let s = store();
    s.write("projects/u.md", &fm("T", "project", "active", &[], "mood: fine\n"));
    s.commit_all("projects: u");
    s.git(&["mv", "projects/u.md", "projects/v.md"]).ok();
    let run = gate(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "a move adds no line of its own (brain lists renames apart)");
}

// ------------------------------------------------------------------ the inbox

#[test]
fn a_malformed_capture_the_commit_adds_is_an_error() {
    let s = store();
    let path = "raw/inbox/2026-12-10-0800-e-00000001.md";
    s.stage(path, "no frontmatter\n");
    let run = gate(&s).code(1);
    let errors = run.errors();
    assert_eq!(
        holding(&errors, &format!("{path}: no frontmatter: a capture opens with `---` and `captured: …`")),
        1,
        "{errors:?}"
    );
    assert_eq!(run.warnings(), Vec::<&str>::new());
    s.pinax(&["check", "--staged", PAGE]).ok();
}

// ------------------------------------------------------------------ raw/ is immutable

#[test]
fn a_raw_file_is_added_or_removed_never_modified() {
    let s = store();
    s.stage("raw/2026-12-09-a.md", "doc\n");
    gate(&s).ok();
    s.commit_past_hooks("store: 1 file");
    s.stage("raw/2026-12-09-a.md", "doc, edited\n");
    let run = gate(&s).code(1);
    let store = store_arg(&s);
    assert_eq!(
        run.errors(),
        [format!(
            "raw/2026-12-09-a.md: raw/ is immutable — captured inputs are never edited. Restore it (git -C {store} \
             restore --staged --worktree raw/2026-12-09-a.md) and record the correction on the page that compiles it"
        )]
    );
    s.git(&["rm", "-q", "-f", "raw/2026-12-09-a.md"]).ok();
    gate(&s).ok();
}

// ------------------------------------------------------------------ the stamp

#[test]
fn the_gate_judges_the_staged_stamp() {
    let s = store();
    let drop = format!(
        ".pinax-version: the commit would drop the store's stamp (HEAD has v23): restore it (git -C {} restore \
         --staged --worktree .pinax-version)",
        store_arg(&s)
    );
    s.stage(STAMP.0, "22\n");
    let run = gate(&s).ok();
    assert_eq!(run.said(), ["note: store is v22, CLI expects v23 — run `pinax sync`"]);
    s.stage(STAMP.0, "99\n");
    let run = gate(&s).code(1);
    assert_eq!(
        run.said(),
        [format!("error: {NEWER}"), "note: store is v99, CLI expects v23 — rebuild this machine".to_owned(), count(1)]
    );
    s.stage(STAMP.0, "v20x\n");
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), [drop.as_str()]);
    s.git(&["rm", "-q", "--cached", STAMP.0]).ok();
    s.write(STAMP.0, "23\n");
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), [drop.as_str()]);
    assert_eq!(run.said()[1], "note: store is unstamped, CLI expects v23 — run `pinax sync`");
}

#[test]
fn a_newer_stamp_in_the_index_or_the_working_tree_alone_is_refused() {
    let s = store();
    s.stage(STAMP.0, "99\n");
    s.write(STAMP.0, "23\n");
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), [NEWER], "the index's stamp");
    s.stage(STAMP.0, "23\n");
    s.write(STAMP.0, "99\n");
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), [NEWER], "the working stamp");
    assert_eq!(run.said()[1], "pinax check: 1 error(s)", "the note is the index's stamp's: none");
}

#[test]
fn a_committed_newer_stamp_cannot_be_hidden() {
    let s = store();
    s.stage(STAMP.0, "99\n");
    s.commit_past_hooks("store: 1 file");
    s.git(&["rm", "-q", STAMP.0]).ok();
    s.stage("projects/p2.md", &project("P2", ""));
    let run = gate(&s).code(1);
    assert_eq!(holding(&run.errors(), NEWER), 1, "{:?}", run.said());
}

/// The count line of a check with `n` errors.
fn count(n: usize) -> String {
    format!("pinax check: {n} error(s)")
}

// ------------------------------------------------------------------ failing closed

#[test]
fn a_textconv_that_fails_leaves_the_verdict_as_it_was() {
    let s = store();
    s.stage(PAGE, &project("P", "\nfirst\n>>>>>>> kept\n"));
    s.commit_past_hooks("projects: 1 file");
    s.stage(PAGE, &project("P", "\nfirst\n>>>>>>> kept\n<<<<<<< added\n"));
    let before = gate(&s).code(1);
    assert_eq!(before.errors(), [format!("{PAGE}: unresolved conflict markers")]);
    // The added lines come from HEAD's text and the index's: a textconv git would run is never asked.
    let fail = s.root().join("fail-textconv");
    fs::write(&fail, "#!/bin/sh\nexit 1\n").expect("a script");
    fs::set_permissions(&fail, fs::Permissions::from_mode(0o755)).expect("its mode");
    s.git(&["config", "diff.git-crypt.textconv", &format!("{} diff", fail.display())]).ok();
    let after = gate(&s).code(1);
    assert_eq!(after.said(), before.said());
}

#[test]
fn an_attribute_line_that_switches_the_diff_off_is_refused() {
    let s = store();
    s.write(PAGE, &project("P", "\nfirst\n"));
    s.commit_all("projects: 1 file");
    s.stage(PAGE, &project("P", "\nmore\n"));
    let info = s.store().join(".git/info/attributes");
    fs::write(&info, "*.md -diff\n").expect("info/attributes");
    // G5 refuses the attribute line that switches the textconv off (ST18), before the staged tree is read.
    let run = gate(&s).code(1);
    assert_eq!(
        run.errors(),
        [format!(
            "{}: info/attributes holds an attribute line — it can switch encryption off; empty it (comments only)",
            info.display()
        )]
    );
}

// ------------------------------------------------------------------ the index a commit hook is given

/// Installs a pre-commit hook in the store that runs the gate.
fn hook(s: &Sandbox) {
    let hooks = s.store().join(".git/hooks");
    fs::create_dir_all(&hooks).expect("the hooks directory");
    let path = hooks.join("pre-commit");
    fs::write(&path, format!("#!/bin/sh\nexec '{}' check --staged\n", bin().display())).expect("the hook");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("its mode");
}

#[test]
fn the_hook_judges_the_index_git_commits() {
    let s = store();
    s.write(PAGE, &project("P", "\nfirst\n"));
    s.commit_all("projects: 1 file");
    hook(&s);
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    s.write(PAGE, &project("P", "\nsee [[nope]]\n"));
    for args in
        [&["commit", "-q", "-a", "-m", "projects: 1 file"][..], &["commit", "-q", "-m", "projects: 1 file", PAGE]]
    {
        let run = s.git(args);
        assert_ne!(run.code, 0, "{args:?}: {}", run.stderr);
        assert!(run.stderr.contains(&format!("error: {PAGE}: broken link [[nope]] — no such page")), "{}", run.stderr);
        assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    }
    s.write(PAGE, &project("P", "\nmore\n"));
    s.git(&["commit", "-q", "-a", "-m", "projects: 1 file"]).ok();
}

#[test]
fn a_staged_page_that_does_not_decrypt_is_an_error_never_skipped() {
    let s = store();
    s.stage("projects/q.md", &project("Q", ""));
    let fail = s.root().join("fail-smudge");
    fs::write(&fail, "#!/bin/sh\nexit 1\n").expect("a script");
    fs::set_permissions(&fail, fs::Permissions::from_mode(0o755)).expect("its mode");
    s.git(&["config", "filter.git-crypt.smudge", &format!("{} smudge", fail.display())]).ok();
    // G3 reads it first (ST18): the gate stops at its refusal, before the content rules would read nothing.
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), ["projects/q.md: does not decrypt (tampered, or written by a locked checkout)"]);
}

#[test]
fn every_page_of_a_large_staged_tree_is_read() {
    let s = store();
    let name = |n: usize| format!("projects/c{n:03}.md");
    for n in 0..201 {
        s.write(&name(n), &project("C", ""));
    }
    s.commit_all("projects: 201 files");
    for n in 0..201 {
        s.write(&name(n), &project("C", "\nmore\n"));
    }
    let last = name(200);
    s.write(&last, &fm("C", "project", "active", &[], "mood: fine\n"));
    s.git(&["add", "projects"]).ok();
    let run = gate(&s).code(1);
    assert_eq!(
        run.errors(),
        [format!("{last}: unknown key 'mood' — declare it under [schema] extra_fields in pinax.toml, or remove it")]
    );
}

#[test]
fn another_repository_s_index_is_not_the_store_s() {
    let s = store();
    let other = s.root().join("other");
    s.git_init_at(&other);
    fs::write(other.join("a.txt"), "a\n").expect("a file");
    s.git_in(&other, &["add", "a.txt"]).ok();
    s.stage("projects/q.md", &project("Q", "\nsee [[nope]]\n"));
    let s = s
        .with_env("GIT_DIR", &other.join(".git").display().to_string())
        .with_env("GIT_INDEX_FILE", &other.join(".git/index").display().to_string());
    let run = s.pinax_in(&other, &["check", "--staged"]).code(1);
    assert_eq!(run.errors(), ["projects/q.md: broken link [[nope]] — no such page"]);
}

#[test]
fn the_store_s_hook_keeps_its_index_wherever_it_is() {
    let s = store();
    s.stage("projects/q.md", &project("Q", "\nsee [[nope]]\n"));
    let elsewhere = s.root().join("elsewhere-index");
    fs::copy(s.store().join(".git/index"), &elsewhere).expect("an index of its own");
    s.git(&["reset", "-q"]).ok();
    gate(&s).ok();
    let s = s.with_env("GIT_INDEX_FILE", &elsewhere.display().to_string());
    let run = s.pinax_in(&s.store(), &["check", "--staged"]).code(1);
    assert_eq!(run.errors(), ["projects/q.md: broken link [[nope]] — no such page"]);
}

#[test]
fn the_index_and_head_are_listed_once_a_run() {
    let s = store();
    s.stage("projects/q.md", &project("Q", ""));
    s.stage("projects/r.md", &project("R", "\nsee [[q]]\n"));
    let log = s.root().join("git.log");
    let wrapper = s.root().join("git-wrapper");
    fs::write(&wrapper, format!("#!/bin/sh\necho \"$*\" >> '{}'\nexec git \"$@\"\n", log.display()))
        .expect("a wrapper");
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).expect("its mode");
    let s = s.with_env("PINAX_GIT", &wrapper.display().to_string());
    gate(&s).ok();
    let calls = fs::read_to_string(&log).expect("git ran");
    let store = store_arg(&s);
    let listing = |verb: &str| {
        calls.lines().filter(|l| *l == format!("--literal-pathspecs --no-replace-objects -C {store} {verb}")).count()
    };
    assert_eq!(listing("ls-files -s -z"), 1, "{calls}");
    assert_eq!(listing("ls-tree -r -z HEAD"), 1, "{calls}");
}
