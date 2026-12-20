//! `pinax where [--dir D] [--json] [--hook] [--session S] [--all]` (ST30; brain.py 13359–13692, 9613–9639): a
//! folder's workspace, its identity (the normalised remote, `git:<root[:12]>`, or its path from the home, `//sub` for a
//! claim on a subfolder) and its state: tracked by the live page that claims it (the most specific claim wins),
//! ignored or snoozed in workspaces.md, or undecided with the pages it looks like and the live areas. `--hook` is the
//! text a session start is told: the store lines (the store when it is not the default one, a folder inside another
//! store, a plain store's encryption line), then the advice for a tracked or an undecided workspace and nothing for the
//! store itself or an ignored or snoozed one; it never fails. The cases are brain's (test_slow_hooks'
//! SessionHooksNameTheStore, test_fast_remedies' where --hook, test_slow_encryption's session hooks on a locked store);
//! brain has no direct test of identities and claims, so those are new.

use pinax_spec::{Sandbox, fm, resolved};

/// The day the runs see: after the pages' own dates.
const DAY: &str = "2026-12-09";

/// The session reference a harness passes.
const SESSION: &str = "claude-code:5e731cf2";

/// A store that keeps workspaces, at `DAY`.
fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.workspaces_store();
    s
}

/// A page of `kind` and `status` at `<bucket>/<slug>.md`, titled `title`, with `extra` frontmatter lines.
fn page(s: &Sandbox, path: &str, title: &str, kind: &str, status: &str, extra: &str) {
    s.write(path, &fm(title, kind, status, &[], extra));
}

/// The `repos:` lines claiming each of `claims`.
fn repos(claims: &[&str]) -> String {
    let items: String = claims.iter().map(|c| format!("  - {c}\n")).collect();
    format!("repos:\n{items}")
}

/// `pinax where --dir <dir> <args>`, which must exit 0; its stdout.
#[track_caller]
fn where_at(s: &Sandbox, dir: &std::path::Path, args: &[&str]) -> String {
    let dir = dir.to_str().expect("UTF-8");
    let run = s.pinax(&[&["where", "--dir", dir], args].concat()).ok();
    run.stdout
}

/// The store's line of the hook's text: the sandbox's store is never the default one.
fn store_line(s: &Sandbox) -> String {
    format!("store: {}", resolved(&s.store()))
}

/// The sentence on filing a session, which names the store's own rules.
fn filing(s: &Sandbox) -> String {
    format!(
        "If the user asks to put this session in the pinax, follow {}/.agents/rules/file-a-session.md: find where it \
         belongs, propose a filing plan, discuss it, and write only what they agree to.",
        resolved(&s.store())
    )
}

// ------------------------------------------------------------------ identity

#[test]
fn a_repository_is_its_normalised_remote() {
    let s = store();
    let cases = [
        ("https", &[("origin", "https://GitHub.com/acme/tool.git")][..], "github.com/acme/tool"),
        ("ssh", &[("origin", "ssh://git@git.example.org:2222/team/tool.git/")], "git.example.org/team/tool"),
        ("scp", &[("origin", "git@gitlab.com:group/sub/tool")], "gitlab.com/group/sub/tool"),
        // origin first, whatever the other remotes are called
        (
            "origin",
            &[("upstream", "https://github.com/up/tool"), ("origin", "https://github.com/me/tool")],
            "github.com/me/tool",
        ),
        // a local-path remote names a place on one machine: the next remote, by name, names the project
        ("local", &[("a", "/srv/git/tool.git"), ("b", "https://example.com/b/tool")], "example.com/b/tool"),
    ];
    for (rel, remotes, want) in cases {
        let repo = s.repo_at(&format!("code/{rel}"), remotes);
        let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &repo, &["--json"])).expect("JSON");
        assert_eq!((doc["workspace"].as_str(), doc["kind"].as_str()), (Some(want), Some("git")), "{rel}: {doc}");
    }
}

