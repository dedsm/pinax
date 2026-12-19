//! The encryption gate (ST18; brain.py 2725–2950: `_gate_encryption`, `_fixed_problems`, `_attribute_sources`,
//! `_decrypt_problems`, `_staged_marker_errors`, `_worktree_marker_errors`, `_check_commit_msg`; the cases of
//! test_slow_crypt_gate's Bypasses, FailsClosed (G7) and NoVerify, test_fast_encryption's FixedFiles and Constants
//! (G6), and test_fast_gate's whole-page markers, renamed).
//!
//! Under `--staged`, after G1 and the fixed clock: G2 (every staged file but `.gitattributes`, `.gitignore` and
//! `.git-crypt/` is a regular file holding ciphertext), G3 (each encrypted entry the commit changes decrypts, to
//! something that is neither ciphertext nor empty), G4 (the fixed files hold the bytes Pinax writes today, and
//! `.git-crypt/` only git-crypt's attributes and OpenPGP key files) and G5 (no attribute source but the root
//! `.gitattributes` and git-crypt's), all on the raw bytes the index holds, every finding reported; when any fails the
//! gate stops there, before the content rules would read ciphertext. Then, after the pages, G7: no line the commit adds
//! to a markdown file starts a conflict marker. A plain `check` of the whole store reports every marker in a page, and,
//! in an unlocked store, G5. `check --commit-msg F` is G6 alone, in every state: the message is a generated one.

use std::fs;
use std::os::unix::fs::symlink;

use pinax_spec::{BRAIN_GITATTRIBUTES, CRYPT_HEADER, GITCRYPT_ATTRIBUTES, GITIGNORE, Run, Sandbox, fm};

/// A conflict git leaves in a file.
const MARKERS: &str = "<<<<<<< ours\nmine\n=======\ntheirs\n>>>>>>> theirs\n";

/// G2's reason for a file staged in plaintext.
const PLAINTEXT: &str = "staged in plaintext — every file but .gitattributes, .gitignore and .git-crypt/ is encrypted";

/// G2's reason for a link or a submodule.
const NOT_REGULAR: &str = "not a regular file (symlinks and submodules are not stored)";

/// G4's reason.
const FIXED: &str = "must equal the bytes pinax writes — run `pinax sync`";

/// G6's refusal.
const G6: &str = "error: commit messages are generated: run `pinax commit` without -m; the narrative goes in --log";

/// A key file's path as git-crypt writes it.
const KEY: &str = ".git-crypt/keys/default/0/0123456789abcdef0123456789abcdef01234567.gpg";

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
fn page(title: &str, body: &str) -> String {
    format!("{}{body}", fm(title, "project", "active", &[], ""))
}

/// The bytes of `a` followed by those of `b`.
fn joined(a: &[u8], b: &[u8]) -> Vec<u8> {
    [a, b].concat()
}

// ------------------------------------------------------------------ G2, G3 and G5 under --staged

