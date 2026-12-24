//! `pinax sync` adopting a brain v22 store as a Pinax v23 store (no brain behaviour: brain never adopted a store; the
//! forms it reads are brain's, renamed by the glossary's table, and the sync it runs is `cmd_sync`, brain.py
//! 13763–14156).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::{
    BRAIN_GITATTRIBUTES, BRAIN_PERSONAL, GITATTRIBUTES, GITKEEP, HOOKS, Sandbox, fm, git_crypt, resolved,
};

const BEGIN: &str = "<!-- BEGIN generated: run `pinax reindex` — hand edits here are overwritten -->";
const BRAIN_BEGIN: &str = "<!-- BEGIN generated: run `brain reindex` — hand edits here are overwritten -->";
const SUBJECT: &str = "pinax sync: adopt brain v22 (v22 → v23)";
const THEN: &str = "  then: normalize, reindex, untrack newly-ignored, commit with the stamp as one adoption commit\n";
const HOOKS_STEP: &str =
    "  hooks    pre-commit, commit-msg, pre-push, post-commit (pinax's shims in place of brain's)\n";
const FILTER_STEP: &str = "  filter   git-crypt (re-pointed at this machine's)\n";
const CACHE_STEP: &str = "  cache    .git/pinax/ (the activity cache, rebuilt; .git/brain/ left as it is)\n";
const DIRTY: &str = "pinax: store has uncommitted changes — commit yours first (pinax commit) so the sync commits stay \
                     tight and revertible; if they belong to another session, wait for it to commit:";

/// What a brain store's manual held as Pinax's before the test made it brain's: the files sync puts back.
struct Manual {
    agents: String,
    claude: String,
}

/// Brain's git-crypt: a link to the one on PATH, at `brain-bin/git-crypt` under the sandbox's root, as brain's package
/// named a git-crypt of its own.
fn brain_git_crypt(s: &Sandbox) -> PathBuf {
    let link = s.root().join("brain-bin").join("git-crypt");
    if !link.exists() {
        fs::create_dir_all(link.parent().expect("a parent")).expect("brain's bin");
        std::os::unix::fs::symlink(git_crypt(), &link).expect("brain's git-crypt");
    }
    link
}

/// Commits every change on `date` past the hooks: what brain's own commits left in history.
fn brain_commit(s: &Sandbox, date: &str, message: &str) {
    s.git(&["add", "-A"]).set_up();
    s.git_on(date, &["-c", "core.hooksPath=/dev/null", "commit", "-q", "--no-verify", "-m", message]).set_up();
}

/// Makes the store's path a brain v22 store, as brain left one: a committed Pinax store (`committed_store`) given
/// brain's files (`brain.toml`, `.brain-version` 22, brain's `.gitattributes`, a manual naming brain, index.md's
/// region opened by brain's marker) in history, brain's hook shims, its git-crypt filter pointed at brain's
/// git-crypt, and brain's activity cache in `.git/brain/`, none in `.git/pinax/`. Pinax's manual, which sync puts
/// back.
fn brain_store(s: &Sandbox) -> Manual {
    s.committed_store();
    let manual = Manual { agents: s.read("AGENTS.md"), claude: s.read("CLAUDE.md") };
    s.git(&["mv", "pinax.toml", "brain.toml"]).set_up();
    s.git(&["rm", "-q", ".pinax-version"]).set_up();
    s.write(".brain-version", "22\n");
    s.write(".gitattributes", BRAIN_GITATTRIBUTES);
    s.write("AGENTS.md", &manual.agents.replace("pinax", "brain"));
    s.write("CLAUDE.md", &manual.claude.replace("pinax", "brain"));
    for rel in ["index.md", "mocs/meetings.md"] {
        let text = s.read(rel);
        assert!(text.contains(BEGIN), "the new store's {rel} has a generated region");
        s.write(rel, &text.replace(BEGIN, BRAIN_BEGIN));
    }
    // brain's history: one commit whose message the gate generated, as every one it let through was
    s.git(&["add", "-A"]).set_up();
    s.git_on(
        "2026-01-02",
        &["-c", "core.hooksPath=/dev/null", "commit", "--amend", "-q", "--no-verify", "-m", "store: 40 files"],
    )
    .set_up();
    for name in HOOKS {
        let shim = format!("#!/bin/sh\n# brain-hook {name} v1\nexec brain hook {name} \"$@\"\n");
        let path = s.hooks_dir().join(name);
        fs::write(&path, shim).expect("brain's shim");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("executable");
    }
    let brain_gc = brain_git_crypt(s);
    for (key, verb) in [
        ("filter.git-crypt.clean", "clean"),
        ("filter.git-crypt.smudge", "smudge"),
        ("diff.git-crypt.textconv", "diff"),
    ] {
        s.git(&["config", key, &format!("{} {verb}", brain_gc.display())]).set_up();
    }
    let git_dir = s.store().join(".git");
    fs::create_dir_all(git_dir.join("brain")).expect(".git/brain");
    fs::write(git_dir.join("brain/activity-v2.json"), "{\"brain\": true}\n").expect("brain's cache");
    let _ = fs::remove_dir_all(git_dir.join("pinax"));
    manual
}

