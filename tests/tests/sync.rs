use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::coded::{codes_in, without_codes};
use pinax_spec::noted::{NEWS, Note, every_note, news, news_told};
use pinax_spec::store::{NEWER, PINAX_BEHIND, SOURCE, SYNCED, VERSION};
use pinax_spec::{
    BRAIN_GITATTRIBUTES, BRAIN_PERSONAL, CRYPT_HEADER, GITATTRIBUTES, GITIGNORE, GITKEEP, Run, Sandbox, TASKS_BRANCH,
    fm, series_page,
};

const TRAILER: &str = "\n\nPinax-Mechanical: true";
const DIRTY: &str = "pinax: store has uncommitted changes — commit yours first (pinax commit) so the sync commits stay \
                     tight and revertible; if they belong to another session, wait for it to commit:";
const THEN: &str = "  then: normalize, reindex, untrack newly-ignored, commit\n";
const UNSTAMPED: &str = "the store has never been stamped — its schema state is unknown";
const NOT_STAMPED: &str =
    "NOT stamped — check the store with `pinax check`, then stamp it with `pinax version --stamp`:";

type Snapshot = (String, std::collections::BTreeMap<String, Vec<u8>>, String, Option<Vec<u8>>);

fn snapshot(s: &Sandbox) -> Snapshot {
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let status = s.git(&["status", "--porcelain", "-z", "--untracked-files=all"]).ok().stdout;
    let exclude = fs::read(s.store().join(".git/info/exclude")).ok();
    (head, s.tree(), status, exclude)
}

fn whole(s: &Sandbox) -> (Snapshot, String, Vec<String>) {
    let index = s.git(&["ls-files", "-s", "-z"]).ok().stdout;
    let store = s.store();
    let dirs = walkdir::WalkDir::new(&store)
        .min_depth(1)
        .into_iter()
        .filter_entry(|e| !(e.depth() == 1 && e.file_name() == ".git"))
        .map(|e| e.expect("a directory entry"))
        .filter(|e| e.file_type().is_dir())
        .map(|e| e.path().strip_prefix(&store).expect("under the store").to_string_lossy().into_owned())
        .collect();
    (snapshot(s), index, dirs)
}

fn refusing_git(s: &Sandbox, before: &str) -> String {
    let refuse = s.root().join("refuse");
    let script = format!(
        "#!/bin/sh\nfor a in \"$@\"; do if [ \"$a\" = commit ]; then\n{before}echo 'refused by the gate' >&2\nexit 1\n\
         fi; done\nexec git \"$@\"\n"
    );
    fs::write(&refuse, script).expect("the program");
    fs::set_permissions(&refuse, fs::Permissions::from_mode(0o755)).expect("executable");
    refuse.display().to_string()
}

fn count(s: &Sandbox) -> usize {
    s.git(&["rev-list", "--count", "HEAD"]).ok().stdout.trim().parse().expect("a count")
}

fn tracked(s: &Sandbox) -> Vec<String> {
    s.git(&["ls-files", "-z"]).ok().stdout.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect()
}

fn commit_unchecked(s: &Sandbox) {
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("store: an older CLI's files");
}

fn older_manual_store(s: &Sandbox) {
    s.committed_store();
    let agents = s.read("AGENTS.md");
    s.write("AGENTS.md", &agents.replace("pinax-template v24", "pinax-template of an older CLI"));
    commit_unchecked(s);
}

fn sync(s: &Sandbox, args: &[&str]) -> Run {
    s.pinax(&[&["sync"], args].concat())
}

#[test]
fn ac1a_a_dry_run_prints_each_action_of_the_plan_and_changes_nothing() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.write(".gitattributes", BRAIN_GITATTRIBUTES);
    s.write(".gitignore", &format!("{GITIGNORE}drafts/\n"));
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    fs::remove_dir_all(s.store().join("goals")).expect("goals/ removed");
    s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    s.write("AGENTS.md", "# An edited manual\n");
    commit_unchecked(&s);
    let before = snapshot(&s);
    let run = sync(&s, &["--dry-run"]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "pinax sync (dry run, v24 → v24):\n  fixed    .gitattributes\n  fixed    .gitignore\n  exclude  drafts/\n  \
             replace  AGENTS.md\n  create   CLAUDE.md\n  mkdir    goals\n  create   goals/.gitkeep\n  remove   \
             .agents/rules/retired.md\n{THEN}"
        )
    );
    assert_eq!(snapshot(&s), before, "the dry run changed the store");
}

#[test]
fn ac1a_a_dry_run_of_a_current_store_plans_nothing() {
    let s = Sandbox::new();
    s.committed_store();
    let before = snapshot(&s);
    let run = sync(&s, &["--dry-run"]).ok();
    assert_eq!(
        run.stdout,
        format!("pinax sync (dry run, v24 → v24):\n  noop     template files all present and current\n{THEN}")
    );
    assert_eq!(snapshot(&s), before, "the dry run changed the store");
}

#[test]
fn ac1a_a_folder_on_disk_that_holds_no_file_git_sees_is_not_made_again() {
    let s = Sandbox::new();
    s.committed_store();
    fs::remove_file(s.store().join("areas/.gitkeep")).expect("areas/.gitkeep removed");
    commit_unchecked(&s);
    assert!(s.store().join("areas").is_dir(), "areas/ stays on disk, empty");
    let run = sync(&s, &["--dry-run"]).ok();
    assert_eq!(run.stdout, format!("pinax sync (dry run, v24 → v24):\n  create   areas/.gitkeep\n{THEN}"));
}

#[test]
fn ac1b_a_plain_store_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.git_init();
    s.clean_store();
    s.write("projects/p.md", &fm("P", "project", "todo", &[], ""));
    s.commit_all("store: 3 files");
    s.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"]
    );
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_dirty_tree_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.write("mocs/now.md", &format!("{}\nan edit of mine\n", s.read("mocs/now.md")));
    s.write("projects/draft.md", &fm("Draft", "project", "planned", &[], ""));
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), [DIRTY, "   M mocs/now.md"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_staged_change_and_a_deletion_are_dirt_and_a_deleted_page_sync_would_create_is_one_too() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("PERSONAL.md", "# Personal\n\nMine, no longer the template's.\n");
    commit_unchecked(&s);
    fs::remove_file(s.store().join("PERSONAL.md")).expect("PERSONAL.md removed");
    fs::remove_file(s.store().join("index.md")).expect("index.md removed");
    s.git(&["rm", "-q", "log.md"]).set_up();
    s.write("mocs/now.md", &format!("{}\nan edit of mine\n", s.read("mocs/now.md")));
    s.git(&["add", "mocs/now.md"]).set_up();
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), [DIRTY, "   D PERSONAL.md", "   D index.md", "  D  log.md", "  M  mocs/now.md"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_deleted_template_stub_is_no_dirt_and_sync_puts_it_back() {
    let s = Sandbox::new();
    s.committed_store();
    let personal = s.read("PERSONAL.md");
    let removals: [&dyn Fn(); 2] =
        [&|| fs::remove_file(s.store().join("PERSONAL.md")).expect("PERSONAL.md removed"), &|| {
            s.git(&["rm", "-q", "PERSONAL.md"]).set_up();
        }];
    for remove in removals {
        remove();
        let run = sync(&s, &[]).ok();
        assert_eq!(
            run.stdout,
            "committed mechanical refresh: 1 template action(s), 1 file(s), 0 untracked\nstore already stamped v24\n"
        );
        assert_eq!(s.read("PERSONAL.md"), personal);
        assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    }
}

#[test]
fn ac1c_a_store_whose_gate_is_not_installed_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    older_manual_store(&s);
    fs::remove_file(s.hooks_dir().join("pre-commit")).expect("the pre-commit hook removed");
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), ["pinax: commit gate not installed: run `pinax hooks --install`", "  pre-commit: missing"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_store_stamped_ahead_of_the_binary_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.committed_store();
    for version in ["25", "99"] {
        s.write(".pinax-version", &format!("{version}\n"));
        let before = snapshot(&s);
        for args in [&[][..], &["--dry-run"]] {
            let run = sync(&s, args).code(1);
            assert_eq!(
                run.said(),
                [format!("pinax: store is v{version}, ahead of cli v24 — rebuild this machine first")],
                "{args:?}"
            );
            assert_eq!(run.stdout, "", "{args:?}");
            assert_eq!(snapshot(&s), before, "{args:?}");
        }
    }
}

#[test]
fn ac119a_a_stamp_below_23_is_refused_before_anything_is_planned() {
    let s = Sandbox::new();
    s.committed_store();
    s.write(".pinax-version", "22\n");
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    commit_unchecked(&s);
    for version in ["22", "21", "1", "0", "-1"] {
        s.write(".pinax-version", &format!("{version}\n"));
        let before = snapshot(&s);
        for args in [&[][..], &["--dry-run"]] {
            let run = sync(&s, args).code(1);
            assert_eq!(run.said(), [format!("pinax: store is v{version}, and pinax sync starts at v23")], "{args:?}");
            assert_eq!(run.stdout, "", "{args:?}: nothing is planned");
            assert_eq!(snapshot(&s), before, "{args:?}");
        }
    }
}

#[test]
fn ac1c_sync_refreshes_the_store_in_one_mechanical_commit_and_warms_the_activity_cache() {
    let s = Sandbox::new();
    s.committed_store();
    let (agents, claude) = (s.read("AGENTS.md"), s.read("CLAUDE.md"));
    s.write("AGENTS.md", "# An edited manual\n");
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    s.write("projects/tracked.md", &fm("Tracked", "project", "todo", &[], ""));
    s.write("areas/.gitkeep", "");
    s.write("tmp/scratch.md", "scratch, ignored since\n");
    s.git(&["add", "-A"]).set_up();
    s.git(&["add", "-f", "tmp/scratch.md"]).set_up();
    s.commit_past_hooks("store: an older CLI's files");
    s.write("projects/draft.md", &fm("Draft", "project", "planned", &[], ""));
    let draft = s.read("projects/draft.md");
    let cache = s.store().join(".git/pinax/activity-v2.json");
    let _ = fs::remove_file(&cache);
    s.pinax(&["reindex", "--check"]).code(1);
    let n = count(&s);

    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 3 template action(s), 5 file(s), 1 untracked\nstore already stamped v24\n"
    );
    assert_eq!(count(&s), n + 1, "the refresh alone, the stamp being right");
    assert_eq!(
        s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end(),
        format!("pinax sync: mechanical refresh (v24 → v24){TRAILER}")
    );
    assert_eq!(s.read(".pinax-version"), "24\n");
    assert_eq!((s.read("AGENTS.md"), s.read("CLAUDE.md")), (agents, claude), "the manual is the template's");
    assert!(!s.store().join(".agents/rules/retired.md").exists());
    assert!(s.read("projects/tracked.md").contains("\nstatus: planned\n"), "the tracked page normalized");
    assert_eq!(s.read("areas/.gitkeep"), GITKEEP, "the .gitkeep keeps its folder");
    assert!(tracked(&s).contains(&"areas/.gitkeep".to_owned()));
    assert!(!tracked(&s).contains(&"tmp/scratch.md".to_owned()), "the ignored file untracked");
    assert_eq!(s.read("tmp/scratch.md"), "scratch, ignored since\n", "and kept on disk");
    assert!(s.read("log.md").contains("\n- 2026-01-15 — pinax sync: mechanical refresh, v24 → v24\n"));
    assert!(cache.is_file(), "the activity cache warmed");
    let index = s.read("index.md");
    assert!(index.contains("[[tracked]]") && !index.contains("[[draft]]"), "reindexed from the staged tree: {index}");
    assert_eq!(s.read("projects/draft.md"), draft, "the untracked draft untouched");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "?? projects/draft.md\n");

    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let again = sync(&s, &[]).ok();
    assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    fs::remove_file(s.store().join("projects/draft.md")).expect("the draft removed");
    s.pinax(&["reindex", "--check"]).ok();
}

