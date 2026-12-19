//! `pinax encrypt --deep`: the gate's deep findings over history (ST55; brain.py 3084–3106 `_deep_findings`,
//! 13249–13285 `_deep_unavailable` and `_encrypt_status`'s deep form; the cases of test_slow_crypt_gate's Deep and
//! test_slow_encryption's deep checks, renamed).
//!
//! P1's blob check over every local ref (refs/stash and refs/notes/* included), its message check over branches and
//! remote-tracking refs, then G5. One walk per ref, in git's order, leaving out what the refs before it reach, so each
//! finding names the ref it came from: `pinax-gate: <ref>: <finding>`, on stderr, exit 1. The state comes first on
//! stdout, as `--status` prints it; a clean check says so on stdout, exit 0. A locked store or a directory that is no
//! repository is a finding of its own, never a clean check. `--json` adds the findings to `--status`'s document.

use pinax_spec::{BRAIN_GITATTRIBUTES, Run, Sandbox, fm};

const CLEAN: &str = "deep: every blob is ciphertext that decrypts or a fixed file, every message is generated\n";

const LOCKED: &str = "pinax-gate: store is locked (git-crypt): the history cannot be decrypted here";

/// A store opted in to fixed-clock commits, everything committed and pushed to `origin`, a bare repository beside it.
fn pushed() -> Sandbox {
    let s = Sandbox::new();
    s.opted_in_store();
    s.bare_remote();
    s
}

fn deep(s: &Sandbox) -> Run {
    s.pinax(&["encrypt", "--deep"])
}

/// A project page with nothing to report.
fn page(title: &str) -> String {
    fm(title, "project", "active", &[], "")
}

/// The id `spec` names in the store.
fn id(s: &Sandbox, spec: &str) -> String {
    s.git(&["rev-parse", spec]).set_up().stdout.trim().to_owned()
}

/// A commit holding `files` (each a path and the bytes it holds, written as they are, past every filter) on top of
/// HEAD, with `message`, at `reference`; its id.
fn plumb(s: &Sandbox, files: &[(&str, &[u8])], message: &str, reference: &str) -> String {
    let blobs: Vec<(&str, String)> = files.iter().map(|(path, data)| (*path, s.raw_blob(data))).collect();
    let files: Vec<(&str, &str)> = blobs.iter().map(|(path, id)| (*path, id.as_str())).collect();
    s.plumb(&files, "HEAD", message, reference)
}

#[test]
fn a_clean_history_with_a_stash_passes() {
    let s = pushed();
    s.write("projects/p1.md", &page("P1"));
    s.git(&["add", "projects/p1.md"]).set_up();
    s.git(&["stash", "-q"]).set_up();
    let run = deep(&s).ok();
    assert_eq!(run.stdout, format!("state: unlocked\n{CLEAN}"));
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn each_finding_names_the_ref_it_came_from() {
    let s = pushed();
    let leak = plumb(&s, &[("projects/leak.md", b"plain\n")], "projects: 1 file", "refs/heads/leak");
    // what a textconv cache keeps: decrypted text in a notes ref
    let note = s.root().join("note");
    std::fs::write(&note, "a sentence from a page\n").expect("setting up the test: a note");
    s.git(&["notes", "--ref", "textconv/git-crypt", "add", "-F", note.to_str().expect("UTF-8"), "HEAD"]).set_up();
    plumb(&s, &[(".gitattributes", BRAIN_GITATTRIBUTES.as_bytes())], "projects: 1 file", "refs/heads/released");
    let side = plumb(&s, &[(".gitattributes", b"* -filter\n")], "projects: 1 file", "refs/heads/side");
    let run = deep(&s).code(1);
    assert_eq!(run.stdout, "state: unlocked\n", "no clean line beside findings");
    let said = run.said();
    assert_eq!(said.len(), 3, "{said:?}");
    assert_eq!(said[0], format!("pinax-gate: refs/heads/leak: {leak} projects/leak.md: not ciphertext"));
    assert_eq!(
        said[1],
        format!("pinax-gate: refs/heads/side: {side} .gitattributes: not a released form of this fixed file")
    );
    assert!(
        said[2].starts_with("pinax-gate: refs/notes/textconv/git-crypt: ") && said[2].ends_with(": not ciphertext"),
        "plaintext under refs/notes names that ref: {said:?}"
    );
}

#[test]
fn a_stash_that_holds_plaintext_is_named() {
    let s = pushed();
    let stash = plumb(&s, &[("projects/stashed.md", b"plain\n")], "WIP on main: notes", "refs/stash");
    let run = deep(&s).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: refs/stash: {stash} projects/stashed.md: not ciphertext")]);
}

#[test]
fn a_history_git_cannot_read_is_never_a_clean_check() {
    let s = pushed().with_failing_git("for-each-ref");
    let run = deep(&s).code(1);
    assert_eq!(run.stdout, "state: unlocked\n");
    assert_eq!(
        run.said(),
        ["pinax-gate: cannot list the refs: git for-each-ref: fatal: simulated for-each-ref failure"]
    );
    let s = pushed().with_failing_git("zz-unreadable");
    s.git(&["update-ref", "refs/tags/zz-unreadable", "HEAD"]).set_up();
    let run = deep(&s).code(1);
    assert_eq!(run.stdout, "state: unlocked\n");
    let said = run.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("pinax-gate: refs/tags/zz-unreadable: cannot be read: "), "{said:?}");
}

