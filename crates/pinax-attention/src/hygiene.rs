//! The store's upkeep (brain.py 8617–8664, 8784–8860 `_state`'s store tokens, 6566–6612, 6678–6687, 6893–6926,
//! 8521–8557, 8955–9050): what the store tokens are raised from, read by the caller, and the tokens themselves. The
//! encryption findings of an unlocked store, the stamp against the CLI's format, a repository whose commit gate git
//! would not run, a configuration that is invalid or cannot be read, the inbox's oldest capture, log.md quiet for a
//! week or long enough to rotate, heavy raw files undigested for a week, digests whose source changed, pages that
//! cannot be read, broken links, a `now` page that holds too much or fell behind the log, and how the store stands
//! against its remote. Each token's detail is brain's, renamed by the glossary.

use pinax_capture::inbox::captures;
use pinax_commits::remote::RemoteState;
use pinax_encryption::state::CryptState;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::version::CLI_VERSION;

use crate::token::{Key, Token};

/// A pending capture this many days old is a breach (brain's `HEALTH_INBOX_AGE_DAYS`).
const INBOX_AGE_DAYS: i64 = 3;

/// Days without a log entry before health mentions it (brain's `HEALTH_LOG_QUIET_DAYS`).
const LOG_QUIET_DAYS: i64 = 7;

/// A raw file undigested longer than this is flagged (brain's `HEALTH_DIGEST_AGE_DAYS`): a fresh capture gets a week.
const DIGEST_AGE_DAYS: i64 = 7;

/// A raw file this heavy wants a digest (brain's `DIGEST_MIN_BYTES`).
const DIGEST_MIN_BYTES: u64 = 16 * 1024;

/// A `now` page saying more than this many lines holds generated content (brain's `NOW_MAX_LINES`).
const NOW_MAX_LINES: usize = 60;

/// A `now` page this many days behind the log has been overtaken (brain's `NOW_STALE_DAYS`).
const NOW_STALE_DAYS: i64 = 14;

/// How the store's configuration read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ConfigRead {
    /// Valid.
    #[default]
    Ok,
    /// Its problems: how many, and whether pinax.toml has any (else they are all local.toml's).
    Invalid { count: usize, in_store: bool },
    /// It could not be read at all: why. The run uses the defaults.
    Unavailable(String),
}

/// mocs/now.md, as the caller read it: its body after the frontmatter, and its `updated` date when it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NowPage {
    pub body: String,
    pub updated: Option<Date>,
}

/// The store's own state beside its pages, read by the caller: what the store tokens are raised from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Upkeep {
    /// The stamp's format; none when the store is unstamped.
    pub version: Option<i64>,
    /// An unlocked store's encryption findings, each its detail and its remedy.
    pub encryption: Vec<(String, String)>,
    /// A repository whose commit gate git would not run.
    pub hooks_missing: bool,
    pub config: ConfigRead,
    /// The store's files, among which the inbox's captures are.
    pub files: Vec<RelPath>,
    /// log.md's text, when it can be read.
    pub log: Option<String>,
    /// log.md's lines, when rotate-log has work to do on it (Capture's `rotate::due`).
    pub log_to_rotate: Option<usize>,
    /// Each raw file no digest compiles, with its size in bytes.
    pub undigested: Vec<(RelPath, u64)>,
    /// How many digests' sources changed since they were digested.
    pub drifted: usize,
    /// The pages that cannot be read, by path.
    pub unreadable: Vec<RelPath>,
    /// How many links the lint finds broken or ambiguous.
    pub broken_links: usize,
    /// mocs/now.md, when there is one that can be read.
    pub now: Option<NowPage>,
    /// How the store stands against its remote; none with no repository or remote to read it from.
    pub remote: Option<RemoteState>,
    /// The store as a remedy names it: its path, links resolved, quoted for a shell.
    pub store_arg: String,
}

/// The days from `date` to `today`.
fn days_since(date: &str, today: Date) -> Option<i64> {
    date.parse::<Date>().ok().map(|d| today.days_since(d))
}

/// The date a capture's file name opens with, when its name is a capture's (`<date>-<HHMM>-e-<8 hex>.md`).
fn capture_date(name: &str) -> Option<&str> {
    let b = name.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|s| s.iter().all(u8::is_ascii_digit));
    let shaped = b.len() == 29
        && digits(0..4)
        && b[4] == b'-'
        && digits(5..7)
        && b[7] == b'-'
        && digits(8..10)
        && b[10] == b'-'
        && digits(11..15)
        && name[15..].starts_with("-e-")
        && name[18..26].bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        && name.ends_with(".md");
    shaped.then(|| &name[..10])
}

/// The dated entries of log.md's `text`, newest first as it keeps them: the date of each line opening `- <date> `.
pub(crate) fn log_dates(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| l.starts_with("- "))
        .take(10_000)
        .filter_map(|l| {
            let date = l.get(2..12)?;
            let shaped =
                date.bytes().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == b'-' } else { c.is_ascii_digit() });
            (shaped && l[12..].starts_with(' ')).then_some(date)
        })
        .collect()
}

/// The lines a `now` page's body says: its HTML comments and blank lines left out (an unterminated comment hides the
/// rest), so the template's own instructions never count against it (brain's `_now_content_lines`).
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