#[test]
fn without_a_remote_a_repository_is_its_root_commit_and_a_folder_its_path() {
    let s = store();
    let local = s.repo_at("code/local", &[("origin", "file:///srv/git/local.git")]);
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &local, &["--json"])).expect("JSON");
    assert_eq!(doc["workspace"], format!("git:{}", s.root_commit(&local)).as_str());
    assert_eq!(doc["kind"], "git");

    // a repository with no commit and no remote has no identity of its own: it is a folder
    let empty = s.home_dir("code/empty");
    s.git_init_at(&empty);
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &empty, &["--json"])).expect("JSON");
    assert_eq!((doc["workspace"].as_str(), doc["kind"].as_str()), (Some("~/code/empty"), Some("path")));

    let home: serde_json::Value = serde_json::from_str(&where_at(&s, &s.home(), &["--json"])).expect("JSON");
    assert_eq!(home["workspace"], "~");

    // outside the home, the path itself
    let elsewhere = s.root().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("a folder");
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &elsewhere, &["--json"])).expect("JSON");
    assert_eq!(doc["workspace"], resolved(&elsewhere).as_str());
}

// ------------------------------------------------------------------ states

#[test]
fn an_undecided_folder_names_the_pages_it_looks_like_and_the_live_areas() {
    let s = store();
    // the repository's name in the slug or the title (10), in links (5), each mention in the body (1, at most 4)
    page(&s, "projects/widget.md", "Widget", "project", "active", "");
    page(&s, "projects/tools.md", "Tools", "project", "active", "links:\n  - https://example.com/acme/widget\n");
    s.write(
        "resources/notes.md",
        &format!("{}\nThe widget, the widget and the widget again.\n", fm("Notes", "resource", "active", &[], "")),
    );
    // one passing mention is no lead; a finished page, a person and a MOC are never suggested
    s.write("resources/once.md", &format!("{}\nA widget.\n", fm("Once", "resource", "active", &[], "")));
    page(&s, "projects/widget-old.md", "Widget", "project", "done", "finished: 2026-12-02\n");
    s.write("resources/widget-person.md", &fm("Widget", "resource", "active", &["person"], ""));
    page(&s, "mocs/widget-map.md", "Widget", "moc", "active", "");
    // live areas, whatever they are about
    page(&s, "areas/home.md", "Home", "area", "active", "");
    page(&s, "areas/garden.md", "Garden", "area", "planned", "");
    let dir = s.home_dir("code/widget");
    assert_eq!(
        where_at(&s, &dir, &[]),
        "workspace  ~/code/widget\nundecided  — pinax track <page> | pinax ignore | pinax snooze\n\
         likely     widget, tools, notes\n"
    );
    let real = resolved(&dir);
    assert_eq!(
        where_at(&s, &dir, &["--json"]),
        format!(
            "{{\n  \"dir\": \"{real}\",\n  \"workspace\": \"~/code/widget\",\n  \"sub\": \"\",\n  \"kind\": \"path\",\n  \
             \"root\": \"{real}\",\n  \"state\": \"undecided\",\n  \"candidates\": [\n    \"widget\",\n    \"tools\",\n    \
             \"notes\"\n  ],\n  \"areas\": [\n    \"home\"\n  ]\n}}\n"
        )
    );
}

#[test]
fn a_short_name_suggests_nothing() {
    let s = store();
    page(&s, "projects/ab.md", "Ab", "project", "active", "");
    let dir = s.home_dir("code/ab");
    assert_eq!(
        where_at(&s, &dir, &[]),
        "workspace  ~/code/ab\nundecided  — pinax track <page> | pinax ignore | pinax snooze\n"
    );
}