#[test]
fn every_bypass_is_refused_with_its_message_and_the_gate_stops_there() {
    let s = store();
    // G2: a filter overridden at add, a blob written past the filters, a link, a submodule
    s.write("projects/p1.md", &page("P1", ""));
    s.add_past_the_filter(&["projects/p1.md"]);
    s.stage_raw("projects/p2.md", b"plain\n", "100644");
    symlink("../PERSONAL.md", s.store().join("projects/link.md")).expect("a link");
    s.git(&["add", "projects/link.md"]).ok();
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    s.git(&["update-index", "--add", "--cacheinfo", &format!("160000,{head},vendor")]).ok();
    // G2 and G5: a nested .gitattributes and info/attributes switch the filter off
    s.write("raw/.gitattributes", "* !filter !diff\n");
    s.write("raw/2026-12-09-a.md", "doc\n");
    s.git(&["add", "raw/2026-12-09-a.md"]).ok();
    s.write(".git/info/attributes", "resources/** !filter !diff\n");
    s.write("resources/2026-12-09-b.md", "doc\n");
    s.git(&["add", "resources/2026-12-09-b.md"]).ok();
    // G3: what an edit in a locked checkout stages, a working file encrypted twice, an empty file, an empty .gitkeep
    s.stage_raw("PERSONAL.md", &joined(&s.blob("HEAD:PERSONAL.md"), b"appended\n"), "100644");
    s.write_bytes("projects/p.md", &s.blob("HEAD:projects/p.md"));
    s.git(&["add", "projects/p.md"]).ok();
    s.write("projects/empty.md", "");
    s.write("projects/.gitkeep", "");
    s.git(&["add", "projects/empty.md", "projects/.gitkeep"]).ok();
    // G5: one in the index, a case variant in the working tree, attr.tree, GIT_ATTR_SOURCE
    s.stage_raw("areas/.gitattributes", b"# nothing\n", "100644");
    s.write("sub/.GitAttributes", "* !filter\n");
    let tree = s.git(&["rev-parse", "HEAD^{tree}"]).ok().stdout.trim().to_owned();
    s.git(&["config", "attr.tree", &tree]).ok();
    let index = fs::read(s.store().join(".git/index")).expect("the index");
    let s = s.with_env("GIT_ATTR_SOURCE", "HEAD");
    let run = gate(&s).code(1);
    let info = s.store().join(".git/info/attributes");
    let attribute = |path: &str, place: &str| {
        format!(
            "error: {path}: an attribute file besides the root .gitattributes (in the {place}) — it can switch \
             encryption off; remove it"
        )
    };
    let want = [
        format!("error: areas/.gitattributes: {PLAINTEXT}"),
        format!("error: projects/link.md: {NOT_REGULAR}"),
        format!("error: projects/p1.md: {PLAINTEXT}"),
        format!("error: projects/p2.md: {PLAINTEXT}"),
        format!("error: raw/2026-12-09-a.md: {PLAINTEXT}"),
        format!("error: resources/2026-12-09-b.md: {PLAINTEXT}"),
        format!("error: vendor: {NOT_REGULAR}"),
        "error: PERSONAL.md: does not decrypt (tampered, or written by a locked checkout)".to_owned(),
        "error: projects/.gitkeep: empty — an encrypted empty file looks changed to git forever (and breaks `git \
         merge`): give it a line (`pinax normalize` fills an empty `.gitkeep`)"
            .to_owned(),
        "error: projects/empty.md: empty — an encrypted empty file looks changed to git forever (and breaks `git \
         merge`): give it a line (`pinax normalize` fills an empty `.gitkeep`)"
            .to_owned(),
        "error: projects/p.md: encrypted twice — run `pinax encrypt --unlock`, then add it again".to_owned(),
        attribute("areas/.gitattributes", "index"),
        attribute("raw/.gitattributes", "working tree"),
        attribute("sub/.GitAttributes", "working tree"),
        format!(
            "error: {}: info/attributes holds an attribute line — it can switch encryption off; empty it (comments \
             only)",
            info.display()
        ),
        format!(
            "error: attr.tree is set ({tree}) — it makes git read attributes from another tree; unset it (git config \
             --unset attr.tree)"
        ),
        "error: GIT_ATTR_SOURCE is set — it makes git read attributes from another tree; unset it".to_owned(),
        "pinax check: 17 error(s)".to_owned(),
    ];
    assert_eq!(run.said(), want);
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout.trim(), head, "the refusal committed nothing");
    assert_eq!(fs::read(s.store().join(".git/index")).expect("the index"), index, "nor touched the index");
}

