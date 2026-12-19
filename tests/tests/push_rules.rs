//! P1, the pre-push check (ST18; brain.py 2953–3081: `_pre_push`, `_blob_findings`, `_message_findings`,
//! `_introducing_commits`; the cases of test_slow_crypt_gate's PrePush and test_fast_encryption's BlobFindings and
//! PrePushLines, renamed).
//!
//! `pinax check --pre-push REMOTE URL` reads git's pre-push lines on stdin (`<local ref> <local id> <remote ref>
//! <remote id>`) and judges what each would send: the commits the remote lacks (not the remote's own id when it is
//! here, nor what any of REMOTE's remote-tracking branches holds). Every blob among them is ciphertext that decrypts
//! (to something neither ciphertext nor empty), a released form of a fixed file (brain's included), or an OpenPGP key
//! file under `.git-crypt/keys/default/0/`; every commit's message is a generated one. A deletion sends nothing; only
//! branches are pushed; a locked or plain checkout pushes nothing. Each refusal is a line on stderr starting
//! `pinax-gate:`, naming the commit that brought the blob; any refusal fails the push (exit 1).

use pinax_spec::{BRAIN_GITATTRIBUTES, GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, Run, Sandbox, fm};

/// The id git gives no object: a branch's id on the side that has none.
const ZERO: &str = "0000000000000000000000000000000000000000";

/// A key file's path as git-crypt writes it.
const KEY: &str = ".git-crypt/keys/default/0/0123456789abcdef0123456789abcdef01234567.gpg";

/// A store opted in to fixed-clock commits, everything committed and pushed to `origin`, a bare repository beside it.
fn pushed() -> Sandbox {
    let s = Sandbox::new();
    s.opted_in_store();
    s.bare_remote();
    s
}

/// The remote's path.
fn remote(s: &Sandbox) -> String {
    s.root().join("remote.git").display().to_string()
}

/// `pinax check --pre-push origin <url>` with `lines` on stdin.
fn pre_push(s: &Sandbox, lines: &str) -> Run {
    s.pinax_with_input(&["check", "--pre-push", "origin", &remote(s)], lines)
}

/// The id `spec` names in the store.
fn id(s: &Sandbox, spec: &str) -> String {
    s.git(&["rev-parse", spec]).ok().stdout.trim().to_owned()
}

/// The pre-push line of a push of `local` to the remote's main, which has `remote`.
fn main_line(local: &str, remote: &str) -> String {
    format!("refs/heads/main {local} refs/heads/main {remote}\n")
}

/// The pre-push line of a push of HEAD to the remote's main, as it stands.
fn head_line(s: &Sandbox) -> String {
    main_line(&id(s, "HEAD"), &id(s, "origin/main"))
}

/// A project page with nothing to report.
fn page(title: &str) -> String {
    fm(title, "project", "active", &[], "")
}

/// A commit of `rel` holding `text`, encrypted, with a generated message, past every hook; its id.
fn commit_page(s: &Sandbox, rel: &str, text: &str) -> String {
    s.stage(rel, text);
    s.commit_past_hooks("projects: 1 file");
    id(s, "HEAD")
}

#[test]
fn ciphertext_with_generated_messages_leaves_in_silence() {
    let s = pushed();
    commit_page(&s, "projects/q.md", &page("Q"));
    commit_page(&s, "projects/r.md", &page("R"));
    let run = pre_push(&s, &head_line(&s)).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![]));
}