/// What is wrong with the `now` page, when something is (brain's `_now_health`): it says too much, it fell behind the
/// newest log entry, or both, each wanting other advice.
fn now_fault(now: &NowPage, newest_log: Option<&str>) -> Option<String> {
    let behind = match (now.updated, newest_log.and_then(|d| d.parse::<Date>().ok())) {
        (Some(updated), Some(newest)) => Some(newest.days_since(updated)),
        _ => None,
    };
    let oversized = content_lines(&now.body) > NOW_MAX_LINES;
    let stale = behind.is_some_and(|b| b > NOW_STALE_DAYS);
    let behind = behind.unwrap_or_default();
    match (oversized, stale) {
        (true, true) => Some(format!("now.md needs trimming and is {behind}d stale (see pinax review)")),
        (true, false) => Some("now.md needs trimming (see pinax review)".to_owned()),
        (false, true) => Some(format!("now.md is {behind}d behind the log (see pinax review)")),
        (false, false) => None,
    }
}

/// The store tokens `upkeep` raises in a store in `crypt` on `today`, the clock, the tasks and the pages' own aside.
pub fn tokens(upkeep: &Upkeep, crypt: &CryptState, today: Date) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut encryption = upkeep.encryption.clone();
    if *crypt == CryptState::Plain {
        let remedy = crypt.remedy().map(|r| r.to_string()).unwrap_or_default();
        encryption = vec![("store is not encrypted (plain)".to_owned(), remedy)];
    }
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
    // A plain store's only remedy is the move (the `encryption` token says so): sync refuses it.
    if upkeep.version != Some(CLI_VERSION) && *crypt != CryptState::Plain {
        let seen = upkeep.version.map_or_else(|| "unstamped".to_owned(), |v| format!("v{v}"));
        tokens.push(Token::new(Key::VersionDrift, 1, format!("store {seen} < cli v{CLI_VERSION} — run pinax sync")));
    }
    if upkeep.hooks_missing {
        tokens.push(Token::new(Key::Hooks, 1, "commit gate not installed — run pinax hooks --install".to_owned()));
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
    let oldest = pending
        .iter()
        .filter_map(|p| capture_date(p.as_str().rsplit('/').next().unwrap_or_default()))
        .filter_map(|d| days_since(d, today))
        .max();
    // An undated capture (added by hand) cannot age: it is flagged rather than left to hide.
    if !pending.is_empty() && oldest.is_none_or(|d| d >= INBOX_AGE_DAYS) {
        let age = oldest.map_or_else(|| "age unknown".to_owned(), |d| format!("oldest {d}d"));
        tokens.push(Token::new(Key::Inbox, pending.len(), format!("inbox {} pending ({age})", pending.len())));
    }
    let dates = upkeep.log.as_deref().map(log_dates).unwrap_or_default();
    if let Some(last) = dates.first().and_then(|d| days_since(d, today)).filter(|&d| d > LOG_QUIET_DAYS) {
        tokens.push(Token::new(Key::LogQuiet, 1, format!("last log entry {last}d ago")));
    }
    if let Some(lines) = upkeep.log_to_rotate {
        tokens.push(Token::new(Key::LogSize, 1, format!("log.md {lines} lines — run pinax rotate-log")));
    }
    let old_raw = upkeep
        .undigested
        .iter()
        .filter(|(_, size)| *size >= DIGEST_MIN_BYTES)
        .filter(|(path, _)| {
            let name = path.as_str().rsplit('/').next().unwrap_or_default();
            let date = name.get(..10).filter(|_| name.as_bytes().get(10) == Some(&b'-'));
            date.and_then(|d| days_since(d, today)).is_none_or(|age| age > DIGEST_AGE_DAYS)
        })
        .count();
    if old_raw > 0 {
        let detail = format!("{old_raw} heavy raw file(s) undigested (see pinax review)");
        tokens.push(Token::new(Key::Undigested, old_raw, detail));
    }
    if upkeep.drifted > 0 {
        let detail = format!("{} digest source(s) changed — run pinax check", upkeep.drifted);
        tokens.push(Token::new(Key::DigestDrift, upkeep.drifted, detail));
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
        if remote.ahead > 0 {
            let mut token = Token::new(Key::Ahead, count(remote.ahead), format!("{} unpushed commit(s)", remote.ahead));
            token.remedy = format!("push: git -C {store} push");
            tokens.push(token);
        }
    }
    tokens
}

/// A count of commits, as a token counts.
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
    fn a_capture_s_name_and_its_date() {
        assert_eq!(capture_date("2026-12-01-1000-e-0000abcd.md"), Some("2026-12-01"));
        assert_eq!(capture_date("2026-12-01-1000-e-0000ABCD.md"), None);
        assert_eq!(capture_date("by-hand.md"), None);
    }

    #[test]
    fn the_log_s_dates_and_the_now_page_s_content() {
        assert_eq!(
            log_dates("# Log\n\n- 2026-12-08 a\n  more\n- 2026-12-01 b\n- 2026-11-xx c\n- 2026-11-01x\n"),
            ["2026-12-08", "2026-12-01"]
        );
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
            remote: Some(RemoteState { ahead: 2, behind: 1, fetched_at: None }),
            store_arg: "'/a b'".into(),
            ..current()
        };
        let t = tokens(&remote, &CryptState::Unlocked, d("2026-12-09"));
        assert_eq!(keys(&t), ["behind", "ahead"]);
        assert_eq!(t[0].detail, "1 commit(s) behind remote — git -C '/a b' pull --rebase before writing");
        assert_eq!(t[1].remedy, "push: git -C '/a b' push");
    }
}
