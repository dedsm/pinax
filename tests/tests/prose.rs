//! `scripts/check.d/prose`: the prose rule (AGENTS.md rule 11) on planted trees and on the checkout.

use std::path::PathBuf;

use pinax_spec::{Run, Sandbox, checkout};

/// The check run on the fixture tree `name`, planted in a sandbox, tracked by git when `track`.
fn check_tree(name: &str, track: bool) -> Run {
    let s = Sandbox::new();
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
fn a_tree_whose_comments_and_documents_hold_none_of_it_passes() {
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

#[test]
fn a_file_not_yet_tracked_is_read() {
    let run = check_tree("story-id-in-a-comment", false);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
}

#[test]
fn the_checkout_passes() {
    let s = Sandbox::new();
    let root: PathBuf = checkout();
    s.tool_in(&root.join("scripts/check.d/prose"), &root, &[]).ok();
}
