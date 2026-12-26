use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::workload::{clean_store, project};
use pinax_spec::{Run, Sandbox, WORKSPACES, checkout};
use serde_json::{Value, json};

const NOW: &str = "2026-12-07T10:05:00Z";

const SESSION: &str = "5e731cf2";

fn script(name: &str) -> PathBuf {
    checkout().join("nix/hooks").join(name)
}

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
    let path = script("session-start.sh");
    let input = input.to_string();
    let mut all = vec![("HOOK", utf8(&path)), ("AGENT", agent), ("HOOK_INPUT", input.as_str())];
    all.extend_from_slice(env);
    s.shell(r#"printf '%s' "$HOOK_INPUT" | bash "$HOOK" "$AGENT""#, &all)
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

fn notify(s: &Sandbox) -> String {
    let sent = s.root().join("sent");
    let recorder = s.root().join("record");
    if !recorder.exists() {
        fs::write(&recorder, "#!/bin/sh\nprintf '%s\\n' \"$1\" >> \"$SENT\"\n").expect("setting up the test: a sender");
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&recorder, fs::Permissions::from_mode(0o755)).expect("setting up the test: a sender");
    }
    let path = script("health-notify.sh");
    s.shell(
        r#"bash "$NOTIFY" "$SENDER""#,
        &[("NOTIFY", utf8(&path)), ("SENDER", utf8(&recorder)), ("SENT", utf8(&sent))],
    )
    .ok();
    fs::read_to_string(&sent).unwrap_or_default()
}

#[test]
fn ac3c_a_due_slot_sends_the_tokens_once() {
    let (s, _) = store();
    assert_eq!(notify(&s), "1 overdue\n");
    assert_eq!(notify(&s), "1 overdue\n");
}

#[test]
fn ac3c_a_store_with_no_token_sends_nothing() {
    let (s, _) = store();
    s.write("projects/o1.md", &project("O1", &[]));
    assert_eq!(notify(&s), "");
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

fn recording_pinax(s: &Sandbox, before: &str) -> (String, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let (dir, runs) = (s.root().join("recorded"), s.root().join("runs"));
    fs::create_dir_all(&dir).expect("a directory");
    let script = format!("#!/bin/sh\necho \"$1\" >>'{}'\n{before}exec '{}' \"$@\"\n", utf8(&runs), utf8(&pinax_spec::bin()));
    fs::write(dir.join("pinax"), script).expect("a program");
    fs::set_permissions(dir.join("pinax"), fs::Permissions::from_mode(0o755)).expect("executable");
    (format!("{}:{}", utf8(&dir), std::env::var("PATH").unwrap_or_default()), runs)
}

#[test]
fn ac162i_opening_a_session_runs_the_health_once_and_says_what_it_said() {
    let (s, dir) = store();
    s.write("PERSONAL.md", "# Mine\n\nRead the index first.\n");
    let (path, runs) = recording_pinax(&s, "");
    for (agent, input) in [
        ("claude-code", json!({ "cwd": utf8(&dir), "session_id": SESSION })),
        ("antigravity", json!({ "workspaceRoot": utf8(&dir), "conversationId": SESSION })),
    ] {
        for (due, tokens) in [(&[("due", "2026-12-05")][..], "Workload: 1 overdue — run pinax day"), (&[], "")] {
            s.write("projects/o1.md", &project("O1", due));
            let health = health_hook(&s);
            let run = hook(&s, agent, &input, &[("PATH", &path)]).ok();
            assert_eq!(fs::read_to_string(&runs).expect("the runs"), "health\nwhere\n", "{agent}");
            fs::remove_file(&runs).expect("counted");
            let said = parsed(&run);
            let to_the_agent = match agent {
                "claude-code" => &said["hookSpecificOutput"]["additionalContext"],
                _ => &said["injectSteps"][0]["systemMessage"]["systemMessage"],
            };
            assert!(to_the_agent.as_str().is_some_and(|text| text.contains(&health)), "{said}");
            if agent == "claude-code" {
                let to_the_person = said.get("systemMessage").and_then(Value::as_str).unwrap_or_default();
                let want = if tokens.is_empty() { String::new() } else { format!("pinax health: {tokens}") };
                assert_eq!(to_the_person, want);
            }
        }
    }
}

#[test]
fn ac162i_a_health_that_breaks_is_run_once_and_said_to_the_agent_and_the_person() {
    let (s, dir) = store();
    let failed = "pinax health failed — run: pinax health";
    for broken in ["exit 2", "exit 1", "echo half; exit 2"] {
        let (path, runs) = recording_pinax(&s, &format!("if [ \"$1\" = health ]; then {broken}; fi\n"));
        let input = json!({ "cwd": utf8(&dir), "session_id": SESSION });
        let said = parsed(&hook(&s, "claude-code", &input, &[("PATH", &path)]).ok());
        assert_eq!(fs::read_to_string(&runs).expect("the runs"), "health\nwhere\n", "{broken}");
        fs::remove_file(&runs).expect("counted");
        assert_eq!(said["systemMessage"], format!("pinax health: {failed}"), "{broken}");
        let context = said["hookSpecificOutput"]["additionalContext"].as_str().expect("additionalContext");
        assert!(context.contains(failed) && !context.contains("half"), "{broken}: {context}");
    }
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