#[test]
fn ac1c_sync_writes_the_fixed_files_moves_an_extra_ignore_line_to_info_exclude_and_makes_the_missing_scaffold() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let agents = s.read("AGENTS.md").replace("pinax-template of an older CLI", "pinax-template v24");
    s.write(".gitattributes", BRAIN_GITATTRIBUTES);
    fs::remove_dir_all(s.store().join("goals")).expect("goals/ removed");
    commit_unchecked(&s);
    s.write(".gitignore", &format!("{GITIGNORE}drafts/\n"));
    let exclude = s.store().join(".git/info/exclude");

    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "moved to {}: drafts/\ncommitted mechanical refresh: 6 template action(s), 4 file(s), 0 untracked\nstore \
             already stamped v24\n",
            exclude.display()
        )
    );
    assert_eq!(s.read(".gitattributes"), GITATTRIBUTES);
    assert_eq!(s.read(".gitignore"), GITIGNORE);
    assert_eq!(s.read("AGENTS.md"), agents);
    let excluded = fs::read_to_string(&exclude).expect("info/exclude");
    assert!(excluded.ends_with("drafts/\n"), "{excluded}");
    assert_eq!(excluded.lines().filter(|l| *l == "drafts/").count(), 1, "{excluded}");
    assert_eq!(s.read("goals/.gitkeep"), GITKEEP);
    assert!(tracked(&s).contains(&"goals/.gitkeep".to_owned()));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(
        sync(&s, &["--dry-run"]).ok().stdout,
        format!("pinax sync (dry run, v24 → v24):\n  noop     template files all present and current\n{THEN}")
    );
}

#[test]
fn ac1c_a_store_never_stamped_is_refreshed_but_not_stamped_and_sync_says_why() {
    let s = Sandbox::new();
    s.committed_store();
    let claude = s.read("CLAUDE.md");
    s.git(&["rm", "-q", ".pinax-version", "CLAUDE.md"]).set_up();
    s.commit_past_hooks("store: 2 files");
    let dry = sync(&s, &["--dry-run"]).ok();
    assert_eq!(dry.stdout, format!("pinax sync (dry run, v? → v24):\n  create   CLAUDE.md\n{THEN}"));
    let n = count(&s);

    let run = sync(&s, &[]).code(1);
    assert_eq!(run.stdout, "committed mechanical refresh: 1 template action(s), 1 file(s), 0 untracked\n");
    assert_eq!(run.said(), [NOT_STAMPED, UNSTAMPED]);
    assert_eq!(count(&s), n + 1, "the refresh alone");
    assert_eq!(s.git(&["log", "-1", "--format=%s"]).ok().stdout, "pinax sync: mechanical refresh (v? → v24)\n");
    assert!(s.read("log.md").contains("\n- 2026-01-15 — pinax sync: mechanical refresh, v? → v24\n"));
    assert_eq!(s.read("CLAUDE.md"), claude);
    assert!(!s.store().join(".pinax-version").exists());
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac1d_a_refused_commit_puts_back_every_kind_of_change_keeps_another_s_edit_and_the_next_sync_succeeds() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let other = fm("Other", "project", "planned", &[], "");
    s.write("projects/other.md", &other);
    s.write("goals/.gitkeep", "");
    s.write("projects/old/x.md", &fm("Old", "project", "planned", &[], ""));
    fs::remove_dir_all(s.store().join("areas")).expect("areas/ removed");
    commit_unchecked(&s);
    s.git(&["rm", "-q", "--cached", "log.md"]).set_up();
    s.commit_past_hooks("store: log.md never committed");
    s.write(".agents/rules/mine.md", "# A rule of mine, never committed\n");
    fs::write(s.store().join(".git/info/exclude"), "projects/old/\n").expect("an exclude rule");
    let their_page = s.store().join("projects/other.md");
    let git = refusing_git(&s, &format!("printf 'their edit\\n' >> '{}'\n", their_page.display()));
    let (before, head) = (whole(&s), s.git(&["rev-parse", "HEAD"]).ok().stdout);

    let run = s.pinax_with_env(&["sync"], "PINAX_GIT", &git).code(1);
    assert_eq!(
        run.said().first().copied(),
        Some(
            "pinax: mechanical commit failed (pre-commit gate?), and the store is as it was; fix what it names, then \
             run `pinax sync` again:"
        ),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("refused by the gate"), "{}", run.stderr);
    assert!(!run.stdout.contains("stamped"), "{}", run.stdout);
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    assert_eq!(s.read("projects/other.md"), format!("{other}their edit\n"), "the other session's edit kept");
    assert_eq!(s.git(&["status", "--porcelain", "--", "projects/other.md"]).ok().stdout, " M projects/other.md\n");
    s.write("projects/other.md", &other);
    assert_eq!(
        whole(&s),
        before,
        "a file removed, created, filled, staged untracked or untracked is as it was, nothing staged"
    );

    let run = sync(&s, &[]).ok();
    assert!(run.stdout.ends_with("store already stamped v24\n"), "{}", run.stdout);
    assert_eq!(s.read("goals/.gitkeep"), GITKEEP);
    assert_eq!(s.read("areas/.gitkeep"), GITKEEP);
    assert!(!s.store().join(".agents/rules/mine.md").exists());
    let now = tracked(&s);
    assert!(now.contains(&"log.md".to_owned()) && !now.contains(&"projects/old/x.md".to_owned()), "{now:?}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac1d_a_step_that_fails_after_the_first_write_puts_back_what_sync_changed() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    commit_unchecked(&s);
    let rules = s.store().join(".agents/rules");
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o555)).expect("read-only");
    let before = whole(&s);
    let run = sync(&s, &[]);
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o755)).expect("writable again");
    let run = run.code(1);
    let said = run.said().join("\n");
    assert!(
        said.starts_with(
            "pinax: sync stopped, and the store is as it was: .agents/rules/retired.md: cannot be removed ("
        ),
        "{said}"
    );
    assert_eq!(whole(&s), before, "AGENTS.md, replaced before the removal failed, is as it was");
}

#[test]
fn ac1c_a_manual_file_is_replaced_in_place_its_mode_kept_even_when_read_only() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let agents = s.store().join("AGENTS.md");
    fs::set_permissions(&agents, fs::Permissions::from_mode(0o444)).expect("read-only");
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh: 1 template action(s)"), "{}", run.stdout);
    assert!(s.read("AGENTS.md").contains("pinax-template v24"));
    let mode = fs::metadata(&agents).expect("AGENTS.md").permissions().mode() & 0o777;
    fs::set_permissions(&agents, fs::Permissions::from_mode(0o644)).expect("writable again");
    assert_eq!(mode, 0o444);
}

#[test]
fn ac1d_a_manual_file_that_is_a_link_is_never_written_through_and_the_store_is_put_back() {
    let s = Sandbox::new();
    older_manual_store(&s);
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    std::os::unix::fs::symlink("AGENTS.md", s.store().join("CLAUDE.md")).expect("CLAUDE.md a link to AGENTS.md");
    commit_unchecked(&s);
    let before = whole(&s);
    let run = sync(&s, &[]).code(1);
    let said = run.said().join("\n");
    assert!(
        said.starts_with("pinax: sync stopped, and the store is as it was: CLAUDE.md: cannot be written ("),
        "{said}"
    );
    assert_eq!(whole(&s), before, "AGENTS.md, replaced before the link was refused, is as it was");
}

#[test]
fn ac1b_the_fixed_clock_refuses_a_sync_unless_the_store_opts_in_and_never_its_dry_run() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.git(&["config", "--unset", "pinax.fixedClockCommits"]).set_up();
    let before = whole(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: test clock set: refusing to commit (PINAX_NOW set; unset it — only a test store opts in, with `git \
             config pinax.fixedClockCommits true`)"]
    );
    assert_eq!(whole(&s), before);
    assert!(sync(&s, &["--dry-run"]).ok().stdout.starts_with("pinax sync (dry run, v24 → v24):\n"));
}

#[test]
fn ac1b_a_store_with_no_commit_yet_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.initialised_store().set_up();
    s.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
    let state = |s: &Sandbox| (s.tree(), s.git(&["status", "--porcelain", "-z", "--untracked-files=all"]).ok().stdout);
    let before = state(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), ["pinax: no commit yet: commit the store's files first (the manual's 'First commit')"]);
    assert_eq!(state(&s), before);
}

#[test]
fn ac1e_the_dirty_check_names_a_path_git_quotes_as_any_other() {
    let s = Sandbox::new();
    s.committed_store();
    for rel in ["projects/a b.md", "projects/café.md"] {
        s.write(rel, &fm("Q", "project", "planned", &[], ""));
    }
    commit_unchecked(&s);
    for rel in ["projects/a b.md", "projects/café.md"] {
        s.write(rel, &format!("{}\nan edit of mine\n", s.read(rel)));
    }
    s.write("projects/ünstaged draft.md", &fm("Draft", "project", "planned", &[], ""));
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), [DIRTY, "   M projects/a b.md", "   M projects/café.md"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1c_a_tracked_file_the_ignore_rules_now_cover_is_untracked_and_never_rewritten() {
    let s = Sandbox::new();
    s.committed_store();
    let page = fm("Old", "project", "todo", &[], "");
    s.write("tmp/.gitkeep", "");
    s.write("projects/old/x.md", &page);
    s.git(&["add", "-f", "tmp/.gitkeep", "projects/old/x.md"]).set_up();
    s.commit_past_hooks("store: 2 files");
    fs::write(s.store().join(".git/info/exclude"), "projects/old/\n").expect("an exclude rule");
    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 0 template action(s), 0 file(s), 2 untracked\nstore already stamped v24\n"
    );
    assert_eq!((s.read("tmp/.gitkeep"), s.read("projects/old/x.md")), (String::new(), page));
    let now = tracked(&s);
    assert!(!now.iter().any(|p| p == "tmp/.gitkeep" || p == "projects/old/x.md"), "{now:?}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac1e_the_untracking_takes_a_path_git_quotes_as_any_other() {
    let s = Sandbox::new();
    s.committed_store();
    for rel in ["tmp/my notes.md", "tmp/café.md"] {
        s.write(rel, "scratch\n");
    }
    s.git(&["add", "-f", "tmp"]).set_up();
    s.commit_past_hooks("store: 2 files");
    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 0 template action(s), 0 file(s), 2 untracked\nstore already stamped v24\n"
    );
    let now = tracked(&s);
    assert!(!now.iter().any(|p| p.starts_with("tmp/")), "{now:?}");
    assert_eq!((s.read("tmp/my notes.md"), s.read("tmp/café.md")), ("scratch\n".into(), "scratch\n".into()));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac95b_sync_fills_a_current_store_s_empty_raw_gitkeep_and_commits_it() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("raw/.gitkeep", "");
    commit_unchecked(&s);
    let n = count(&s);
    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 0 template action(s), 1 file(s), 0 untracked\nstore already stamped v24\n"
    );
    assert_eq!(count(&s), n + 1);
    assert_eq!(s.read("raw/.gitkeep"), GITKEEP);
    assert_eq!(s.git(&["show", "--textconv", "HEAD:raw/.gitkeep"]).ok().stdout, GITKEEP, "the commit holds the fill");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the store is clean");
}