#[test]
fn a_tracked_repository_names_its_page_from_any_subfolder() {
    let s = store();
    let repo = s.repo_at("code/widget", &[("origin", "git@github.com:Acme/Widget.git")]);
    std::fs::create_dir_all(repo.join("src")).expect("a subfolder");
    page(
        &s,
        "projects/widget.md",
        "Widget",
        "project",
        "active",
        &format!("next: ship it\n{}", repos(&["github.com/Acme/Widget"])),
    );
    assert_eq!(
        where_at(&s, &repo.join("src"), &[]),
        "workspace  github.com/Acme/Widget  (subfolder src)\ntracked    by widget (active) via 'github.com/Acme/Widget'\n"
    );
    let (dir, root) = (resolved(&repo.join("src")), resolved(&repo));
    assert_eq!(
        where_at(&s, &repo.join("src"), &["--json"]),
        format!(
            "{{\n  \"dir\": \"{dir}\",\n  \"workspace\": \"github.com/Acme/Widget\",\n  \"sub\": \"src\",\n  \
             \"kind\": \"git\",\n  \"root\": \"{root}\",\n  \"state\": \"tracked\",\n  \"claim\": \"github.com/Acme/Widget\",\n  \
             \"page\": \"widget\",\n  \"status\": \"active\",\n  \"next\": \"ship it\",\n  \"others\": []\n}}\n"
        )
    );
}

#[test]
fn the_most_specific_claim_wins_and_a_finished_page_claims_nothing() {
    let s = store();
    let repo = s.repo_at("code/mono", &[("origin", "https://github.com/acme/mono")]);
    std::fs::create_dir_all(repo.join("services/api/v1")).expect("subfolders");
    page(&s, "areas/platform.md", "Platform", "area", "active", &repos(&["github.com/acme/mono/"]));
    page(&s, "projects/api.md", "API", "project", "active", &repos(&["github.com/acme/mono//services/api"]));
    page(
        &s,
        "projects/old.md",
        "Old",
        "project",
        "done",
        &format!("finished: 2026-12-02\n{}", repos(&["github.com/acme/mono//services"])),
    );
    s.write(
        "archive/gone.md",
        &fm("Gone", "project", "active", &[], &repos(&["github.com/acme/mono//services/api/v1"])),
    );
    assert_eq!(
        where_at(&s, &repo.join("services/api/v1"), &[]),
        "workspace  github.com/acme/mono  (subfolder services/api/v1)\n\
         tracked    by api (active) via 'github.com/acme/mono//services/api'\n"
    );
    assert_eq!(
        where_at(&s, &repo, &[]),
        "workspace  github.com/acme/mono\ntracked    by platform (active) via 'github.com/acme/mono'\n"
    );
    // two live pages on one claim: the first in the store's order (projects before areas) is the owner, the others listed
    page(&s, "projects/rival.md", "Rival", "project", "active", &repos(&["github.com/acme/mono"]));
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &repo, &["--json"])).expect("JSON");
    assert_eq!((doc["page"].as_str(), doc["others"].clone()), (Some("rival"), serde_json::json!(["platform"])));
}

#[test]
fn ignored_and_snoozed_folders_until_the_snooze_ends() {
    let s = store();
    s.write(
        "workspaces.md",
        &pinax_spec::WORKSPACES
            .replace("## Ignored\n\n_(none)_", "## Ignored\n\n- `~/code/old` — 2026-11-01")
            .replace("## Snoozed\n\n_(none)_", "## Snoozed\n\n- `~/code/later` — until 2026-12-20"),
    );
    let old = s.home_dir("code/old/deeper");
    assert_eq!(where_at(&s, &old, &[]), "workspace  ~/code/old/deeper\nignored    via '~/code/old' (workspaces.md)\n");
    let later = s.home_dir("code/later");
    assert_eq!(where_at(&s, &later, &[]), "workspace  ~/code/later\nsnoozed    until 2026-12-20 via '~/code/later'\n");
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &later, &["--json"])).expect("JSON");
    assert_eq!(
        (doc["state"].as_str(), doc["claim"].as_str(), doc["until"].as_str()),
        (Some("snoozed"), Some("~/code/later"), Some("2026-12-20"))
    );
    // the last day of a snooze still counts; the day after, it is undecided again
    let s = s.at("2026-12-20");
    assert!(where_at(&s, &later, &[]).contains("snoozed"));
    let s = s.at("2026-12-21");
    assert!(where_at(&s, &later, &[]).contains("undecided"));
}

