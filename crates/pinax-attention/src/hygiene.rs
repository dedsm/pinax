use pinax_capture::inbox::{captured_on, captures};
use pinax_capture::log::entry_dates;
use pinax_commits::remote::RemoteState;
use pinax_encryption::state::{CryptState, UNLOCK_COMMAND};
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::version::{Behind, CLI_VERSION, Untold};
use pinax_tasks::task::TASKS_BRANCH;

use crate::token::{Key, Token};

const INBOX_AGE_DAYS: i64 = 3;

const LOG_QUIET_DAYS: i64 = 7;

const DIGEST_AGE_DAYS: i64 = 7;

pub const DIGEST_MIN_BYTES: u64 = 16 * 1024;

const NOW_MAX_LINES: usize = 60;

const NOW_STALE_DAYS: i64 = 14;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ConfigRead {
    #[default]
    Ok,
    Invalid {
        count: usize,
        in_store: bool,
    },
    Unavailable(String),
}

pub const NOW_PAGE: RelPath = RelPath::from_static("mocs/now.md");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NowPage {
    pub body: String,
    pub updated: Option<Date>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Upkeep {
    pub version: Option<i64>,
    pub behind: Option<Behind>,
    pub untold: usize,
    pub attribute_sources: Vec<String>,
    pub fixed_moved: Vec<RelPath>,
    pub ciphertext: Vec<RelPath>,
    pub hooks_missing: bool,
    pub config: ConfigRead,
    pub files: Vec<RelPath>,
    pub log: Option<String>,
    pub log_to_rotate: Option<usize>,
    pub undigested: Vec<(RelPath, u64, Option<Date>)>,
    pub drifted: Vec<RelPath>,
    pub unreadable: Vec<RelPath>,
    pub broken_links: usize,
    pub now: Option<NowPage>,
    pub remote: Option<RemoteState>,
    pub store_arg: String,
}

fn content_lines(body: &str) -> usize {
    let mut said = String::new();
    let mut rest = body;
    while let Some(open) = rest.find("<!--") {
        said.push_str(&rest[..open]);
        match rest[open + 4..].find("-->") {
            Some(close) => rest = &rest[open + 4 + close + 3..],
            None => {
                rest = "";
                break;
            }
        }
    }
    said.push_str(rest);
    said.lines().filter(|l| !l.trim().is_empty()).count()
}

struct NowFaults {
    lines: usize,
    behind: Option<i64>,
    oversized: bool,
    stale: bool,
}

fn now_faults(now: &NowPage, newest_log: Option<Date>) -> Option<NowFaults> {
    let behind = match (now.updated, newest_log) {
        (Some(updated), Some(newest)) => Some(newest.days_since(updated)),
        _ => None,
    };
    let lines = content_lines(&now.body);
    let oversized = lines > NOW_MAX_LINES;
    let stale = behind.is_some_and(|b| b > NOW_STALE_DAYS);
    (oversized || stale).then_some(NowFaults { lines, behind, oversized, stale })
}

pub fn now_warning(now: &NowPage, newest_log: Option<Date>) -> Option<String> {
    let NowFaults { lines, behind, oversized, stale } = now_faults(now, newest_log)?;
    let mut head = format!("now.md — {lines} lines of content");
    if stale {
        head.push_str(&format!(", {}d behind the newest log entry", behind.unwrap_or_default()));
    }
    let mut out = vec![head];
    if oversized {
        out.push(
            "   ⚠ likely holds content `pinax review` now generates; keep only why this ordering and what you're \
             deliberately not doing"
                .to_owned(),
        );
    }
    if stale {
        out.push(
            "   ⚠ the work moved on without it — re-read it, rewrite the judgment that changed, and delete what has \
             been settled"
                .to_owned(),
        );
    }
    Some(out.join("\n"))
}

fn now_fault(now: &NowPage, newest_log: Option<Date>) -> Option<String> {
    let NowFaults { oversized, stale, behind, .. } = now_faults(now, newest_log)?;
    let behind = behind.unwrap_or_default();
    match (oversized, stale) {
        (true, true) => Some(format!("now.md needs trimming and is {behind}d stale (see pinax review)")),
        (true, false) => Some("now.md needs trimming (see pinax review)".to_owned()),
        (false, true) => Some(format!("now.md is {behind}d behind the log (see pinax review)")),
        (false, false) => None,
    }
}

pub fn hooks_token() -> Token {
    Token::new(Key::Hooks, 1, "commit gate not installed — run pinax hooks --install".to_owned())
}

const PLAIN: &str = "store is not encrypted (plain)";

pub fn plain_token() -> Token {
    Token::new(Key::Encryption, 1, PLAIN.to_owned())
}

fn encryption_findings(upkeep: &Upkeep) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = upkeep
        .attribute_sources
        .iter()
        .map(|message| (message.clone(), "remove the source (pinax check names it)".to_owned()))
        .collect();
    for path in &upkeep.fixed_moved {
        found.push((format!("{path} is not the fixed bytes pinax writes"), "run `pinax sync`".to_owned()));
    }
    if !upkeep.ciphertext.is_empty() {
        let named: Vec<&str> = upkeep.ciphertext.iter().take(3).map(RelPath::as_str).collect();
        let detail = format!("{} working file(s) still ciphertext: {}", upkeep.ciphertext.len(), named.join(", "));
        found.push((detail, format!("run `{UNLOCK_COMMAND}`")));
    }
    found
}

