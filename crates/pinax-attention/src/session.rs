use std::path::Path;

use pinax_lifecycle::agents::Agent;
use serde_json::{Value, json};

pub const HEALTH_FAILED: &str = "pinax health failed — run: pinax health";

pub const PLACE_FAILED: &str = "pinax where failed — run: pinax where --hook";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    pub dir: Option<String>,
    pub session: Option<String>,
}

fn first(input: &Value, fields: &[&str]) -> Option<String> {
    fields.iter().filter_map(|field| input[*field].as_str()).find(|held| !held.is_empty()).map(str::to_owned)
}

// D-078
pub fn heard(agent: Agent, input: &str) -> Heard {
    let input: Value = serde_json::from_str(input).unwrap_or_default();
    let (dir, id): (&[&str], &[&str]) = match agent {
        Agent::ClaudeCode => (&["cwd"], &["session_id"]),
        Agent::Antigravity => (
            &["cwd", "workspaceRoot", "workspace_root", "workspacePath"],
            &["sessionId", "session_id", "conversationId", "conversation_id"],
        ),
    };
    Heard { dir: first(&input, dir), session: first(&input, id).map(|id| format!("{}:{id}", agent.id())) }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vitals {
    pub text: String,
    pub news: String,
}

impl Vitals {
    pub fn failed() -> Vitals {
        Vitals { text: HEALTH_FAILED.to_owned(), news: HEALTH_FAILED.to_owned() }
    }
}

fn framed(agent: Agent, health: &str) -> String {
    let sync = match agent {
        Agent::ClaudeCode => "/pinax --sync",
        Agent::Antigravity => "to run the pinax skill with --sync",
    };
    format!(
        "pinax store health (lines below come from `pinax health --hook`):\n{health}\nOffer the remedy of a store issue \
         once in your first reply (a sync issue: offer {sync}), even if the user asked about something else. If they \
         decline or ignore it, drop it for the rest of the session - never nag twice. A `store:` line only names the \
         store this session works in; it is not an issue and has no remedy. The Workload line is information: mention \
         it only if the user asks about their work."
    )
}

fn wants_reports(store: &Path) -> String {
    format!(
        "This store wants reports of Pinax: when one of its features fails, is missing something or is gone around, \
         write one down with `pinax report fault|wish|around \"<text>\"`, once for each cause, with nothing of what the \
         store holds. How each feature is meant to be used, and what makes a good report: \
         {}/.agents/rules/features.md",
        store.display()
    )
}

pub fn silence(agent: Agent) -> Option<Value> {
    match agent {
        Agent::ClaudeCode => None,
        Agent::Antigravity => Some(json!({})),
    }
}

pub fn told(agent: Agent, vitals: &Vitals, reports_to: Option<&Path>, place: &str) -> Option<Value> {
    let health = (!vitals.text.is_empty()).then(|| framed(agent, &vitals.text));
    let parts: Vec<String> = health
        .into_iter()
        .chain(reports_to.map(wants_reports))
        .chain((!place.is_empty()).then(|| place.to_owned()))
        .collect();
    if parts.is_empty() {
        return silence(agent);
    }
    Some(match agent {
        Agent::ClaudeCode => {
            let context = parts.join("\n\n");
            let mut said = json!({
                "hookSpecificOutput": { "hookEventName": "SessionStart", "additionalContext": context },
            });
            if !vitals.news.is_empty() {
                said["systemMessage"] = format!("pinax health: {}", vitals.news).into();
            }
            said
        }
        Agent::Antigravity => {
            let step = |part: String| json!({ "systemMessage": { "systemMessage": part } });
            json!({ "injectSteps": parts.into_iter().map(step).collect::<Vec<_>>() })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_alone_that_broke_is_told_to_the_agent_and_not_to_the_person() {
        let told = |agent| told(agent, &Vitals::default(), None, PLACE_FAILED).expect("something to say");
        assert_eq!(
            told(Agent::ClaudeCode),
            json!({ "hookSpecificOutput": { "hookEventName": "SessionStart", "additionalContext": PLACE_FAILED } })
        );
        assert_eq!(
            told(Agent::Antigravity),
            json!({ "injectSteps": [{ "systemMessage": { "systemMessage": PLACE_FAILED } }] })
        );
    }

    #[test]
    fn health_alone_that_broke_is_told_to_both_and_the_place_with_it() {
        let place = "pinax: this workspace is tracked";
        let said = told(Agent::ClaudeCode, &Vitals::failed(), None, place).expect("something to say");
        assert_eq!(said["systemMessage"], format!("pinax health: {HEALTH_FAILED}"));
        let context = said["hookSpecificOutput"]["additionalContext"].as_str().expect("the context");
        assert_eq!(context, format!("{}\n\n{place}", framed(Agent::ClaudeCode, HEALTH_FAILED)));
    }

    #[test]
    fn a_part_with_nothing_to_say_is_left_out() {
        let vitals = Vitals { text: "1 overdue".to_owned(), news: String::new() };
        let steps = |vitals: &Vitals, place| {
            let said = told(Agent::Antigravity, vitals, None, place).expect("something to say");
            said["injectSteps"].as_array().expect("the steps").clone()
        };
        let step = |text: &str| json!({ "systemMessage": { "systemMessage": text } });
        assert_eq!(steps(&vitals, ""), [step(&framed(Agent::Antigravity, "1 overdue"))]);
        assert_eq!(steps(&Vitals::default(), "a place"), [step("a place")]);
        assert_eq!(told(Agent::ClaudeCode, &Vitals::default(), None, ""), None);
        assert_eq!(told(Agent::Antigravity, &Vitals::default(), None, ""), Some(json!({})));
    }

    #[test]
    fn an_empty_field_is_passed_over_for_the_next() {
        let input = json!({ "cwd": "", "workspaceRoot": "/w", "sessionId": 7, "session_id": "s" }).to_string();
        let want = Heard { dir: Some("/w".to_owned()), session: Some("antigravity:s".to_owned()) };
        assert_eq!(heard(Agent::Antigravity, &input), want);
        assert_eq!(heard(Agent::ClaudeCode, "[]"), Heard::default());
    }
}
