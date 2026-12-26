use std::path::Path;

use pinax_spec::{PAGE, Run, Sandbox, TASKS_BRANCH, fm};

fn store() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    s.bare_remote();
    s
}

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

#[track_caller]
fn commit_page(s: &Sandbox, slug: &str) -> Run {
    s.pinax(&["new", "project", slug, "--status", "active"]).ok();
    s.pinax(&["commit", &format!("projects/{slug}.md")]).ok()
}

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
    let remote = s.remote_head();
    s.git(&["checkout", "-q", "--detach"]).ok();
    assert_eq!(commit_page(&s, "p3").said(), Vec::<&str>::new());
    assert_eq!(s.remote_head(), remote, "nothing pushed");
    s.git(&["checkout", "-q", "-B", "main"]).ok();
    commit_page(&s, "p4");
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
fn a_deferred_push_pushes_nothing() {
    let s = store();
    let remote = s.remote_head();
    let committed = |slug: &str, push: &str| {
        s.pinax(&["new", "project", slug, "--status", "active"]).ok();
        s.pinax_env(&[("PINAX_HOOK_PUSH", push)], &["commit", &format!("projects/{slug}.md")]).ok()
    };
    assert_eq!(committed("p5", "defer").said(), Vec::<&str>::new());
    assert_eq!(s.remote_head(), remote);
    committed("p6", "now");
    assert_eq!(s.remote_head(), head(&s), "only defer defers");
}