#[test]
fn a_replace_ref_hides_nothing() {
    let s = pushed();
    let leak = plumb(&s, &[("projects/leak.md", b"plain\n")], "projects: 1 file", "refs/heads/leak");
    let clean = plumb(&s, &[], "projects: 1 file", "refs/heads/clean");
    s.git(&["replace", &leak, &clean]).set_up();
    let plain = s.raw_blob(b"plain too\n");
    let cipher = id(&s, "HEAD:projects/p.md");
    plumb(&s, &[("projects/other.md", b"plain too\n")], "projects: 1 file", "refs/heads/other");
    s.git(&["replace", &plain, &cipher]).set_up();
    let run = deep(&s).code(1);
    let said = run.said();
    assert!(
        said.contains(&format!("pinax-gate: refs/heads/leak: {leak} projects/leak.md: not ciphertext").as_str()),
        "a replaced commit is read as it is: {said:?}"
    );
    assert!(
        said.iter().any(
            |l| l.starts_with("pinax-gate: refs/heads/other: ") && l.ends_with("projects/other.md: not ciphertext")
        ),
        "a replaced blob is read as it is: {said:?}"
    );
}

#[test]
fn a_commit_two_refs_reach_is_named_once_under_the_first() {
    let s = pushed();
    let leak = plumb(&s, &[("projects/leak.md", b"plain\n")], "projects: 1 file", "refs/heads/a");
    s.git(&["update-ref", "refs/heads/b", &leak]).set_up();
    s.git(&["update-ref", "refs/tags/t", &leak]).set_up();
    let run = deep(&s).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: refs/heads/a: {leak} projects/leak.md: not ciphertext")]);
}

#[test]
fn messages_are_judged_on_branches_and_remote_tracking_refs_only() {
    let s = pushed();
    let branch = plumb(&s, &[], "notes about the day", "refs/heads/notes");
    let tracking = plumb(&s, &[], "more notes", "refs/remotes/origin/notes");
    plumb(&s, &[], "a tag's notes", "refs/tags/notes");
    let run = deep(&s).code(1);
    assert_eq!(
        run.said(),
        [
            format!("pinax-gate: refs/heads/notes: {branch}: commit message is not generated"),
            format!("pinax-gate: refs/remotes/origin/notes: {tracking}: commit message is not generated"),
        ]
    );
}

#[test]
fn a_blob_a_ref_names_directly_is_never_passed_over() {
    let s = pushed();
    let blob = s.raw_blob(b"plain\n");
    s.git(&["update-ref", "refs/tags/lone", &blob]).set_up();
    let run = deep(&s).code(1);
    let said = run.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("pinax-gate: refs/tags/lone: "), "{said:?}");
    assert!(said[0].contains(&blob), "the finding names the blob: {said:?}");
}

#[test]
fn the_attribute_sources_are_judged_after_the_refs() {
    let s = pushed();
    let notes = plumb(&s, &[], "notes about the day", "refs/heads/notes");
    s.git(&["config", "attr.tree", "HEAD"]).set_up();
    let run = deep(&s).code(1);
    assert_eq!(
        run.said(),
        [
            format!("pinax-gate: refs/heads/notes: {notes}: commit message is not generated"),
            "pinax-gate: attr.tree is set (HEAD) — it makes git read attributes from another tree; unset it (git \
             config --unset attr.tree)"
                .to_owned(),
        ]
    );
}

#[test]
fn a_locked_store_is_a_finding_of_its_own_in_either_form() {
    let s = Sandbox::new();
    s.locked_store();
    let run = deep(&s).code(1);
    assert!(run.stdout.starts_with("state: locked (no key on this checkout)\n"), "{}", run.stdout);
    assert!(!run.stdout.contains("deep:"), "never a clean line: {}", run.stdout);
    assert_eq!(run.said(), [LOCKED]);
    let run = s.pinax(&["encrypt", "--deep", "--json"]).code(1);
    let doc = run.json();
    assert_eq!(doc["state"], "locked");
    assert_eq!(doc["findings"], serde_json::json!([LOCKED]));
}

#[test]
fn a_directory_that_is_no_repository_has_no_history_to_check() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("setting up the test: a directory");
    let run = deep(&s).code(1);
    assert_eq!(run.stdout, "state: off (not a git repository)\n");
    let why = format!("pinax-gate: {} is not a git repository: there is no history to check", s.store().display());
    assert_eq!(run.said(), [why.as_str()]);
    let doc = s.pinax(&["encrypt", "--deep", "--json"]).code(1).json();
    assert_eq!(doc["findings"], serde_json::json!([why]));
}

#[test]
fn the_json_holds_the_state_and_every_finding() {
    let s = pushed();
    let doc = s.pinax(&["encrypt", "--deep", "--json"]).ok().json();
    assert_eq!((doc["state"].as_str(), &doc["findings"]), (Some("unlocked"), &serde_json::json!([])));
    assert_eq!(doc["hooks"], true);
    let notes = plumb(&s, &[], "notes about the day", "refs/heads/notes");
    let run = s.pinax(&["encrypt", "--deep", "--json"]).code(1);
    assert_eq!(run.said(), Vec::<&str>::new(), "the findings are in the document, not on stderr");
    assert_eq!(
        run.json()["findings"],
        serde_json::json!([format!("pinax-gate: refs/heads/notes: {notes}: commit message is not generated")])
    );
}

#[test]
fn deep_is_a_mode_of_its_own() {
    let s = Sandbox::new();
    s.crypt_store();
    for other in ["--status", "--unlock", "--lock", "--verify-key", "--repoint"] {
        s.pinax(&["encrypt", "--deep", other]).code(2);
    }
    let run = s.pinax(&["encrypt", "--deep", "--key-file", "k"]).code(1);
    assert_eq!(run.said(), ["pinax: --key-file goes with --unlock"]);
}