#[test]
fn what_the_gate_lets_through() {
    // Comments in info/attributes, a core.attributesFile (the root .gitattributes outranks it: the blob is still
    // ciphertext), and a binary capture whose textconv diff shows a marker (G7 reads markdown alone).
    let s = store();
    s.write(".git/info/attributes", "# comments only\n\n");
    let attrs = s.root().join("attrs");
    fs::write(&attrs, "* !filter !diff\n").expect("an attributes file");
    s.git(&["config", "core.attributesFile", &attrs.display().to_string()]).ok();
    s.write("raw/2026-12-09-a.md", "doc\n");
    s.write_bytes("raw/2026-12-09-scan.bin", b"\x00\x01scan\xff\n<<<<<<< x\n");
    s.git(&["add", "raw/2026-12-09-a.md", "raw/2026-12-09-scan.bin"]).ok();
    assert!(s.blob(":raw/2026-12-09-a.md").starts_with(CRYPT_HEADER), "core.attributesFile switched nothing off");
    let run = gate(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn a_plaintext_file_committed_past_the_hooks_blocks_the_next_commit() {
    let s = store();
    s.write("projects/leak.md", &page("Leak", ""));
    s.add_past_the_filter(&["projects/leak.md"]);
    s.commit_past_hooks("projects: 1 file");
    s.stage("projects/q.md", &page("Q", ""));
    let run = gate(&s).code(1);
    assert_eq!(run.said(), [format!("error: projects/leak.md: {PLAINTEXT}").as_str(), "pinax check: 1 error(s)"]);
}

#[test]
fn a_read_the_encryption_rules_need_that_fails_is_an_error_never_a_pass() {
    let s = store();
    s.stage("projects/q.md", &page("Q", ""));
    for (word, want) in [
        ("ls-files", "simulated ls-files failure"),
        ("--batch", "simulated --batch failure"),
        ("attr.tree", "cannot tell whether attr.tree is set: "),
        ("--filters", "projects/q.md: does not decrypt (tampered, or written by a locked checkout)"),
    ] {
        let git = s.failing_git(word);
        let run = s.pinax_with_env(&["check", "--staged"], "PINAX_GIT", &git.display().to_string()).code(1);
        assert!(run.errors().iter().any(|e| e.contains(want)), "{word}: {:?}", run.said());
    }
}

// ------------------------------------------------------------------ G4

/// A case of G4: why, the change staged, the errors the gate gives.
type Case<'a> = (&'a str, &'a dyn Fn(), Vec<String>);

#[test]
fn the_fixed_files_hold_today_s_bytes_and_git_crypt_s_directory_its_own() {
    let s = store();
    s.stage_raw(".git-crypt/.gitattributes", GITCRYPT_ATTRIBUTES.as_bytes(), "100644");
    s.stage_raw(KEY, b"\x85\x01\x0copenpgp", "100644");
    let run = gate(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "the fixed files and a real key file pass");
    s.commit_past_hooks("store: 2 files");
    let holds_only = "holds only git-crypt's .gitattributes and keys/default/0/<fingerprint>.gpg — remove it (git rm \
                      --cached)";
    let cases: [Case<'_>; 8] = [
        (
            "a changed line in .gitattributes",
            &|| {
                s.stage_raw(".gitattributes", format!("{}*.md -diff\n", pinax_spec::GITATTRIBUTES).as_bytes(), "100644")
            },
            vec![format!(".gitattributes: {FIXED}")],
        ),
        (
            "an extra line in .gitignore",
            &|| s.stage_raw(".gitignore", format!("{GITIGNORE}notes/\n").as_bytes(), "100644"),
            vec![format!(".gitignore: {FIXED}")],
        ),
        (
            "a missing fixed file",
            &|| {
                s.git(&["rm", "-q", "--cached", ".gitignore"]).ok();
            },
            vec![format!(".gitignore: {FIXED}")],
        ),
        (
            "a stray file under .git-crypt",
            &|| s.stage_raw(".git-crypt/notes.txt", b"\x85hello", "100644"),
            vec![format!(".git-crypt/notes.txt: .git-crypt/ {holds_only}")],
        ),
        (
            "a key file that is not OpenPGP",
            &|| s.stage_raw(KEY, b"plaintext key", "100644"),
            vec![format!(
                "{KEY}: not an OpenPGP message (a key file git-crypt writes starts with an OpenPGP packet) — remove \
                 it (git rm --cached)"
            )],
        ),
        (
            "a key file that is a link",
            &|| s.stage_raw(KEY, b"elsewhere", "120000"),
            vec![format!("{KEY}: {NOT_REGULAR}"), format!("{KEY}: .git-crypt/ {holds_only}")],
        ),
        (
            "git-crypt's attributes changed",
            &|| s.stage_raw(".git-crypt/.gitattributes", b"* !filter\n", "100644"),
            vec![format!(".git-crypt/.gitattributes: {FIXED}")],
        ),
        (
            "brain's released .gitattributes is history's, never a commit's",
            &|| s.stage_raw(".gitattributes", BRAIN_GITATTRIBUTES.as_bytes(), "100644"),
            vec![format!(".gitattributes: {FIXED}")],
        ),
    ];
    for (why, change, want) in cases {
        change();
        let run = gate(&s).code(1);
        assert_eq!(run.errors(), want, "{why}");
        assert_eq!(run.said().last().copied(), Some(format!("pinax check: {} error(s)", want.len()).as_str()), "{why}");
        s.git(&["reset", "-q"]).ok();
    }
}

// ------------------------------------------------------------------ G7

#[test]
fn a_conflict_marker_the_commit_adds_is_refused_in_the_staged_blob() {
    let s = store();
    let quoted = "projects/\u{e9}t\u{e9}.md";
    s.stage(quoted, &page("Summer", ""));
    s.commit_past_hooks("projects: 1 file");
    s.stage(quoted, &page("Summer", MARKERS));
    s.write(quoted, &page("Summer", "resolved\n"));
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), [format!("{quoted}: unresolved conflict markers")]);
    s.stage(quoted, &page("Summer", "resolved\n"));
    gate(&s).ok();
}