#[test]
fn a_push_the_pre_push_gate_refuses_is_not_rebased() {
    let s = store();
    commit_quietly(&s, "p6", "my own words");
    let remote = s.remote_head();
    s.write(PAGE, &format!("{}\nanother session's edit\n", fm("P", "project", "active", &[], "")));
    let run = commit_page(&s, "p7");
    let before = head(&s);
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
fn ac162h_a_rebase_that_conflicts_is_taken_back_and_left_to_a_person() {
    let s = store();
    let clone = s.other_machine();
    s.push_from(&clone, PAGE, &fm("Theirs", "project", "active", &[], ""), "projects: 1 file");
    let mine = fm("Mine", "project", "active", &[], "");
    s.write(PAGE, &mine);
    let run = s.pinax(&["commit", PAGE]).ok();
    assert!(
        run.stderr.contains(&format!(
            "pinax: not pushed — {PAGE} changed here and on the remote, and git cannot merge encrypted files.\n\
             The rebase was taken back (`git rebase --abort`), and your commit is kept here: say which pages, and leave \
             it to a person."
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
    let gone = s.root().join("gone.git");
    s.git(&["remote", "set-url", "origin", gone.to_str().expect("UTF-8")]).ok();
    let before = head(&s);
    let run = commit_page(&s, "p7");
    let said = run.said().join("\n");
    assert!(
        said.starts_with(
            "pinax: not pushed — could not rebase on the remote (unreachable?); the commit is kept, and the next \
             commit pushes it (never force).\n  "
        ),
        "{said}"
    );
    assert_eq!(s.git(&["rev-parse", "HEAD~1"]).ok().stdout.trim(), before, "the commit is kept");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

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
fn the_warm_runs_whether_the_commit_was_pushed_or_not() {
    let s = Sandbox::new();
    s.hooked_store();
    s.warm("inline");
    let cache = s.store().join(".git/pinax/activity-v2.json");
    s.pinax(&["new", "project", "p1", "--status", "active"]).ok();
    s.pinax_env(&[("PINAX_HOOK_PUSH", "defer")], &["commit", "projects/p1.md"]).ok();
    assert!(cache.is_file(), "a deferred push still warms");
    std::fs::remove_file(&cache).expect("removed");
    s.git(&["checkout", "-q", "--detach"]).ok();
    commit_page(&s, "p2");
    assert!(cache.is_file(), "a detached HEAD pushes nothing and still warms");
}

#[test]
fn ac162e_a_commit_starts_no_other_pinax_but_the_push_s_one_look() {
    let s = store();
    let git = s.watched_git();
    let s = s.with_env("PINAX_GIT", &git.program);
    let two = "the commit's own, and the one the push's hook starts";
    s.pinax(&["new", "project", "p1", "--status", "active"]).ok();
    git.programs_that_ran_git();
    s.pinax(&["commit", "projects/p1.md"]).ok();
    git.has_pushed();
    assert_eq!(s.remote_head(), head(&s));
    assert_eq!(git.programs_that_ran_git(), 2, "{two}");

    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    git.programs_that_ran_git();
    let made = app.post("/api/change", &serde_json::json!({"path": "projects/p1.md", "change": {"standing": {"was": "active", "to": "blocked"}}}));
    git.has_pushed();
    assert_eq!(s.remote_head(), head(&s), "{made}");
    assert_eq!(git.programs_that_ran_git(), 2, "the app's own, and the one the push's hook starts");
    drop(web);

    let clone = s.other_machine();
    s.push_from(&clone, "resources/theirs.md", &fm("Theirs", "resource", "active", &[], ""), "resources: 1 file");
    s.pinax(&["new", "project", "p2", "--status", "active"]).ok();
    git.programs_that_ran_git();
    let run = s.pinax(&["commit", "projects/p2.md"]).ok();
    assert!(run.stderr.contains("pinax: remote had moved — rebased"), "{}", run.stderr);
    assert_eq!(s.remote_head(), head(&s));
    assert!(git.programs_that_ran_git() <= 3, "the commit's own, and one look at each push");

    s.git(&["remote", "remove", "origin"]).ok();
    s.pinax(&["new", "project", "p3", "--status", "active"]).ok();
    git.programs_that_ran_git();
    s.pinax(&["commit", "projects/p3.md"]).ok();
    assert_eq!(git.programs_that_ran_git(), 1, "nothing is pushed, so nothing is looked at");
}

#[test]
fn ac162e_the_warm_nobody_waits_for_is_made_all_the_same() {
    let s = Sandbox::new();
    s.hooked_store();
    s.warm("detach");
    let kept = s.store().join(".git/pinax");
    s.pinax(&["day"]).ok();
    let cache = kept.join("activity-v2.json");
    std::fs::remove_file(&cache).expect("the cache a read made");
    s.shell("mkfifo warmed", &[]).ok();
    let warmed = s.root().join("warmed");
    let slow = s.root().join("git-held");
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in *' log '*) read -r _ <'{}' ;; esac\nexec git \"$@\"\n",
        warmed.display()
    );
    std::fs::write(&slow, script).expect("a program");
    std::fs::set_permissions(&slow, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("executable");
    s.pinax(&["new", "project", "p1", "--status", "active"]).ok();
    s.pinax_env(&[("PINAX_GIT", slow.to_str().expect("UTF-8"))], &["commit", "projects/p1.md"]).ok();
    assert!(!cache.exists(), "the commit is over, and the warming is not");
    std::fs::write(&warmed, "go on\n").expect("the warming goes on");
    let told = format!("timeout 30 sh -c \"until [ -e '{}' ]; do :; done\"", cache.display());
    s.shell(&told, &[]).ok();
}

#[test]
fn ac162e_a_plain_git_revert_is_refused_at_the_push_by_its_message() {
    let s = store();
    commit_page(&s, "p1");
    let sent = s.remote_head();
    s.git(&["-c", "core.editor=true", "revert", "HEAD"]).ok();
    let reverted = head(&s);
    let run = s.git(&["push", "-q", "origin", "main"]).code(1);
    let why = format!("pinax-gate: {reverted}: commit message is not generated");
    assert!(run.said().contains(&why.as_str()), "{}", run.stderr);
    assert_eq!(s.remote_head(), sent);
}

fn remote_tasks(s: &Sandbox) -> String {
    let remote = s.root().join("remote.git");
    s.git_in(&remote, &["rev-parse", "-q", "--verify", TASKS_BRANCH]).stdout.trim().to_owned()
}

fn tasks_tip(s: &Sandbox) -> String {
    s.git(&["rev-parse", TASKS_BRANCH]).ok().stdout.trim().to_owned()
}

#[test]
fn ac156f_a_change_of_a_task_is_sent_once_made_and_the_store_s_own_branch_is_not() {
    let s = store();
    commit_quietly(&s, "p1", "projects: 1 file");
    let before = s.remote_head();
    let run = s.pinax(&["task", "add", "a"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "a push that goes through says nothing");
    let first = tasks_tip(&s);
    assert_eq!(remote_tasks(&s), first);
    s.pinax(&["task", "add", "b"]).ok();
    assert_ne!(tasks_tip(&s), first);
    assert_eq!(remote_tasks(&s), tasks_tip(&s));
    assert_eq!(s.remote_head(), before);
}

#[test]
fn ac156f_a_deferred_push_sends_no_task_and_a_moved_remote_is_rebased_over() {
    let s = store();
    s.pinax(&["task", "add", "a"]).ok();
    let sent = remote_tasks(&s);
    let run = s.pinax_env(&[("PINAX_HOOK_PUSH", "defer")], &["task", "add", "b"]).ok();
    assert_eq!((run.said(), remote_tasks(&s)), (Vec::new(), sent.clone()));
    let remote = s.root().join("remote.git");
    let tree = format!("{TASKS_BRANCH}^{{tree}}");
    let theirs = s.git_in(&remote, &["commit-tree", &tree, "-p", &sent, "-m", "tasks: 1 file"]).ok().stdout;
    s.git_in(&remote, &["update-ref", &format!("refs/heads/{TASKS_BRANCH}"), theirs.trim()]).ok();
    let run = s.pinax(&["task", "add", "c"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(remote_tasks(&s), tasks_tip(&s));
    s.git(&["merge-base", "--is-ancestor", theirs.trim(), TASKS_BRANCH]).ok();
}

#[test]
fn ac156f_a_change_that_was_not_sent_says_so_and_the_next_one_sends_it_too() {
    let s = store();
    s.pinax(&["task", "add", "a"]).ok();
    let sent = remote_tasks(&s);
    let (remote, away) = (s.root().join("remote.git"), s.root().join("away.git"));
    std::fs::rename(&remote, &away).expect("the remote gone");
    let run = s.pinax(&["task", "add", "b"]).ok();
    assert!(run.stdout.starts_with("added task:"), "{}", run.stdout);
    assert!(run.stderr.contains("the change of the tasks is kept but not sent"), "{}", run.stderr);
    std::fs::rename(&away, &remote).expect("the remote back");
    assert_eq!(remote_tasks(&s), sent);
    let run = s.pinax(&["task", "add", "c"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(remote_tasks(&s), tasks_tip(&s));
    let count = s.git(&["rev-list", "--count", TASKS_BRANCH]).ok().stdout;
    assert_eq!(count.trim(), "3");
}

#[test]
fn ac156f_a_change_is_kept_and_not_sent_while_the_look_before_a_push_is_not_installed() {
    for hooks_elsewhere in [false, true] {
        let s = Sandbox::new();
        s.opted_in_store();
        s.bare_remote();
        if hooks_elsewhere {
            s.install_hooks();
            s.git(&["config", "core.hooksPath", "/nonexistent-hooks"]).ok();
        }
        let run = s.pinax(&["task", "add", "a"]).ok();
        let said = "the change of the tasks is kept but not sent (commit gate not installed: run `pinax hooks --install`)";
        assert!(run.stderr.contains(said), "{hooks_elsewhere}: {}", run.stderr);
        assert_eq!(remote_tasks(&s), "", "{hooks_elsewhere}");
        s.git(&["config", "--unset", "core.hooksPath"]);
        s.pinax(&["hooks", "--install"]).ok();
        s.pinax(&["task", "add", "b"]).ok();
        assert_eq!(remote_tasks(&s), tasks_tip(&s), "{hooks_elsewhere}");
    }
}

#[test]
fn ac156f_a_command_that_changed_no_task_sends_nothing_and_says_nothing_of_it() {
    let s = store();
    s.pinax(&["task", "add", "a"]).ok();
    let id = s.pinax(&["task", "list"]).ok().stdout[5..13].to_owned();
    std::fs::rename(s.root().join("remote.git"), s.root().join("away.git")).expect("the remote gone");
    let folder = s.tasks_folder();
    for is_there in [true, false] {
        for args in [&["task", "stop", &id][..], &["task", "reopen", &id], &["task", "set", &id, "--text", "a"]] {
            if !is_there {
                s.git(&["worktree", "remove", "--force", folder.to_str().expect("UTF-8")]).ok();
            }
            assert_eq!(s.pinax(args).ok().said(), Vec::<&str>::new(), "{is_there}: {args:?}");
        }
    }
}

#[test]
fn ac156f_a_store_with_no_origin_sends_no_task_and_says_nothing() {
    let s = Sandbox::new();
    s.hooked_store();
    let run = s.pinax(&["task", "add", "a"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn ac156f_a_move_and_an_import_send_the_tasks_they_change() {
    let s = store();
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    s.keeps_task("a", &["pat-doe"], "2026-12-01");
    s.pinax(&["mv", "pat-doe", "resources/pat-roe"]).ok();
    assert_eq!(remote_tasks(&s), tasks_tip(&s), "a move");
    let from = s.root().join("old-tasks");
    std::fs::create_dir_all(from.join("pending")).expect("a folder of tasks");
    std::fs::write(from.join("pending/0a0a0a0a-1111-4000-8000-000000000001.yml"), "summary: b\n").expect("a task");
    let before = tasks_tip(&s);
    s.pinax(&["task", "import", from.to_str().expect("UTF-8")]).ok();
    assert_ne!(tasks_tip(&s), before);
    assert_eq!(remote_tasks(&s), tasks_tip(&s), "an import");
    let sent = tasks_tip(&s);
    let (remote, away) = (s.root().join("remote.git"), s.root().join("away.git"));
    std::fs::rename(&remote, &away).expect("the remote gone");
    let said = "the change of the tasks is kept but not sent";
    let run = s.pinax(&["mv", "pat-roe", "resources/pat-poe"]).ok();
    assert!(run.stderr.contains(said), "a move: {}", run.stderr);
    std::fs::write(from.join("pending/0b0b0b0b-1111-4000-8000-000000000002.yml"), "summary: c\n").expect("a task");
    let run = s.pinax(&["task", "import", from.to_str().expect("UTF-8")]).ok();
    assert!(run.stderr.contains(said), "an import: {}", run.stderr);
    std::fs::rename(&away, &remote).expect("the remote back");
    assert_eq!(remote_tasks(&s), sent);
}