/// Everything an adoption could change: HEAD, the working tree's files, git's account of the tree, the hooks, the
/// git-crypt filter, and what `.git/pinax/` and `.git/brain/` hold.
fn snapshot(s: &Sandbox) -> Vec<String> {
    let mut out = vec![
        s.git(&["rev-parse", "HEAD"]).ok().stdout,
        format!("{:?}", s.tree()),
        s.git(&["status", "--porcelain", "-z", "--untracked-files=all"]).ok().stdout,
        s.git(&["config", "--get-regexp", "git-crypt"]).stdout,
    ];
    for name in HOOKS {
        out.push(fs::read_to_string(s.hooks_dir().join(name)).unwrap_or_default());
    }
    for dir in ["pinax", "brain"] {
        let dir = s.store().join(".git").join(dir);
        let mut held: Vec<String> = walkdir::WalkDir::new(&dir)
            .into_iter()
            .filter_map(Result::ok)
            .map(|e| format!("{} {:?}", e.path().display(), fs::read(e.path()).ok()))
            .collect();
        held.sort();
        out.extend(held);
    }
    out
}

fn count(s: &Sandbox) -> usize {
    s.git(&["rev-list", "--count", "HEAD"]).ok().stdout.trim().parse().expect("a count")
}

fn real(p: &Path) -> PathBuf {
    fs::canonicalize(p).expect("a path that exists")
}

/// Brain's local.toml on this machine (`~/.config/brain/local.toml`).
fn brain_local(s: &Sandbox) -> PathBuf {
    s.home().join(".config/brain/local.toml")
}

/// Brain's notify state on this machine (`~/.local/state/brain/notify.json`).
fn brain_notify(s: &Sandbox) -> PathBuf {
    s.home().join(".local/state/brain/notify.json")
}

fn pinax_notify(s: &Sandbox) -> PathBuf {
    s.home().join(".local/state/pinax/notify.json")
}

fn put(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("its folder");
    fs::write(path, text).expect("written");
}

fn dry_run(s: &Sandbox) -> String {
    s.pinax(&["sync", "--dry-run"]).ok().stdout
}

