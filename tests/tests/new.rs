//! `pinax new KIND SLUG` (E12; brain.py 3905–4362: the body skeletons and `cmd_new`, its shape branches for series,
//! reviews and evidence left to E31, E33 and E34): one page created, schema-perfect, with its kind's skeleton (or its
//! shape's), its path printed, and nothing else in the store changed. The slug is whitelisted part by part; an event's
//! file name takes today's date from the clock; a stem another file of the store already has is refused, as is a page
//! that would break the schema or the horizon rule. The cases are brain's (test_fast_fields, test_fast_dates,
//! test_fast_horizon, test_fast_gate and the writer rows of test_slow_encryption), renamed by the glossary.

use pinax_spec::{Sandbox, fm};

/// A clean store at the harness's clock (2026-01-15).
fn store() -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    s
}

/// `pinax new <args>`, which must succeed printing `path` alone and change nothing but create that file; its text.
#[track_caller]
fn created(s: &Sandbox, args: &[&str], path: &str) -> String {
    let before = s.tree();
    let run = s.pinax(&[&["new"], args].concat()).ok();
    assert_eq!(run.stdout, format!("{path}\n"));
    assert_eq!(run.said(), Vec::<&str>::new(), "new says nothing on stderr");
    let mut after = s.tree();
    assert!(after.remove(path).is_some(), "{path} was not created");
    assert_eq!(after, before, "new changed a file besides {path}");
    s.read(path)
}

/// `pinax new <args>`, which must exit with `code` and write nothing; what it said on stderr.
#[track_caller]
fn refused(s: &Sandbox, args: &[&str], code: i32) -> String {
    let before = s.tree();
    let run = s.pinax(&[&["new"], args].concat()).code(code);
    assert_eq!(run.stdout, "");
    assert_eq!(s.tree(), before, "a refused new changed the store");
    run.said().join("\n")
}

// ------------------------------------------------------------------ skeletons

