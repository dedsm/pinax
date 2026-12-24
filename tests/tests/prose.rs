use std::path::PathBuf;

use pinax_spec::{Run, Sandbox, archcheck, checkout};

fn with_archcheck(s: Sandbox) -> Sandbox {
    s.with_env("PINAX_ARCHCHECK", archcheck().to_str().expect("a UTF-8 path"))
}

fn check_tree(name: &str, track: bool) -> Run {
    let s = with_archcheck(Sandbox::new());
    s.plant(&format!("prose/{name}"));
    s.git(&["init", "-q"]).ok();
    if track {
        s.git(&["add", "-A"]).ok();
    }
    let script = checkout().join("scripts/check.d/prose");
    let root = s.store();
    s.tool_in(&script, &root, &[root.to_str().expect("a UTF-8 path")])
}

fn check(name: &str) -> Run {
    check_tree(name, true)
}

#[track_caller]
fn refuses(name: &str, said: &[&str]) {
    let run = check(name);
    assert_eq!(run.code, 1, "{name}: {}{}", run.stdout, run.stderr);
    let text = format!("{}{}", run.stdout, run.stderr);
    for want in said {
        assert!(text.contains(want), "{name} says {want:?}:\n{text}");
    }
    assert!(text.contains("AGENTS.md rule 11"), "{name} names the rule:\n{text}");
}

#[test]
fn ac119i_a_tree_of_strings_printed_docs_and_bare_citations_passes() {
    check("passing").ok();
}

#[test]
fn a_story_id_in_a_comment_fails() {
    refuses("story-id-in-a-comment", &["a story id in a comment: crates/demo/src/lib.rs:1:"]);
}

#[test]
fn a_proposal_id_in_a_trailing_comment_fails() {
    refuses("proposal-id-in-a-comment", &["a proposal id in a comment: crates/demo/src/lib.rs:1:"]);
}

#[test]
fn a_criterion_id_in_a_living_document_fails() {
    refuses("criterion-id-in-a-document", &["a criterion id in a living document: AGENTS.md:3:"]);
}

#[test]
fn a_person_s_name_in_a_living_document_fails() {
    refuses("name-in-a-document", &["a person's name in a living document: docs/design/architecture/glossary.md:3:"]);
}

#[test]
fn a_block_comment_in_a_test_fails() {
    refuses("block-comment-in-a-test", &["a story id in a comment: tests/tests/demo.rs:1:"]);
}

#[test]
fn an_id_in_lower_case_in_an_agent_file_fails() {
    refuses("lowercase-id-in-an-agent-file", &["a proposal id in a living document: .claude/agents/reader.md:3:"]);
}

#[track_caller]
fn refuses_the_comment(name: &str, at: &str) {
    let run = check(name);
    let text = format!("{}{}", run.stdout, run.stderr);
    assert_eq!(run.code, 1, "{name}: {text}");
    let said: Vec<&str> = text.lines().filter(|l| l.starts_with("prose: a comment in Rust code: ")).collect();
    assert!(said.iter().any(|l| l.contains(&format!(": {at}: "))), "{name} names {at}:\n{text}");
    assert_eq!(said.len(), 1, "{name}:\n{text}");
    assert!(text.contains("AGENTS.md rule 11"), "{name} names the rule:\n{text}");
}

#[test]
fn ac119i_a_comment_of_each_kind_is_refused_by_its_file_and_line() {
    for (name, at) in [
        ("line-comment", "crates/demo/src/lib.rs:1"),
        ("trailing-comment", "xtask/src/main.rs:1"),
        ("block-comment", "tools/demo/src/main.rs:2"),
        ("module-doc", "tests/src/lib.rs:1"),
        ("item-doc", "crates/demo/src/lib.rs:1"),
        ("comment-in-a-macro", "crates/demo/src/lib.rs:3"),
        ("block-item-doc", "crates/demo/src/lib.rs:1"),
        ("block-module-doc", "crates/demo/src/lib.rs:1"),
    ] {
        refuses_the_comment(name, at);
    }
}