fn with_config(toml: &str) -> Sandbox {
    let s = Sandbox::new();
    s.committed_store();
    s.write("pinax.toml", toml);
    commit_unchecked(&s);
    s
}

const WITH_UI: &str = "# mine\n[ui]\n# tabs\norder = [\"today\"]\n\n# rest\n[quiet]\nfocus = 5\n";

#[test]
fn ac118d_sync_removes_the_ui_table_and_nothing_else_in_its_mechanical_commit() {
    let s = with_config(WITH_UI);
    let before = count(&s);
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), "# mine\n# rest\n[quiet]\nfocus = 5\n");
    assert_eq!(count(&s), before + 1);
    assert!(s.git(&["log", "-1", "--format=%B"]).ok().stdout.contains(TRAILER.trim_start()));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    let again = sync(&s, &[]).ok();
    assert!(again.stdout.contains("nothing to do"), "{}", again.stdout);
    assert_eq!(count(&s), before + 1);
}

#[test]
fn ac118d_a_dotted_line_goes_alone() {
    let s = with_config("# a\nui.order = [\n  \"today\",\n] # why\n\n# b\n[quiet]\nfocus = 5\n");
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), "# a\n\n# b\n[quiet]\nfocus = 5\n");
}

#[test]
fn ac118d_a_dry_run_names_the_step_and_changes_nothing() {
    let s = with_config(WITH_UI);
    let before = whole(&s);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains("  clear    pinax.toml (ui, no setting)\n"), "{plan}");
    assert_eq!(whole(&s), before);
}

#[test]
fn ac118d_an_uncommitted_page_commits_first_then_the_store_syncs() {
    let s = with_config(WITH_UI);
    s.write("projects/later.md", &fm("Later", "project", "active", &[], ""));
    s.pinax(&["commit", "projects/later.md"]).ok();
    sync(&s, &[]).ok();
    assert!(!s.read("pinax.toml").contains("[ui]"));
}

#[test]
fn ac118d_a_pinax_toml_that_is_no_toml_is_left_as_it_is() {
    let broken = "[ui]\norder = [\n";
    let s = with_config(broken);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(!plan.contains("clear"), "{plan}");
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), broken);
    let said = s.pinax(&["config", "--check"]).code(1).stderr;
    assert!(said.contains("error: pinax.toml:2:"), "{said}");
}

fn told(s: &Sandbox, table: &str) -> String {
    format!("{}: delete [stores.\"{}\".{table}", s.local_toml().display(), s.store().display())
}

#[test]
fn ac118f_sync_changes_no_local_toml_and_names_what_to_delete_there() {
    let s = with_config("[ui]\norder = []\n[quiet]\nfocus = 5\n");
    let store = s.store().display().to_string();
    let local = format!(
        "[stores.\"{store}\".session]\nagent = [\"codex\"]\n[stores.\"{store}\".ui]\norder = []\nhide = []\n\
         [stores.\"{store}\".notify]\nenabled = false\n"
    );
    s.write_local(&local);
    let session = format!("{}] and the `agent` under it", told(&s, "session"));
    let ui = format!("{}] and the `order`, `hide` under it", told(&s, "ui"));
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains(&session) && plan.contains(&ui), "{plan}");
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.contains(&session) && run.stdout.contains(&ui), "{}", run.stdout);
    assert_eq!(std::fs::read_to_string(s.local_toml()).expect("local.toml"), local);
    assert_eq!(s.read("pinax.toml"), "[quiet]\nfocus = 5\n", "it goes on");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "and commits");
    s.write_local(&format!("[stores.\"{store}\".notify]\nenabled = false\n"));
    let run = sync(&s, &[]).ok();
    assert!(!run.stdout.contains("delete") && !run.stderr.contains("no setting"), "{}{}", run.stdout, run.stderr);
}

#[test]
fn ac118f_a_dotted_or_inline_name_is_named_as_no_header() {
    let s = with_config("[quiet]\nfocus = 5\n");
    let store = s.store().display().to_string();
    s.write_local(&format!("[stores.\"{store}\"]\nui.order = []\nsession = {{ agent = [\"codex\"] }}\n"));
    let run = sync(&s, &["--dry-run"]).ok();
    for (name, key) in [("ui", "order"), ("session", "agent")] {
        let said = format!("delete `{name}` and the `{key}` under it from [stores.\"{store}\"]");
        assert!(run.stdout.contains(&said), "{}", run.stdout);
    }
}

#[test]
fn ac118f_another_store_s_table_is_not_named() {
    let s = with_config("[quiet]\nfocus = 5\n");
    s.write_local("[stores.\"/elsewhere\".session]\nagent = [\"codex\"]\n");
    let run = sync(&s, &[]).ok();
    assert!(!run.stdout.contains("delete") && !run.stderr.contains("no setting"), "{}{}", run.stdout, run.stderr);
}

const BRAIN_LOCAL: &str = ".config/brain/local.toml";

const BRAIN_NOTIFY: &str = ".local/state/brain/notify.json";

fn plant_brain_s_files(s: &Sandbox) {
    let table = format!("[stores.\"{}\".notify]\nenabled = false\n", s.store().display());
    for (rel, text) in [(BRAIN_LOCAL, table.as_str()), (BRAIN_NOTIFY, "{\"schema\": 1, \"stores\": {}}\n")] {
        let path = s.home().join(rel);
        fs::create_dir_all(path.parent().expect("a parent")).expect("setting up the test: its folder");
        fs::write(path, text).expect("setting up the test: a file of brain's in the home");
    }
}

#[test]
fn ac119a_a_store_stamped_by_brain_version_alone_is_refreshed_as_one_never_stamped_and_adopted_by_nothing() {
    let s = Sandbox::new();
    s.committed_store();
    plant_brain_s_files(&s);
    let toml = "[quiet]\nfocus = 5\n";
    s.write("brain.toml", toml);
    s.write(".brain-version", "22\n");
    s.git(&["rm", "-q", "-f", ".pinax-version", "CLAUDE.md", "pinax.toml"]).set_up();
    commit_unchecked(&s);
    let claude_and_toml = "  create   CLAUDE.md\n  create   pinax.toml\n";
    assert_eq!(
        sync(&s, &["--dry-run"]).ok().stdout,
        format!("pinax sync (dry run, v? → v24):\n{claude_and_toml}{THEN}")
    );
    let n = count(&s);
    let run = sync(&s, &[]).code(1);
    let refreshed = "committed mechanical refresh: 2 template action(s), 2 file(s), 0 untracked\n";
    assert_eq!(run.stdout, format!("{refreshed}{ASK_THE_PERSON}"), "its new pinax.toml says nothing of reports");
    assert_eq!(run.said(), [NOT_STAMPED, UNSTAMPED]);
    assert_eq!(count(&s), n + 1, "the refresh alone");
    assert_eq!(s.git(&["log", "-1", "--format=%s"]).ok().stdout, "pinax sync: mechanical refresh (v? → v24)\n");
    assert_eq!((s.read("brain.toml").as_str(), s.read(".brain-version").as_str()), (toml, "22\n"), "left as they were");
    assert!(!s.read("pinax.toml").contains("\nfocus = 5\n"), "the scaffold, not brain.toml's settings");
    assert!(!s.store().join(".pinax-version").exists());
}

#[test]
fn ac119a_a_current_store_s_sync_names_no_file_of_brain_s_in_the_store_or_the_home() {
    let s = Sandbox::new();
    s.committed_store();
    plant_brain_s_files(&s);
    s.write("brain.toml", "no toml [\n");
    s.write(".brain-version", "22\n");
    commit_unchecked(&s);
    let homes = |s: &Sandbox| [BRAIN_LOCAL, BRAIN_NOTIFY].map(|rel| fs::read(s.home().join(rel)).expect("still there"));
    let before = (snapshot(&s), homes(&s));
    let plan = sync(&s, &["--dry-run"]).ok();
    assert_eq!(
        plan.stdout,
        format!("pinax sync (dry run, v24 → v24):\n  noop     template files all present and current\n{THEN}")
    );
    let run = sync(&s, &[]).ok();
    assert_eq!(run.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
    assert_eq!((plan.said(), run.said()), (Vec::<&str>::new(), Vec::<&str>::new()));
    assert_eq!((snapshot(&s), homes(&s)), before);
}

#[test]
fn ac119a_no_command_reads_brain_s_configuration_or_its_files_in_the_home() {
    let s = Sandbox::new();
    s.committed_store();
    fs::remove_file(s.store().join("pinax.toml")).expect("setting up the test: no pinax.toml");
    let said = |s: &Sandbox| {
        [
            &["config", "--json"][..],
            &["config", "--check"],
            &["check"],
            &["health"],
            &["day", "--json"],
            &["notify", "--status"],
            &["version"],
            &["where"],
        ]
        .map(|args| {
            let run = s.pinax(args);
            (args, run.code, run.stdout, run.stderr)
        })
    };
    let before = said(&s);
    plant_brain_s_files(&s);
    s.write("brain.toml", "[quiet]\nfocus = 5\n");
    assert_eq!(said(&s), before);
}

#[test]
fn ac119b_the_sync_of_an_adopted_store_that_is_current_finds_nothing_to_do() {
    let s = Sandbox::new();
    s.adopted_store();
    let before = whole(&s);
    let run = sync(&s, &[]).ok();
    assert_eq!(run.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(whole(&s), before);
    assert_eq!(s.read("PERSONAL.md"), BRAIN_PERSONAL, "sync replaces no PERSONAL.md");
}

#[test]
fn ac162e_what_a_sync_commits_is_sent() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.bare_remote();
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh"), "{}", run.stdout);
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    assert_eq!(s.remote_head(), head, "sent by Pinax, with no hook after the commit");
    assert_eq!(run.said(), Vec::<&str>::new(), "a push that goes through says nothing");
}

#[test]
fn ac131i_sync_removes_the_tasks_timeout_and_nothing_else() {
    let s =
        with_config("[tasks]\nowed_tag = \"owed\"\n# mine\ntimeout_seconds = 3 # x\n# more\nwaiting_tag = \"wait\"\n");
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains("  clear    pinax.toml (tasks.timeout_seconds, no setting)\n"), "{plan}");
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), "[tasks]\nowed_tag = \"owed\"\n# mine\n# more\nwaiting_tag = \"wait\"\n");

    let s = with_config("tasks = { owed_tag = \"owed\", timeout_seconds = 3 }\n");
    sync(&s, &[]).ok();
    let left = s.read("pinax.toml");
    assert!(left.contains("owed_tag = \"owed\"") && !left.contains("timeout_seconds"), "{left}");
}

fn message(s: &Sandbox, rev: &str) -> String {
    s.git(&["log", "-1", "--format=%B", rev]).ok().stdout.trim_end().to_owned()
}

