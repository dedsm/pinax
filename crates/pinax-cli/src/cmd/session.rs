use std::io::{self, IsTerminal, Read, Write};
use std::path::PathBuf;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use pinax_attention::session::{PLACE_FAILED, Vitals, heard, silence, told};
use pinax_config::reports::wanted;
use pinax_lifecycle::agents::Agent;
use serde_json::Value;

use super::workspaces::WhereArgs;
use super::{Context, Ran, health, workspaces};

#[derive(Debug, clap::Args)]
pub struct SessionStartArgs {
    /// The agent whose hook this is.
    #[arg(value_parser = agent())]
    pub agent: Agent,
}

fn agent() -> impl TypedValueParser<Value = Agent> {
    PossibleValuesParser::new(Agent::ALL.map(Agent::id))
        .map(|id| Agent::ALL.into_iter().find(|agent| agent.id() == id).expect("an agent the list has"))
}

pub fn start(args: &SessionStartArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let heard = heard(args.agent, &given());
    let vitals = health::vitals(cx);
    let asked =
        WhereArgs { dir: heard.dir.map(PathBuf::from), json: false, hook: true, session: heard.session, all: false };
    let mut place = Vec::new();
    let place = match workspaces::locate(&asked, cx, &mut place) {
        Ok(0) => String::from_utf8_lossy(&place).trim_end().to_owned(),
        _ => PLACE_FAILED.to_owned(),
    };
    let wants_reports = cx.config().is_ok_and(|config| wanted(&config) == Some(true));
    say(told(args.agent, &vitals, wants_reports.then_some(cx.store), &place), out)?;
    Ok(0)
}

pub fn silent(agent: Agent, out: &mut dyn Write) -> io::Result<()> {
    say(silence(agent), out)
}

pub fn broken(agent: Agent, out: &mut dyn Write) -> io::Result<()> {
    say(told(agent, &Vitals::failed(), None, PLACE_FAILED), out)
}

fn given() -> String {
    let mut input = Vec::new();
    let stdin = io::stdin();
    if !stdin.is_terminal() {
        let _ = stdin.lock().read_to_end(&mut input);
    }
    String::from_utf8_lossy(&input).into_owned()
}

fn say(said: Option<Value>, out: &mut dyn Write) -> io::Result<()> {
    said.map_or(Ok(()), |said| writeln!(out, "{said:#}"))
}