pub fn tokens(upkeep: &Upkeep, crypt: &CryptState, today: Date) -> Vec<Token> {
    let mut tokens = Vec::new();
    let encryption = if *crypt == CryptState::Plain {
        let remedy = crypt.remedy().map(|r| r.to_string()).unwrap_or_default();
        vec![(PLAIN.to_owned(), remedy)]
    } else {
        encryption_findings(upkeep)
    };
    if !encryption.is_empty() {
        let detail: Vec<&str> = encryption.iter().map(|(d, _)| d.as_str()).collect();
        let mut remedies: Vec<&str> = Vec::new();
        for (_, r) in &encryption {
            if !remedies.contains(&r.as_str()) {
                remedies.push(r);
            }
        }
        let mut token = Token::new(Key::Encryption, encryption.len(), detail.join("; "));
        token.remedy = remedies.join("; ");
        tokens.push(token);
    }
    if upkeep.version != Some(CLI_VERSION) && *crypt != CryptState::Plain {
        let seen = upkeep.version.map_or_else(|| "unstamped".to_owned(), |v| format!("v{v}"));
        tokens.push(Token::new(Key::VersionDrift, 1, format!("store {seen} < cli v{CLI_VERSION} — run pinax sync")));
    }
    if let Some(behind) = upkeep.behind.filter(|_| *crypt != CryptState::Plain) {
        let key = match behind {
            Behind::Manual => Key::ManualBehind,
            Behind::Pinax => Key::PinaxBehind,
        };
        tokens.push(Token::new(key, 1, behind.to_string()));
    }
    let is_current = upkeep.version == Some(CLI_VERSION) && upkeep.behind.is_none();
    if upkeep.untold > 0 && is_current && *crypt != CryptState::Plain {
        tokens.push(Token::new(Key::News, upkeep.untold, Untold(upkeep.untold).to_string()));
    }
    if upkeep.hooks_missing {
        tokens.push(hooks_token());
    }
    match &upkeep.config {
        ConfigRead::Ok => {}
        ConfigRead::Unavailable(why) => tokens.push(Token::new(Key::Config, 1, format!("{why} — run pinax check"))),
        ConfigRead::Invalid { count, in_store } => {
            let which = if *in_store { "pinax.toml" } else { "local.toml" };
            let detail = format!("{which} invalid ({count} error(s)) — run pinax config --check");
            tokens.push(Token::new(Key::Config, *count, detail));
        }
    }

    let pending = captures(&upkeep.files);
    let oldest = pending.iter().filter_map(|p| captured_on(p)).map(|d| today.days_since(d)).max();
    if !pending.is_empty() && oldest.is_none_or(|d| d >= INBOX_AGE_DAYS) {
        let age = oldest.map_or_else(|| "age unknown".to_owned(), |d| format!("oldest {d}d"));
        tokens.push(Token::new(Key::Inbox, pending.len(), format!("inbox {} pending ({age})", pending.len())));
    }
    let dates = upkeep.log.as_deref().map(entry_dates).unwrap_or_default();
    if let Some(last) = dates.first().map(|&d| today.days_since(d)).filter(|&d| d > LOG_QUIET_DAYS) {
        tokens.push(Token::new(Key::LogQuiet, 1, format!("last log entry {last}d ago")));
    }
    if let Some(lines) = upkeep.log_to_rotate {
        tokens.push(Token::new(Key::LogSize, 1, format!("log.md {lines} lines — run pinax rotate-log")));
    }
    let old_raw = upkeep
        .undigested
        .iter()
        .filter(|(_, size, _)| *size >= DIGEST_MIN_BYTES)
        .filter(|(_, _, dated)| dated.is_none_or(|d| today.days_since(d) > DIGEST_AGE_DAYS))
        .count();
    if old_raw > 0 {
        let detail = format!("{old_raw} heavy raw file(s) undigested (see pinax review)");
        tokens.push(Token::new(Key::Undigested, old_raw, detail));
    }
    if !upkeep.drifted.is_empty() {
        let n = upkeep.drifted.len();
        let detail = format!("{n} digest source(s) changed — run pinax check");
        tokens.push(Token::new(Key::DigestDrift, n, detail));
    }
    if !upkeep.unreadable.is_empty() {
        let named: Vec<&str> = upkeep.unreadable.iter().take(3).map(RelPath::as_str).collect();
        let detail = format!("{} unreadable page(s): {}", upkeep.unreadable.len(), named.join(", "));
        tokens.push(Token::new(Key::Unreadable, upkeep.unreadable.len(), detail));
    }
    if upkeep.broken_links > 0 {
        let detail = format!("{} broken link(s) — run pinax links", upkeep.broken_links);
        tokens.push(Token::new(Key::Links, upkeep.broken_links, detail));
    }
    if let Some(fault) = upkeep.now.as_ref().and_then(|now| now_fault(now, dates.first().copied())) {
        tokens.push(Token::new(Key::NowRot, 1, fault));
    }
    if let Some(remote) = &upkeep.remote {
        let store = &upkeep.store_arg;
        if remote.behind > 0 {
            let fix = format!("git -C {store} pull --rebase before writing");
            let mut token = Token::new(
                Key::Behind,
                count(remote.behind),
                format!("{} commit(s) behind remote — {fix}", remote.behind),
            );
            token.remedy = fix;
            tokens.push(token);
        }
        let unsent = [
            (remote.ahead, "unpushed commit(s)", format!("push: git -C {store} push")),
            (remote.tasks, "unpushed task change(s)", format!("git -C {store} push origin {TASKS_BRANCH}")),
        ];
        let unsent: Vec<_> = unsent.into_iter().filter(|(n, ..)| *n > 0).collect();
        if !unsent.is_empty() {
            let details: Vec<String> = unsent.iter().map(|(n, what, _)| format!("{n} {what}")).collect();
            let remedies: Vec<&str> = unsent.iter().map(|(.., remedy)| remedy.as_str()).collect();
            let mut token = Token::new(Key::Ahead, count(remote.ahead + remote.tasks), details.join(", "));
            token.remedy = remedies.join(" && ");
            tokens.push(token);
        }
    }
    tokens
}