#[test]
fn ac182b_sync_renames_no_field_and_makes_one_commit() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let person = fm("Pat Doe", "resource", "active", &["person"], "dstask_tag: pat\n");
    let series = series_page("Leads", &["pat-doe"], "dstask_tag: leads\n");
    s.write("resources/pat-doe.md", &person);
    s.write("resources/n-0000a1.md", &series);
    s.commit_all_past_the_gate("resources: 2 files");
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains("  replace  AGENTS.md\n") && !plan.contains("rename"), "{plan}");
    let before = count(&s);
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh: 1 template action(s), "), "{}", run.stdout);
    assert_eq!(count(&s), before + 1);
    assert_eq!(message(&s, "HEAD"), format!("pinax sync: mechanical refresh (v24 → v24){TRAILER}"));
    let files = s.git(&["show", "--format=", "--name-only", "HEAD"]).ok().stdout;
    assert_eq!(files.lines().collect::<Vec<_>>(), ["AGENTS.md", "log.md"]);
    assert_eq!((s.read("resources/pat-doe.md"), s.read("resources/n-0000a1.md")), (person, series));
}

#[test]
fn ac182c_the_person_pages_commit_of_a_store_s_history_is_sent_and_leaves_the_sync_nothing_to_do() {
    let s = Sandbox::new();
    s.committed_store();
    s.bare_remote();
    for versions in ["v23 → v23", "v? → v23"] {
        for trailer in [TRAILER, ""] {
            s.commit_past_hooks(&format!("pinax sync: the person pages' task tag ({versions}){trailer}"));
        }
    }
    let (sent, head) = (s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned());
    let line = format!("refs/heads/main {head} refs/heads/main {sent}\n");
    let remote = s.root().join("remote.git").display().to_string();
    let run = s.pinax_with_input(&["check", "--pre-push", "origin", &remote], &line).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    let run = sync(&s, &[]).ok();
    assert_eq!(run.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
}

#[test]
fn ac212a_a_store_made_by_an_older_cli_has_the_rule_file_of_a_round_once_synced_and_the_row_that_leads_there() {
    let s = Sandbox::new();
    s.committed_store();
    let round = ".agents/rules/consolidate.md";
    let made = s.tree().get(round).cloned();
    assert!(made.is_some(), "a store that is made has it");
    let row = |s: &Sandbox| s.read("AGENTS.md").lines().any(|line| line.ends_with("| `consolidate.md` |"));
    fs::remove_file(s.store().join(round)).expect("the rule file removed");
    let agents = s.read("AGENTS.md");
    let older: Vec<&str> = agents.lines().filter(|line| !line.contains("consolidate.md")).collect();
    s.write("AGENTS.md", &(older.join("\n") + "\n"));
    commit_unchecked(&s);
    assert!(!row(&s));

    let planned = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(planned.contains(&format!("  create   {round}\n")), "{planned}");
    sync(&s, &[]).ok();
    assert_eq!(s.tree().get(round).cloned(), made);
    assert!(row(&s) && tracked(&s).contains(&round.to_owned()));
}

#[test]
fn ac227b_a_sync_records_which_pinax_it_was_in_its_commit_and_once() {
    let s = Sandbox::new();
    s.committed_store();
    let records: [(&str, Option<String>, &str); 5] = [
        ("none", None, "create"),
        ("an older version's", Some("version = \"0.0.1\"\nsource = 2999-01-01T00:00:00Z\n".to_owned()), "replace"),
        ("an older build's", Some(format!("version = \"{VERSION}\"\nsource = 2020-01-01T00:00:00Z\n")), "replace"),
        ("one of a build with no date", Some(format!("version = \"{VERSION}\"\n")), "replace"),
        ("one that cannot be read", Some("no record [\n".to_owned()), "replace"),
    ];
    for (which, record, action) in records {
        match record {
            Some(text) => s.write(SYNCED, &text),
            None => drop(fs::remove_file(s.store().join(SYNCED))),
        }
        commit_unchecked(&s);
        let plan = sync(&s, &["--dry-run"]).ok().stdout;
        let planned = format!("pinax sync (dry run, v24 → v24):\n  {action:8} .pinax-synced\n{THEN}");
        assert!(plan.starts_with(&planned), "{which}: {plan}");
        let n = count(&s);
        let run = sync(&s, &[]).ok();
        assert!(run.stdout.starts_with("committed mechanical refresh: 1 template action(s), 1 file(s)"), "{which}");
        assert_eq!(count(&s), n + 1, "{which}: one commit");
        let committed = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
        assert_eq!(committed.lines().collect::<Vec<_>>(), [SYNCED, "log.md"], "{which}");
        let kept = s.read(SYNCED);
        let source = SOURCE.map(|date| format!("source = {date}\n")).unwrap_or_default();
        assert!(kept.starts_with(&format!("version = \"{VERSION}\"\n{source}")), "{which}: {kept}");
        assert_eq!(kept.matches("source").count(), SOURCE.iter().count(), "{which}: {kept}");
        let before = snapshot(&s);
        let another_day = s.pinax_with_env(&["sync"], "PINAX_NOW", "2027-03-04").ok();
        assert_eq!(another_day.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n", "{which}");
        let again = sync(&s, &[]).ok();
        assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n", "{which}");
        assert_eq!(snapshot(&s), before, "{which}: written once");
    }
}

#[test]
fn ac227c_a_store_synced_by_a_newer_pinax_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("AGENTS.md", "# The manual of a newer Pinax\n");
    for (version, source) in NEWER {
        s.synced_by(version, source);
        commit_unchecked(&s);
        let before = snapshot(&s);
        for args in [&[][..], &["--dry-run"]] {
            let run = sync(&s, args).code(1);
            assert_eq!(run.said(), [format!("pinax: {PINAX_BEHIND}")], "{version} of {source}, {args:?}");
            assert_eq!(run.stdout, "", "{version} of {source}, {args:?}");
            assert_eq!(snapshot(&s), before, "{version} of {source}, {args:?}");
        }
    }
}

#[test]
fn ac227d_a_sync_that_only_records_the_pinax_or_creates_a_file_names_none_of_the_owner_s() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
    let changes: [(&str, &dyn Fn()); 2] = [
        ("replace  .pinax-synced", &|| s.synced_by("0.0.1", "2026-01-01T00:00:00Z")),
        ("create   CLAUDE.md", &|| fs::remove_file(s.store().join("CLAUDE.md")).expect("a file of the manual removed")),
    ];
    for (step, change) in changes {
        change();
        commit_unchecked(&s);
        let plan = sync(&s, &["--dry-run"]).ok().stdout;
        assert!(plan.contains(step) && !plan.contains(TO_CHECK), "{step}: {plan}");
        let run = sync(&s, &[]).ok().stdout;
        assert!(run.starts_with("committed ") && !run.contains(TO_CHECK), "{step}: {run}");
    }
    s.write("CLAUDE.md", "# An older manual\n");
    commit_unchecked(&s);
    assert!(sync(&s, &[]).ok().stdout.ends_with(&format!("{TO_CHECK}  PERSONAL.md\n")), "the manual replaced");
}

#[test]
fn ac227d_a_personal_md_the_owner_wrote_nothing_in_is_not_named() {
    let s = Sandbox::new();
    s.committed_store();
    let template = s.read("PERSONAL.md");
    let mine = format!("{template}\nSearch with rg.\n");
    let states = [(" \n", false), (template.as_str(), false), (BRAIN_PERSONAL, false), (mine.as_str(), true)];
    for (personal, is_named) in states {
        s.write("PERSONAL.md", personal);
        s.write("CLAUDE.md", "# An older manual\n");
        commit_unchecked(&s);
        for args in [&["--dry-run"][..], &[]] {
            let said = sync(&s, args).ok().stdout;
            assert_eq!(said.ends_with(&format!("\n{TO_CHECK}  PERSONAL.md\n")), is_named, "{personal:?}: {said}");
            assert_eq!(said.contains(TO_CHECK), is_named, "{personal:?}: {said}");
        }
    }
}

#[test]
fn ac227d_the_owner_s_own_file_is_named_when_git_ignores_it() {
    let s = Sandbox::new();
    s.committed_store();
    s.write(".git/info/exclude", "CLAUDE.local.md\n.claude/settings.local.json\n");
    s.write("CLAUDE.local.md", "Search with rg.\n");
    s.write(".claude/settings.local.json", "{}\n");
    s.write("CLAUDE.md", "# An older manual\n");
    commit_unchecked(&s);
    for args in [&["--dry-run"][..], &[]] {
        let said = sync(&s, args).ok().stdout;
        assert!(said.ends_with(&format!("\n{TO_CHECK}  CLAUDE.local.md\n")), "{args:?}: {said}");
    }
}

const TO_CHECK: &str = "check against the new manual:\n";

const AGENTS_FILES: [&str; 5] = [
    ".agents/skills/mine/SKILL.md",
    ".claude/commands/tidy.md",
    ".claude/settings.json",
    "CLAUDE.local.md",
    "GEMINI.md",
];

#[test]
fn ac227d_a_sync_that_changes_the_manual_ends_with_the_owner_s_files_for_agents() {
    let s = Sandbox::new();
    s.committed_store();
    let changes: [&dyn Fn(); 2] = [&|| s.write("CLAUDE.md", "# An older manual\n"), &|| {
        s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    }];
    for file in AGENTS_FILES {
        s.write(file, "a line of mine\n");
    }
    s.write("projects/agents.md", &fm("Agents", "project", "planned", &[], ""));
    for (personal, last) in [(None, ""), (Some("# Personal\n\nSearch with rg.\n"), "  PERSONAL.md\n")] {
        if let Some(text) = personal {
            s.write("PERSONAL.md", text);
        }
        let named: String = AGENTS_FILES.iter().map(|file| format!("  {file}\n")).collect();
        let end = format!("\n{TO_CHECK}{named}{last}");
        for change in changes {
            change();
            commit_unchecked(&s);
            for args in [&["--dry-run"][..], &[]] {
                let run = sync(&s, args).ok();
                assert!(run.stdout.ends_with(&end), "{args:?}: {}", run.stdout);
            }
            assert!(!sync(&s, &[]).ok().stdout.contains(TO_CHECK), "the manual is as it was");
        }
    }
}

#[test]
fn ac227d_the_owner_s_files_are_named_last_and_only_when_there_are_any_and_the_manual_changed() {
    let s = Sandbox::new();
    older_manual_store(&s);
    for args in [&["--dry-run"][..], &[]] {
        assert!(!sync(&s, args).ok().stdout.contains(TO_CHECK), "{args:?}: the owner wrote nothing for agents");
    }
    s.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
    fs::remove_file(s.store().join("workspaces.md")).expect("a page of the scaffold removed");
    commit_unchecked(&s);
    for args in [&["--dry-run"][..], &[]] {
        assert!(!sync(&s, args).ok().stdout.contains(TO_CHECK), "{args:?}: no file of the manual changed");
    }
    s.write("AGENTS.md", "# An older manual\n");
    commit_unchecked(&s);
    s.write_local(&format!("[stores.\"{}\".ui]\norder = []\n", s.store().display()));
    for args in [&["--dry-run"][..], &[]] {
        let run = sync(&s, args).ok();
        assert!(run.stdout.contains("delete by hand: "), "{args:?}: {}", run.stdout);
        assert!(run.stdout.ends_with(&format!("\n{TO_CHECK}  PERSONAL.md\n")), "{args:?}: {}", run.stdout);
    }
}