#[test]
fn a_marker_outside_the_buckets_is_refused_and_one_already_committed_is_not() {
    let s = store();
    s.stage("projects/m.md", &page("M", "text\n>>>>>>> theirs\n"));
    s.commit_past_hooks("projects: 1 file");
    s.stage("projects/m.md", &page("M", "text\n>>>>>>> theirs\nmore\n"));
    gate(&s).ok();
    s.stage("README.md", &format!("# Notes\n{MARKERS}"));
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), ["README.md: unresolved conflict markers"]);
}

#[test]
fn a_plain_check_of_the_store_reports_a_marker_anywhere_in_a_page_and_another_attribute_file() {
    let s = store();
    s.write("projects/m.md", &page("M", "text\n>>>>>>> theirs\n"));
    s.write("tmp/lab/log.md", MARKERS);
    s.write("sub/.gitattributes", "* !filter\n");
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(
        run.errors(),
        [
            "projects/m.md: unresolved conflict markers",
            "sub/.gitattributes: an attribute file besides the root .gitattributes (in the working tree) — it can \
             switch encryption off; remove it",
        ]
    );
    let run = s.pinax(&["check", "projects/m.md"]).ok();
    assert_eq!(run.errors(), Vec::<&str>::new(), "a check of the pages named reads neither");
}

#[test]
fn a_store_that_is_no_repository_has_its_markers_reported_and_no_attribute_sources() {
    let s = Sandbox::new();
    s.clean_store();
    s.write("projects/m.md", &page("M", MARKERS));
    s.write("sub/.gitattributes", "* !filter\n");
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(run.errors(), ["projects/m.md: unresolved conflict markers"]);
}

// ------------------------------------------------------------------ G6

/// `pinax check --commit-msg <file>` on a message file holding `text`.
fn commit_msg(s: &Sandbox, text: &str) -> Run {
    let file = s.root().join("msg");
    fs::write(&file, text).expect("a message file");
    s.pinax(&["check", "--commit-msg", &file.display().to_string()])
}

#[test]
fn the_message_is_judged_as_git_stores_it() {
    let s = store();
    for text in ["store: 3 files\n\n", "projects: 1 file", "projects: 1 file\n \n\t\n"] {
        let run = commit_msg(&s, text).ok();
        assert_eq!(run.said(), Vec::<&str>::new(), "{text:?}");
    }
    for text in ["notes about the day\n", "projects: 1 file\n\n# Conflicts:\n#\tlog.md", "Merge branch 'side'\n"] {
        let run = commit_msg(&s, text).code(1);
        assert_eq!(run.said(), [G6], "{text:?}");
    }
}

#[test]
fn a_message_file_is_read_from_the_working_directory_and_one_missing_is_an_error() {
    let s = store();
    let elsewhere = s.root().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a directory");
    fs::write(elsewhere.join("msg"), "notes\n").expect("a message file");
    s.write("msg", "projects: 1 file\n");
    let run = s.pinax_in(&elsewhere, &["check", "--commit-msg", "msg"]).code(1);
    assert_eq!(run.said(), [G6], "the file is the working directory's, not the store's");
    let run = s.pinax(&["check", "--commit-msg", "nowhere"]).code(1);
    let said = run.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("error: cannot read the commit message ("), "{said:?}");
}

#[test]
fn the_message_is_judged_in_every_state_and_under_the_fixed_clock() {
    let s = Sandbox::new();
    s.locked_store();
    commit_msg(&s, "projects: 1 file\n").ok();
    assert_eq!(commit_msg(&s, "notes\n").code(1).said(), [G6]);
    let s = Sandbox::new();
    s.crypt_store();
    commit_msg(&s, "projects: 1 file\n").ok();
}