#[test]
fn the_store_itself_is_no_workspace() {
    let s = store();
    std::fs::create_dir_all(s.store().join("projects")).expect("a bucket");
    assert_eq!(
        where_at(&s, &s.store().join("projects"), &[]),
        format!("inside the pinax store itself ({})\n", resolved(&s.store()))
    );
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &s.store(), &["--json"])).expect("JSON");
    assert_eq!(doc, serde_json::json!({"state": "store", "dir": resolved(&s.store())}));
}

#[test]
fn where_runs_in_the_working_directory_and_says_nothing_of_what_is_not_there() {
    let s = store();
    let dir = s.home_dir("code/widget");
    let run = s.pinax_in(&dir, &["where"]).ok();
    assert!(run.stdout.starts_with("workspace  ~/code/widget\n"), "{}", run.stdout);
    // a folder that does not exist, and a machine with no store: nothing, exit 0
    assert_eq!(where_at(&s, &s.home().join("missing"), &[]), "");
    let none = Sandbox::new().at(DAY);
    let run = none.pinax(&["where", "--dir", dir.to_str().expect("UTF-8")]).ok();
    assert_eq!(run.stdout, "");
}

#[test]
fn all_lists_every_claim_then_the_ignored_and_the_snoozed() {
    let s = store();
    page(&s, "areas/platform.md", "Platform", "area", "active", &repos(&["github.com/acme/mono", "~/notes"]));
    page(&s, "projects/rival.md", "Rival", "project", "active", &repos(&["github.com/acme/mono"]));
    page(&s, "projects/old.md", "Old", "project", "done", &format!("finished: 2026-12-02\n{}", repos(&["~/old"])));
    s.write(
        "workspaces.md",
        &pinax_spec::WORKSPACES
            .replace("## Ignored\n\n_(none)_", "## Ignored\n\n- `~/code/old` — 2026-11-01\n- `~/code/bare`")
            .replace("## Snoozed\n\n_(none)_", "## Snoozed\n\n- `~/code/later` — until 2026-12-20"),
    );
    let run = s.pinax(&["where", "--all"]).ok();
    assert_eq!(
        run.stdout,
        "tracked   github.com/acme/mono  → rival, platform\n\
         tracked   ~/notes  → platform\n\
         ignored   ~/code/bare\n\
         ignored   ~/code/old  (since 2026-11-01)\n\
         snoozed   ~/code/later  until 2026-12-20\n"
    );
}

// ------------------------------------------------------------------ the session hook

#[test]
fn the_hook_asks_once_about_an_undecided_workspace() {
    // test_fast_remedies: the where hook points at the store's own rules
    let s = store();
    page(&s, "projects/widget.md", "Widget", "project", "active", "");
    page(&s, "areas/home.md", "Home", "area", "active", "");
    let dir = s.home_dir("code/widget");
    let text = where_at(&s, &dir, &["--hook", "--session", SESSION]);
    let advice = format!(
        "pinax: this workspace (~/code/widget) is not tracked yet. Once, at the first natural pause after the user's \
         request is handled (never before), ask whether the pinax should track it: under which page (likely pages: \
         [[widget]]; areas: [[home]]; or a new project), ignore it for good, or decide later. Record the answer with \
         `pinax track <page>`, `pinax ignore` or `pinax snooze` (asks again in 30 days) and commit with `pinax commit`. \
         If they don't answer, drop it for this session. {}\nSession reference, for filing this session later: {SESSION}",
        filing(&s)
    );
    assert_eq!(text, format!("{}\n{advice}\n", store_line(&s)));
    // with nothing to suggest, and no session
    let bare = store();
    let text = where_at(&bare, &bare.home_dir("code/widget"), &["--hook"]);
    assert!(text.contains("(likely pages: none found; areas: none; or a new project)"), "{text}");
    assert!(!text.contains("Session reference"), "{text}");
}