#[track_caller]
fn tells(s: &Sandbox, expected: &str, when: &str) {
    let before = snapshot(s);
    for _ in 0..2 {
        let plan = sync(s, &["--dry-run"]).ok().stdout;
        assert!(plan.ends_with(&format!("{THEN}{expected}")), "{when}: {plan}");
        assert_eq!(snapshot(s), before, "{when}: a dry run marks none as told");
    }
    let run = sync(s, &[]).ok().stdout;
    assert!(run.ends_with(&format!("store already stamped v24\n{expected}")), "{when}: {run}");
    let again = sync(s, &[]).ok().stdout;
    assert_eq!(again, "mechanical phase: nothing to do\nstore already stamped v24\n", "{when}: told once");
}

#[test]
fn ac228a_a_sync_ends_with_each_new_or_changed_thing_the_store_was_not_told_newest_first_and_once() {
    let s = Sandbox::new();
    s.committed_store();
    let news = news();
    assert!(news.len() > 2, "{news:?}");
    let others = news.iter().enumerate().filter(|(at, _)| at % 2 == 1).map(|(_, note)| note);
    let states: [(&str, Vec<&Note>); 3] = [
        ("told nothing", Vec::new()),
        ("told every other one", others.collect()),
        ("told all but the last", news[..news.len() - 1].iter().collect()),
    ];
    for (when, was_told) in states {
        s.was_told(was_told.iter().copied());
        commit_unchecked(&s);
        tells(&s, &news_told(news.iter().filter(|note| !was_told.contains(note))), when);
        let mut kept = s.told_by_name();
        let mut all: Vec<_> = news.iter().map(|note| note.name.clone()).collect();
        kept.sort();
        all.sort();
        assert_eq!(kept, all, "{when}: by the notes' own names, which a release does not change");
        let committed = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
        assert_eq!(committed.lines().collect::<Vec<_>>(), [SYNCED, "log.md"], "{when}: kept in the sync's commit");
    }
}

#[test]
fn ac228a_what_is_fixed_gone_or_internal_is_not_told_and_with_nothing_new_there_is_no_heading() {
    let s = Sandbox::new();
    s.committed_store();
    let untold: Vec<Note> = every_note().into_iter().filter(|note| !note.is_of(&["new", "changed"])).collect();
    s.was_told([]);
    commit_unchecked(&s);
    let said = sync(&s, &[]).ok().stdout;
    assert!(said.contains(NEWS), "{said}");
    for note in untold {
        assert!(!said.contains(&note.line), "{}: {said}", note.name);
    }
    s.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
    s.write("CLAUDE.md", "# An older manual\n");
    commit_unchecked(&s);
    for args in [&["--dry-run"][..], &[]] {
        let said = sync(&s, args).ok().stdout;
        assert!(said.ends_with(&format!("{TO_CHECK}  PERSONAL.md\n")) && !said.contains(NEWS), "{args:?}: {said}");
    }
    s.write("CLAUDE.md", "# An older manual\n");
    s.was_told([]);
    commit_unchecked(&s);
    let end = format!("{TO_CHECK}  PERSONAL.md\n{}", news_told(&news()));
    for args in [&["--dry-run"][..], &[]] {
        let said = sync(&s, args).ok().stdout;
        assert!(said.ends_with(&end), "{args:?}: what is new comes last: {said}");
    }
}

#[test]
fn ac228a_a_sync_that_is_refused_tells_nothing_and_marks_none_as_told() {
    let s = Sandbox::new();
    s.committed_store();
    s.was_told([]);
    commit_unchecked(&s);
    s.write("PERSONAL.md", "# Not committed\n");
    let refused = sync(&s, &[]).code(1);
    assert!(!format!("{}{}", refused.stdout, refused.stderr).contains(NEWS), "{}", refused.stdout);
    commit_unchecked(&s);
    let refuse = refusing_git(&s, "");
    let refused = s.pinax_with_env(&["sync"], "PINAX_GIT", &refuse).code(1);
    let said = format!("{}{}", refused.stdout, refused.stderr);
    assert!(said.contains("refused by the gate") && !said.contains(NEWS), "the commit is refused: {said}");
    assert_eq!(s.told_by_name(), Vec::<String>::new());
    tells(&s, &news_told(&news()), "once it is not refused");
}

#[test]
fn ac228a_a_store_never_stamped_is_told_what_is_new_by_the_sync_that_records_it() {
    let s = Sandbox::new();
    s.committed_store();
    s.was_told([]);
    fs::remove_file(s.store().join(".pinax-version")).expect("the stamp removed");
    commit_unchecked(&s);
    let run = sync(&s, &[]).code(1);
    assert!(run.stdout.ends_with(&news_told(&news())), "{}", run.stdout);
    assert_eq!(s.told_by_name().len(), news().len());
}

#[test]
fn ac228b_of_two_ways_to_get_it_the_one_without_nix_is_told_by_a_pinax_that_nix_did_not_build() {
    let s = Sandbox::new();
    s.committed_store();
    let all = news();
    s.was_told([]);
    commit_unchecked(&s);
    let said = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(said.ends_with(&news_told(&all)), "{said}");
    let of = |note: &Note, is_nix: bool| note.ways.iter().find(|way| way.with_nix == Some(is_nix)).cloned();
    let both: Vec<_> = all.iter().filter_map(|note| Some((of(note, true)?, of(note, false)?))).collect();
    assert!(!both.is_empty(), "a note says it both ways");
    for (with, without) in both {
        assert!(said.contains(&format!("\n  {}: {}\n", without.does, without.says)), "{said}");
        assert!(!said.contains(&with.says) && !said.contains("Nix:"), "{said}");
    }
    for note in &all {
        let fits = note.ways.iter().filter(|way| way.with_nix != Some(true)).count();
        assert!(fits <= 1, "{}: one way for one person", note.name);
    }
}

#[test]
fn ac228d_a_store_no_pinax_with_this_synced_is_told_what_the_running_version_brought_alone() {
    let brought: Vec<Note> = news().into_iter().filter(Note::is_of_the_running_version).collect();
    let records: [(&str, Option<String>); 3] = [
        ("no record", None),
        ("one with no notes", Some(format!("version = \"{VERSION}\"\nsource = 2020-01-01T00:00:00Z\n"))),
        ("an older version's", Some("version = \"0.0.1\"\n".to_owned())),
    ];
    for (which, record) in records {
        let s = Sandbox::new();
        s.committed_store();
        match record {
            Some(text) => s.write(SYNCED, &text),
            None => fs::remove_file(s.store().join(SYNCED)).expect("the record removed"),
        }
        commit_unchecked(&s);
        let said = sync(&s, &["--dry-run"]).ok().stdout;
        for older in news().iter().filter(|note| !note.is_of_the_running_version()) {
            assert!(!said.contains(&older.line), "{which}: {} came before: {said}", older.name);
        }
        tells(&s, &news_told(&brought), which);
        assert_eq!(s.told_by_name().len(), news().len(), "{which}: those of the releases before are not told later");
    }
}

const HELD: &str = "\n## Milestones\n\n- [x] 2026-12-20 — Begun\n- [ ] 2027-01-31 — Report sent\n- [ ] Somewhen\n";

fn of_work(title: &str, kind: &str, body: &str) -> String {
    fm(title, kind, "active", &[], "") + body
}

fn dated(s: &Sandbox) -> serde_json::Value {
    s.pinax(&["activity", "--json"]).ok().json()["pages"].clone()
}

