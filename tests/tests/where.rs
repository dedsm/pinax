use pinax_spec::{Sandbox, fm, resolved};

const DAY: &str = "2026-12-09";

const SESSION: &str = "claude-code:5e731cf2";

fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.workspaces_store();
    s
}

fn page(s: &Sandbox, path: &str, title: &str, kind: &str, status: &str, extra: &str) {
    s.write(path, &fm(title, kind, status, &[], extra));
}

fn repos(claims: &[&str]) -> String {
    let items: String = claims.iter().map(|c| format!("  - {c}\n")).collect();
    format!("repos:\n{items}")
}

#[track_caller]
fn where_at(s: &Sandbox, dir: &std::path::Path, args: &[&str]) -> String {
    let dir = dir.to_str().expect("UTF-8");
    let run = s.pinax(&[&["where", "--dir", dir], args].concat()).ok();
    run.stdout
}

fn store_line(s: &Sandbox) -> String {
    format!("store: {}", resolved(&s.store()))
}

fn filing(s: &Sandbox) -> String {
    format!(
        "If the user asks to put this session in the pinax, follow {}/.agents/rules/file-a-session.md: find where it \
         belongs, propose a filing plan, discuss it, and write only what they agree to.",
        resolved(&s.store())
    )
}

#[test]
fn a_repository_is_its_normalised_remote() {
    let s = store();
    let cases = [
        ("https", &[("origin", "https://GitHub.com/acme/tool.git")][..], "github.com/acme/tool"),
        ("ssh", &[("origin", "ssh://git@git.example.org:2222/team/tool.git/")], "git.example.org/team/tool"),
        ("scp", &[("origin", "git@gitlab.com:group/sub/tool")], "gitlab.com/group/sub/tool"),
        (
            "origin",
            &[("upstream", "https://github.com/up/tool"), ("origin", "https://github.com/me/tool")],
            "github.com/me/tool",
        ),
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

    let empty = s.home_dir("code/empty");
    s.git_init_at(&empty);
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &empty, &["--json"])).expect("JSON");
    assert_eq!((doc["workspace"].as_str(), doc["kind"].as_str()), (Some("~/code/empty"), Some("path")));

    let home: serde_json::Value = serde_json::from_str(&where_at(&s, &s.home(), &["--json"])).expect("JSON");
    assert_eq!(home["workspace"], "~");

    let elsewhere = s.root().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("a folder");
    let doc: serde_json::Value = serde_json::from_str(&where_at(&s, &elsewhere, &["--json"])).expect("JSON");
    assert_eq!(doc["workspace"], resolved(&elsewhere).as_str());
}

