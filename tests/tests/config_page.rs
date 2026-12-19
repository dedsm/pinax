//! `pinax config --page P [--json]` (ST51; brain.py's `_config_page`, 11914–11968, and `_resolve_field`, 2374–2444;
//! the `PageChain` cases of test_fast_config).
//!
//! For one page with frontmatter: each per-page setting it takes (`quiet_days` and `lead_days` for a work kind,
//! `lead_days` for another page with a `due`, `owed_alert_days`, `review_cycle` and `review_anchor` for a person,
//! `grace_days` for a series), the value in force, the layer it comes from and the chain of layers that could set
//! it, lowest first, the one that applies marked. The layers: the configuration key (its default, pinax.toml or
//! local.toml), then each ancestor through `parent` that sets the field, farthest first (the nearest wins), then the
//! page itself where the field is allowed on it. `quiet_days` answers to `quiet.<attention>` (`quiet.ordinary`
//! without one), and to `quiet.blocked` alone on a blocked page; an ancestor's reaches only a page with no
//! `attention`. A value that is not one the field takes sets nothing. Beside them: the page's kind, status,
//! attention and dates, its activity (an area's the newest of its descendants' too) with the clock's state when it is
//! degraded, and a person's or series' dstask tag. A page without frontmatter is refused.

use pinax_spec::{Run, Sandbox};
use serde_json::{Value, json};

/// The day brain's `PageChain` cases run on.
const NOW: &str = "2026-12-09T09:00:00Z";

/// brain's `PageChain` configuration: focus work quiet after 5 days, work with no attention after 10.
const QUIET: &str = "[quiet]\nfocus = 5\nordinary = 10\n";

/// A page as brain's `PageChain.write` writes it: `extra` frontmatter lines after the dates.
fn page(title: &str, kind: &str, status: &str, extra: &str) -> String {
    format!(
        "---\ntitle: {title}\nkind: {kind}\nstatus: {status}\nowner: me\ncreated: 2026-11-01\nupdated: 2026-11-01\n\
         {extra}---\n\n# {title}\n"
    )
}

/// A store (no git repository) holding brain's configuration and an area that sets `quiet_days: 30`.
fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write("pinax.toml", QUIET);
    s.write("areas/example-area.md", &page("Area", "area", "active", "quiet_days: 30\n"));
    s
}

/// The project `projects/project-x.md` under the area, `extra` frontmatter lines beside its parent.
fn project_x(s: &Sandbox, status: &str, extra: &str) {
    let extra = format!("parent: \"[[example-area]]\"\n{extra}");
    s.write("projects/project-x.md", &page("Project X", "project", status, &extra));
}

/// `config --page <page> --json`, which must succeed.
#[track_caller]
fn document(s: &Sandbox, page: &str) -> Value {
    s.pinax(&["config", "--page", page, "--json"]).ok().json()
}

/// `config --page <page>`'s text, which must succeed.
#[track_caller]
fn text(s: &Sandbox, page: &str) -> String {
    s.pinax(&["config", "--page", page]).ok().stdout
}

/// The labels of a setting's chain, and which of them applies.
fn chain(setting: &Value) -> Vec<(String, bool)> {
    setting["chain"]
        .as_array()
        .unwrap_or_else(|| panic!("no chain: {setting}"))
        .iter()
        .map(|l| (l["layer"].as_str().unwrap_or_default().to_owned(), l["applies"].as_bool().unwrap_or_default()))
        .collect()
}