#[test]
fn ac264e_a_sync_gives_the_milestones_there_are_their_codes_once_in_its_own_commit() {
    let s = Sandbox::new();
    s.committed_store();
    let one = "\n## Milestones\n\n- [ ] 2027-03-01 — Afloat\n";
    s.write("projects/a.md", &of_work("A", "project", HELD));
    s.write("goals/b.md", &of_work("B", "goal", one));
    s.write("projects/none.md", &of_work("None", "project", "\nWords.\n"));
    s.write("resources/r.md", &of_work("R", "resource", HELD));
    s.pinax(&["reindex"]).ok();
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("projects: 4 files");
    let (was, dates) = (["projects/a.md", "goals/b.md", "resources/r.md"].map(|path| s.read(path)), dated(&s));
    let before = snapshot(&s);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    let codes: Vec<&str> = plan.lines().filter(|line| line.starts_with("  codes ")).collect();
    assert_eq!(codes, ["  codes    goals/b.md (1 milestones)", "  codes    projects/a.md (3 milestones)"], "{plan}");
    let steps: Vec<&str> = plan.lines().skip(1).take_while(|line| !line.starts_with("  then: ")).collect();
    let nothing = "  noop     template files all present and current";
    assert_eq!(steps, [&[nothing][..], &codes].concat(), "the codes are all there is to do: {plan}");
    assert_eq!(snapshot(&s), before, "the dry run changed the store");

    let n = count(&s);
    let said = sync(&s, &[]).ok().stdout;
    let made =
        "committed mechanical refresh: 0 template action(s), 2 file(s), 0 untracked\nstore already stamped v24\n";
    assert_eq!(said, made);
    assert_eq!(count(&s), n + 1, "in the one commit of its refresh");
    let message = s.git(&["log", "-1", "--format=%B"]).ok().stdout;
    assert_eq!(message.trim_end(), format!("pinax sync: mechanical refresh (v24 → v24){TRAILER}"));
    for (path, was, given) in [("projects/a.md", &was[0], 3), ("goals/b.md", &was[1], 1)] {
        let now = s.read(path);
        assert_eq!(&without_codes(&now), was, "the codes alone, and `updated` as it was: {path}");
        assert_eq!(codes_in(&now).len(), given, "{path}: {now}");
        assert_eq!(s.git(&["show", "--textconv", &format!("HEAD:{path}")]).ok().stdout, now, "{path}");
    }
    assert_eq!(s.read("resources/r.md"), was[2], "a page of no work");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(dated(&s), dates, "the activity of each page stays");

    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    assert_eq!(sync(&s, &[]).ok().stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    assert!(!sync(&s, &["--dry-run"]).ok().stdout.contains("  codes "), "once");
}

#[test]
fn ac264e_a_page_the_sync_brings_to_its_form_and_gives_codes_has_both_and_what_the_gate_only_warned_of_stops_none() {
    let s = Sandbox::new();
    s.committed_store();
    let warned = "\n## Milestones\n\n- [ ] 2027-1-31 — Report sent\n- [ ] STO-1 is Done\n";
    s.write("projects/a.md", &of_work("A", "project", warned).replace("status: active", "status: todo"));
    s.pinax(&["reindex"]).ok();
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("projects: 1 file");
    let warnings = |s: &Sandbox| s.pinax(&["check"]).warnings().into_iter().map(str::to_owned).collect::<Vec<_>>();
    let before = warnings(&s);
    assert_eq!(before.len(), 2, "{before:?}");
    sync(&s, &[]).ok();
    let now = s.read("projects/a.md");
    assert!(now.contains("\nstatus: planned\n"), "{now}");
    assert_eq!(codes_in(&now).len(), 2, "{now}");
    assert_eq!(warnings(&s), before, "as it was warned of before, its code no part of the line");
}

const OPEN: &str = "open/aaaaaaaa-0000-4000-8000-000000000001.toml";

const DONE: &str = "done/bbbbbbbb-0000-4000-8000-000000000002.toml";

const LATER: &str = "open/cccccccc-0000-4000-8000-000000000003.toml";

const RING: &str = "text = \"Ring the notary\"\nstate = \"open\"\n";

const SENT: &str =
    "# by hand\nnotes = \"À la main\"\ntext   = \"Send the rota\"\nstate = \"open\"\ndone = 2026-01-05T10:00:00Z";

const ROPE: &str = "text = \"Buy a rope\"\nstate = \"open\"\n";

fn of_before(s: &Sandbox) {
    s.committed_store();
    s.keeps_on_the_branch(&[(OPEN, Some(RING)), (DONE, Some(SENT))]);
    s.is_of_23();
}

fn sends_the_branch(s: &Sandbox, dir: &Path) {
    s.git_in(dir, &["push", "-q", "--no-verify", "origin", TASKS_BRANCH]).ok();
}

fn sent_before(s: &Sandbox) {
    of_before(s);
    s.bare_remote();
    sends_the_branch(s, &s.store());
}

fn tip_in(s: &Sandbox, dir: &Path) -> Option<String> {
    let run = s.git_in(dir, &["rev-parse", "-q", "--verify", &format!("refs/heads/{TASKS_BRANCH}")]);
    (run.code == 0).then(|| run.stdout.trim().to_owned())
}

fn tip_on_origin(s: &Sandbox) -> Option<String> {
    tip_in(s, &s.root().join("remote.git"))
}

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

#[track_caller]
fn nothing_of_the_branch_is_left_in(s: &Sandbox, dir: &Path, of_the_folder: &Path) {
    assert_eq!(tip_in(s, dir), None, "the branch");
    assert!(!s.branch_folder_of(dir).exists(), "its folder");
    assert!(!of_the_folder.exists(), "its key, in git's part of the folder");
}

#[test]
fn ac261d_ac261f_a_sync_moves_the_tasks_and_the_stamp_in_one_commit_and_the_branch_its_folder_and_its_key_go() {
    let s = Sandbox::new();
    of_before(&s);
    let (before, of_the_folder) = (head(&s), s.git_dir_of(&s.branch_folder()));
    let planned = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(planned.starts_with("pinax sync (dry run, v23 → v24):\n"), "{planned}");
    assert!(planned.contains("\n  move     pinax-tasks → tasks/\n"), "{planned}");
    assert!(planned.contains("\n  stamp    .pinax-version\n"), "{planned}");
    assert_eq!((head(&s), tip_in(&s, &s.store()).is_some(), s.committed_tasks()), (before.clone(), true, Vec::new()));

    let run = sync(&s, &[]).ok();
    assert!(run.stdout.contains("moved 2 task(s) to tasks/\n"), "{}", run.stdout);
    assert!(run.stdout.contains("store stamped v24\n"), "{}", run.stdout);
    assert_eq!(s.git(&["rev-parse", "HEAD~1"]).ok().stdout.trim(), before, "one commit");
    assert!(message(&s, "HEAD").starts_with("pinax sync: mechanical refresh (v23 → v24)\n"), "{}", message(&s, "HEAD"));
    let files = s.git(&["show", "--format=", "--name-only", "HEAD"]).ok().stdout;
    let moved = [format!("tasks/{DONE}"), format!("tasks/{OPEN}")];
    assert_eq!(files.lines().collect::<Vec<_>>(), [".pinax-version", "log.md", &moved[0], &moved[1]]);
    for (at, bytes) in moved.iter().zip([SENT, RING]) {
        assert_eq!(s.read(at), bytes);
        assert!(s.blob(&format!("HEAD:{at}")).starts_with(CRYPT_HEADER), "{at}");
    }
    assert_eq!(
        (s.read(".pinax-version").as_str(), s.git(&["status", "--porcelain"]).ok().stdout),
        ("24\n", String::new())
    );
    assert!(!s.read("log.md").contains("task"), "{}", s.read("log.md"));
    nothing_of_the_branch_is_left_in(&s, &s.store(), &of_the_folder);
    assert_eq!(s.pinax(&["task", "list"]).ok().stdout, "task:aaaaaaaa  Ring the notary\n");
    assert_eq!(s.kept_task("bbbbbbbb-0000-4000-8000-000000000002")["notes"], "À la main");
    let again = sync(&s, &[]).ok();
    assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
}

#[test]
fn ac261d_a_store_with_no_tasks_is_stamped_alone() {
    let s = Sandbox::new();
    s.committed_store();
    s.is_of_23();
    let before = head(&s);
    let planned = sync(&s, &["--dry-run"]).ok().stdout;
    assert_eq!(planned, format!("pinax sync (dry run, v23 → v24):\n  stamp    .pinax-version\n{THEN}"));
    let run = sync(&s, &[]).ok();
    assert!(!run.stdout.contains("task") && run.stdout.contains("store stamped v24\n"), "{}", run.stdout);
    assert_eq!(s.git(&["rev-parse", "HEAD~1"]).ok().stdout.trim(), before);
    assert_eq!(message(&s, "HEAD"), format!("pinax sync: mechanical refresh (v23 → v24){TRAILER}"));
    assert_eq!(s.git(&["show", "--format=", "--name-only", "HEAD"]).ok().stdout, ".pinax-version\nlog.md\n");
    assert_eq!(s.read(".pinax-version"), "24\n");
    assert_eq!(s.pinax(&["task", "list"]).ok().stdout, "no open tasks\n");
}

#[test]
fn ac261d_a_store_whose_folder_is_gone_or_whose_tasks_are_on_origin_alone_has_them_moved() {
    for is_here in [true, false] {
        let s = Sandbox::new();
        sent_before(&s);
        let folder = s.branch_folder();
        s.git(&["worktree", "remove", "--force", folder.to_str().expect("UTF-8")]).ok();
        if !is_here {
            s.git(&["branch", "-q", "-D", TASKS_BRANCH]).ok();
        }
        sync(&s, &[]).ok();
        assert_eq!((s.read(&format!("tasks/{OPEN}")), s.read(&format!("tasks/{DONE}"))), (RING.into(), SENT.into()));
        assert_eq!((tip_in(&s, &s.store()), tip_on_origin(&s)), (None, None), "{is_here}");
    }
}

#[test]
fn ac261d_what_another_machine_sent_and_what_was_not_sent_here_are_moved_together() {
    let s = Sandbox::new();
    sent_before(&s);
    let clone = s.other_machine();
    s.keeps_on_the_branch_of(&clone, &[(LATER, Some(ROPE))]);
    sends_the_branch(&s, &clone);
    let changed = RING.replace("notary", "bank");
    s.keeps_on_the_branch(&[(OPEN, Some(&changed))]);
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.contains("moved 3 task(s) to tasks/\n"), "{}", run.stdout);
    assert_eq!(s.committed_tasks(), [DONE, OPEN, LATER]);
    assert_eq!((s.read(&format!("tasks/{OPEN}")), s.read(&format!("tasks/{LATER}"))), (changed, ROPE.to_owned()));
    assert_eq!((tip_in(&s, &s.store()), tip_on_origin(&s)), (None, None));
    assert_eq!(s.remote_head(), head(&s));
}

fn git_that_writes(s: &Sandbox, task: &str, does: &str) -> String {
    let (at, ran, program) = (s.store().join("tasks").join(task), s.root().join("ran"), s.root().join("others"));
    let script = format!(
        "#!/bin/sh\nat='{}'\nif [ -f \"$at\" ] && [ ! -e '{ran}' ]; then : > '{ran}'; {does}; fi\nexec git \"$@\"\n",
        at.display(),
        ran = ran.display()
    );
    fs::write(&program, script).expect("the program");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("executable");
    program.display().to_string()
}

fn each_has_one_more(s: &Sandbox) {
    s.bare_remote();
    sends_the_branch(s, &s.store());
    let clone = s.other_machine();
    s.keeps_on_the_branch_of(&clone, &[(LATER, Some(ROPE))]);
    sends_the_branch(s, &clone);
    s.keeps_on_the_branch(&[(&LATER.replace("open", "done").replace('c', "d"), Some(SENT))]);
}

fn both_changed(s: &Sandbox) {
    s.bare_remote();
    sends_the_branch(s, &s.store());
    let clone = s.other_machine();
    s.keeps_on_the_branch_of(&clone, &[(OPEN, Some(&RING.replace("notary", "port")))]);
    sends_the_branch(s, &clone);
    s.keeps_on_the_branch(&[(OPEN, Some(&RING.replace("notary", "bank")))]);
}

