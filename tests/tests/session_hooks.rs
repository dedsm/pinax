use std::path::{Path, PathBuf};

use pinax_spec::workload::{clean_store, project};
use pinax_spec::{Run, Sandbox, WORKSPACES, bin, fm};
use serde_json::{Value, json};

const NOW: &str = "2026-12-07T10:05:00Z";

const SESSION: &str = "5e731cf2";

fn store() -> (Sandbox, PathBuf) {
    let s = clean_store(NOW);
    s.write("workspaces.md", WORKSPACES);
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    let dir = s.home_dir("code/widget");
    (s, dir)
}

fn utf8(p: &Path) -> &str {
    p.to_str().expect("setting up the test: a UTF-8 path")
}

fn hook(s: &Sandbox, agent: &str, input: &Value, env: &[(&str, &str)]) -> Run {
    s.runner(bin()).env(env).input(input.to_string().as_bytes()).run(&["session-start", agent])
}

fn parsed(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("the hook printed no JSON ({e}):\n{}", run.stdout))
}

fn health_hook(s: &Sandbox) -> String {
    s.pinax(&["health", "--hook"]).stdout.trim_end().to_owned()
}

fn where_hook(s: &Sandbox, dir: &Path, session: &str) -> String {
    s.pinax(&["where", "--hook", "--dir", utf8(dir), "--session", session]).ok().stdout.trim_end().to_owned()
}

#[test]
fn ac3d_claude_code_hook_shows_the_tokens_and_gives_the_session_its_workspace() {
    let (s, dir) = store();
    s.write("PERSONAL.md", "# Mine\n\nRead the index first.\n");
    let health = health_hook(&s);
    assert!(health.contains("Workload: 1 overdue") && health.contains("PERSONAL.md"), "{health}");
    let tokens = s.pinax(&["health"]).code(1).stdout.trim_end().to_owned();
    assert_eq!(tokens, "Workload: 1 overdue — run pinax day");
    let place = where_hook(&s, &dir, &format!("claude-code:{SESSION}"));
    let run = hook(&s, "claude-code", &json!({ "cwd": utf8(&dir), "session_id": SESSION }), &[]).ok();
    let doc = parsed(&run);
    assert_eq!(doc["systemMessage"], format!("pinax health: {tokens}"));
    assert_eq!(doc["hookSpecificOutput"]["hookEventName"], "SessionStart");
    let context = doc["hookSpecificOutput"]["additionalContext"].as_str().expect("additionalContext");
    assert!(context.contains(&health), "{context}");
    assert!(context.ends_with(&place), "{context}");
}

#[test]
fn ac3d_a_store_with_no_token_says_nothing_to_the_person() {
    let (s, dir) = store();
    s.write("projects/o1.md", &project("O1", &[]));
    s.write("PERSONAL.md", "# Mine\n\nRead the index first.\n");
    let health = s.pinax(&["health", "--hook"]).ok().stdout.trim_end().to_owned();
    assert!(health.contains("PERSONAL.md"), "{health}");
    let place = where_hook(&s, &dir, &format!("claude-code:{SESSION}"));
    let run = hook(&s, "claude-code", &json!({ "cwd": utf8(&dir), "session_id": SESSION }), &[]).ok();
    let doc = parsed(&run);
    assert_eq!(doc.get("systemMessage"), None, "{doc}");
    let context = doc["hookSpecificOutput"]["additionalContext"].as_str().expect("additionalContext");
    assert!(context.contains(&health), "{context}");
    assert!(context.ends_with(&place), "{context}");
}

#[test]
fn ac3d_antigravity_hook_injects_the_health_and_the_workspace() {
    let (s, dir) = store();
    let health = health_hook(&s);
    let place = where_hook(&s, &dir, &format!("antigravity:{SESSION}"));
    let run = hook(&s, "antigravity", &json!({ "workspaceRoot": utf8(&dir), "conversationId": SESSION }), &[]).ok();
    let doc = parsed(&run);
    let steps: Vec<&str> = doc["injectSteps"]
        .as_array()
        .unwrap_or_else(|| panic!("no injectSteps: {doc}"))
        .iter()
        .map(|step| step["systemMessage"]["systemMessage"].as_str().expect("a step's text"))
        .collect();
    assert_eq!(steps.len(), 2, "{doc}");
    assert!(steps[0].contains(&health), "{}", steps[0]);
    assert_eq!(steps[1], place);
}

