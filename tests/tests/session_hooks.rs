//! The agents' SessionStart hook and the notifier the flake's Home Manager module installs (`nix/hooks/`), run as the
//! module runs them, with this `pinax` and jq on PATH (brain.nix's claude and antigravity health hooks and
//! mkHealthNotify; the flake's checks drive the same scripts against a fake binary for each exit status).

use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::workload::{clean_store, project};
use pinax_spec::{Run, Sandbox, WORKSPACES, checkout};
use serde_json::{Value, json};

// A Monday after 10:00: the built-in notify schedule's slot (Mondays at 10:00) is due.
const NOW: &str = "2026-12-07T10:05:00Z";

const SESSION: &str = "5e731cf2";

fn script(name: &str) -> PathBuf {
    checkout().join("nix/hooks").join(name)
}

// A store whose health raises one workload token, and an undecided workspace beside it.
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

// The hook as an agent runs it: its input on stdin, the agent its one argument.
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

// What pinax itself says, which the hook passes on unchanged.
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
    // the person is shown the tokens alone, as plain `pinax health` prints them: the store line and the owner's
    // pointer are for the agent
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
    // exit 0, its text the store line and the owner's pointer: the agent is given it, the person is shown nothing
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
    // any value, the empty one too
    for value in ["", "1"] {
        let run = hook(&s, "claude-code", &input, &[("SKIP_PINAX_HOOK", value)]).ok();
        assert_eq!(run.stdout, "", "SKIP_PINAX_HOOK={value:?}");
        let run = hook(&s, "antigravity", &input, &[("SKIP_PINAX_HOOK", value)]).ok();
        assert_eq!(run.stdout.trim_end(), "{}", "SKIP_PINAX_HOOK={value:?}");
    }
}

// The notifier as the timer runs it, its sender a recorder of each message it is given.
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
    // the slot is claimed: the next run within it sends nothing more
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