#[test]
fn ac2a_ac2c_sync_adopts_a_brain_store_s_files_hooks_filter_and_cache_in_one_mechanical_commit() {
    let s = Sandbox::new();
    let manual = brain_store(&s);
    let toml = s.read("brain.toml");
    let before = count(&s);
    let run = s.pinax(&["sync"]).ok();
    assert_eq!(count(&s), before + 1, "one commit");
    let message = s.git(&["log", "-1", "--format=%B"]).ok().stdout;
    assert_eq!(message.trim_end(), format!("{SUBJECT}\n\nPinax-Mechanical: true"));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the store is clean");
    let tree = s.git(&["ls-tree", "--name-only", "HEAD"]).ok().stdout;
    let names: Vec<&str> = tree.lines().collect();
    for (name, held) in
        [(".pinax-version", true), ("pinax.toml", true), (".brain-version", false), ("brain.toml", false)]
    {
        assert_eq!(names.contains(&name), held, "{name} in HEAD:\n{tree}");
    }
    assert!(
        s.read("log.md").contains("\n- 2026-01-15 — pinax sync: adopt brain v22, v22 → v23\n"),
        "{}",
        s.read("log.md")
    );
    let hooks = real(&s.hooks_dir());
    assert_eq!(
        run.stdout,
        format!(
            "committed adoption of brain v22: 10 step(s), 9 file(s), 0 untracked\ngit-crypt filter → {}\ninstalled \
             pre-commit, commit-msg, pre-push, post-commit in {}\nstamped v23 — store is current\n",
            git_crypt().display(),
            hooks.display()
        )
    );
    assert!(!s.store().join("brain.toml").exists(), "brain.toml is renamed");
    assert_eq!(s.read("pinax.toml"), toml, "pinax.toml is brain.toml, its bytes kept");
    assert!(!s.store().join(".brain-version").exists(), ".brain-version is renamed");
    assert_eq!(s.read(".pinax-version"), "23\n");
    assert_eq!(s.read(".gitattributes"), GITATTRIBUTES);
    assert_eq!((s.read("AGENTS.md"), s.read("CLAUDE.md")), (manual.agents, manual.claude), "the manual is Pinax's");
    for rel in ["index.md", "mocs/meetings.md"] {
        let text = s.read(rel);
        assert!(text.contains(BEGIN) && !text.contains(BRAIN_BEGIN), "{rel}'s region's marker is Pinax's:\n{text}");
    }
    for name in HOOKS {
        let shim = fs::read_to_string(s.hooks_dir().join(name)).expect("a shim");
        assert!(shim.contains(&format!("# pinax-hook {name} v1\n")), "{name}: {shim}");
    }
    s.pinax(&["hooks", "--check"]).ok();
    for (key, verb) in [
        ("filter.git-crypt.clean", "clean"),
        ("filter.git-crypt.smudge", "smudge"),
        ("diff.git-crypt.textconv", "diff"),
    ] {
        let value = s.git(&["config", key]).ok().stdout;
        assert_eq!(value.trim_end(), format!("{} {verb}", git_crypt().display()), "{key}");
    }
    let git_dir = s.store().join(".git");
    let cache = fs::read_to_string(git_dir.join("pinax/activity-v2.json")).expect("the activity cache in .git/pinax/");
    let cache: serde_json::Value = serde_json::from_str(&cache).expect("the cache is JSON");
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    assert_eq!((&cache["algo"], &cache["head"]), (&serde_json::json!(2), &serde_json::json!(head.trim())), "rebuilt");
    assert_eq!(
        fs::read_to_string(git_dir.join("brain/activity-v2.json")).ok().as_deref(),
        Some("{\"brain\": true}\n"),
        ".git/brain/ is left as it was"
    );
    s.pinax(&["version"]).ok();
    let run = s.pinax(&["sync"]).ok();
    assert_eq!(
        run.stdout, "mechanical phase: nothing to do\nstore already stamped v23\n",
        "a second sync is a Pinax one"
    );
}

#[test]
fn ac2a_the_gate_still_accepts_brain_s_released_blobs_in_history() {
    let s = Sandbox::new();
    brain_store(&s);
    s.pinax(&["sync"]).ok();
    let remote = s.root().join("remote.git");
    let remote = remote.to_str().expect("UTF-8");
    s.git_in(s.root(), &["init", "-q", "--bare", remote]).set_up();
    s.git(&["remote", "add", "origin", remote]).set_up();
    // the whole history is new to the remote: Pinax's pre-push gate reads brain's .gitattributes in it
    s.git(&["push", "-q", "origin", "main"]).ok();
}

