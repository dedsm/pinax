//! The post-commit hook: the push after a commit (ST21; brain.py 12593–12714: `_hook_post_commit` and
//! `_post_commit_push`; the cases of test_slow_hooks' PostCommit, renamed).
//!
//! After every commit on a branch, the hook pushes it to `origin`, so a commit is also a backup. When the remote has
//! moved (another machine pushed first) it rebases the store's commits on top and pushes again, but only with a clean
//! tree: uncommitted changes are another session's, never stashed or touched, and the commit waits for a later push.
//! A rebase that conflicts (git cannot merge ciphertext) is aborted, the store left as committed. A push the pre-push
//! gate refuses is never taken for a moved remote. It never fails the commit and never forces. A detached HEAD or no
//! `origin` pushes nothing; PINAX_HOOK_PUSH=defer leaves the push to the writer, and PINAX_AUTOPUSH (which the hook
//! sets for the rebase it runs) stops it. Then it warms the activity cache as `hooks.warm` says.

use std::path::Path;

use pinax_spec::{PAGE, Run, Sandbox, fm};

/// A store opted in to fixed-clock commits, its hooks installed, pushed to a bare `origin`.
fn store() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    s.bare_remote();
    s
}

/// HEAD's id.
fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

/// A new project page `slug`, committed with `pinax commit` (which runs the hooks); what the commit printed.
#[track_caller]
fn commit_page(s: &Sandbox, slug: &str) -> Run {
    s.pinax(&["new", "project", slug, "--status", "active"]).ok();
    s.pinax(&["commit", &format!("projects/{slug}.md")]).ok()
}

/// A new project page `slug`, committed with git past the hooks.
#[track_caller]
fn commit_quietly(s: &Sandbox, slug: &str, message: &str) {
    s.pinax(&["new", "project", slug, "--status", "active"]).ok();
    s.git(&["add", &format!("projects/{slug}.md")]).ok();
    s.git(&["-c", "core.hooksPath=/dev/null", "commit", "-qm", message]).ok();
}

#[test]
fn a_commit_is_pushed() {
    let s = store();
    let run = commit_page(&s, "p1");
    assert_eq!(s.remote_head(), head(&s));
    assert_eq!(run.said(), Vec::<&str>::new(), "a push that goes through says nothing");
}

#[test]
fn a_push_the_remote_refuses_says_why_and_keeps_the_commit() {
    let s = store();
    let hook = s.root().join("remote.git/hooks/pre-receive");
    std::fs::create_dir_all(hook.parent().expect("a parent")).expect("the remote's hooks");
    std::fs::write(&hook, "#!/bin/sh\necho 'refused: for a test' >&2\nexit 1\n").expect("a refusing hook");
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("executable");
    let before = s.remote_head();
    let run = commit_page(&s, "p2");
    assert!(run.stderr.contains("refused: for a test"), "the push's stderr is shown:\n{}", run.stderr);
    assert!(
        run.stderr.contains("pinax: rebased on the remote, but the push failed — push again later (never force)."),
        "{}",
        run.stderr
    );
    assert_eq!(s.remote_head(), before);
    assert_ne!(head(&s), before, "the commit is kept");
}

#[test]
fn a_detached_head_pushes_nothing_and_a_branch_does() {
    let s = store();
    commit_quietly(&s, "p3", "projects: 1 file");
    let remote = s.remote_head();
    s.git(&["checkout", "-q", "--detach"]).ok();
    let run = s.hook(&["post-commit"], &[]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()));
    assert_eq!(s.remote_head(), remote, "nothing pushed");
    s.git(&["checkout", "-q", "main"]).ok();
    s.hook(&["post-commit"], &[]).ok();
    assert_eq!(s.remote_head(), head(&s));
}

#[test]
fn no_origin_pushes_nothing() {
    let s = store();
    s.git(&["remote", "remove", "origin"]).ok();
    let remote = s.remote_head();
    let run = commit_page(&s, "p4");
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(s.remote_head(), remote);
}

#[test]
fn a_deferred_push_and_the_hook_s_own_rebase_push_nothing() {
    let s = store();
    commit_quietly(&s, "p5", "projects: 1 file");
    let remote = s.remote_head();
    for env in [("PINAX_HOOK_PUSH", "defer"), ("PINAX_AUTOPUSH", "1")] {
        let run = s.hook(&["post-commit"], &[env]).ok();
        assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()), "{env:?}");
        assert_eq!(s.remote_head(), remote, "{env:?}");
    }
    s.hook(&["post-commit"], &[("PINAX_HOOK_PUSH", "now"), ("PINAX_AUTOPUSH", "")]).ok();
    assert_eq!(s.remote_head(), head(&s), "only defer defers, and an empty PINAX_AUTOPUSH is unset");
}

#[test]
fn a_push_the_pre_push_gate_refuses_is_not_rebased() {
    let s = store();
    commit_quietly(&s, "p6", "my own words");
    let remote = s.remote_head();
    let before = head(&s);
    // Another session's uncommitted edit: a refusal taken for a moved remote would say the tree is not clean.
    s.write(PAGE, &format!("{}\nanother session's edit\n", fm("P", "project", "active", &[], "")));
    let run = s.hook(&["post-commit"], &[]).ok();
    let said = run.said();
    assert!(said.iter().any(|l| l.starts_with("pinax-gate: ")), "{said:?}");
    assert_eq!(
        said.last().copied(),
        Some("pinax: not pushed — the pre-push check refused it (above); fix what it names, then push")
    );
    assert!(said.iter().all(|l| l.starts_with("pinax-gate: ") || l.starts_with("pinax: not pushed")), "{said:?}");
    assert_eq!((s.remote_head(), head(&s)), (remote, before), "nothing pushed, nothing rebased");
}