#[test]
fn a_plaintext_blob_is_refused_naming_the_commit_that_brought_it() {
    let s = pushed();
    s.write("projects/leak.md", &page("Leak"));
    s.add_past_the_filter(&["projects/leak.md"]);
    s.commit_past_hooks("projects: 1 file");
    let leak = id(&s, "HEAD");
    commit_page(&s, "projects/q.md", &page("Q"));
    let run = pre_push(&s, &head_line(&s)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {leak} projects/leak.md: not ciphertext")]);
    assert_eq!(run.stdout, "");
}

#[test]
fn a_replace_ref_hides_nothing_a_push_sends() {
    let s = pushed();
    s.write("projects/leak.md", &page("Leak"));
    s.add_past_the_filter(&["projects/leak.md"]);
    s.commit_past_hooks("projects: 1 file");
    let leak = id(&s, "HEAD");
    let clean = s.plumb(&[], "HEAD~1", "projects: 1 file", "refs/heads/clean");
    s.git(&["replace", &leak, &clean]).set_up();
    let run = pre_push(&s, &head_line(&s)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {leak} projects/leak.md: not ciphertext")]);
}

#[test]
fn a_message_that_is_not_generated_is_refused() {
    let s = pushed();
    s.commit_past_hooks("notes about the day");
    let notes = id(&s, "HEAD");
    let run = pre_push(&s, &head_line(&s)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {notes}: commit message is not generated")]);
}

#[test]
fn only_what_the_remote_lacks_is_judged() {
    let s = pushed();
    s.commit_past_hooks("notes about the day");
    s.git(&["push", "-q", "--no-verify", "origin", "main"]).ok();
    commit_page(&s, "projects/q.md", &page("Q"));
    pre_push(&s, &head_line(&s)).ok();
    let side = s.plumb(&[], "HEAD", "projects: 1 file", "refs/heads/side");
    pre_push(&s, &format!("refs/heads/side {side} refs/heads/side {ZERO}\n")).ok();
}

#[test]
fn the_remote_s_own_id_is_left_out_and_one_not_here_is_no_failure() {
    let s = pushed();
    s.commit_past_hooks("notes about the day");
    let notes = id(&s, "HEAD");
    s.git(&["push", "-q", "--no-verify", "origin", "main"]).ok();
    s.git(&["update-ref", "-d", "refs/remotes/origin/main"]).ok();
    commit_page(&s, "projects/q.md", &page("Q"));
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), &notes)).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "the remote's id is here, though no remote-tracking branch holds it");
    let s = pushed();
    commit_page(&s, "projects/q.md", &page("Q"));
    let elsewhere = "2222222222222222222222222222222222222222";
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), elsewhere)).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "another machine pushed what is not here");
}

#[test]
fn a_first_push_of_a_store_pinax_wrote_leaves() {
    let s = Sandbox::new();
    s.opted_in_store();
    let remote = remote(&s);
    s.git_in(s.root(), &["init", "-q", "--bare", &remote]).ok();
    s.git(&["remote", "add", "origin", &remote]).ok();
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), ZERO)).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn each_fixed_file_leaves_in_today_s_form_and_no_other_unreleased_one() {
    let s = pushed();
    let today = [
        (".gitattributes", s.raw_blob(GITATTRIBUTES.as_bytes())),
        (".gitignore", s.raw_blob(GITIGNORE.as_bytes())),
        (".git-crypt/.gitattributes", s.raw_blob(GITCRYPT_ATTRIBUTES.as_bytes())),
    ];
    let mut base = s.plumb(&[(".gitattributes", &s.raw_blob(b"# x\n"))], "HEAD", "projects: 1 file", "refs/heads/base");
    s.git(&["push", "-q", "--no-verify", "origin", "base"]).ok();
    for (path, blob) in &today {
        let side = s.plumb(&[(path, blob)], &base, "projects: 1 file", "refs/heads/side");
        let run = pre_push(&s, &format!("refs/heads/side {side} refs/heads/side {ZERO}\n")).ok();
        assert_eq!(run.said(), Vec::<&str>::new(), "today's {path}");
        base = side;
    }
    for path in [".gitignore", ".git-crypt/.gitattributes"] {
        let plain = s.raw_blob(b"plain\n");
        let bad = s.plumb(&[(path, &plain)], &base, "projects: 1 file", "refs/heads/other");
        let run = pre_push(&s, &format!("refs/heads/other {bad} refs/heads/other {ZERO}\n")).code(1);
        assert_eq!(run.said(), [format!("pinax-gate: {bad} {path}: not a released form of this fixed file")]);
    }
}