#[test]
fn the_hook_offers_updates_in_a_tracked_workspace() {
    let s = store();
    let repo = s.repo_at("code/widget", &[("origin", "https://github.com/acme/widget.git")]);
    page(
        &s,
        "projects/widget.md",
        "Widget",
        "project",
        "active",
        &format!("next: ship it\n{}", repos(&["github.com/acme/widget"])),
    );
    let text = where_at(&s, &repo, &["--hook"]);
    let advice = format!(
        "pinax: this workspace (github.com/acme/widget) is tracked by [[widget]] (active; next: ship it). At natural \
         checkpoints — a commit, a PR, a decision, the end of a task — offer the user a one-line pinax update (a \
         `pinax log` entry, a new `next`, `verified today`, a decision for the page) and write it only if they say \
         yes. Never mid-task, never unasked, at most once per checkpoint. {}",
        filing(&s)
    );
    assert_eq!(text, format!("{}\n{advice}\n", store_line(&s)));
}

#[test]
fn the_hook_says_nothing_more_in_the_store_or_an_ignored_or_snoozed_workspace() {
    let s = store();
    s.write(
        "workspaces.md",
        &pinax_spec::WORKSPACES
            .replace("## Ignored\n\n_(none)_", "## Ignored\n\n- `~/code/old` — 2026-11-01")
            .replace("## Snoozed\n\n_(none)_", "## Snoozed\n\n- `~/code/later` — until 2026-12-20"),
    );
    let only = format!("{}\n", store_line(&s));
    for dir in [s.home_dir("code/old"), s.home_dir("code/later"), s.store()] {
        assert_eq!(where_at(&s, &dir, &["--hook", "--session", SESSION]), only, "{}", dir.display());
    }
}

#[test]
fn the_hook_warns_from_inside_another_store() {
    // test_slow_hooks: SessionHooksNameTheStore, where warns from another store's folder
    let s = store();
    let other = s.root().join("other");
    std::fs::create_dir_all(other.join("projects")).expect("another store");
    std::fs::write(other.join(".pinax-version"), "23\n").expect("its stamp");
    let text = where_at(&s, &other.join("projects"), &["--hook"]);
    let lines: Vec<&str> = text.lines().collect();
    let (other, here) = (resolved(&other), resolved(&s.store()));
    assert_eq!(
        lines[..2],
        [
            store_line(&s).as_str(),
            format!("this folder is the pinax store {other}, but pinax works in {here}: start with PINAX_DIR={other}")
                .as_str()
        ]
    );
    // from its own folder, the store is named alone
    assert_eq!(where_at(&s, &s.store(), &["--hook"]), format!("{}\n", store_line(&s)));
}

#[test]
fn the_hook_on_a_locked_store_says_it_is_locked() {
    // test_slow_encryption: day and the session hooks say locked; the session hook never unlocks
    let s = Sandbox::new().at(DAY);
    s.locked_store();
    let dir = s.home_dir("code/widget");
    let run = s.pinax(&["where", "--hook", "--dir", dir.to_str().expect("UTF-8")]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "{}\nstore is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs your GPG \
             key)\n",
            store_line(&s)
        )
    );
    assert!(!run.stderr.contains("unlocking it first"), "{}", run.stderr);
    // without --hook, a page reader has nothing to read
    let run = s.pinax(&["where", "--dir", dir.to_str().expect("UTF-8")]).code(1);
    assert_eq!(run.said(), ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"]);
}

#[test]
fn the_hook_on_a_plain_store_says_it_is_not_encrypted() {
    let s = store();
    s.git_init();
    s.commit_all("store: 3 files");
    let plain = "store is not encrypted (plain) — pinax encrypt --status";
    let dir = s.home_dir("code/widget");
    let text = where_at(&s, &dir, &["--hook"]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], [store_line(&s).as_str(), plain]);
    assert!(lines[2].starts_with("pinax: this workspace (~/code/widget) is not tracked yet."), "{text}");
    assert_eq!(where_at(&s, &s.store(), &["--hook"]), format!("{}\n{plain}\n", store_line(&s)));
}

#[test]
fn the_hook_with_no_store_names_the_store_alone() {
    let s = Sandbox::new().at(DAY);
    let dir = s.home_dir("code/widget");
    let run = s.pinax(&["where", "--hook", "--dir", dir.to_str().expect("UTF-8")]).ok();
    assert_eq!(run.stdout, format!("store: {}/store\n", resolved(s.root())));
}