#[test]
fn ac2b_the_machine_files_that_move_are_named_each_with_its_remedy() {
    let s = Sandbox::new();
    brain_store(&s);
    let store = s.store();
    put(&brain_local(&s), &format!("[stores.\"{}\".hooks]\nwarm = \"off\"\n", store.display()));
    put(&brain_notify(&s), "{\n  \"schema\": 1,\n  \"stores\": {}\n}\n");
    let (bl, pl, bn, pn) = (brain_local(&s), s.local_toml(), brain_notify(&s), pinax_notify(&s));
    // Pinax's local.toml holds this store's table already (committed_store's warm)
    let local = format!(
        "{}: pinax reads this store's table from {}, which has one already: merge [stores.\"{}\"] into it, then \
         remove it from {}",
        bl.display(),
        pl.display(),
        store.display(),
        bl.display()
    );
    let notify = format!(
        "{}: pinax keeps the notify state in {}: mkdir -p {} && mv {} {}",
        bn.display(),
        pn.display(),
        pn.parent().expect("a parent").display(),
        bn.display(),
        pn.display()
    );
    let plan = dry_run(&s);
    assert!(plan.ends_with(&format!("  machine  {local}\n  machine  {notify}\n{THEN}")), "{plan}");
    let run = s.pinax(&["sync"]).ok();
    assert!(
        run.stdout
            .ends_with(&format!("stamped v23 — store is current\nmove by hand: {local}\nmove by hand: {notify}\n")),
        "{}",
        run.stdout
    );
    assert!(bl.is_file() && bn.is_file() && !pn.exists(), "the machine's files are left where they are");
}

#[test]
fn ac2b_a_remedy_for_each_state_of_pinax_s_files_and_a_table_for_another_store_is_not_named() {
    let s = Sandbox::new();
    brain_store(&s);
    put(&pinax_notify(&s), "{\n  \"schema\": 1,\n  \"stores\": {}\n}\n");
    put(&brain_notify(&s), "{\n  \"schema\": 1,\n  \"stores\": {}\n}\n");
    put(&brain_local(&s), &format!("[stores.\"{}\".hooks]\nwarm = \"off\"\n", s.store().display()));
    fs::remove_file(s.local_toml()).expect("pinax's local.toml removed");
    let (bl, pl, bn) = (brain_local(&s), s.local_toml(), brain_notify(&s));
    let plan = dry_run(&s);
    let local = format!(
        "  machine  {}: pinax reads this store's table from {}: mkdir -p {} && mv {} {}\n",
        bl.display(),
        pl.display(),
        pl.parent().expect("a parent").display(),
        bl.display(),
        pl.display()
    );
    let notify = format!(
        "  machine  {}: pinax keeps the notify state in {}: rm {}\n",
        bn.display(),
        pinax_notify(&s).display(),
        bn.display()
    );
    assert!(plan.ends_with(&format!("{local}{notify}{THEN}")), "{plan}");
    put(&pl, "[stores.\"/elsewhere\".hooks]\nwarm = \"off\"\n");
    let plan = dry_run(&s);
    let local = format!(
        "  machine  {}: pinax reads this store's table from {}: copy [stores.\"{}\"] into it, then remove it from {}\n",
        bl.display(),
        pl.display(),
        s.store().display(),
        bl.display()
    );
    assert!(plan.ends_with(&format!("{local}{notify}{THEN}")), "Pinax's local.toml without the store's table:\n{plan}");
    put(&bl, "[stores.\"/elsewhere\".hooks]\nwarm = \"off\"\n");
    let plan = dry_run(&s);
    assert!(!plan.contains(&bl.display().to_string()), "a table for another store moves nothing:\n{plan}");
}

#[test]
fn ac2c_the_dry_run_lists_every_step_and_changes_nothing() {
    let s = Sandbox::new();
    brain_store(&s);
    let before = snapshot(&s);
    assert_eq!(
        dry_run(&s),
        format!(
            "pinax sync (dry run, adopting brain v22, v22 → v23):\n  rename   brain.toml → pinax.toml\n  rename   \
             .brain-version → .pinax-version\n  fixed    .gitattributes\n  replace  AGENTS.md\n  replace  CLAUDE.md\n  \
             convert  index.md\n  convert  mocs/meetings.md\n{HOOKS_STEP}{FILTER_STEP}{CACHE_STEP}{THEN}"
        )
    );
    assert_eq!(snapshot(&s), before, "the dry run changed the store");
}

