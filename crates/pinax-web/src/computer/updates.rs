use pinax_views::words::{capital, listed_in_words};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::start::{AgentStands, Connections, Stands};

pub enum Update {
    Ready,
    Busy,
    Placed,
    Failed(Fails),
}

pub enum Fails {
    NoAnswer,
    NotWhole,
    DoesNotStart(String),
    Stopped(String),
}

pub enum Which {
    App,
    Agent(&'static str),
    Reminders,
}

pub struct Brought {
    pub part: Which,
    pub why_not: Option<String>,
}

pub struct Updated {
    pub from: String,
    pub to: String,
    pub parts: Vec<Brought>,
}

/// The update to the newer Pinax is `ready` to be asked for, `busy`, `placed`, with the start of the newer one left to do,
/// or it `failed`, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum UpdateWords {
    Ready(String),
    Busy,
    Placed(String),
    Failed(String),
}

/// What the update that brought this Pinax did, and whether what it left can be tried `again`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UpdatedWords {
    pub title: String,
    pub text: Option<String>,
    pub again: bool,
}

/// Whether the newer Pinax is `in_place` of this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PutTold {
    pub in_place: bool,
}

/// The `address` the newer Pinax opens for the page that asked, once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NextTold {
    pub address: String,
}

/// Whether something is still left to try `again`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RetryTold {
    pub again: bool,
}

fn sentence(said: &str) -> String {
    let said = said.trim();
    if said.ends_with('.') { said.to_owned() } else { format!("{said}.") }
}

impl Update {
    pub(super) fn words(self, (running, newer): (&str, &str)) -> UpdateWords {
        match self {
            Update::Ready => UpdateWords::Ready(format!(
                "You have {running}. Your brain stays as it is, and Pinax starts again when it has ended."
            )),
            Update::Busy => UpdateWords::Busy,
            Update::Placed => UpdateWords::Placed(format!(
                "Pinax {newer} is in place. This page is still of {running}, until Pinax starts again."
            )),
            Update::Failed(fails) => {
                UpdateWords::Failed(format!("{} You still have {running}, and it works as before.", fails.said()))
            }
        }
    }
}

impl Fails {
    fn said(self) -> String {
        match self {
            Fails::NoAnswer => "GitHub gave no answer.".to_owned(),
            Fails::NotWhole => "The download did not arrive whole.".to_owned(),
            Fails::DoesNotStart(why) => format!("The newer one does not start here: {}", sentence(&why)),
            Fails::Stopped(why) => format!("The install script stopped: {}", sentence(&why)),
        }
    }
}

impl Which {
    fn named(&self) -> String {
        match self {
            Which::App => "the app".to_owned(),
            Which::Agent(name) => format!("{name}'s part"),
            Which::Reminders => "the reminders".to_owned(),
        }
    }
}

impl Updated {
    fn has_left(&self, is_it: impl Fn(&Which) -> bool) -> bool {
        self.parts.iter().any(|one| one.why_not.is_some() && is_it(&one.part))
    }

    pub fn still_connects(&self, now: Connections) -> Connections {
        let agents = now.agents.into_iter().map(|AgentStands { name, stands }| {
            let is_left = self.has_left(|part| matches!(part, Which::Agent(of) if *of == name));
            let is_there = is_left && matches!(stands, Stands::Offered | Stands::Left);
            AgentStands { stands: if is_there { Stands::Connected } else { stands }, name }
        });
        let is_unheard = now.reminders == Stands::Left && self.has_left(|part| matches!(part, Which::Reminders));
        let reminders = if is_unheard { Stands::Connected } else { now.reminders };
        Connections { agents: agents.collect(), reminders, ..now }
    }
}

fn are(parts: &[&Brought]) -> String {
    let names: Vec<String> = parts.iter().map(|one| one.part.named()).collect();
    let is = if matches!(parts, [Brought { part: Which::App | Which::Agent(_), .. }]) { "is" } else { "are" };
    format!("{} {is}", listed_in_words(&names))
}

impl From<Updated> for UpdatedWords {
    fn from(updated: Updated) -> UpdatedWords {
        let Updated { from, to, parts } = &updated;
        let (brought, left): (Vec<_>, Vec<_>) = parts.iter().partition(|one| one.why_not.is_none());
        let has_it = format!("You have Pinax {to} now");
        if left.is_empty() {
            let text = (!brought.is_empty()).then(|| format!("{} of {to} too.", capital(&are(&brought))));
            return UpdatedWords { title: has_it, text, again: false };
        }
        let why = |one: &&Brought| {
            let why = sentence(one.why_not.as_deref().unwrap_or_default());
            if left.len() == 1 { capital(&why) } else { format!("{}: {why}", capital(&one.part.named())) }
        };
        let brought = (!brought.is_empty()).then(|| format!("{} of {to}.", capital(&are(&brought))));
        let text = left.iter().map(why).chain(brought).collect::<Vec<_>>().join(" ");
        UpdatedWords { title: format!("{has_it}, but {} still of {from}", are(&left)), text: Some(text), again: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(parts: Vec<(Which, Option<&str>)>) -> UpdatedWords {
        let parts = parts.into_iter().map(|(part, why)| Brought { part, why_not: why.map(str::to_owned) }).collect();
        Updated { from: "0.7.0".to_owned(), to: "0.8.0".to_owned(), parts }.into()
    }

    #[test]
    fn what_an_update_left_behind_is_connected_still_and_nothing_else_is_said_to_be() {
        let agent = |name: &str, stands| AgentStands { name: name.to_owned(), stands };
        let part = |part, why: Option<&str>| Brought { part, why_not: why.map(str::to_owned) };
        let updated = Updated {
            from: "0.7.0".to_owned(),
            to: "0.8.0".to_owned(),
            parts: vec![part(Which::Agent("Claude Code"), Some("no room")), part(Which::Reminders, None)],
        };
        let now = Connections {
            agents: vec![agent("Claude Code", Stands::Offered), agent("Antigravity", Stands::Offered)],
            reminders: Stands::Left,
            every_minutes: 15,
            reminds_of: None,
        };
        let told = updated.still_connects(now.clone());
        assert_eq!(told.agents, [agent("Claude Code", Stands::Connected), agent("Antigravity", Stands::Offered)]);
        assert_eq!(told.reminders, Stands::Left);
        let updated = Updated { parts: vec![part(Which::Reminders, Some("no answer"))], ..updated };
        for (stands, told) in [(Stands::Left, Stands::Connected), (Stands::Offered, Stands::Offered)] {
            assert_eq!(updated.still_connects(Connections { reminders: stands, ..now.clone() }).reminders, told);
        }
    }

    #[test]
    fn what_was_brought_along_is_named_and_what_was_not_with_why() {
        let words = told(vec![(Which::Agent("Claude Code"), None)]);
        assert_eq!(words.text.as_deref(), Some("Claude Code's part is of 0.8.0 too."));
        let words = told(vec![(Which::App, None), (Which::Reminders, Some("systemd did not answer"))]);
        assert_eq!(words.title, "You have Pinax 0.8.0 now, but the reminders are still of 0.7.0");
        assert_eq!(words.text.as_deref(), Some("Systemd did not answer. The app is of 0.8.0."));
        let words = told(vec![(Which::App, Some("no room.")), (Which::Reminders, Some("no answer"))]);
        assert_eq!(words.title, "You have Pinax 0.8.0 now, but the app and the reminders are still of 0.7.0");
        assert_eq!(words.text.as_deref(), Some("The app: no room. The reminders: no answer."));
        assert!(words.again);
    }
}