#[test]
fn each_line_is_decided_before_the_history_is_read() {
    let s = pushed();
    let head = id(&s, "HEAD");
    let deletion = format!("(delete) {ZERO} refs/heads/side {head}\n");
    pre_push(&s, &deletion).ok();
    let tag = format!("refs/tags/t1 {head} refs/tags/t1 {ZERO}\n");
    let run = pre_push(&s, &format!("{deletion}refs/heads/main\n{tag}")).code(1);
    assert_eq!(run.said(), ["pinax-gate: refs/tags/t1: only branches are pushed"]);
    pre_push(&s, "").ok();
}

#[test]
fn a_locked_or_plain_checkout_pushes_nothing() {
    let s = Sandbox::new();
    s.locked_store();
    let head = id(&s, "HEAD");
    let run = s.pinax_with_input(&["check", "--pre-push", "origin", "x"], &main_line(&head, ZERO)).code(1);
    assert_eq!(run.said(), ["pinax-gate: store is locked (git-crypt): nothing is pushed from a locked checkout"]);
    let s = Sandbox::new();
    s.git_init();
    s.clean_store();
    s.commit_all("store: 2 files");
    let run = s.pinax_with_input(&["check", "--pre-push", "origin", "x"], "").code(1);
    assert_eq!(run.said(), ["pinax-gate: this store is not encrypted: nothing is pushed from it"]);
}

#[test]
fn a_fixed_file_leaves_only_in_a_released_form() {
    let s = pushed();
    let brain = s.raw_blob(BRAIN_GITATTRIBUTES.as_bytes());
    let side = s.plumb(&[(".gitattributes", &brain)], "HEAD", "projects: 1 file", "refs/heads/side");
    let line = |sha: &str| format!("refs/heads/side {sha} refs/heads/side {ZERO}\n");
    let run = pre_push(&s, &line(&side)).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "brain's released .gitattributes passes");
    let other = s.raw_blob(b"* -filter\n");
    let bad = s.plumb(&[(".gitattributes", &other)], "HEAD", "projects: 1 file", "refs/heads/other");
    let run = pre_push(&s, &line(&bad)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {bad} .gitattributes: not a released form of this fixed file")]);
}

#[test]
fn a_key_file_leaves_only_as_an_openpgp_message() {
    let s = pushed();
    let good = s.raw_blob(b"\x85\x01key");
    let side = s.plumb(&[(KEY, &good)], "HEAD", "projects: 1 file", "refs/heads/side");
    pre_push(&s, &format!("refs/heads/side {side} refs/heads/side {ZERO}\n")).ok();
    let plain = s.raw_blob(b"plain key");
    let bad = s.plumb(&[(KEY, &plain)], "HEAD", "projects: 1 file", "refs/heads/other");
    let run = pre_push(&s, &format!("refs/heads/other {bad} refs/heads/other {ZERO}\n")).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {bad} {KEY}: not ciphertext")]);
}

#[test]
fn each_blob_that_does_not_decrypt_keeps_its_reason() {
    let s = pushed();
    let page_blob = s.blob("HEAD:projects/p.md");
    let tampered = s.raw_blob(&[page_blob.as_slice(), b"appended\n"].concat());
    let twice = s.filtered_blob("projects/twice.md", &page_blob);
    let empty = s.filtered_blob("resources/empty.md", b"");
    let files = [("projects/bad.md", tampered.as_str()), ("projects/twice.md", &twice), ("resources/empty.md", &empty)];
    let sha = s.plumb(&files, "HEAD", "projects: 3 files", "refs/heads/main");
    let run = pre_push(&s, &head_line(&s)).code(1);
    let mut said = run.said();
    said.sort_unstable();
    assert_eq!(
        said,
        [
            format!("pinax-gate: {sha} projects/bad.md: does not decrypt"),
            format!("pinax-gate: {sha} projects/twice.md: encrypted twice"),
            format!("pinax-gate: {sha} resources/empty.md: empty"),
        ]
    );
}

#[test]
fn a_range_that_cannot_be_read_is_refused() {
    let s = pushed();
    let missing = "1111111111111111111111111111111111111111";
    let run = pre_push(&s, &main_line(missing, &id(&s, "origin/main"))).code(1);
    let said = run.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("pinax-gate: refs/heads/main: cannot check what would be pushed: "), "{said:?}");
}