#[test]
fn ac2a_brain_s_meet_and_perf_regions_in_pages_are_converted() {
    let s = Sandbox::new();
    brain_store(&s);
    let meet = "<!-- BEGIN generated: brain meet — open dstask tasks for this series on 2026-01-02 -->\n- none\n\
                <!-- END generated -->\n";
    let perf = "<!-- BEGIN generated: brain perf — from 2025-12-01 to 2026-01-02, collected 2026-01-02 -->\n\
                Evidence:\n- none in the window\n<!-- END generated -->\n";
    s.write("resources/m.md", &format!("{}\n## Promises\n{meet}", fm("M", "resource", "active", &[], "")));
    s.write("resources/r.md", &format!("{}\n## Evidence\n{perf}", fm("R", "resource", "active", &[], "")));
    brain_commit(&s, "2026-01-03", "resources: 2 files");
    let plan = dry_run(&s);
    assert!(
        plan.contains("  convert  mocs/meetings.md\n  convert  resources/m.md\n  convert  resources/r.md\n"),
        "{plan}"
    );
    s.pinax(&["sync"]).ok();
    assert!(
        s.read("resources/m.md").ends_with(&meet.replace("brain meet", "pinax meet")),
        "{}",
        s.read("resources/m.md")
    );
    assert!(
        s.read("resources/r.md").ends_with(&perf.replace("brain perf", "pinax perf")),
        "{}",
        s.read("resources/r.md")
    );
}

#[test]
fn ac2c_the_adoption_subject_is_a_mechanical_one() {
    let s = Sandbox::new();
    s.passing_hooks_store();
    s.write("log.md", "# Log\n\n- 2026-01-01 — x\n");
    s.pinax(&["commit", "-m", SUBJECT, "log.md"]).ok();
    let message = s.git(&["log", "-1", "--format=%B"]).ok().stdout;
    assert_eq!(message.trim_end(), format!("{SUBJECT}\n\nPinax-Mechanical: true"), "commit -m marks it mechanical");
}