#[test]
fn ac119i_what_no_program_prints_is_refused_beside_the_help_and_the_schemas_that_are() {
    for (name, line) in [
        ("unread-doc", 1),
        ("comment-among-flags", 4),
        ("doc-of-a-skipped-flag", 6),
        ("block-doc-of-a-flag", 3),
        ("comment-among-fields", 4),
        ("doc-of-a-skipped-field", 6),
    ] {
        refuses_the_comment(name, &format!("crates/demo/src/args.rs:{line}"));
    }
}

#[test]
fn ac119i_a_citation_is_its_number_alone_on_a_line_of_its_own() {
    refuses_the_comment("citation-with-words", "crates/demo/src/lib.rs:1");
    refuses_the_comment("trailing-citation", "crates/demo/src/lib.rs:1");
}

#[test]
fn ac119i_the_planted_failures_of_the_fixtures_are_skipped() {
    let s = with_archcheck(Sandbox::new());
    s.write("tests/fixtures/prose/planted/src/lib.rs", "// Adds one to the count.\npub fn demo() {}\n");
    s.write("AGENTS.md", "# Rules\n");
    s.git(&["init", "-q"]).ok();
    let root = s.store();
    s.tool_in(&checkout().join("scripts/check.d/prose"), &root, &[root.to_str().expect("a UTF-8 path")]).ok();
}

#[test]
fn ac119i_a_file_whose_comments_cannot_be_told_never_passes() {
    let s = with_archcheck(Sandbox::new());
    s.write("crates/demo/src/lib.rs", "pub fn demo( { // half a function\n");
    s.git(&["init", "-q"]).ok();
    let root = s.store();
    let run = s.tool_in(&checkout().join("scripts/check.d/prose"), &root, &[root.to_str().expect("a UTF-8 path")]);
    let text = format!("{}{}", run.stdout, run.stderr);
    assert_ne!(run.code, 0, "{text}");
    assert!(text.contains("crates/demo/src/lib.rs"), "{text}");
}

fn without_archcheck(args: &[&str], agents: &str) -> Run {
    let s = Sandbox::new();
    let missing = s.root().join("no-archcheck");
    let s = s.with_env("PINAX_ARCHCHECK", missing.to_str().expect("a UTF-8 path"));
    s.write("crates/demo/src/lib.rs", "// Adds one to the count.\npub fn demo() {}\n");
    s.write("AGENTS.md", agents);
    s.git(&["init", "-q"]).ok();
    let root = s.store();
    let args: Vec<&str> = args.iter().copied().chain([root.to_str().expect("a UTF-8 path")]).collect();
    s.tool_in(&checkout().join("scripts/check.d/prose"), &root, &args)
}

#[test]
fn ac119i_the_documents_alone_are_read_with_nothing_built() {
    without_archcheck(&["--documents"], "# Rules\n").ok();
    let run = without_archcheck(&["--documents"], "# Rules\n\nAs ST12 asked.\n");
    let text = format!("{}{}", run.stdout, run.stderr);
    assert_eq!(run.code, 1, "{text}");
    assert!(text.contains("a story id in a living document: AGENTS.md:3:"), "{text}");
    assert!(!text.contains("a comment in Rust code"), "{text}");
}

#[test]
fn ac119i_code_is_never_passed_when_archcheck_is_not_built() {
    let run = without_archcheck(&[], "# Rules\n");
    assert_eq!(run.code, 2, "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains("prose: archcheck could not read the Rust code's comments"), "{}", run.stderr);
}

#[test]
fn a_file_not_yet_tracked_is_read() {
    let run = check_tree("story-id-in-a-comment", false);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
}

#[test]
fn ac119i_the_checkout_passes() {
    let s = with_archcheck(Sandbox::new());
    let root: PathBuf = checkout();
    s.tool_in(&root.join("scripts/check.d/prose"), &root, &[]).ok();
}