#[test]
fn ac3d_skip_pinax_hook_silences_both_hooks() {
    let (s, dir) = store();
    let input = json!({ "cwd": utf8(&dir), "session_id": SESSION });
    for value in ["", "1"] {
        let run = hook(&s, "claude-code", &input, &[("SKIP_PINAX_HOOK", value)]).ok();
        assert_eq!(run.stdout, "", "SKIP_PINAX_HOOK={value:?}");
        let run = hook(&s, "antigravity", &input, &[("SKIP_PINAX_HOOK", value)]).ok();
        assert_eq!(run.stdout.trim_end(), "{}", "SKIP_PINAX_HOOK={value:?}");
    }
}

#[test]
fn ac93a_a_store_pinax_init_made_gives_no_owner_s_instructions_line_in_health_nor_the_session() {
    let s = Sandbox::new().at(NOW);
    s.committed_store();
    assert!(
        !s.read("PERSONAL.md").trim().is_empty(),
        "the new store's PERSONAL.md is its template, which is not blank"
    );
    let dir = s.home_dir("code/widget");
    let health = health_hook(&s);
    let run = hook(&s, "claude-code", &json!({ "cwd": utf8(&dir), "session_id": SESSION }), &[]).ok();
    let doc = parsed(&run);
    let context = doc["hookSpecificOutput"]["additionalContext"].as_str().expect("additionalContext");
    assert!(context.contains(&health), "{context}");
    assert!(!context.contains("owner's instructions"), "{context}");
    let run = s.pinax(&["health", "--no-fetch", "--json"]);
    assert!(!run.json()["hook"].as_str().expect("the hook's text").contains("owner's instructions"), "{}", run.stdout);
}

const FAILED: &str = "pinax health failed — run: pinax health";

const LOST: &str = "pinax where failed — run: pinax where --hook";

fn told_health(health: &str, sync: &str) -> String {
    format!(
        "pinax store health (lines below come from `pinax health --hook`):\n{health}\nOffer the remedy of a store issue \
         once in your first reply (a sync issue: offer {sync}), even if the user asked about something else. If they \
         decline or ignore it, drop it for the rest of the session - never nag twice. A `store:` line only names the \
         store this session works in; it is not an issue and has no remedy. The Workload line is information: mention \
         it only if the user asks about their work."
    )
}

const SYNC: [(&str, &str); 2] =
    [("claude-code", "/pinax --sync"), ("antigravity", "to run the pinax skill with --sync")];

fn as_told(agent: &str, news: Option<&str>, parts: &[String]) -> Value {
    if agent == "antigravity" {
        let steps = parts.iter().map(|part| json!({ "systemMessage": { "systemMessage": part } }));
        return json!({ "injectSteps": steps.collect::<Vec<_>>() });
    }
    let output = json!({ "hookEventName": "SessionStart", "additionalContext": parts.join("\n\n") });
    match news {
        Some(news) => json!({ "systemMessage": format!("pinax health: {news}"), "hookSpecificOutput": output }),
        None => json!({ "hookSpecificOutput": output }),
    }
}

#[test]
fn ac195c_a_session_is_told_the_health_and_the_workspace_word_for_word_in_each_agent_s_form() {
    let (s, dir) = store();
    s.write("PERSONAL.md", "# Mine\n\nRead the index first.\n");
    for (agent, sync) in SYNC {
        let place = where_hook(&s, &dir, &format!("{agent}:{SESSION}"));
        for (due, news) in [(&[("due", "2026-12-05")][..], Some("Workload: 1 overdue — run pinax day")), (&[], None)]
        {
            s.write("projects/o1.md", &project("O1", due));
            let parts = [told_health(&health_hook(&s), sync), place.clone()];
            let run = hook(&s, agent, &json!({ "cwd": utf8(&dir), "session_id": SESSION }), &[]).ok();
            assert_eq!(parsed(&run), as_told(agent, news, &parts), "{agent}");
        }
    }
}