#[test]
fn ac2d_a_brain_store_below_v22_is_sent_to_brain_sync() {
    let s = Sandbox::new();
    brain_store(&s);
    s.write(".brain-version", "21\n");
    brain_commit(&s, "2026-01-03", "store: 1 file");
    let before = snapshot(&s);
    for args in [&["sync", "--dry-run"][..], &["sync"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(
            run.said(),
            ["pinax: store is v21, and pinax sync starts at v22 — bring it to v22 with `brain sync` first"],
            "{args:?}"
        );
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac2d_a_plain_brain_store_is_refused() {
    let s = Sandbox::new();
    s.git_init();
    s.clean_store();
    s.write(".brain-version", "22\n");
    s.write("brain.toml", "");
    s.write("projects/p.md", &fm("P", "project", "todo", &[], ""));
    s.commit_all("store: 4 files");
    s.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
    let before = snapshot(&s);
    let run = s.pinax(&["sync"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"]
    );
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac2d_a_dirty_brain_store_is_refused_before_anything_changes() {
    let s = Sandbox::new();
    brain_store(&s);
    s.write("mocs/now.md", &format!("{}\nan edit of mine\n", s.read("mocs/now.md")));
    let before = snapshot(&s);
    let run = s.pinax(&["sync"]).code(1);
    assert_eq!(run.said(), [DIRTY, "   M mocs/now.md"]);
    assert_eq!(snapshot(&s), before, "neither the files, the hooks nor the filter changed");
}

#[test]
fn ac2c_a_refused_adoption_commit_puts_the_store_back_as_brain_left_it() {
    let s = Sandbox::new();
    brain_store(&s);
    // brain.toml holds a value the gate refuses once it is the staged pinax.toml
    s.write("brain.toml", "[quiet.focus]\nx = 1\n");
    brain_commit(&s, "2026-01-03", "store: 1 file");
    let before = snapshot(&s);
    let run = s.pinax(&["sync"]).code(1);
    let said = run.said().join("\n");
    assert!(
        said.starts_with(
            "pinax: mechanical commit failed (pre-commit gate?), and the store is as it was; fix what it names, then \
             run `pinax sync` again:\n"
        ),
        "{said}"
    );
    assert_eq!(snapshot(&s), before, "the files, the hooks and the filter are brain's again");
    // and once the owner fixes what the gate named, the adoption runs
    s.write("brain.toml", "# brain's configuration, the defaults kept\n");
    brain_commit(&s, "2026-01-04", "store: 1 file");
    let run = s.pinax(&["sync"]).ok();
    assert!(run.stdout.starts_with("committed adoption of brain v22: "), "{}", run.stdout);
    assert_eq!(s.read(".pinax-version"), "23\n");
}

#[test]
fn ac2e_after_adoption_activity_reads_brain_s_history() {
    let s = Sandbox::new();
    brain_store(&s);
    for slug in ["a", "b", "c"] {
        // made the day they were committed: a page's dates are no later than its history
        let page = fm(&slug.to_uppercase(), "project", "active", &[], "").replace("2026-12-01", "2026-01-05");
        s.write(&format!("projects/{slug}.md"), &page);
    }
    brain_commit(&s, "2026-01-05", "projects: 3 files");
    s.write("projects/c.md", &format!("{}\nwork on c\n", s.read("projects/c.md")));
    brain_commit(&s, "2026-01-08", "projects: 1 file");
    for (slug, date, message) in [
        ("a", "2026-01-09", "brain sync: mechanical refresh (v21 → v22)"),
        ("b", "2026-01-10", "projects: 1 file\n\nBrain-Mechanical: true"),
    ] {
        s.write(
            &format!("projects/{slug}.md"),
            &format!("{}\nmechanical line\n", s.read(&format!("projects/{slug}.md"))),
        );
        brain_commit(&s, date, message);
    }
    s.pinax(&["sync"]).ok();
    let doc = s.pinax(&["activity", "--json"]).ok().json();
    for (slug, date) in [("a", "2026-01-05"), ("b", "2026-01-05"), ("c", "2026-01-08")] {
        assert_eq!(doc["pages"][format!("projects/{slug}.md")]["date"], date, "{slug}");
    }
}

#[test]
fn ac2e_a_store_stamped_by_brain_version_is_read_as_one() {
    let s = Sandbox::new();
    put(&s.store().join(".brain-version"), "22\n");
    let run = s.pinax(&["version"]).code(1);
    assert_eq!(run.stdout, "cli v23, store v22\n");
}

#[test]
fn ac2e_where_takes_a_brain_store_as_the_store_enclosing_a_folder() {
    let s = Sandbox::new().at("2026-12-09");
    s.workspaces_store();
    let other = s.root().join("other");
    fs::create_dir_all(other.join("projects")).expect("a brain store");
    fs::write(other.join(".brain-version"), "22\n").expect("its stamp");
    let dir = other.join("projects");
    let run = s.pinax(&["where", "--dir", dir.to_str().expect("UTF-8"), "--hook"]).ok();
    let (other, here) = (resolved(&other), resolved(&s.store()));
    assert!(
        run.stdout.lines().any(|line| line
            == format!(
                "this folder is the pinax store {other}, but pinax works in {here}: start with PINAX_DIR={other}"
            )),
        "{}",
        run.stdout
    );
}

#[test]
fn ac93b_an_adopted_store_s_brain_template_gives_no_owner_s_instructions_line() {
    let s = Sandbox::new();
    brain_store(&s);
    s.write("PERSONAL.md", BRAIN_PERSONAL);
    brain_commit(&s, "2026-01-03", "store: 1 file");
    s.pinax(&["sync"]).ok();
    assert_eq!(s.read("PERSONAL.md"), BRAIN_PERSONAL, "sync replaces no PERSONAL.md");
    let lines = s.hook_lines();
    assert!(!lines.iter().any(|l| l.contains("owner's instructions")), "{lines:?}");
}

#[test]
fn ac93c_an_adopted_store_keeps_the_owner_s_own_text_and_gives_the_line() {
    let s = Sandbox::new();
    brain_store(&s);
    let own = "# Personal instructions\n\nRead the index first; never touch archive/.\n";
    s.write("PERSONAL.md", own);
    brain_commit(&s, "2026-01-03", "store: 1 file");
    s.pinax(&["sync"]).ok();
    assert_eq!(s.read("PERSONAL.md"), own, "adoption keeps the owner's text");
    let lines = s.hook_lines();
    assert_eq!(lines.last(), Some(&s.instructions_line()), "{lines:?}");
}

#[test]
fn ac95a_a_brain_store_whose_raw_gitkeep_is_empty_is_adopted_in_one_commit_with_it_filled() {
    let s = Sandbox::new();
    brain_store(&s);
    s.write("raw/.gitkeep", "");
    brain_commit(&s, "2026-01-03", "store: 1 file");
    assert_eq!(s.git(&["ls-files", "--", "raw/.gitkeep"]).ok().stdout, "raw/.gitkeep\n", "tracked, empty");
    let before = count(&s);
    s.pinax(&["sync"]).ok();
    assert_eq!(count(&s), before + 1, "one adoption commit");
    let message = s.git(&["log", "-1", "--format=%B"]).ok().stdout;
    assert_eq!(message.trim_end(), format!("{SUBJECT}\n\nPinax-Mechanical: true"));
    assert_eq!(s.read("raw/.gitkeep"), GITKEEP);
    assert_eq!(s.git(&["show", "--textconv", "HEAD:raw/.gitkeep"]).ok().stdout, GITKEEP, "the commit holds the fill");
    assert_eq!(s.read(".pinax-version"), "23\n");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the store is clean");
}

#[test]
fn ac118e_adopting_a_store_with_ui_gives_a_pinax_toml_without_it_in_the_one_commit() {
    let s = Sandbox::new();
    brain_store(&s);
    s.write("brain.toml", "# mine\n[ui]\norder = [\"today\"]\n\n[quiet]\nfocus = 5\n");
    brain_commit(&s, "2026-01-03", "store: 1 file");
    let before = count(&s);
    s.pinax(&["sync"]).ok();
    assert_eq!(count(&s), before + 1, "one commit");
    assert_eq!(s.read("pinax.toml"), "# mine\n[quiet]\nfocus = 5\n");
    let run = s.pinax(&["check"]).ok();
    assert!(!run.stdout.contains("ui") && !run.stderr.contains("ui:"), "{}{}", run.stdout, run.stderr);
    let config = s.pinax(&["config", "--check"]).ok();
    assert_eq!(config.said(), Vec::<&str>::new());
}

#[test]
fn ac118f_a_brain_local_toml_moved_as_told_warns_and_keeps_its_other_settings() {
    let s = Sandbox::new();
    brain_store(&s);
    fs::remove_file(s.local_toml()).expect("pinax's local.toml removed");
    let store = s.store().display().to_string();
    let local = format!(
        "[stores.\"{store}\".session]\nagent = [\"codex\"]\n[stores.\"{store}\".ui]\norder = []\n\
         [stores.\"{store}\".notify]\nenabled = false\n"
    );
    put(&brain_local(&s), &local);
    s.pinax(&["sync"]).ok();
    fs::rename(brain_local(&s), s.local_toml()).expect("moved as told");
    let run = s.pinax(&["config", "--json"]).ok();
    for name in ["session", "ui"] {
        let warned = format!("warning: local.toml: {name}: no setting, ignored — delete it");
        assert!(run.said().contains(&warned.as_str()), "{}", run.stderr);
    }
    let doc = run.json();
    let row = doc["keys"].as_array().expect("keys").iter().find(|k| k["key"] == "notify.enabled").expect("the key");
    assert_eq!((&row["value"], &row["source"]), (&serde_json::json!(false), &serde_json::json!("local.toml")));
}

#[test]
fn ac118a_a_committed_capture_with_a_view_stops_no_adoption() {
    let s = Sandbox::new();
    brain_store(&s);
    let path = "raw/inbox/2026-12-10-0800-e-355b6f74.md";
    let text = "---\ncaptured: 2026-12-10 08:00\nfrom: today\n---\nx\n";
    s.write(path, text);
    brain_commit(&s, "2026-01-03", "raw: 1 file");
    let before = count(&s);
    s.pinax(&["sync"]).ok();
    assert_eq!(count(&s), before + 1, "adopted in one commit");
    assert_eq!(s.read(path), text);
}