/// brain's `test_config_page_prints_the_chain`, the whole text and document of it.
#[test]
fn a_project_shows_its_settings_their_chain_and_its_activity() {
    let s = store();
    project_x(&s, "active", "attention: focus\nquiet_days: 2\n");
    insta::assert_snapshot!(text(&s, "project-x"), @r"
    page             projects/project-x.md
    kind             project
    status           active
    attention        focus
    created          2026-11-01
    updated          2026-11-01
    activity         2026-11-01   created (clock degraded: not a git repository)
    quiet_days       2            page
        pinax.toml quiet.focus = 5
        page = 2   ← applies
    lead_days        never        default due.lead_days
        default due.lead_days = 0   ← applies
    ");
    insta::assert_snapshot!(s.pinax(&["config", "--page", "project-x", "--json"]).ok().stdout, @r#"
    {
      "page": "projects/project-x.md",
      "kind": "project",
      "status": "active",
      "attention": "focus",
      "dates": {
        "created": "2026-11-01",
        "updated": "2026-11-01"
      },
      "activity": {
        "date": "2026-11-01",
        "evidence": "created",
        "clock": "degraded",
        "detail": "not a git repository"
      },
      "settings": {
        "quiet_days": {
          "value": 2,
          "source": "page",
          "chain": [
            {
              "layer": "pinax.toml quiet.focus",
              "value": "5",
              "applies": false
            },
            {
              "layer": "page",
              "value": "2",
              "applies": true
            }
          ]
        },
        "lead_days": {
          "value": 0,
          "source": "default due.lead_days",
          "chain": [
            {
              "layer": "default due.lead_days",
              "value": "0",
              "applies": true
            }
          ]
        }
      }
    }
    "#);
}

/// A row of the worked table: the page's attention, its own `quiet_days` and its status, then the value in force,
/// its source and the chain's labels when the row checks them.
type Row<'a> = (&'a str, &'a str, &'a str, i64, &'a str, &'a [&'a str]);

/// brain's worked `quiet_days` table (`PageChain.TABLE`, less the flag's rows: no command here takes one).
#[test]
fn quiet_days_follows_brains_worked_table() {
    let table: &[Row<'_>] = &[
        ("focus", "", "active", 5, "pinax.toml quiet.focus", &[]),
        (
            "",
            "",
            "active",
            30,
            "ancestor areas/example-area.md",
            &["pinax.toml quiet.ordinary", "ancestor areas/example-area.md"],
        ),
        ("", "0", "active", 0, "page", &[]),
        ("focus", "2", "active", 2, "page", &["pinax.toml quiet.focus", "page"]),
        ("", "9", "active", 9, "page", &[]),
        ("tracking", "", "active", 21, "default quiet.tracking", &[]),
        // A blocked page answers to quiet.blocked alone.
        ("", "5", "blocked", 0, "default quiet.blocked", &["default quiet.blocked"]),
    ];
    let s = store();
    for &(attention, own, status, value, source, labels) in table {
        let mut extra = String::new();
        if !attention.is_empty() {
            extra += &format!("attention: {attention}\n");
        }
        if !own.is_empty() {
            extra += &format!("quiet_days: {own}\n");
        }
        project_x(&s, status, &extra);
        let row = format!("attention {attention:?}, own {own:?}, {status}");
        let setting = &document(&s, "project-x")["settings"]["quiet_days"];
        assert_eq!((&setting["value"], &setting["source"]), (&json!(value), &json!(source)), "{row}");
        let found = chain(setting);
        let applies: Vec<bool> = found.iter().map(|(_, hit)| *hit).collect();
        assert_eq!(applies.iter().filter(|hit| **hit).count(), 1, "{row}: one layer applies");
        assert_eq!(applies.last(), Some(&true), "{row}: the last layer applies");
        if !labels.is_empty() {
            assert_eq!(found.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), labels, "{row}");
        }
        let shown = if value == 0 { "never".to_owned() } else { value.to_string() };
        let line = text(&s, "project-x").lines().find(|l| l.starts_with("quiet_days ")).map(str::to_owned);
        let words = line.as_deref().map(|l| l.split_whitespace().take(2).collect::<Vec<_>>());
        assert_eq!(words, Some(vec!["quiet_days", shown.as_str()]), "{row}: a 0 from a layer is shown as never");
    }
}

/// brain's `test_the_nearest_ancestor_wins`.
#[test]
fn the_nearest_ancestor_that_sets_a_field_wins() {
    let s = store();
    s.write("goals/example-goal.md", &page("Goal", "goal", "active", "parent: \"[[example-area]]\"\n"));
    s.write("projects/project-x.md", &page("Project X", "project", "active", "parent: \"[[example-goal]]\"\n"));
    let y = "parent: \"[[project-x]]\"\nquiet_days: 3\n";
    s.write("projects/project-y.md", &page("Project Y", "project", "active", y));
    s.write("projects/project-z.md", &page("Project Z", "project", "active", "parent: \"[[project-y]]\"\n"));
    let quiet = |slug: &str| document(&s, slug)["settings"]["quiet_days"].clone();
    assert_eq!(quiet("project-x")["value"], json!(30));
    let z = quiet("project-z");
    assert_eq!((&z["value"], &z["source"]), (&json!(3), &json!("ancestor projects/project-y.md")));
    assert_eq!(
        chain(&z),
        [
            ("pinax.toml quiet.ordinary".to_owned(), false),
            ("ancestor areas/example-area.md".to_owned(), false),
            ("ancestor projects/project-y.md".to_owned(), true),
        ],
        "every ancestor that sets it, farthest first"
    );
}

/// A value the field does not take sets nothing, on the page or on an ancestor; nor does a field on a page it is not
/// allowed on (a goal's own `quiet_days`), though the goal still inherits it.
#[test]
fn a_value_the_field_does_not_take_sets_nothing() {
    let s = store();
    s.write("areas/example-area.md", &page("Area", "area", "active", "quiet_days: lots\n"));
    project_x(&s, "active", "quiet_days: 400\n");
    let setting = &document(&s, "project-x")["settings"]["quiet_days"];
    assert_eq!((&setting["value"], &setting["source"]), (&json!(10), &json!("pinax.toml quiet.ordinary")));
    assert_eq!(chain(setting).len(), 1);

    s.write("areas/example-area.md", &page("Area", "area", "active", "quiet_days: 30\n"));
    let goal = "parent: \"[[example-area]]\"\nquiet_days: 9\n";
    s.write("goals/example-goal.md", &page("Goal", "goal", "active", goal));
    let setting = &document(&s, "example-goal")["settings"]["quiet_days"];
    assert_eq!((&setting["value"], &setting["source"]), (&json!(30), &json!("ancestor areas/example-area.md")));
}

/// A page of no work kind takes `lead_days` only when it has a `due`, and inherits it; a page with neither takes no
/// setting at all.
#[test]
fn a_page_with_a_due_date_takes_lead_days_from_its_ancestors() {
    let s = store();
    s.write("areas/example-area.md", &page("Area", "area", "active", "lead_days: 7\n"));
    let extra = "parent: \"[[example-area]]\"\ndue: 2027-01-10\n";
    s.write("resources/ref.md", &page("Ref", "resource", "active", extra));
    let doc = document(&s, "ref");
    assert_eq!(doc["dates"], json!({"created": "2026-11-01", "updated": "2026-11-01", "due": "2027-01-10"}));
    let settings = doc["settings"].as_object().expect("settings");
    assert_eq!(settings.keys().collect::<Vec<_>>(), ["lead_days"]);
    let lead = &settings["lead_days"];
    assert_eq!((&lead["value"], &lead["source"]), (&json!(7), &json!("ancestor areas/example-area.md")));

    s.write("resources/plain.md", &page("Plain", "resource", "active", ""));
    let doc = document(&s, "plain");
    assert_eq!((&doc["settings"], &doc["attention"]), (&json!({}), &Value::Null));
    assert!(!text(&s, "plain").contains("lead_days"));
}

/// A person takes the owed alert and the review cycle, neither inherited, and shows its dstask tag: its own, else its
/// file's stem. A configured anchor is a date, an unset one null.
#[test]
fn a_person_shows_its_alert_its_review_cycle_and_its_dstask_tag() {
    let s = store();
    s.write("pinax.toml", &format!("{QUIET}[reviews]\ncycle = \"6m\"\nanchor = 2026-01-05\n"));
    let pat = "tags: [person]\nowed_alert_days: 5\n";
    s.write("resources/pat-doe.md", &page("Pat Doe", "resource", "active", pat));
    let doc = document(&s, "pat-doe");
    let settings = doc["settings"].as_object().expect("settings");
    assert_eq!(settings.len(), 3);
    let pick = |name: &str| (settings[name]["value"].clone(), settings[name]["source"].clone());
    assert_eq!(pick("owed_alert_days"), (json!(5), json!("page")));
    assert_eq!(pick("review_cycle"), (json!("6m"), json!("pinax.toml reviews.cycle")));
    assert_eq!(pick("review_anchor"), (json!("2026-01-05"), json!("pinax.toml reviews.anchor")));
    let shown = text(&s, "pat-doe");
    let rows: Vec<&str> =
        shown.lines().filter_map(|l| l.split_whitespace().next()).filter(|w| w.contains('_')).collect();
    assert_eq!(rows, ["owed_alert_days", "review_cycle", "review_anchor", "dstask_tag"], "brain's order");
    assert!(shown.contains("\nowed_alert_days  5            page\n"), "{shown}");
    assert!(shown.ends_with("\ndstask_tag       pat-doe      filename stem\n"), "{shown}");

    let own = "tags: [person]\ndstask_tag: pat\nreview_cycle: 3m\n";
    s.write("resources/pat-doe.md", &page("Pat Doe", "resource", "active", own));
    s.write("pinax.toml", QUIET);
    let doc = document(&s, "pat-doe");
    assert_eq!(doc["settings"]["review_cycle"]["value"], json!("3m"));
    assert_eq!(doc["settings"]["review_anchor"]["value"], Value::Null);
    let shown = text(&s, "pat-doe");
    assert!(shown.contains("\nreview_anchor    (unset)      default reviews.anchor\n"), "{shown}");
    assert!(shown.ends_with("\ndstask_tag       pat          page\n"), "{shown}");
}

/// A series takes its grace days, its own or the configuration's (an ancestor's never reaches it: only `lead_days`
/// and `quiet_days` inherit), and shows its dstask tag.
#[test]
fn a_series_shows_its_grace_days_and_its_dstask_tag() {
    let s = store();
    s.write("areas/example-area.md", &page("Area", "area", "active", "grace_days: 4\n"));
    let extra = "parent: \"[[example-area]]\"\ntags: [series]\nwith: [\"[[pat-doe]]\"]\n";
    s.write("resources/weekly.md", &page("Weekly", "resource", "active", extra));
    let doc = document(&s, "weekly");
    let grace = &doc["settings"]["grace_days"];
    assert_eq!((&grace["value"], &grace["source"]), (&json!(0), &json!("default meetings.grace_days")));
    assert!(text(&s, "weekly").ends_with("\ndstask_tag       weekly       filename stem\n"));
    s.write("resources/weekly.md", &page("Weekly", "resource", "active", &format!("{extra}grace_days: 2\n")));
    let grace = &document(&s, "weekly")["settings"]["grace_days"];
    assert_eq!((&grace["value"], &grace["source"]), (&json!(2), &json!("page")));
}

/// With the history, the clock's state is ok and said nowhere; an area's activity is its newest descendant's.
#[test]
fn the_activity_is_the_clocks_and_an_areas_is_its_descendants() {
    let s = store();
    s.git_init();
    project_x(&s, "active", "");
    s.commit_on("2026-11-01", "store: 4 files");
    s.write("projects/project-x.md", &(s.read("projects/project-x.md") + "\nmore work\n"));
    let sha = s.commit_on("2026-11-20", "projects: 1 file");
    let short = &sha[..7];
    let doc = document(&s, "project-x");
    assert_eq!(
        doc["activity"],
        json!({"date": "2026-11-20", "evidence": format!("commit {short}"), "clock": "ok", "detail": null})
    );
    let line = text(&s, "project-x").lines().find(|l| l.starts_with("activity ")).map(str::to_owned);
    assert_eq!(line, Some(format!("activity         2026-11-20   commit {short}")));
    let area = document(&s, "example-area")["activity"].clone();
    assert_eq!(area["evidence"], json!(format!("descendant projects/project-x.md: commit {short}")));
}

/// A page with no activity date shows `none` and `no date`.
#[test]
fn a_page_with_no_date_has_no_activity() {
    let s = store();
    s.write("resources/undated.md", "---\ntitle: Undated\nkind: resource\nstatus: active\n---\n\n# Undated\n");
    let doc = document(&s, "undated");
    assert_eq!((&doc["activity"]["date"], &doc["activity"]["evidence"]), (&Value::Null, &Value::Null));
    let line = text(&s, "undated").lines().find(|l| l.starts_with("activity ")).map(str::to_owned);
    assert_eq!(line.as_deref(), Some("activity         none         no date (clock degraded: not a git repository)"));
}

/// A page without frontmatter is refused, and a reference that names no page.
#[test]
fn a_page_without_frontmatter_is_refused() {
    let s = store();
    s.write("resources/bare.md", "# Bare\n\nno frontmatter here\n");
    let run: Run = s.pinax(&["config", "--page", "bare"]).code(1);
    assert_eq!(run.said(), ["pinax: resources/bare.md is not a page with frontmatter"]);
    assert_eq!(run.stdout, "");
    let run = s.pinax(&["config", "--page", "nowhere", "--json"]).code(1);
    assert_eq!(run.said(), ["pinax: no page matching 'nowhere'"]);
}