type Stopping = (&'static str, fn(&Sandbox) -> Option<String>, &'static [&'static str]);

#[test]
fn ac261e_a_move_that_is_stopped_changes_nothing_and_says_what_stopped_it() {
    let cases: [Stopping; 11] = [
        (
            "the folder tasks holds a file",
            |s| {
                s.write("tasks/notes.md", "# Mine\n");
                commit_unchecked(s);
                None
            },
            &["tasks/notes.md"],
        ),
        (
            "the folder tasks holds a file git does not see",
            |s| {
                s.write("tasks/open/mine.toml", "text = \"mine\"\n");
                let exclude = s.store().join(".git/info/exclude");
                fs::write(exclude, "tasks/\n").expect("what git leaves out");
                None
            },
            &["tasks/open/mine.toml"],
        ),
        (
            "both branches changed one task",
            |s| {
                both_changed(s);
                None
            },
            &["cannot be joined", TASKS_BRANCH],
        ),
        ("git refuses the commit", |s| Some(refusing_git(s, "")), &["refused by the gate"]),
        (
            "git refuses the commit of what both branches had",
            |s| {
                each_has_one_more(s);
                Some(refusing_git(s, ""))
            },
            &["refused by the gate"],
        ),
        ("a task has other bytes", |s| Some(git_that_writes(s, OPEN, "echo '# theirs' >> \"$at\"")), &[OPEN]),
        ("a task is not there", |s| Some(git_that_writes(s, OPEN, "rm \"$at\"")), &[OPEN]),
        ("a finished one has other bytes", |s| Some(git_that_writes(s, DONE, "echo '#' >> \"$at\"")), &[DONE]),
        ("a finished one is not there", |s| Some(git_that_writes(s, DONE, "rm \"$at\"")), &[DONE]),
        (
            "a task is there twice",
            |s| {
                s.keeps_on_the_branch(&[(&OPEN.replace("open", "done"), Some(RING))]);
                None
            },
            &["aaaaaaaa-0000-4000-8000-000000000001", "twice"],
        ),
        (
            "a change no command made is in the branch's folder",
            |s| {
                fs::write(s.branch_folder().join(OPEN), ROPE).expect("a change by hand");
                None
            },
            &["holds changes no command made"],
        ),
    ];
    for (why, plants, says) in cases {
        let s = Sandbox::new();
        of_before(&s);
        let git = plants(&s);
        let as_it_is = |s: &Sandbox| {
            let held = [OPEN, DONE].map(|at| fs::read(s.branch_folder().join(at)).expect("the task, where it was"));
            let on_origin = s.root().join("remote.git").exists().then(|| tip_on_origin(s));
            (whole(s), tip_in(s, &s.store()), on_origin, held)
        };
        let before = as_it_is(&s);
        let env: Vec<(&str, &str)> = git.iter().map(|git| ("PINAX_GIT", git.as_str())).collect();
        let run = s.pinax_env(&env, &["sync"]).code(1);
        for word in says {
            assert!(run.stderr.contains(word), "{why}: {word:?} in {}", run.stderr);
        }
        assert_eq!(as_it_is(&s), before, "{why}");
        assert!(s.pinax(&["task", "list"]).code(1).stderr.contains("wait to be moved"), "{why}");
    }
}

#[test]
fn ac261f_the_branch_on_origin_goes_once_the_move_is_there_and_never_before() {
    let s = Sandbox::new();
    sent_before(&s);
    let tip = tip_on_origin(&s);
    assert!(tip.is_some());
    for n in 1..=2 {
        let run = s.pinax_env(&[("PINAX_HOOK_PUSH", "defer")], &["sync"]).ok();
        assert_eq!(tip_on_origin(&s), tip, "{n}: the move is not on origin: {}", run.stdout);
        assert_eq!(tip_in(&s, &s.store()), None, "{n}");
    }
    s.git(&["push", "-q", "origin", "main"]).ok();
    let run = sync(&s, &[]).ok();
    assert_eq!(tip_on_origin(&s), None, "{}{}", run.stdout, run.stderr);
    assert_eq!(s.remote_head(), head(&s));
    let again = sync(&s, &[]).ok();
    assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
}

#[test]
fn ac261f_a_sync_that_sends_the_move_deletes_the_branch_on_origin_and_one_that_cannot_reach_it_leaves_it_to_the_next() {
    for is_reached in [true, false] {
        let s = Sandbox::new();
        sent_before(&s);
        let (remote, away) = (s.root().join("remote.git"), s.root().join("away.git"));
        if !is_reached {
            fs::rename(&remote, &away).expect("the remote gone");
            sync(&s, &[]).ok();
            assert_eq!(tip_in(&s, &s.store()), None, "what is here goes");
            fs::rename(&away, &remote).expect("the remote back");
            assert!(tip_on_origin(&s).is_some());
        }
        sync(&s, &[]).ok();
        assert_eq!((tip_on_origin(&s), s.remote_head()), (None, head(&s)), "{is_reached}");
        assert_eq!(s.committed_tasks(), [DONE, OPEN], "{is_reached}");
    }
}

#[test]
fn ac261f_a_push_that_origin_refused_leaves_the_branch_there_though_origin_answers() {
    for is_moved_on in [true, false] {
        let s = Sandbox::new();
        sent_before(&s);
        if is_moved_on {
            s.push_from(&s.other_machine(), "log.md", "# Log\n\n- 2026-01-14 — theirs\n", "log");
        } else {
            let takes_no_page = s.root().join("remote.git/hooks/update");
            fs::create_dir_all(takes_no_page.parent().expect("a folder")).expect("origin's hooks");
            fs::write(&takes_no_page, "#!/bin/sh\n[ \"$1\" != refs/heads/main ]\n").expect("origin's hook");
            fs::set_permissions(&takes_no_page, fs::Permissions::from_mode(0o755)).expect("executable");
        }
        let (tip, main) = (tip_on_origin(&s), s.remote_head());
        for n in 1..=2 {
            let run = sync(&s, &[]).ok();
            let said = if is_moved_on { "not pushed" } else { "the push failed" };
            assert!(run.stderr.contains(said), "{is_moved_on} {n}: {}", run.stderr);
            assert_eq!((tip_on_origin(&s), s.remote_head()), (tip.clone(), main.clone()), "{is_moved_on} {n}");
            assert_eq!((tip_in(&s, &s.store()), s.committed_tasks()), (None, vec![DONE.into(), OPEN.into()]));
        }
    }
}

#[test]
fn ac261f_the_move_is_found_on_origin_under_later_commits_and_rebased_over_another_machine_s() {
    let s = Sandbox::new();
    sent_before(&s);
    let (remote, away) = (s.root().join("remote.git"), s.root().join("away.git"));
    fs::rename(&remote, &away).expect("the remote gone");
    sync(&s, &[]).ok();
    fs::rename(&away, &remote).expect("the remote back");
    assert_eq!(s.pinax(&["task", "add", "Buy a rope"]).ok().said(), Vec::<&str>::new());
    assert!(s.remote_head() == head(&s) && tip_on_origin(&s).is_some(), "a task alone deletes no branch");
    sync(&s, &[]).ok();
    assert_eq!(tip_on_origin(&s), None);

    let s = Sandbox::new();
    sent_before(&s);
    s.push_from(&s.other_machine(), "projects/theirs.md", "# Theirs\n", "projects: 1 file");
    let run = sync(&s, &[]).ok();
    assert!(run.stderr.contains("rebased"), "{}", run.stderr);
    assert_eq!((tip_on_origin(&s), s.remote_head()), (None, head(&s)));
    assert_eq!(s.committed_tasks(), [DONE, OPEN]);
}

#[test]
fn ac261f_a_branch_that_holds_no_task_goes_as_one_that_does() {
    let s = Sandbox::new();
    s.committed_store();
    s.keeps_on_the_branch(&[(OPEN, Some(RING))]);
    s.keeps_on_the_branch(&[(OPEN, None)]);
    s.is_of_23();
    let of_the_folder = s.git_dir_of(&s.branch_folder());
    let run = sync(&s, &[]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    assert!(!run.stdout.contains("task(s)"), "{}", run.stdout);
    assert_eq!(s.read(".pinax-version"), "24\n");
    assert_eq!(s.committed_tasks(), Vec::<String>::new());
    nothing_of_the_branch_is_left_in(&s, &s.store(), &of_the_folder);
}

fn elsewhere(s: &Sandbox) -> (PathBuf, PathBuf) {
    sent_before(s);
    let clone = s.other_machine();
    s.git_in(&clone, &["config", "pinax.fixedClockCommits", "true"]).set_up();
    s.git_in(&clone, &["config", "--unset", "core.hooksPath"]).ok();
    on(s, &clone, &["hooks", "--install"]).ok();
    let folder = s.branch_checked_out_at(&clone);
    (clone, s.git_dir_of(&folder))
}

fn on(s: &Sandbox, dir: &Path, args: &[&str]) -> Run {
    s.pinax_env(&[("PINAX_DIR", dir.to_str().expect("UTF-8"))], args)
}

#[track_caller]
fn shows(s: &Sandbox, said: &str, words: &[&str]) {
    let ways: Vec<&str> = said.split('`').filter(|words| words.starts_with("git -C ")).collect();
    let [way] = ways[..] else { panic!("one command that shows them: {said}") };
    let shown = s.shell(way, &[]).ok().stdout;
    assert_eq!(shown.lines().filter(|line| line.starts_with("commit ")).count(), words.len(), "{way}: {shown}");
    for word in words {
        assert!(shown.contains(word), "{way}: {word:?} in {shown}");
    }
}

#[test]
fn ac261g_a_clone_of_a_store_moved_elsewhere_loses_its_own_branch_folder_and_key_at_its_next_sync() {
    for is_behind in [false, true] {
        let s = Sandbox::new();
        let (clone, of_the_folder) = elsewhere(&s);
        if is_behind {
            s.keeps_on_the_branch(&[(LATER, Some(ROPE))]);
            sends_the_branch(&s, &s.store());
        }
        sync(&s, &[]).ok();
        assert_eq!(tip_on_origin(&s), None);
        s.git_in(&clone, &["pull", "-q", "origin", "main"]).ok();
        let run = on(&s, &clone, &["sync"]).ok();
        assert_eq!(run.said(), Vec::<&str>::new(), "{is_behind}");
        nothing_of_the_branch_is_left_in(&s, &clone, &of_the_folder);
        let listed = on(&s, &clone, &["task", "list"]).ok().stdout;
        assert!(listed.contains("Ring the notary") && listed.contains("Buy a rope") == is_behind, "{listed}");
        let again = on(&s, &clone, &["sync"]).ok();
        assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
    }
}

#[test]
fn ac261g_a_clone_that_did_not_take_the_move_in_yet_takes_it_in_and_makes_no_second_one() {
    let s = Sandbox::new();
    let (clone, of_the_folder) = elsewhere(&s);
    sync(&s, &[]).ok();
    let moved = head(&s);
    on(&s, &clone, &["sync"]).ok();
    assert_eq!(s.git_in(&clone, &["rev-parse", "HEAD"]).ok().stdout.trim(), moved, "the move there is");
    assert_eq!(s.remote_head(), moved);
    nothing_of_the_branch_is_left_in(&s, &clone, &of_the_folder);
    assert_eq!(on(&s, &clone, &["task", "list"]).ok().stdout, "task:aaaaaaaa  Ring the notary\n");
}

#[test]
fn ac261h_a_lock_of_a_clone_that_took_the_move_in_and_was_not_synced_leaves_no_task_readable() {
    let s = Sandbox::new();
    let (clone, of_the_folder) = elsewhere(&s);
    sync(&s, &[]).ok();
    s.git_in(&clone, &["pull", "-q", "origin", "main"]).ok();
    assert!(s.branch_folder_of(&clone).join(OPEN).exists());
    on(&s, &clone, &["encrypt", "--lock"]).ok();
    assert!(!s.branch_folder_of(&clone).exists() && !of_the_folder.exists(), "the folder and its key");
    assert!(fs::read(clone.join("tasks").join(OPEN)).expect("the task").starts_with(CRYPT_HEADER));
}

#[test]
fn ac261g_a_branch_here_with_changes_the_move_did_not_have_is_left_and_the_sync_says_how_many_and_what_shows_them() {
    let s = Sandbox::new();
    let (clone, of_the_folder) = elsewhere(&s);
    s.keeps_on_the_branch_of(&clone, &[(LATER, Some(ROPE))]);
    let tip = s.keeps_on_the_branch_of(&clone, &[(OPEN, Some(&RING.replace("notary", "bank")))]);
    sync(&s, &[]).ok();
    s.git_in(&clone, &["pull", "-q", "origin", "main"]).ok();
    for n in 1..=2 {
        let run = on(&s, &clone, &["sync"]).ok();
        assert!(run.stderr.contains("2 change(s) of tasks that the move did not have"), "{n}: {}", run.stderr);
        shows(&s, &run.stderr, &["Buy a rope", "Ring the bank"]);
        assert_eq!(tip_in(&s, &clone), Some(tip.clone()), "{n}");
        assert!(
            !s.branch_folder_of(&clone).exists() && !of_the_folder.exists(),
            "{n}: what a lock would leave readable"
        );
    }
    let listed = on(&s, &clone, &["task", "list"]).ok().stdout;
    assert_eq!(listed, "task:aaaaaaaa  Ring the notary\n");
}

#[test]
fn ac261g_a_branch_on_origin_with_changes_the_move_did_not_have_is_left_and_the_sync_says_so() {
    let s = Sandbox::new();
    let (clone, _) = elsewhere(&s);
    s.pinax_env(&[("PINAX_HOOK_PUSH", "defer")], &["sync"]).ok();
    let tip = s.keeps_on_the_branch_of(&clone, &[(LATER, Some(ROPE))]);
    sends_the_branch(&s, &clone);
    s.git(&["push", "-q", "origin", "main"]).ok();
    for n in 1..=2 {
        let run = sync(&s, &[]).ok();
        assert!(run.stderr.contains("1 change(s) of tasks that the move did not have"), "{n}: {}", run.stderr);
        shows(&s, &run.stderr, &["Buy a rope"]);
        assert_eq!(tip_on_origin(&s), Some(tip.clone()), "{n}");
    }
}

#[test]
fn ac261g_a_folder_with_a_change_no_command_made_is_left_with_its_branch_and_said() {
    let s = Sandbox::new();
    let (clone, of_the_folder) = elsewhere(&s);
    let by_hand = s.branch_folder_of(&clone).join(OPEN);
    fs::write(&by_hand, ROPE).expect("a change by hand");
    sync(&s, &[]).ok();
    s.git_in(&clone, &["pull", "-q", "origin", "main"]).ok();
    let run = on(&s, &clone, &["sync"]).ok();
    assert!(run.stderr.contains("holds changes no command made, not committed"), "{}", run.stderr);
    assert_eq!(fs::read_to_string(&by_hand).expect("what was written by hand"), ROPE);
    assert!(tip_in(&s, &clone).is_some() && of_the_folder.exists());
}

#[test]
fn ac261d_the_tasks_of_a_store_never_stamped_wait_and_are_moved_and_a_stamp_by_hand_is_refused_until_then() {
    let s = Sandbox::new();
    s.committed_store();
    s.keeps_on_the_branch(&[(OPEN, Some(RING)), (DONE, Some(SENT))]);
    s.git(&["rm", "-q", ".pinax-version"]).set_up();
    s.commit_past_hooks("store: 1 file");
    for args in [&["task", "list"][..], &["task", "add", "a"], &["version", "--stamp"]] {
        let said = s.pinax(args).code(1).stderr;
        assert!(said.contains("wait to be moved") && said.contains("`pinax sync`"), "{args:?}: {said}");
    }
    assert!(!s.store().join("tasks").exists() && !s.store().join(".pinax-version").exists());
    let run = sync(&s, &[]).code(1);
    assert!(run.stdout.ends_with("moved 2 task(s) to tasks/\n"), "{}", run.stdout);
    assert_eq!(run.said(), [NOT_STAMPED, UNSTAMPED], "and nothing of a change the move did not have");
    assert_eq!((s.read(&format!("tasks/{OPEN}")), s.read(&format!("tasks/{DONE}"))), (RING.into(), SENT.into()));
    assert_eq!((tip_in(&s, &s.store()), s.branch_folder().exists()), (None, false));
    assert_eq!(s.pinax(&["task", "list"]).ok().stdout, "task:aaaaaaaa  Ring the notary\n");
    s.pinax(&["version", "--stamp"]).ok();
    assert_eq!(sync(&s, &[]).ok().stdout, "mechanical phase: nothing to do\nstore already stamped v24\n");
}

#[test]
fn ac261g_a_clone_that_does_not_have_what_was_moved_says_that_it_cannot_tell_and_counts_nothing() {
    let s = Sandbox::new();
    let (clone, of_the_folder) = elsewhere(&s);
    s.keeps_on_the_branch(&[(LATER, Some(ROPE))]);
    sends_the_branch(&s, &s.store());
    sync(&s, &[]).ok();
    s.git_in(&clone, &["pull", "-q", "origin", "main"]).ok();
    let (remote, away) = (s.root().join("remote.git"), s.root().join("away.git"));
    fs::rename(&remote, &away).expect("the remote gone");
    let run = on(&s, &clone, &["sync"]).ok();
    assert!(!run.stderr.contains("change(s) of tasks"), "{}", run.stderr);
    assert!(run.stderr.contains("cannot be told"), "{}", run.stderr);
    assert!(!run.stderr.contains("branch -D"), "no word of how to lose what may not be moved: {}", run.stderr);
    assert!(tip_in(&s, &clone).is_some(), "it is left");
    fs::rename(&away, &remote).expect("the remote back");
    assert_eq!(on(&s, &clone, &["sync"]).ok().said(), Vec::<&str>::new());
    nothing_of_the_branch_is_left_in(&s, &clone, &of_the_folder);
}

#[test]
fn ac261g_a_sync_that_is_refused_takes_in_nothing_of_a_move_made_elsewhere() {
    for (says, is_so) in [
        (
            "commit gate not installed",
            (|s, dir| {
                fs::remove_file(dir.join(".git/hooks/pre-commit")).expect("the pre-commit hook removed");
                s.git_in(dir, &["status", "--porcelain"]).ok()
            }) as fn(&Sandbox, &Path) -> Run,
        ),
        ("AGENTS.md", |s, dir| {
            fs::write(dir.join("AGENTS.md"), "half written\n").expect("a change");
            s.git_in(dir, &["status", "--porcelain"]).ok()
        }),
    ] {
        let s = Sandbox::new();
        let (clone, _) = elsewhere(&s);
        sync(&s, &[]).ok();
        is_so(&s, &clone);
        let at = |s: &Sandbox| s.git_in(&clone, &["rev-parse", "HEAD"]).ok().stdout;
        let before = at(&s);
        let run = on(&s, &clone, &["sync"]).code(1);
        assert!(run.stderr.contains(says) && !run.stderr.contains("cannot be taken in"), "{}", run.stderr);
        assert_eq!(at(&s), before, "{says}");
    }
}

#[test]
fn ac261g_a_page_that_came_with_a_move_made_elsewhere_is_given_codes_as_it_was_sent() {
    let s = Sandbox::new();
    let (clone, of_the_folder) = elsewhere(&s);
    sync(&s, &[]).ok();
    let page = of_work("A", "project", HELD);
    s.write("projects/a.md", &page);
    s.git(&["add", "projects/a.md"]).set_up();
    s.commit_past_hooks("projects: 1 file");
    s.git(&["push", "-q", "origin", "HEAD"]).ok();
    let run = on(&s, &clone, &["sync"]).ok();
    assert!(!run.stdout.contains("moved"), "{}", run.stdout);
    let now = fs::read_to_string(clone.join("projects/a.md")).expect("the page");
    assert_eq!((without_codes(&now), codes_in(&now).len()), (page, 3));
    nothing_of_the_branch_is_left_in(&s, &clone, &of_the_folder);
}

#[test]
fn ac261g_what_a_clone_never_sent_is_counted_though_the_other_computer_moved_what_it_never_sent_either() {
    let s = Sandbox::new();
    let (clone, _) = elsewhere(&s);
    s.keeps_on_the_branch(&[(OPEN, Some(&RING.replace("notary", "port")))]);
    let tip = s.keeps_on_the_branch_of(&clone, &[(LATER, Some(ROPE))]);
    sync(&s, &[]).ok();
    s.git_in(&clone, &["pull", "-q", "origin", "main"]).ok();
    for n in 1..=2 {
        let run = on(&s, &clone, &["sync"]).ok();
        assert!(run.stderr.contains("1 change(s) of tasks that the move did not have"), "{n}: {}", run.stderr);
        shows(&s, &run.stderr, &["Buy a rope"]);
        assert_eq!(tip_in(&s, &clone), Some(tip.clone()), "{n}");
    }
}

const ASKS: &str = "Should agents write down what goes wrong with Pinax? They stay in this store, and nothing is sent. \
                    [y/N] ";

const ASK_THE_PERSON: &str = "ask the person: should agents write down what goes wrong with Pinax? They stay in this store, and nothing is \
     sent.\n  yes: pinax report --on\n  no: pinax report --off\n";

#[test]
fn ac275e_with_nobody_to_ask_a_sync_ends_with_what_to_ask_the_person_until_they_answered() {
    for (flag, wanted) in [("--on", "true"), ("--off", "false")] {
        let s = Sandbox::new();
        s.committed_store();
        s.wants_reports(None);
        let config = s.read("pinax.toml");
        for args in [&["--dry-run"][..], &[], &[]] {
            let said = sync(&s, args).ok().stdout;
            assert_eq!(said.ends_with(&format!("\n{ASK_THE_PERSON}")), args.is_empty(), "{args:?}: {said}");
            assert_eq!(said.contains("pinax report"), args.is_empty(), "{args:?}: {said}");
            assert_eq!(s.read("pinax.toml"), config, "{args:?}: nobody answered");
        }
        s.was_told([]);
        s.write("AGENTS.md", "# An older manual\n");
        s.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
        commit_unchecked(&s);
        let said = sync(&s, &[]).ok().stdout;
        let last = format!("{TO_CHECK}  PERSONAL.md\n{}{ASK_THE_PERSON}", news_told(&news()));
        assert!(said.ends_with(&last), "after all the rest: {said}");
        s.pinax(&["report", flag]).ok();
        assert!(s.read("pinax.toml").ends_with(&format!("[reports]\nwanted = {wanted}\n")));
        let again = sync(&s, &[]).ok().stdout;
        assert_eq!(again, "mechanical phase: nothing to do\nstore already stamped v24\n", "{flag}: answered");
    }
}

#[test]
fn ac275e_at_a_terminal_a_sync_that_is_done_asks_and_keeps_the_answer_in_a_commit_of_its_own() {
    let s = Sandbox::new().with_hc();
    s.committed_store();
    for (answer, says, wanted) in [("y", "reports are on", true), ("", "reports are off", false)] {
        s.wants_reports(None);
        s.write("AGENTS.md", "# An older manual\n");
        commit_unchecked(&s);
        let (before, config) = (count(&s), s.read("pinax.toml"));
        let run = s.pinax_at_a_terminal(&["sync"], &[answer]).ok();
        assert!(run.stdout.starts_with("committed mechanical refresh: 1 template action(s)"), "{}", run.stdout);
        assert!(run.stdout.ends_with(&format!("\n{ASKS}{says}\n")), "{answer:?}: {}", run.stdout);
        assert!(!run.stdout.contains(ASK_THE_PERSON), "{answer:?}: {}", run.stdout);
        assert_eq!(count(&s), before + 2, "{answer:?}: the sync's commit, then the answer's");
        assert_eq!(s.git(&["log", "-1", "--format=%s"]).ok().stdout, "store: 1 file\n");
        assert_eq!(s.git(&["show", "--format=", "--name-only", "HEAD"]).ok().stdout, "pinax.toml\n");
        assert_eq!(
            s.read("pinax.toml"),
            format!("{config}\n[reports]\nwanted = {wanted}\n"),
            "{answer:?}: the rest is kept"
        );
        let again = s.pinax_at_a_terminal(&["sync"], &["y"]).ok();
        assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v24\n", "{answer:?}");
    }
    let nothing = "mechanical phase: nothing to do\nstore already stamped v24\n";
    for (answer, says) in [("YES", "reports are on"), ("yess", "reports are off")] {
        s.wants_reports(None);
        let run = s.pinax_at_a_terminal(&["sync"], &[answer]).ok();
        assert_eq!(run.stdout, format!("{nothing}{ASKS}{says}\n"), "with nothing to sync it asks too");
    }
    s.wants_reports(None);
    let before = snapshot(&s);
    let run = s.pinax_at_a_terminal(&["sync", "--dry-run"], &["y"]).ok();
    assert!(run.stdout.ends_with(THEN), "{}", run.stdout);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac275e_a_sync_that_is_refused_asks_nothing() {
    let s = Sandbox::new().with_hc();
    s.committed_store();
    s.wants_reports(None);
    s.write("PERSONAL.md", "# Not committed\n");
    let run = sync(&s, &[]).code(1);
    assert!(!format!("{}{}", run.stdout, run.stderr).contains("pinax report"), "{}{}", run.stdout, run.stderr);
    let before = snapshot(&s);
    let run = s.pinax_at_a_terminal(&["sync"], &["y"]).code(1);
    let said = format!("{}{}", run.stdout, run.stderr);
    assert!(!said.contains("write down what goes wrong") && !said.contains("reports are"), "{said}");
    assert_eq!(snapshot(&s), before);
}