#[test]
fn ac195c_the_folder_and_the_session_are_read_from_what_each_agent_gives_or_else_the_folder_it_runs_in() {
    let (s, dir) = store();
    let elsewhere = s.home_dir("code/other");
    let (at, other) = (utf8(&dir), utf8(&elsewhere));
    let session = |id: &str| Some(id.to_owned());
    for (agent, input, folder, id) in [
        ("claude-code", json!({ "cwd": at, "session_id": "a1" }).to_string(), &dir, session("a1")),
        ("claude-code", json!({ "workspaceRoot": at, "sessionId": "a1" }).to_string(), &elsewhere, None),
        (
            "antigravity",
            json!({ "cwd": at, "workspaceRoot": other, "sessionId": "a1" }).to_string(),
            &dir,
            session("a1"),
        ),
        ("antigravity", json!({ "workspaceRoot": at, "session_id": "a2" }).to_string(), &dir, session("a2")),
        ("antigravity", json!({ "workspace_root": at, "conversationId": "a3" }).to_string(), &dir, session("a3")),
        ("antigravity", json!({ "workspacePath": at, "conversation_id": "a4" }).to_string(), &dir, session("a4")),
        ("claude-code", json!({ "cwd": null }).to_string(), &elsewhere, None),
        ("claude-code", "no JSON".to_owned(), &elsewhere, None),
        ("antigravity", String::new(), &elsewhere, None),
    ] {
        let run = s.runner(bin()).cwd(&elsewhere).input(input.as_bytes()).run(&["session-start", agent]).ok();
        let told = parsed(&run);
        let place = match id {
            Some(id) => where_hook(&s, folder, &format!("{agent}:{id}")),
            None => s.pinax_in(folder, &["where", "--hook"]).ok().stdout.trim_end().to_owned(),
        };
        let said = match agent {
            "claude-code" => told["hookSpecificOutput"]["additionalContext"].as_str(),
            _ => told["injectSteps"][1]["systemMessage"]["systemMessage"].as_str(),
        };
        assert!(said.is_some_and(|said| said.ends_with(&place)), "{agent} {input}: {told}\nnot: {place}");
    }
}

#[test]
fn ac195c_opening_a_session_asks_the_remote_once_and_a_health_that_breaks_is_said_to_the_agent_and_the_person() {
    let s = clean_store(NOW).counting_programs();
    s.bare_remote();
    let _ = s.programs_started();
    hook(&s, "claude-code", &json!({ "cwd": utf8(&s.home()) }), &[]).ok();
    let fetches = s.programs_started().into_iter().filter(|program| program.contains(" fetch ")).count();
    assert_eq!(fetches, 1, "one health, which fetches once");

    let default = s.default_store();
    for broken in [("PINAX_NOW", "no day"), ("PINAX_DIR", utf8(&default))] {
        for (agent, sync) in SYNC {
            let run = hook(&s, agent, &json!({ "cwd": utf8(&s.home()) }), &[broken]).ok();
            let parts = [told_health(FAILED, sync), LOST.to_owned()];
            assert_eq!(parsed(&run), as_told(agent, Some(FAILED), &parts), "{agent} {broken:?}");
        }
    }
}

#[test]
fn ac195c_with_nothing_to_say_claude_code_hears_nothing_and_antigravity_an_empty_answer() {
    let s = Sandbox::new().without("PINAX_NOW").without("PINAX_DIR");
    for (agent, said) in [("claude-code", ""), ("antigravity", "{}\n")] {
        let run = hook(&s, agent, &json!({ "cwd": utf8(&s.home()) }), &[]).ok();
        assert_eq!((run.stdout.as_str(), run.stderr.as_str()), (said, ""), "{agent}");
        let broken = [("SKIP_PINAX_HOOK", ""), ("PINAX_NOW", "no day")];
        let run = hook(&s, agent, &json!({}), &broken).ok();
        assert_eq!(run.stdout, said, "{agent}, silenced");
    }
}

#[test]
fn ac195c_an_agent_pinax_does_not_know_is_a_usage_error_that_names_those_it_does() {
    let run = hook(&clean_store(NOW), "another", &json!({}), &[]).code(2);
    assert!(run.stderr.contains("claude-code") && run.stderr.contains("antigravity"), "{}", run.stderr);
}