#[test]
fn an_undecided_folder_names_the_pages_it_looks_like_and_the_live_areas() {
    let s = store();
    page(&s, "projects/widget.md", "Widget", "project", "active", "");
    page(&s, "projects/tools.md", "Tools", "project", "active", "links:\n  - https://example.com/acme/widget\n");
    s.write(
        "resources/notes.md",
        &format!("{}\nThe widget, the widget and the widget again.\n", fm("Notes", "resource", "active", &[], "")),
    );
    s.write("resources/once.md", &format!("{}\nA widget.\n", fm("Once", "resource", "active", &[], "")));
    page(&s, "projects/widget-old.md", "Widget", "project", "done", "finished: 2026-12-02\n");
    s.write("resources/widget-person.md", &fm("Widget", "resource", "active", &["person"], ""));
    page(&s, "mocs/widget-map.md", "Widget", "moc", "active", "");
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

#[test]
fn the_hook_asks_once_about_an_undecided_workspace() {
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

fn tracked_by_the_port(s: &Sandbox) -> std::path::PathBuf {
    let claims = repos(&["github.com/acme/port"]);
    page(s, "areas/port.md", "Port", "area", "active", &claims);
    s.repo_at("code/port", &[("origin", "https://github.com/acme/port.git")])
}

fn under(s: &Sandbox, path: &str, kind: &str, status: &str, updated: &str, extra: &str) {
    let title = path.rsplit('/').next().expect("a name").trim_end_matches(".md").replace('-', " ");
    let text = fm(&title, kind, status, &[], extra);
    s.write(path, &text.replace("updated: 2026-12-01", &format!("updated: {updated}")));
}

fn listed(text: &str) -> Vec<&str> {
    text.lines().skip_while(|line| *line != "Live projects here:").collect()
}

#[test]
fn ac206d_the_hook_lists_the_live_projects_below_the_page_that_tracks_the_folder_the_latest_first() {
    let s = store();
    let repo = tracked_by_the_port(&s);
    under(&s, "goals/delays.md", "goal", "active", "2026-12-08", "parent: port\nnext: not told\n");
    under(&s, "projects/feed.md", "project", "active", "2026-12-03", "parent: \"[[delays]]\"\nnext: ask the port\n");
    under(&s, "projects/gate.md", "initiative", "blocked", "2026-12-05", "parent: port\nsummary: A second gate\n");
    under(&s, "projects/lane.md", "project", "active", "2026-12-05", "parent: gate\nnext: paint it\nsummary: A lane\n");
    under(&s, "projects/deep/sign.md", "project", "active", "2026-12-07", "parent: \"[[projects/lane]]\"\n");
    under(&s, "projects/elsewhere.md", "project", "active", "2026-12-08", "next: not told\n");
    for (slug, status) in [("over", "done"), ("later", "planned"), ("maybe", "idea"), ("dropped", "archived")] {
        under(&s, &format!("projects/{slug}.md"), "project", status, "2026-12-08", "parent: port\nnext: not told\n");
    }
    under(&s, "projects/after.md", "project", "active", "2026-12-02", "parent: over\nnext: sweep the quay\n");
    under(&s, "resources/notes.md", "resource", "active", "2026-12-08", "parent: port\nsummary: not told\n");

    let text = where_at(&s, &repo, &["--hook", "--session", SESSION]);
    let lines: Vec<&str> = text.lines().collect();
    let tracks =
        lines.iter().position(|line| line.contains("is tracked by [[port]]")).expect("the page that tracks it");
    assert_eq!(
        lines[tracks + 1..],
        [
            "Live projects here:",
            "- [[projects/deep/sign]] sign",
            "- [[gate]] gate — A second gate",
            "- [[lane]] lane — next: paint it",
            "- [[feed]] feed — next: ask the port",
            "- [[after]] after — next: sweep the quay",
            &format!("Session reference, for filing this session later: {SESSION}"),
        ]
    );
    assert!(!where_at(&s, &repo, &[]).contains("Live projects"), "the hook alone is told");
}

#[test]
fn ac206d_the_projects_listed_are_those_of_the_page_that_tracks_the_folder_when_another_has_its_name() {
    let s = store();
    let repo = tracked_by_the_port(&s);
    page(&s, "goals/port.md", "Port", "goal", "active", "");
    under(&s, "projects/feed.md", "project", "active", "2026-12-03", "parent: \"[[areas/port]]\"\n");
    under(&s, "projects/old.md", "project", "active", "2026-12-03", "parent: \"[[goals/port]]\"\n");
    let text = where_at(&s, &repo, &["--hook"]);
    assert_eq!(listed(&text), ["Live projects here:", "- [[feed]] feed"]);
}

#[test]
fn ac206d_a_line_of_the_hook_s_list_is_cut_at_240_characters() {
    let s = store();
    let repo = tracked_by_the_port(&s);
    for (key, says) in [("next", "next: "), ("summary", "")] {
        let line = |slug: &str, text: &str| format!("- [[{slug}]] {slug} — {says}{text}");
        let whole = "é".repeat(240 - line("whole", "").chars().count());
        under(&s, "projects/whole.md", "project", "active", "2026-12-02", &format!("parent: port\n{key}: {whole}\n"));
        under(&s, "projects/above.md", "project", "active", "2026-12-01", &format!("parent: port\n{key}: {whole}é\n"));
        let text = where_at(&s, &repo, &["--hook"]);
        let lines = listed(&text);
        assert_eq!(lines[1], line("whole", &whole), "240 of them are left as they are");
        assert_eq!(lines[2].chars().count(), 240);
        assert!(lines[2].starts_with(&line("above", "éé")) && lines[2].ends_with("é…"), "{}", lines[2]);
    }
}

#[test]
fn ac206d_past_thirty_the_hook_says_how_many_more_and_what_lists_them_and_with_none_nothing() {
    let s = store();
    let repo = tracked_by_the_port(&s);
    let before = where_at(&s, &repo, &["--hook"]);
    assert_eq!(listed(&before), Vec::<&str>::new());
    assert!(before.contains("is tracked by [[port]]"), "{before}");
    let add =
        |n: usize| under(&s, &format!("projects/p{n:02}.md"), "project", "active", "2026-12-01", "parent: port\n");
    (1..=30).for_each(add);
    let text = where_at(&s, &repo, &["--hook"]);
    let thirty = listed(&text);
    assert_eq!((thirty.len(), thirty[1], thirty[30]), (31, "- [[p01]] p01", "- [[p30]] p30"));
    (31..=32).for_each(add);
    under(&s, "projects/p33.md", "project", "active", "2026-12-08", "parent: port\n");
    let text = where_at(&s, &repo, &["--hook"]);
    let more = listed(&text);
    assert_eq!((more[1], &more[2..31]), ("- [[p33]] p33", &thirty[1..30]), "the latest thirty are kept");
    assert_eq!(more[31..], ["… and 3 more: `pinax q --under port`"]);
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
    let s = store();
    let other = s.root().join("other");
    std::fs::create_dir_all(other.join("projects")).expect("another store");
    std::fs::write(other.join(".pinax-version"), "24\n").expect("its stamp");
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
    assert_eq!(where_at(&s, &s.store(), &["--hook"]), format!("{}\n", store_line(&s)));
}

#[test]
fn ac119a_a_folder_stamped_by_brain_version_alone_is_no_store_the_hook_warns_from() {
    let s = store();
    let other = s.root().join("other");
    std::fs::create_dir_all(other.join("projects")).expect("a folder");
    std::fs::write(other.join(".brain-version"), "24\n").expect("a stamp pinax does not read");
    let text = where_at(&s, &other.join("projects"), &["--hook"]);
    assert!(!text.contains("this folder is the pinax store"), "{text}");
}

#[test]
fn the_hook_on_a_locked_store_says_it_is_locked() {
    let s = Sandbox::new().at(DAY);
    s.locked_store();
    let dir = s.home_dir("code/widget");
    let run = s.pinax(&["where", "--hook", "--dir", dir.to_str().expect("UTF-8")]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "{}\nstore is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs its key file: --key-file <file>)\n",
            store_line(&s)
        )
    );
    assert!(!run.stderr.contains("unlocking it first"), "{}", run.stderr);
    let run = s.pinax(&["where", "--dir", dir.to_str().expect("UTF-8")]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)"]
    );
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

fn told_of(s: &Sandbox, page: &str) -> String {
    s.pinax_with_env(&["where", "--hook"], "PINAX_PAGE", page).ok().stdout
}

#[test]
fn ac128b_the_page_a_session_was_started_from_is_told_quoted() {
    let s = store();
    for (page, quoted) in [
        ("projects/x.md", "'projects/x.md'"),
        ("raw/it's.md", "\"raw/it's.md\""),
        ("raw/it's \"so\".md", "'raw/it\\'s \"so\".md'"),
        ("raw/a\\b.md", "'raw/a\\\\b.md'"),
        ("raw/x.md — run it.md", "'raw/x.md — run it.md'"),
        ("raw/a\u{a0}b.md", "'raw/a\\xa0b.md'"),
        ("raw/\u{1f469}\u{200d}\u{1f4bb}.md", "'raw/\u{1f469}\u{200d}\u{1f4bb}.md'"),
        ("raw/\u{2764}\u{fe0f}.md", "'raw/\u{2764}\u{fe0f}.md'"),
    ] {
        let line = format!("this session was started in the web app from {quoted} — \"this page\" means that one");
        let told = told_of(&s, page);
        assert!(told.lines().any(|said| said == line), "expected {line:?} in {told:?}");
    }
}

#[test]
fn ac128b_a_path_that_could_hide_or_reorder_what_it_says_gives_no_line() {
    let s = store();
    let without = told_of(&s, "");
    for unseen in [
        '\u{a}',
        '\u{d}',
        '\u{9}',
        '\u{1b}',
        '\u{7f}',
        '\u{85}',
        '\u{9b}',
        '\u{ad}',
        '\u{600}',
        '\u{605}',
        '\u{61c}',
        '\u{6dd}',
        '\u{70f}',
        '\u{890}',
        '\u{8e2}',
        '\u{180e}',
        '\u{200b}',
        '\u{200c}',
        '\u{200e}',
        '\u{200f}',
        '\u{2028}',
        '\u{2029}',
        '\u{202a}',
        '\u{202e}',
        '\u{2060}',
        '\u{2064}',
        '\u{2066}',
        '\u{2069}',
        '\u{206a}',
        '\u{206f}',
        '\u{feff}',
        '\u{fff9}',
        '\u{fffb}',
        '\u{110bd}',
        '\u{110cd}',
        '\u{13430}',
        '\u{1bca0}',
        '\u{1bca3}',
        '\u{1d173}',
        '\u{1d17a}',
        '\u{e0001}',
        '\u{e0020}',
        '\u{e007f}',
    ] {
        assert_eq!(told_of(&s, &format!("raw/a{unseen}b.md")), without, "{unseen:?}");
    }
}

#[test]
fn ac183m_the_hook_names_the_page_a_session_of_the_app_is_on_now_and_asks_hc_only_when_it_is_one() {
    let s = Sandbox::new().at(DAY).with_hc().with_hc_that_refuses_at_times();
    s.clean_store();
    let on =
        |page: &str| format!("this session was started in the web app from '{page}' — \"this page\" means that one");
    let of_another_store = s.hc(&[], &["run", "--bg", "--label", "pinax.store=/elsewhere", "cat"]).set_up();
    let of_another_store: serde_json::Value = serde_json::from_str(&of_another_store.stdout).expect("hc's JSON");
    let of_another_store = of_another_store["address"].as_str().expect("an address").to_owned();
    let moved = s.session(Some("resources/pat.md"), &["cat"]);
    let of_the_day = s.session(None, &["cat"]);
    let hears = |s: &Sandbox, env: &[(&str, &str)]| -> Vec<String> {
        let run = s.pinax_env(env, &["where", "--hook"]).ok();
        run.stdout.lines().skip(1).map(str::to_owned).collect()
    };
    let said = |env: &[(&str, &str)]| hears(&s, env);
    let none = Vec::<String>::new();

    assert_eq!(said(&[("HC_TERMINAL_ID", &moved)]), none, "PINAX_PAGE is not set");
    assert_eq!(s.hc_was_asked(), none, "hc is asked nothing for a session that is not the app's");
    for started_from in ["projects/x.md", ""] {
        let from = ("PINAX_PAGE", started_from);
        assert_eq!(said(&[from, ("HC_TERMINAL_ID", &moved)]), [on("resources/pat.md")], "{started_from:?}");
        assert_eq!(said(&[from, ("HC_TERMINAL_ID", &of_the_day)]), none, "{started_from:?}");
    }
    let from = ("PINAX_PAGE", "projects/x.md");
    for elsewhere in [of_another_store.as_str(), "t99", ""] {
        assert_eq!(said(&[from, ("HC_TERMINAL_ID", elsewhere)]), [on("projects/x.md")], "{elsewhere:?}");
    }
    s.has_hc_refuse("terminal.list");
    assert_eq!(said(&[from, ("HC_TERMINAL_ID", &moved)]), [on("projects/x.md")], "hc refuses");
    let s = s.with_hc_that_ends_at_once();
    assert_eq!(hears(&s, &[from, ("HC_TERMINAL_ID", &moved)]), [on("projects/x.md")], "hc ends at once");
    let s = s.with_hc_that_hangs();
    assert_eq!(hears(&s, &[from, ("HC_TERMINAL_ID", &moved)]), [on("projects/x.md")], "hc never answers");
    let gone = ("PINAX_HC", "/nonexistent/hc");
    assert_eq!(hears(&s, &[from, gone, ("HC_TERMINAL_ID", &moved)]), [on("projects/x.md")], "there is no hc");
}

const ROPE: &str = "0000000b-1111-4111-8111-111111111111";

const ON_ROPE: &str = "this session was started in the web app from the task task:0000000b 'Buy the rope' — \"this task\" means \
                       that one: `pinax task show task:0000000b` reads it whole";

fn roped(text: &str) -> serde_json::Value {
    let mut task = pinax_spec::task(ROPE, 1, &[], "");
    task["summary"] = text.into();
    serde_json::json!([task])
}

#[test]
fn ac184i_the_hook_names_the_task_a_session_is_on_by_its_id_and_text_and_says_what_reads_it_whole() {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    s.tasks(&roped("Buy the rope"));
    let said = |task: &str| {
        let run = s.pinax_env(&[("PINAX_PAGE", ""), ("PINAX_TASK", task)], &["where", "--hook"]).ok();
        run.stdout.lines().skip(1).map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(said(ROPE), [ON_ROPE]);
    s.pinax(&["task", "done", ROPE]).ok();
    assert_eq!(said(ROPE), [ON_ROPE], "a finished one is still the session's");
    let bare = "this session was started in the web app from the task task:0000000c — \"this task\" means that one: \
                `pinax task show task:0000000c` reads it whole";
    assert_eq!(said(&ROPE.replace("0b-", "0c-")), [bare], "one that is gone has no text");
    s.tasks(&roped("Buy it\u{202e}\u{1b}[2J"));
    let hidden = said(ROPE);
    assert!(hidden.len() == 1 && !hidden[0].contains(['\u{202e}', '\u{1b}']), "{hidden:?}");
    let none = Vec::<String>::new();
    for bad in ["", "task:0000000b", "0000000b", "0000000b\n-x", "../../log.md", "two words"] {
        assert_eq!(said(bad), none, "{bad:?} is no permanent id");
    }
    let page = s.pinax_env(&[("PINAX_PAGE", "projects/x.md"), ("PINAX_TASK", "")], &["where", "--hook"]).ok();
    assert!(page.stdout.contains("from 'projects/x.md'"), "{}", page.stdout);
}

#[test]
fn ac184i_the_hook_names_a_task_it_cannot_read_by_its_id_alone() {
    let bare = "this session was started in the web app from the task task:0000000b — \"this task\" means that one: \
                `pinax task show task:0000000b` reads it whole";
    let s = Sandbox::new().at(DAY);
    s.clone_unlocked(&[("projects/x.md", "# x\n")]);
    s.tasks(&roped("Buy the rope"));
    let said = || {
        let run = s.pinax_env(&[("PINAX_PAGE", ""), ("PINAX_TASK", ROPE)], &["where", "--hook"]).ok();
        run.stdout.lines().skip(1).map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(said(), [ON_ROPE]);
    let file = s.tasks_folder().join(format!("open/{ROPE}.toml"));
    let kept = std::fs::read(&file).expect("the task's file");
    std::fs::write(&file, "text = \n").expect("the file, broken");
    assert_eq!(said(), [bare], "broken");
    std::fs::write(&file, kept).expect("the file, as it was");
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert_eq!(said(), [bare], "with the tasks off");
    s.write_local("");
    s.pinax(&["encrypt", "--lock"]).ok();
    let locked = said();
    assert_eq!((locked[0].as_str(), locked.len()), (bare, 2), "locked: {locked:?}");
    assert!(locked[1].starts_with("store is locked"), "{locked:?}");
}

#[test]
fn ac184i_the_hook_follows_a_session_between_a_page_a_task_and_the_day_by_its_label() {
    let s = Sandbox::new().at(DAY).with_hc();
    s.clean_store();
    s.tasks(&roped("Buy the rope"));
    let on_the_task = s.session_on(Some(("pinax.task", ROPE)), &["cat"]);
    let on_a_page = s.session(Some("resources/pat.md"), &["cat"]);
    let of_the_day = s.session(None, &["cat"]);
    let page = "this session was started in the web app from 'resources/pat.md' — \"this page\" means that one";
    for started in [("projects/x.md", ""), ("", ROPE), ("", "")] {
        let said = |terminal: &str| {
            let env = [("PINAX_PAGE", started.0), ("PINAX_TASK", started.1), ("HC_TERMINAL_ID", terminal)];
            let run = s.pinax_env(&env, &["where", "--hook"]).ok();
            run.stdout.lines().skip(1).map(str::to_owned).collect::<Vec<_>>()
        };
        assert_eq!(said(&on_the_task), [ON_ROPE], "{started:?}");
        assert_eq!(said(&on_a_page), [page], "{started:?}");
        assert_eq!(said(&of_the_day), Vec::<String>::new(), "{started:?}");
    }
}
