use pinax_activity::clock::State;
use pinax_tasks::people::Tags;
use pinax_tasks::task::{Remedy, TaskRead, Unread};

use super::{Group, Pass, Reading, unverified};
use crate::hygiene;
use crate::item::{Flag, Item};
use crate::token::{Key, Token, WhySync, sorted};

pub(super) fn tokens(
    pass: &Pass<'_>,
    overdue: usize,
    due_soon: &[Item],
    alerts: &[(i64, i64)],
    unmatched: &[String],
) -> Vec<Token> {
    let reading = pass.reading;
    let mut tokens = Vec::new();
    if overdue > 0 {
        tokens.push(Token::new(Key::Overdue, overdue, format!("{overdue} overdue")));
    }
    if !pass.quiet.is_empty() {
        let n = pass.quiet.len();
        let note = reading.stale.map(|d| format!(" >{d}d")).unwrap_or_default();
        tokens.push(Token::new(Key::Quiet, n, format!("{n} gone quiet{note}")).with_line(format!("{n} quiet")));
    }
    tokens.extend(of_goals(pass));
    if let (Some(oldest), Some(least)) = (alerts.iter().map(|a| a.1).max(), alerts.iter().map(|a| a.0).min()) {
        let n = alerts.len();
        tokens.push(
            Token::new(Key::Owed, n, format!("{n} owed, oldest {oldest}d"))
                .with_line(format!("{n} owed past {least}d")),
        );
    }
    let in_lead = due_soon.iter().filter(|i| i.has(Flag::InLead)).count();
    if in_lead > 0 {
        tokens.push(Token::new(Key::DueSoon, in_lead, format!("{in_lead} due soon")));
    }
    tokens.extend(of_limits(pass));
    tokens.extend(reading.token_sources.iter().flat_map(|source| source.tokens()));
    tokens.extend(store_tokens(reading, unmatched));
    sorted(tokens)
}

fn of_goals(pass: &Pass<'_>) -> Option<Token> {
    let stalled = pass.goals.iter().filter(|g| g.stalled).count();
    let orphaned = pass.goals.iter().filter(|g| g.orphaned).count();
    let mut parts = Vec::new();
    if stalled > 0 {
        parts.push(format!("{stalled} goal(s) stalled"));
    }
    if orphaned > 0 {
        parts.push(if stalled > 0 { format!("{orphaned} orphaned") } else { format!("{orphaned} goal(s) orphaned") });
    }
    (!parts.is_empty()).then(|| Token::new(Key::Goals, stalled + orphaned, parts.join(", ")))
}

fn of_limits(pass: &Pass<'_>) -> Option<Token> {
    let over: Vec<&Group> = pass.groups.iter().filter(|g| g.over()).collect();
    let said = |sep: &str, f: &dyn Fn(&Group) -> String| over.iter().map(|g| f(g)).collect::<Vec<_>>().join(sep);
    (!over.is_empty()).then(|| {
        Token::new(Key::Limit, over.len(), said(", ", &|g| format!("{} {}>{}", g.key.name(), g.items.len(), g.max)))
            .with_line(said(" · ", &|g| format!("{} {}/{}", g.key.name(), g.items.len(), g.max)))
    })
}

pub fn unread_tasks(unread: &Unread) -> Token {
    let mut token = Token::new(Key::Tasks, 1, format!("tasks unavailable: {}", unread.why));
    if let Some(remedy) = &unread.remedy {
        remedy.as_str().clone_into(&mut token.remedy);
        token.sync = (*remedy == Remedy::Sync).then_some(WhySync::Form);
    }
    token
}

fn store_tokens(reading: &Reading<'_>, unmatched: &[String]) -> Vec<Token> {
    let mut tokens = hygiene::tokens(reading.upkeep, reading.crypt, reading.today);
    let unverified = unverified(reading).len();
    if unverified > 0 {
        tokens.push(Token::new(Key::Unverified, unverified, format!("{unverified} never verified")));
    }
    if Tags::of(reading.config).any()
        && let TaskRead::Unavailable(unread) = reading.tasks
    {
        tokens.push(unread_tasks(unread));
    }
    if !unmatched.is_empty() {
        let named: Vec<&str> = unmatched.iter().take(3).map(String::as_str).collect();
        let detail = format!("{} open task(s) carry no person tag: {}", unmatched.len(), named.join(", "));
        tokens.push(Token::new(Key::TasksUnmatched, unmatched.len(), detail));
    }
    if let State::Degraded(why) = &reading.activity.state {
        tokens.push(Token::new(Key::Clock, 1, format!("activity clock degraded ({why})")));
    }
    tokens
}
