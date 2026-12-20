//! The store's upkeep (brain.py 8617–8664, 8784–8860 `_state`'s store tokens, 6566–6612, 6678–6687, 6893–6926,
//! 8521–8557, 8955–9050): what the store tokens are raised from, read by the caller, and the tokens themselves. The
//! encryption findings of an unlocked store, the stamp against the CLI's format, a repository whose commit gate git
//! would not run, a configuration that is invalid or cannot be read, the inbox's oldest capture, log.md quiet for a
//! week or long enough to rotate, heavy raw files undigested for a week, digests whose source changed, pages that
//! cannot be read, broken links, a `now` page that holds too much or fell behind the log, and how the store stands
//! against its remote. Each token's detail is brain's, renamed by the glossary.

use pinax_capture::inbox::{captured_on, captures};
use pinax_capture::log::entry_dates;
use pinax_commits::remote::RemoteState;
use pinax_encryption::state::{CryptState, UNLOCK_COMMAND};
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
pub const DIGEST_MIN_BYTES: u64 = 16 * 1024;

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

/// The `now` page, which now_rot judges.
pub const NOW_PAGE: RelPath = RelPath::from_static("mocs/now.md");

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
    /// An unlocked store's attribute sources the gate refuses (G5), each its finding's message.
    pub attribute_sources: Vec<String>,
    /// An unlocked store's fixed files that are not the bytes Pinax writes (Encryption's `fixed::moved`).
    pub fixed_moved: Vec<RelPath>,
    /// An unlocked store's working files still ciphertext (Encryption's `fixed::still_ciphertext`).
    pub ciphertext: Vec<RelPath>,
    /// A repository whose commit gate git would not run.
    pub hooks_missing: bool,
    pub config: ConfigRead,
    /// The store's files, among which the inbox's captures are.
    pub files: Vec<RelPath>,
    /// log.md's text, when it can be read.
    pub log: Option<String>,
    /// log.md's lines, when rotate-log has work to do on it (Capture's `rotate::due`).
    pub log_to_rotate: Option<usize>,
    /// Each raw file no digest compiles: its path, its size in bytes, and the date its name opens with (Pages'
    /// `named_date`).
    pub undigested: Vec<(RelPath, u64, Option<Date>)>,
    /// The digests whose sources changed since they were digested.
    pub drifted: Vec<RelPath>,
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

/// How the `now` page stands (brain's `_now_faults`): the lines it says, the days it is behind the newest log entry
/// when both are dated, and which of the two faults each trips; none when neither does. `review` and `health` read
/// this one judgment, so they never disagree about which fault fired.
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

/// `review`'s block on the `now` page, when something is wrong with it (brain's `_now_warning`): what is wrong, then
/// what to do about each fault. `newest_log` is the newest log entry's date.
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

/// What is wrong with the `now` page, when something is (brain's `_now_health`): it says too much, it fell behind the
/// newest log entry, or both, each wanting other advice.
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

/// The token of a repository whose commit gate git would not run.
pub fn hooks_token() -> Token {
    Token::new(Key::Hooks, 1, "commit gate not installed — run pinax hooks --install".to_owned())
}

/// What a plain store's `encryption` token says.
const PLAIN: &str = "store is not encrypted (plain)";

/// The `encryption` token of a plain store as the session hook words it (brain's `where --hook`, brain.py 13661–13663):
/// the detail alone, with the token's own remedy.
pub fn plain_token() -> Token {
    Token::new(Key::Encryption, 1, PLAIN.to_owned())
}

/// An unlocked store's encryption findings, each its detail and its remedy (brain's `_encryption_findings`).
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

/// The store tokens `upkeep` raises in a store in `crypt` on `today`, the clock, the tasks and the pages' own aside.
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
    // A plain store's only remedy is the move (the `encryption` token says so): sync refuses it.
    if upkeep.version != Some(CLI_VERSION) && *crypt != CryptState::Plain {
        let seen = upkeep.version.map_or_else(|| "unstamped".to_owned(), |v| format!("v{v}"));
        tokens.push(Token::new(Key::VersionDrift, 1, format!("store {seen} < cli v{CLI_VERSION} — run pinax sync")));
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
    // An undated capture (added by hand) cannot age: it is flagged rather than left to hide.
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
        // an undated raw file cannot age: it is flagged rather than left to hide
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