#[test]
fn a_moved_remote_is_rebased_over_with_a_clean_tree() {
    let s = store();
    let clone = s.other_machine();
    let theirs = fm("Theirs", "resource", "active", &[], "");
    s.push_from(&clone, "resources/theirs.md", &theirs, "resources: 1 file");

    // Another session's uncommitted edit: the commit is left unpushed, the edit untouched.
    let edit = format!("{}\nanother session's edit\n", fm("P", "project", "active", &[], ""));
    s.write(PAGE, &edit);
    let run = commit_page(&s, "p1");
    assert!(
        run.stderr.contains(
            "pinax: not pushed — the remote moved, and the store has other uncommitted changes (another session?). \
             The next commit made with a clean tree pushes it; `pinax health` shows it as unpushed meanwhile."
        ),
        "{}",
        run.stderr
    );
    assert_ne!(s.remote_head(), head(&s));
    assert_eq!(s.read(PAGE), edit);
    s.git(&["checkout", "--", PAGE]).ok();

    // With a clean tree, the next commit rebases over it and pushes.
    let run = commit_page(&s, "p2");
    assert!(
        run.stderr.contains("pinax: remote had moved — rebased local commit(s) on top and pushed."),
        "{}",
        run.stderr
    );
    assert_eq!(s.remote_head(), head(&s));
    assert_eq!(s.read("resources/theirs.md"), theirs);
    assert_eq!(
        s.git(&["log", "--format=%s", "-3"]).ok().stdout,
        "projects: 1 file\nprojects: 1 file\nresources: 1 file\n"
    );
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the rebase left a clean tree");
}

#[test]
fn a_rebase_that_conflicts_is_aborted() {
    let s = store();
    let clone = s.other_machine();
    s.push_from(&clone, PAGE, &fm("Theirs", "project", "active", &[], ""), "projects: 1 file");
    let mine = fm("Mine", "project", "active", &[], "");
    s.write(PAGE, &mine);
    let run = s.pinax(&["commit", PAGE]).ok();
    assert!(
        run.stderr.contains(&format!(
            "pinax: not pushed — {PAGE} changed here and on the remote, and git cannot merge encrypted files.\n\
             Follow \"Two machines changed the same file\" in the manual (.agents/rules/encryption.md), then push."
        )),
        "{}",
        run.stderr
    );
    assert_ne!(s.remote_head(), head(&s));
    assert_eq!(s.git(&["symbolic-ref", "--short", "HEAD"]).ok().stdout, "main\n", "back on the branch");
    assert!(!Path::new(&s.store().join(".git/rebase-merge")).exists(), "no rebase left in progress");
    assert_eq!(s.read(PAGE), mine, "the store as committed");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn a_remote_that_cannot_be_reached_keeps_the_commit() {
    let s = store();
    commit_quietly(&s, "p7", "projects: 1 file");
    let gone = s.root().join("gone.git");
    s.git(&["remote", "set-url", "origin", gone.to_str().expect("UTF-8")]).ok();
    let before = head(&s);
    let run = s.hook(&["post-commit"], &[]).ok();
    let said = run.said().join("\n");
    assert!(
        said.starts_with(
            "pinax: not pushed — could not rebase on the remote (unreachable?); the commit is kept, and the next \
             commit pushes it (never force).\n  "
        ),
        "{said}"
    );
    assert_eq!(head(&s), before);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

// ------------------------------------------------------------------ the activity warm

#[test]
fn the_warm_runs_inline_when_hooks_warm_says_so() {
    let s = Sandbox::new();
    s.hooked_store();
    let cache = s.store().join(".git/pinax/activity-v2.json");
    commit_page(&s, "p1");
    assert!(!cache.exists(), "off: no warm");
    s.warm("inline");
    commit_page(&s, "p2");
    assert!(cache.is_file(), "inline: the cache is warm when the commit returns");
}

#[test]
fn the_warm_runs_whether_the_hook_pushed_or_not_but_not_inside_its_own_push() {
    let s = Sandbox::new();
    s.hooked_store();
    s.warm("inline");
    let cache = s.store().join(".git/pinax/activity-v2.json");
    commit_quietly(&s, "p1", "projects: 1 file");
    s.hook(&["post-commit"], &[("PINAX_AUTOPUSH", "1")]).ok();
    assert!(!cache.exists(), "inside the push's own git runs: no warm");
    s.hook(&["post-commit"], &[("PINAX_HOOK_PUSH", "defer")]).ok();
    assert!(cache.is_file(), "a deferred push still warms");
    std::fs::remove_file(&cache).expect("removed");
    s.git(&["checkout", "-q", "--detach"]).ok();
    s.hook(&["post-commit"], &[]).ok();
    assert!(cache.is_file(), "a detached HEAD pushes nothing and still warms");
}