fn count(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Date {
        text.parse().expect("a date")
    }

    fn keys(tokens: &[Token]) -> Vec<&'static str> {
        tokens.iter().map(|t| t.key.name()).collect()
    }

    fn current() -> Upkeep {
        Upkeep { version: Some(CLI_VERSION), store_arg: "/s".into(), ..Upkeep::default() }
    }

    #[test]
    fn the_now_page_s_content() {
        assert_eq!(content_lines("<!-- a\nb -->\n\n# Now\nsaid\n<!-- open\nhidden\n"), 2);
    }

    #[test]
    fn a_clean_store_raises_nothing() {
        assert!(tokens(&current(), &CryptState::Unlocked, d("2026-12-09")).is_empty());
    }

    #[test]
    fn the_stamp_is_drift_unless_the_store_is_plain() {
        let old = Upkeep { version: Some(22), ..current() };
        let t = tokens(&old, &CryptState::Unlocked, d("2026-12-09"));
        assert_eq!(t[0].detail, "store v22 < cli v23 — run pinax sync");
        assert_eq!(keys(&tokens(&old, &CryptState::Plain, d("2026-12-09"))), ["encryption"]);
        let none = Upkeep { version: None, ..current() };
        assert_eq!(
            tokens(&none, &CryptState::Off, d("2026-12-09"))[0].detail,
            "store unstamped < cli v23 — run pinax sync"
        );
    }

    #[test]
    fn the_remote_s_tokens_name_the_store() {
        let remote = Upkeep {
            remote: Some(RemoteState { ahead: 2, behind: 1, tasks: 0, fetched_at: None }),
            store_arg: "'/a b'".into(),
            ..current()
        };
        let t = tokens(&remote, &CryptState::Unlocked, d("2026-12-09"));
        assert_eq!(keys(&t), ["behind", "ahead"]);
        assert_eq!(t[0].detail, "1 commit(s) behind remote — git -C '/a b' pull --rebase before writing");
        assert_eq!(t[1].remedy, "push: git -C '/a b' push");
    }
}