#[test]
fn a_project_is_schema_perfect_with_its_skeleton() {
    let s = store();
    let text = created(&s, &["project", "project-x"], "projects/project-x.md");
    insta::assert_snapshot!(text, @r###"
---
title: Project X
kind: project
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
---

# Project X

<!-- 2-4 lines: what this is, why it matters now, and what "done" looks like. REWRITE. -->
<!-- TODO: fill -->

**Next:** <!-- one concrete action; mirror it into the `next` field -->

## Why this exists

<!-- The rationale, written once so it isn't re-litigated. Touch only if the premise changes. -->

## Current state

<!-- REWRITE IN PLACE. Never add a second dated "where it stands" section.
     Stamp what you actually checked: "verified against the code 2026-07-26",
     and mirror that date into the `verified` field. -->

## Decisions

<!-- APPEND. `### <decision> — <date>`, each with why + consequences.
     Superseded ones stay, struck through, pointing at what replaced them. -->

## Open

<!-- Questions, risks, blockers. Delete lines as they close — this section should SHRINK. -->

## Tracker

<!-- Optional. One line per external issue, locally annotated. Link, don't duplicate. -->

## Drift

<!-- Optional. Where the design doc, the tracker and the code disagree. Stamp the check date. -->

## Links & sources
"###);
    assert!(text.ends_with("## Links & sources\n"), "{text:?}");
}

#[test]
fn an_initiative_is_a_project_page_in_projects() {
    let s = store();
    let text = created(&s, &["initiative", "big-push"], "projects/big-push.md");
    assert!(text.starts_with("---\ntitle: Big Push\nkind: initiative\nstatus: idea\n"), "{text}");
    assert!(text.contains("\n## Why this exists\n"), "the project skeleton: {text}");
}

#[test]
fn a_goal_has_the_goal_skeleton() {
    let s = store();
    let text = created(&s, &["goal", "ship-it"], "goals/ship-it.md");
    insta::assert_snapshot!(text, @r###"
---
title: Ship It
kind: goal
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
---

# Ship It

<!-- 2-4 lines: the outcome by `due`, and why it earns its place: a quarter goal is one
     of the 3-5 live slots; a half or year goal (`horizon`) is the longer outcome
     the quarter goals under it serve. REWRITE. -->
<!-- TODO: fill -->

**Next:** <!-- one concrete action; mirror it into the `next` field -->

## Why this goal

<!-- The rationale, written once so it isn't re-litigated. Touch only if the premise changes. -->

## Success criteria

<!-- REWRITE IN PLACE. Falsifiable — each line checkable true/false at `due`:
     "shipped X", "p95 under Y", not "made progress on X". -->

## Milestones

<!-- APPEND, then check off. `- [ ]` checkbox lines: review counts checked vs
     total from here at read time — never store a percentage anywhere. A dated one,
     `- [ ] 2027-03-31 — <text>` (a real date, an em dash, the text), is due like a
     `due` date: it shows in `pinax day` and goes overdue. -->

## Decisions

<!-- APPEND. `### <decision> — <date>`, each with why + consequences.
     Superseded ones stay, struck through, pointing at what replaced them. -->

## Open

<!-- Questions, risks, blockers. Delete lines as they close — this section should SHRINK. -->
"###);
}

#[test]
fn an_area_has_the_area_skeleton() {
    let s = store();
    let text = created(&s, &["area", "health"], "areas/health.md");
    insta::assert_snapshot!(text, @r###"
---
title: Health
kind: area
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
---

# Health

<!-- 2-4 lines: the responsibility, and what "healthy" looks like.
     No end state — if it has one, it's a project, not an area. -->
<!-- TODO: fill -->

## The line I hold

<!-- The position you defend. Rewriting this is rare and deserves a log entry. -->

## Current state

<!-- REWRITE IN PLACE. Where adoption/health actually is, and when you last checked. -->

## Live threads

<!-- `### <thread> — <date>` per open debate: positions, who holds what, where it stands.
     Close one by moving its outcome into Decisions, then DELETE it here. -->

## Decisions

<!-- APPEND. -->

## Wins

<!-- Optional (a career area, say). APPEND: `- <date> — <what you delivered> — <evidence link>`.
     The proof you'll want at review or negotiation time, written while it's fresh. -->

## Links & sources
"###);
}

#[test]
fn a_moc_has_the_moc_skeleton() {
    let s = store();
    let text = created(&s, &["moc", "people-map"], "mocs/people-map.md");
    insta::assert_snapshot!(text, @r###"
---
title: People Map
kind: moc
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
---

# People Map

<!-- What this map is for, and the rule for what belongs in it. -->
<!-- TODO: fill -->

<!-- If entries need a legend or grouping convention, state it in one line. -->

## Pages

<!-- One line per member: `- [[page]] — <its role in THIS map>` (index.md
     already carries the summary; the role is what this map adds). A real
     [[link]] only — the gate rejects links to pages that don't exist. -->

## Not here (and why)

<!-- Optional. Near-misses, so the boundary of the map is explicit. -->
"###);
}

#[test]
fn a_resource_has_the_resource_skeleton() {
    let s = store();
    let text = created(&s, &["resource", "how-to"], "resources/how-to.md");
    insta::assert_snapshot!(text, @r###"
---
title: How To
kind: resource
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
---

# How To

<!-- What this is, where it came from, and what it's useful FOR. -->
<!-- TODO: fill -->

**As of:** <date>
<!-- Reference material goes stale silently — stamp it, and mirror into `verified`. -->

## Takeaway

<!-- The compiled version. If a verbatim artifact exists, point at it; don't paraphrase it away. -->

## Relevance

<!-- Which pages consume this, and why. -->

## Source

<!-- Verbatim URL or artifact path. Never paraphrased. -->
"###);
}

#[test]
fn a_person_is_a_resource_tagged_person_with_its_skeleton() {
    let s = store();
    let text = created(&s, &["resource", "pat-doe", "--person"], "resources/pat-doe.md");
    insta::assert_snapshot!(text, @r###"
---
title: Pat Doe
kind: resource
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
tags: [person]
---

# Pat Doe

<!-- Who they are, in one line, and how you know them. -->
<!-- TODO: fill -->

- Contact: <!-- handle / email / phone — whatever exists; omit what doesn't -->

## Context

<!-- What they own, positions they hold, history worth not re-deriving.
     Keep to what you need to work with them — no PII you don't need. -->

## Where we overlap

<!-- Pages in this brain that involve them. -->

Part of [[people]].
"###);
}

#[test]
fn an_org_is_a_resource_tagged_org_with_its_skeleton() {
    let s = store();
    let text = created(&s, &["resource", "acme", "--org"], "resources/acme.md");
    insta::assert_snapshot!(text, @r###"
---
title: Acme
kind: resource
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
tags: [org]
---

# Acme

<!-- Who they are in one line, and your relationship (employer, client, vendor, counterparty). -->
<!-- TODO: fill -->

## Context

<!-- The facts you keep re-deriving: what they do, legal entity, size, how
     they're organised, key people ([[person]] links). REWRITE IN PLACE. -->

## Relationship

<!-- REWRITE IN PLACE. Your current terms with them, and since when. -->

## History

<!-- APPEND. `- <date> — <event> — [[page]]`, one line each; the page holds the detail. -->

Part of [[orgs]].
"###);
}

#[test]
fn a_shape_tag_given_as_a_tag_still_gives_its_skeleton() {
    // `--tags person` without the flag still gets the person shape, as before brain's v16.
    let s = store();
    let text = created(&s, &["resource", "sam-roe", "--tags", "person"], "resources/sam-roe.md");
    assert!(text.contains("\ntags: [person]\n"), "{text}");
    assert!(text.contains("\n## Where we overlap\n"), "the person skeleton: {text}");
    let text = created(&s, &["resource", "beta", "--tags", "x,org"], "resources/beta.md");
    assert!(text.contains("\ntags: [org, x]\n"), "{text}");
    assert!(text.contains("\n## Relationship\n"), "the org skeleton: {text}");
}

// ------------------------------------------------------------------ fields

#[test]
fn every_field_flag_writes_its_field_in_the_registry_s_order() {
    let s = store();
    let args = [
        "project",
        "p",
        "--title",
        "The P",
        "--status",
        "active",
        "--attention",
        "focus",
        "--summary",
        "What it is",
        "--next",
        "call them",
        "--due",
        "2026-03-31",
        "--parent",
        "hub",
        "--tags",
        "b, a,b,,",
    ];
    let text = created(&s, &args, "projects/p.md");
    let fm = text.split("\n---\n").next().expect("frontmatter");
    assert_eq!(
        fm,
        "---\ntitle: The P\nkind: project\nstatus: active\nattention: focus\nnext: call them\nowner: me\ncreated: \
         2026-01-15\nupdated: 2026-01-15\nstarted: 2026-01-15\ndue: 2026-03-31\nsummary: What it is\nparent: \
         \"[[hub]]\"\ntags: [a, b]"
    );
    assert!(text.contains("\n# The P\n"), "the title heads the body: {text}");
}

#[test]
fn a_parent_already_a_reference_is_kept() {
    let s = store();
    let text = created(&s, &["project", "p", "--parent", "[[areas/hub]]"], "projects/p.md");
    assert!(text.contains("\nparent: \"[[areas/hub]]\"\n"), "{text}");
}

#[test]
fn done_stamps_finished() {
    // test_fast_dates: `new --status done` stamps `finished` (the page reads as done everywhere).
    let s = store();
    let text = created(&s, &["project", "done", "--status", "done", "--due", "2026-12-10"], "projects/done.md");
    assert!(text.contains("\nstatus: done\n"), "{text}");
    assert!(text.contains("\nfinished: 2026-01-15\ndue: 2026-12-10\n"), "{text}");
    assert!(!text.contains("started:"), "{text}");
    let run = s.pinax(&["q", "--due-within", "400", "--json"]).ok();
    assert_eq!(run.json(), serde_json::json!([]), "a done page is never due");
}

#[test]
fn the_dates_are_the_clock_s() {
    let s = Sandbox::new().at("2026-07-04T23:30:00Z");
    s.clean_store();
    let text = created(&s, &["area", "home"], "areas/home.md");
    assert!(text.contains("\ncreated: 2026-07-04\nupdated: 2026-07-04\n"), "{text}");
}

#[test]
fn the_title_is_the_slug_s_last_part_in_title_case() {
    let s = store();
    let text = created(&s, &["resource", "notes/v2x-it_s-ok"], "resources/notes/v2x-it_s-ok.md");
    // Python's str.title(): every letter after a non-letter starts a word.
    assert!(text.starts_with("---\ntitle: V2X It_S Ok\n"), "{text}");
    let text = created(&s, &["resource", "2025-12-31-year-end"], "resources/2025-12-31-year-end.md");
    assert!(text.starts_with("---\ntitle: Year End\n"), "a date prefix is the file name's, not the title's: {text}");
}

#[test]
fn an_empty_text_flag_is_no_value() {
    let s = store();
    let args =
        ["project", "p", "--title", "", "--summary", "", "--next", "", "--due", "", "--parent", "", "--tags", ""];
    let text = created(&s, &args, "projects/p.md");
    let fm = text.split("\n---\n").next().expect("frontmatter");
    assert_eq!(fm, "---\ntitle: P\nkind: project\nstatus: idea\nowner: me\ncreated: 2026-01-15\nupdated: 2026-01-15");
}

#[test]
fn a_value_that_breaks_the_schema_is_refused() {
    let s = store();
    let said = refused(&s, &["project", "p", "--due", "someday"], 1);
    assert_eq!(
        said,
        "pinax: refusing to write invalid page:\n  projects/p.md: due 'someday' is not an ISO YYYY-MM-DD date"
    );
}

#[test]
fn new_cannot_make_a_series_without_with() {
    let s = store();
    let said = refused(&s, &["resource", "n-0000a1", "--tags", "series"], 1);
    assert!(said.starts_with("pinax: refusing to write invalid page:\n  resources/n-0000a1.md: series without 'with'"));
}

#[test]
fn a_value_outside_a_flag_s_choices_is_a_usage_error() {
    let s = store();
    for args in [
        &["thing", "x"][..],
        &["project", "x", "--status", "wip"],
        &["project", "x", "--attention", "high"],
        &["goal", "x", "--horizon", "decade"],
    ] {
        refused(&s, args, 2);
    }
}

#[test]
fn a_page_set_made_by_new_checks_clean() {
    // test_fast_fields' UntouchedWithoutConfig.
    let s = store();
    created(&s, &["area", "example-area"], "areas/example-area.md");
    created(&s, &["goal", "example-goal", "--parent", "example-area"], "goals/example-goal.md");
    created(&s, &["project", "project-x", "--parent", "example-goal", "--status", "active"], "projects/project-x.md");
    let run = s.pinax(&["check", "--strict"]).ok();
    assert_eq!(run.warnings(), Vec::<&str>::new());
}

// ------------------------------------------------------------------ slugs

#[test]
fn a_slug_may_carry_directories() {
    let s = store();
    created(&s, &["resource", "scripts/deploy"], "resources/scripts/deploy.md");
    let text = created(&s, &["resource", "scripts/build/"], "resources/scripts/build.md");
    assert!(text.starts_with("---\ntitle: Build\n"), "{text}");
}

#[test]
fn a_slug_outside_the_whitelist_is_refused() {
    let s = store();
    for slug in
        ["", ".", "..", "../x", "a/../b", ".hidden", "a/.b", "a/-x", "_x", "a b", "a\\b", "/abs", "a//b/é", "x?"]
    {
        let said = refused(&s, &["project", slug], 1);
        assert_eq!(said, format!("pinax: invalid slug '{slug}'"), "{slug:?}");
    }
}

#[test]
fn an_omitted_slug_is_an_invalid_slug() {
    let s = store();
    let said = refused(&s, &["project"], 1);
    assert!(said.starts_with("pinax: invalid slug"), "{said}");
}

#[test]
fn a_page_already_there_is_refused() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "idea", &[], ""));
    assert_eq!(refused(&s, &["project", "p"], 1), "pinax: page already exists: projects/p.md");
}

#[test]
fn a_stem_another_file_has_is_refused() {
    let s = store();
    s.write("areas/p.md", &fm("P", "area", "idea", &[], ""));
    s.write("raw/p.md", "a raw note\n");
    assert_eq!(
        refused(&s, &["project", "p"], 1),
        "pinax: a page named 'p' already exists (areas/p.md, raw/p.md) — bare [[p]] links would be ambiguous; pick \
         another slug, or `pinax mv` the old page first"
    );
    s.write("resources/deep/q.md", "# q\n");
    assert_eq!(
        refused(&s, &["resource", "other/q"], 1),
        "pinax: a page named 'q' already exists (resources/deep/q.md) — bare [[q]] links would be ambiguous; pick \
         another slug, or `pinax mv` the old page first"
    );
}

#[test]
fn a_file_out_of_the_store_s_pages_reserves_no_stem() {
    let s = store();
    s.write("tmp/p.md", "scratch\n");
    s.write(".drafts/p.md", "a hidden draft\n");
    created(&s, &["project", "p"], "projects/p.md");
}

#[test]
fn in_a_git_store_an_ignored_file_reserves_no_stem() {
    let s = Sandbox::new();
    s.crypt_store();
    s.write(".gitignore", "drafts/\n");
    s.write("drafts/q.md", "an ignored draft\n");
    s.write("notes/r.md", "an untracked note\n");
    created(&s, &["project", "q"], "projects/q.md");
    let said = refused(&s, &["project", "r"], 1);
    assert!(said.starts_with("pinax: a page named 'r' already exists (notes/r.md)"), "{said}");
}

// ------------------------------------------------------------------ events

#[test]
fn an_event_s_file_name_takes_today_s_date() {
    let s = store();
    let text = created(&s, &["resource", "standup", "--event"], "resources/2026-01-15-standup.md");
    insta::assert_snapshot!(text, @r###"
---
title: Standup
kind: resource
status: done
owner: me
created: 2026-01-15
updated: 2026-01-15
finished: 2026-01-15
tags: [event]
---

# Standup

<!-- One line: what this occasion is, when, with whom — and what it serves (the `parent`). -->
<!-- TODO: fill -->

## Before

<!-- Optional. Prep: the questions, the script, the positions going in. -->

## What happened

<!-- What was said and decided, as recorded at the time. Don't rewrite the record later —
     a correction gets its own dated line. -->

## Follow-ups

<!-- Actions → dstask; decisions → the parent's ## Decisions. Delete each line once it has moved. -->
"###);
}

#[test]
fn an_event_s_date_is_the_clock_s() {
    let s = Sandbox::new().at("2026-03-01T23:30:00Z");
    s.clean_store();
    created(&s, &["resource", "trips/late-call", "--event"], "resources/trips/2026-03-01-late-call.md");
}

#[test]
fn a_dated_event_slug_is_kept_as_given() {
    let s = store();
    let text = created(&s, &["resource", "2025-12-31-retro", "--event"], "resources/2025-12-31-retro.md");
    assert!(text.starts_with("---\ntitle: Retro\n"), "{text}");
}

#[test]
fn an_event_written_ahead_takes_the_status_given() {
    let s = store();
    let text =
        created(&s, &["resource", "offsite", "--event", "--status", "planned"], "resources/2026-01-15-offsite.md");
    assert!(text.contains("\nstatus: planned\n"), "{text}");
    assert!(!text.contains("finished:"), "{text}");
}

// ------------------------------------------------------------------ digests

#[test]
fn a_digest_is_pinned_to_its_raw_file() {
    let s = store();
    s.write("raw/2026-01-10-contract.md", "raw text\n");
    let args = ["resource", "contract-notes", "--digest-of", "raw/2026-01-10-contract.md", "--parent", "hub"];
    let text = created(&s, &args, "resources/contract-notes.md");
    insta::assert_snapshot!(text, @r###"
---
title: Contract Notes
kind: resource
status: idea
owner: me
created: 2026-01-15
updated: 2026-01-15
parent: "[[hub]]"
source: "[[raw/2026-01-10-contract]]"
sha256: 72cb45cc2e6f9cdb33f51b8871e80e4eed2e29655e2bac0002f7f58470871382
tags: [digest]
---

# Contract Notes

<!-- What the source is, who produced it, and why it was kept. -->
<!-- TODO: fill -->

## Key facts

<!-- The load-bearing content with locators (§, page, clause, timestamp), so any claim can be
     checked against the source without reading all of it. Numbers, dates and terms verbatim. -->

## What it means here

<!-- How it bears on the parent page: the judgment the source itself doesn't hold. -->

## Not covered

<!-- Optional. What the source is silent on, so nobody assumes it answered. -->
"###);
    // a bare stem names the one raw/ file that has it
    let text = created(&s, &["resource", "by-stem", "--digest-of", "2026-01-10-contract"], "resources/by-stem.md");
    assert!(text.contains("\nsource: \"[[raw/2026-01-10-contract]]\"\n"), "{text}");
}

#[test]
fn a_digest_of_what_is_no_raw_source_is_refused() {
    let s = store();
    s.write("raw/inbox/2026-01-10-0900-e-0000abcd.md", "a capture\n");
    s.write("notes/x.md", "not raw\n");
    assert_eq!(
        refused(&s, &["resource", "d", "--digest-of", "raw/inbox/2026-01-10-0900-e-0000abcd.md"], 1),
        "pinax: a file in raw/inbox/ is a queue entry, not a source — file it into a page instead"
    );
    for named in ["raw/none.md", "notes/x.md", "none"] {
        assert_eq!(
            refused(&s, &["resource", "d", "--digest-of", named], 1),
            format!(
                "pinax: --digest-of '{named}': not a raw/ markdown file (a PDF is digested through its -fulltext.md \
                 sibling)"
            )
        );
    }
}

// ------------------------------------------------------------------ shapes on other kinds

#[test]
fn a_shape_is_a_resource() {
    let s = store();
    s.write("raw/r.md", "raw text\n");
    for (flag, said) in [
        (&["--person"][..], "pinax: --person applies to `new resource` (a person page is a resource)"),
        (&["--org"], "pinax: --org applies to `new resource` (an org page is a resource)"),
        (&["--event"], "pinax: --event applies to `new resource` (an event page is a resource)"),
        (&["--digest-of", "raw/r.md"], "pinax: --digest-of applies to `new resource` (a digest page is a resource)"),
    ] {
        assert_eq!(refused(&s, &[&["area", "x"][..], flag].concat(), 1), said, "{flag:?}");
    }
}

#[test]
fn a_page_takes_one_shape() {
    let s = store();
    refused(&s, &["resource", "x", "--person", "--org"], 2);
    refused(&s, &["resource", "x", "--event", "--digest-of", "raw/r.md"], 2);
}

// ------------------------------------------------------------------ horizons

#[test]
fn a_goal_takes_a_horizon() {
    let s = store();
    let text = created(&s, &["goal", "g3", "--horizon", "year"], "goals/g3.md");
    assert!(text.contains("\nupdated: 2026-01-15\nhorizon: year\n"), "{text}");
    assert_eq!(
        refused(&s, &["project", "p1", "--horizon", "year"], 1),
        "pinax: --horizon applies to `new goal` (only a goal reaches beyond the quarter)"
    );
}

#[test]
fn new_refuses_a_goal_that_does_not_reach_less_far_than_its_parent() {
    // test_fast_horizon: test_new_takes_a_horizon_and_keeps_the_rule.
    let s = store();
    s.write("goals/g1.md", &fm("G1", "goal", "idea", &[], ""));
    assert_eq!(
        refused(&s, &["goal", "g2", "--parent", "g1"], 1),
        "pinax: refusing to write invalid page:\n  goals/g2.md: horizon nesting — goal [[g2]] (quarter) sits under \
         goal [[g1]] (quarter), and a parent goal must reach further than its child: `pinax set g1 horizon half` or \
         re-parent the child"
    );
    s.write("goals/g1.md", &fm("G1", "goal", "idea", &[], "horizon: year\n"));
    created(&s, &["goal", "g2", "--parent", "g1"], "goals/g2.md");
    s.pinax(&["check"]).ok();
}

#[test]
fn a_nesting_error_already_in_the_store_does_not_block_a_new_goal() {
    let s = store();
    s.write("goals/a.md", &fm("A", "goal", "idea", &[], ""));
    s.write("goals/b.md", &fm("B", "goal", "idea", &[], "parent: \"[[a]]\"\n"));
    created(&s, &["goal", "c", "--horizon", "half"], "goals/c.md");
}

// ------------------------------------------------------------------ the store's state

#[test]
fn an_unlocked_store_takes_a_new_page() {
    let s = Sandbox::new();
    s.crypt_store();
    created(&s, &["project", "p1", "--status", "active"], "projects/p1.md");
}

#[test]
fn a_locked_store_refuses_it() {
    let s = Sandbox::new();
    s.locked_store();
    assert_eq!(
        refused(&s, &["project", "q"], 1),
        "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"
    );
}

#[test]
fn a_plain_store_refuses_it() {
    let s = Sandbox::new();
    s.git_init();
    s.write("projects/x.md", &fm("X", "project", "idea", &[], ""));
    s.commit_all("projects: 1 file");
    assert_eq!(
        refused(&s, &["project", "q"], 1),
        "pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"
    );
}

#[test]
fn a_link_out_of_the_store_is_never_written_through() {
    let s = store();
    let outside = s.root().join("outside");
    std::fs::create_dir_all(&outside).expect("a directory");
    for dir in ["resources", "projects"] {
        std::fs::create_dir_all(s.store().join(dir)).expect("a directory");
    }
    std::os::unix::fs::symlink(&outside, s.store().join("resources/ext")).expect("a link");
    std::os::unix::fs::symlink(outside.join("gone.md"), s.store().join("projects/gone.md")).expect("a link");
    let run = s.pinax(&["new", "resource", "ext/x"]).code(1);
    assert_eq!(run.said(), ["pinax: resources/ext/x.md: cannot be written (a link leads it out of the store)"]);
    let run = s.pinax(&["new", "project", "gone"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(std::fs::read_dir(&outside).expect("the directory").count(), 0, "nothing was written outside");
}

#[test]
fn an_empty_digest_of_asks_for_no_shape() {
    // brain tests the flag for truth.
    let s = store();
    let text = created(&s, &["resource", "plain", "--digest-of", ""], "resources/plain.md");
    assert!(!text.contains("tags:") && !text.contains("source:"), "{text}");
    created(&s, &["area", "home", "--digest-of", ""], "areas/home.md");
}