#[test]
fn ac183m_the_start_hook_names_the_page_its_session_moved_to_and_none_for_the_day() {
    let s = clean_store(NOW).with_hc();
    let hc = s.real().join("bin/hc");
    let store = s.store();
    let input = json!({ "cwd": utf8(&store), "session_id": SESSION });
    let told = |page: Option<&str>| {
        let address = s.session(page, &["cat"]);
        let env = [("PINAX_PAGE", "projects/x.md"), ("PINAX_HC", utf8(&hc)), ("HC_TERMINAL_ID", &address)];
        let said = parsed(&hook(&s, "claude-code", &input, &env).ok());
        said["hookSpecificOutput"]["additionalContext"].as_str().expect("additionalContext").to_owned()
    };
    let moved = told(Some("resources/pat.md"));
    assert!(moved.contains("in the web app from 'resources/pat.md'") && !moved.contains("projects/x.md"), "{moved}");
    let of_the_day = told(None);
    assert!(!of_the_day.contains("in the web app"), "{of_the_day}");
}

#[test]
fn ac184i_the_start_hook_names_the_task_its_session_works_on() {
    let s = clean_store(NOW).with_hc();
    let id = "0000000b-1111-4111-8111-111111111111";
    let mut task = pinax_spec::task(id, 1, &[], "");
    task["summary"] = json!("Buy the rope");
    s.tasks(&json!([task]));
    let hc = s.real().join("bin/hc");
    let input = json!({ "cwd": utf8(&s.store()), "session_id": SESSION });
    let address = s.session_on(Some(("pinax.task", id)), &["cat"]);
    let env = [("PINAX_PAGE", ""), ("PINAX_TASK", id), ("PINAX_HC", utf8(&hc)), ("HC_TERMINAL_ID", &address)];
    let said = parsed(&hook(&s, "claude-code", &input, &env).ok());
    let told = said["hookSpecificOutput"]["additionalContext"].as_str().expect("additionalContext");
    assert!(told.contains("from the task task:0000000b 'Buy the rope'"), "{told}");
    assert!(told.contains("`pinax task show task:0000000b` reads it whole"), "{told}");
}

#[test]
fn ac206d_a_session_is_told_the_live_projects_of_its_folder() {
    let (s, dir) = store();
    s.write("areas/home.md", &fm("Home", "area", "active", &[], "repos:\n  - ~/code/widget\n"));
    s.write("projects/roof.md", &fm("Roof", "project", "active", &[], "parent: home\nnext: call the roofer\n"));
    let list = "Live projects here:\n- [[roof]] Roof — next: call the roofer";
    for (agent, at) in [
        ("claude-code", "/hookSpecificOutput/additionalContext"),
        ("antigravity", "/injectSteps/1/systemMessage/systemMessage"),
    ] {
        let place = where_hook(&s, &dir, &format!("{agent}:{SESSION}"));
        assert!(place.contains(list), "{place}");
        let run = hook(&s, agent, &json!({ "cwd": utf8(&dir), "session_id": SESSION }), &[]).ok();
        let told = parsed(&run);
        let said = told.pointer(at).and_then(Value::as_str).unwrap_or_else(|| panic!("{agent}: {told}"));
        assert!(said.ends_with(&place), "{agent}: {said}");
    }
}

#[test]
fn ac275d_a_session_of_a_store_that_wants_reports_is_told_when_to_write_one_and_where_to_read_how() {
    let (s, dir) = store();
    let input = json!({ "cwd": utf8(&dir), "session_id": SESSION });
    let told = |agent: &str| parsed(&hook(&s, agent, &input, &[]).ok());
    let reports = format!(
        "This store wants reports of Pinax: when one of its features fails, is missing something or is gone around, \
         write one down with `pinax report fault|wish|around \"<text>\"`, once for each cause, with nothing of what the \
         store holds. How each feature is meant to be used, and what makes a good report: \
         {}/.agents/rules/features.md",
        s.store().display()
    );
    for wanted in [Some(true), None, Some(false)] {
        let said = wanted.map(|wanted| format!("[reports]\nwanted = {wanted}\n")).unwrap_or_default();
        s.write("pinax.toml", &said);
        for (agent, sync) in SYNC {
            let health = told_health(&health_hook(&s), sync);
            let place = where_hook(&s, &dir, &format!("{agent}:{SESSION}"));
            let parts = match wanted {
                Some(true) => vec![health, reports.clone(), place],
                _ => vec![health, place],
            };
            let news = Some("Workload: 1 overdue — run pinax day");
            assert_eq!(told(agent), as_told(agent, news, &parts), "{agent}, {wanted:?}");
        }
    }
    assert!(s.store().join(".agents/rules/features.md").is_file(), "the file it names is of the manual");
}
