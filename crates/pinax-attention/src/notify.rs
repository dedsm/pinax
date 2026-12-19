//! The notification schedule (brain.py 9712–9959): a slot is each day in `notify.days` at `notify.at`, in local
//! wall-clock time. A claim is due when the latest slot not after now is later than the last one claimed, so a missed
//! slot fires once; on a store's first claim only a slot from today fires. A slot a DST change skips (02:30 on a
//! spring-forward night) is earlier than the first wall-clock reading after it, so it fires then: the arithmetic is
//! on naive local date-times, never zoned ones (a cron crate's), as brain's is. The claim is written before health
//! runs, so a crashed health run cannot fire the same slot twice.
//!
//! What a notification sends (`health --notify`): under `notify.repeat = always` every token's detail, every slot;
//! under `change` only when the set of tokens differs from the last notification's, each token not in it marked
//! `new:`. A token is the same token across runs by its key and its count, never its text (which may carry an age
//! that moves every day), and the ledger holds it hashed, so it holds no store content.
//!
//! `pinax notify --claim` exits 0 when a slot is due (and claims it), 3 when none is or notifications are disabled,
//! 1 on an error; `--status` prints the schedule, the last claimed slot and the next one.

use std::collections::BTreeSet;
use std::path::Path;

use pinax_config::resolved::{DAYS as WEEKDAYS, REPEATS, Resolved};
use pinax_kernel::date::LocalDateTime;
use sha2::{Digest, Sha256};
use strum::VariantArray;

use crate::ports::{LedgerError, NotifyLedger, slot_text};
use crate::token::{Class, Token};

/// When a notification goes out again: every slot with something to say, or only when it changed. Its variants are
/// in the order of the registry's `notify.repeat` values, which name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray)]
pub enum Repeat {
    Always,
    Change,
}

impl Repeat {
    /// As `notify.repeat` names it.
    pub fn name(self) -> &'static str {
        REPEATS[self as usize]
    }

    /// The policy `notify.repeat`'s value `name` names.
    fn named(name: &str) -> Option<Repeat> {
        REPEATS.iter().position(|r| *r == name).and_then(|i| Repeat::VARIANTS.get(i).copied())
    }
}

/// The store's schedule, from its configuration in force.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub enabled: bool,
    /// The weekdays it fires on, Monday 0, as configured (in order, for the status).
    pub days: Vec<u8>,
    /// The time of day, hour and minute.
    pub at: (u8, u8),
    pub repeat: Repeat,
}

impl Schedule {
    /// The schedule `config` sets (`notify.enabled`, `notify.days`, `notify.at`, `notify.repeat`).
    pub fn of(config: &Resolved) -> Schedule {
        // a resolved configuration holds each key validated; its defaults stand in for a value of another shape
        let defaults = Resolved::defaults();
        let days = |c: &Resolved| -> Option<Vec<u8>> {
            c.value("notify.days")
                .as_list()?
                .iter()
                .map(|d| WEEKDAYS.iter().position(|w| w == d).and_then(|i| u8::try_from(i).ok()))
                .collect()
        };
        let at = |c: &Resolved| -> Option<(u8, u8)> {
            let (h, m) = c.value("notify.at").as_str()?.split_once(':')?;
            Some((h.parse().ok()?, m.parse().ok()?))
        };
        let enabled = |c: &Resolved| c.value("notify.enabled").as_bool();
        let repeat = |c: &Resolved| Repeat::named(c.value("notify.repeat").as_str()?);
        Schedule {
            enabled: enabled(config).or_else(|| enabled(&defaults)).unwrap_or_default(),
            days: days(config).or_else(|| days(&defaults)).unwrap_or_default(),
            at: at(config).or_else(|| at(&defaults)).unwrap_or_default(),
            repeat: repeat(config).or_else(|| repeat(&defaults)).unwrap_or(Repeat::Always),
        }
    }

    /// The slot on the day of `day`, when that day is one of the schedule's.
    fn slot_on(&self, day: LocalDateTime, offset: i64) -> Option<LocalDateTime> {
        let date = day.date().add_days(offset)?;
        if !self.days.contains(&date.weekday()) {
            return None;
        }
        LocalDateTime::new(date, self.at.0, self.at.1, 0).ok()
    }

    /// The newest slot not after `now`; none when the schedule has no day (the registry refuses an empty list).
    pub fn latest(&self, now: LocalDateTime) -> Option<LocalDateTime> {
        (0..8).filter_map(|back| self.slot_on(now, -back)).find(|slot| *slot <= now)
    }

    /// The first slot after `now`.
    pub fn next(&self, now: LocalDateTime) -> Option<LocalDateTime> {
        (0..8).filter_map(|ahead| self.slot_on(now, ahead)).find(|slot| *slot > now)
    }

    /// Whether a slot is due at `now`, `last` the last one claimed (none on a first claim), and the latest slot.
    pub fn decide(&self, last: Option<LocalDateTime>, now: LocalDateTime) -> (bool, Option<LocalDateTime>) {
        let slot = self.latest(now);
        let due = match (slot, last) {
            (None, _) => false,
            (Some(slot), None) => slot.date() == now.date(),
            (Some(slot), Some(last)) => slot > last,
        };
        (due, slot)
    }
}

/// `--claim`: whether a slot is due for the store `key` at `now`, claiming it when it is. A store's first claim
/// records the latest slot even when it is not due, so the next one fires. Disabled notifications are never due.
pub fn claim(
    ledger: &dyn NotifyLedger,
    key: &str,
    schedule: &Schedule,
    now: LocalDateTime,
) -> Result<bool, LedgerError> {
    if !schedule.enabled {
        return Ok(false);
    }
    let mut due = false;
    ledger.update(&mut |l| {
        let entry = l.stores.get(key);
        let (is_due, slot) = schedule.decide(entry.and_then(|e| e.claimed_slot), now);
        due = is_due;
        let Some(slot) = slot else { return false };
        if !is_due && entry.is_some() {
            return false;
        }
        let entry = l.stores.entry(key.to_owned()).or_default();
        entry.claimed_slot = Some(slot);
        entry.claimed_at = Some(now);
        true
    })?;
    Ok(due)
}

/// What `--status` prints of the store at `store`, on `schedule` (`why` the configuration's first problem), its
/// ledger reading `ledger` at `path`, at `now`.
pub fn status_lines(
    store: &Path,
    schedule: &Schedule,
    why: Option<&str>,
    entry: Option<&crate::ports::Entry>,
    path: &Path,
    now: LocalDateTime,
) -> Vec<String> {
    let days: Vec<&str> = schedule.days.iter().map(|d| WEEKDAYS[usize::from(*d)]).collect();
    let mut lines = vec![
        format!("store:         {}", store.display()),
        format!("notifications: {}", if schedule.enabled { "enabled" } else { "disabled" }),
        format!(
            "schedule:      {} at {:02}:{:02} (local time), repeat {}",
            days.join(" "),
            schedule.at.0,
            schedule.at.1,
            schedule.repeat.name()
        ),
    ];
    if let Some(why) = why {
        lines.push(format!("config:        {why} — see `pinax config --check`"));
    }
    let last = entry.and_then(|e| e.claimed_slot);
    let claimed = entry.and_then(|e| e.claimed_at).map(|at| format!(" (claimed {at})")).unwrap_or_default();
    lines.push(format!("last claimed:  {}{claimed}", last.map_or_else(|| "never".to_owned(), slot_text)));
    if schedule.enabled {
        let (due, _) = schedule.decide(last, now);
        lines.push(format!("due now:       {}", if due { "yes" } else { "no" }));
        if let Some(next) = schedule.next(now) {
            lines.push(format!("next slot:     {}", slot_text(next)));
        }
    }
    lines.push(format!("state file:    {}", path.display()));
    lines
}

/// What makes a token the same token across runs: its key and its count, hashed (the first 16 hex digits of the
/// SHA-256 of `<key>\0<count>`).
pub fn token_id(token: &Token) -> String {
    let digest = Sha256::digest(format!("{}\0{}", token.key.name(), token.count));
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// The lines of `tokens` (in the order sent) and whether they are worth sending, `seen` the ids the last
/// notification carried. `always` sends every token, unmarked; `change` sends when the set differs from `seen` in
/// either direction, marking each token not in it `new:`. No token is never sent.
pub fn lines(tokens: &[&Token], seen: &[String], repeat: Repeat) -> (Vec<String>, bool) {
    if repeat == Repeat::Always {
        return (tokens.iter().map(|t| t.detail.clone()).collect(), !tokens.is_empty());
    }
    let known: BTreeSet<&str> = seen.iter().map(String::as_str).collect();
    let ids: Vec<String> = tokens.iter().map(|t| token_id(t)).collect();
    let lines = tokens
        .iter()
        .zip(&ids)
        .map(|(t, id)| format!("{}{}", if known.contains(id.as_str()) { "" } else { "new: " }, t.detail))
        .collect();
    let now: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    (lines, !tokens.is_empty() && now != known)
}

/// What `health --notify` prints for the store `key`: its `tokens`, the workload's first, as `repeat` sends them. The
/// set is remembered in the ledger (ids only), so under `change` what clears and returns is new again. Under `always`
/// remembering is best effort (a ledger it cannot use is the claim's error, never repaired here); under `change` a
/// ledger it cannot use is the error.
pub fn notification(
    ledger: &dyn NotifyLedger,
    key: &str,
    tokens: &[Token],
    repeat: Repeat,
) -> Result<Vec<String>, LedgerError> {
    let mut ordered: Vec<&Token> = tokens.iter().collect();
    ordered.sort_by_key(|t| t.class() != Class::Workload);
    let mut ids: Vec<String> = ordered.iter().map(|t| token_id(t)).collect();
    ids.sort();
    let mut sent = (Vec::new(), false);
    let result = ledger.update(&mut |l| {
        let entry = l.stores.entry(key.to_owned()).or_default();
        if repeat == Repeat::Change {
            sent = lines(&ordered, entry.sent.as_deref().unwrap_or_default(), repeat);
        }
        entry.sent = Some(ids.clone());
        true
    });
    match repeat {
        Repeat::Always => Ok(lines(&ordered, &[], repeat).0),
        Repeat::Change => {
            result?;
            Ok(if sent.1 { sent.0 } else { Vec::new() })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use super::*;
    use crate::ports::{Entry, Ledger, LedgerErrorKind};
    use crate::token::Key;

    fn at(text: &str) -> LocalDateTime {
        let (date, time) = text.split_once('T').expect("a date-time");
        let (h, m) = time.split_once(':').expect("HH:MM");
        LocalDateTime::new(date.parse().expect("a date"), h.parse().expect("an hour"), m.parse().expect("a minute"), 0)
            .expect("a time")
    }

    fn schedule(days: &[&str], when: &str) -> Schedule {
        let days = days
            .iter()
            .map(|d| u8::try_from(WEEKDAYS.iter().position(|w| w == d).expect("a day")).expect("u8"))
            .collect();
        let (h, m) = when.split_once(':').expect("HH:MM");
        Schedule { enabled: true, days, at: (h.parse().expect("h"), m.parse().expect("m")), repeat: Repeat::Always }
    }

    #[test]
    fn the_latest_slot_is_the_newest_one_not_after_now() {
        // 2026-12-07 is a Monday
        let week = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
        for (days, when, now, want) in [
            (&["mon"][..], "10:00", "2026-12-07T10:00", "2026-12-07T10:00"),
            (&["mon"], "10:00", "2026-12-07T09:59", "2026-11-30T10:00"),
            (&["mon"], "10:00", "2026-12-15T08:00", "2026-12-14T10:00"),
            (&["mon", "thu"], "09:30", "2026-12-09T12:00", "2026-12-07T09:30"),
            (&["mon", "thu"], "09:30", "2026-12-10T09:30", "2026-12-10T09:30"),
            (&week, "00:00", "2026-12-09T00:00", "2026-12-09T00:00"),
        ] {
            assert_eq!(schedule(days, when).latest(at(now)), Some(at(want)), "{days:?} {when} {now}");
        }
    }

    #[test]
    fn each_repeat_value_the_registry_takes_is_a_policy() {
        assert_eq!(REPEATS.len(), Repeat::VARIANTS.len());
        assert_eq!((Repeat::named("always"), Repeat::named("change")), (Some(Repeat::Always), Some(Repeat::Change)));
        assert_eq!(Repeat::Change.name(), "change");
    }

    #[test]
    fn decide() {
        let mon10 = schedule(&["mon"], "10:00");
        let sun0230 = schedule(&["sun"], "02:30");
        // (name, last claimed slot, now, schedule, due, the slot when it matters)
        let cases = [
            ("before `at`", None, "2026-12-07T09:59", &mon10, false, None),
            ("the slot", None, "2026-12-07T10:05", &mon10, true, Some("2026-12-07T10:00")),
            ("twice in one slot", Some("2026-12-07T10:00"), "2026-12-07T10:20", &mon10, false, None),
            (
                "a missed slot fires once",
                Some("2026-12-07T10:00"),
                "2026-12-15T08:00",
                &mon10,
                true,
                Some("2026-12-14T10:00"),
            ),
            ("...and only once", Some("2026-12-14T10:00"), "2026-12-15T08:15", &mon10, false, None),
            ("a first run fires no slot from an earlier day", None, "2026-12-08T11:00", &mon10, false, None),
            ("a first run fires today's slot", None, "2026-12-07T23:00", &mon10, true, None),
            // 2027-03-28 is the spring-forward Sunday in Central Europe: 02:30 never happens.
            ("DST: before the skipped slot", Some("2027-03-21T02:30"), "2027-03-28T01:59", &sun0230, false, None),
            (
                "DST: the first run after it",
                Some("2027-03-21T02:30"),
                "2027-03-28T03:00",
                &sun0230,
                true,
                Some("2027-03-28T02:30"),
            ),
            ("DST: once", Some("2027-03-28T02:30"), "2027-03-28T03:15", &sun0230, false, None),
        ];
        for (name, last, now, sched, due, slot) in cases {
            let (got, got_slot) = sched.decide(last.map(at), at(now));
            assert_eq!(got, due, "{name}");
            if let Some(slot) = slot {
                assert_eq!(got_slot, Some(at(slot)), "{name}");
            }
        }
    }

    fn tok(key: Key, count: usize, detail: &str) -> Token {
        Token::new(key, count, detail.to_owned())
    }

    #[test]
    fn the_lines_and_whether_to_send() {
        let over = tok(Key::Overdue, 1, "1 overdue");
        let inbox = tok(Key::Inbox, 3, "3 inbox");
        let gone = tok(Key::Quiet, 2, "2 gone quiet");
        let aged =
            (tok(Key::Inbox, 1, "inbox 1 pending (oldest 22d)"), tok(Key::Inbox, 1, "inbox 1 pending (oldest 23d)"));
        let ids = |ts: &[&Token]| ts.iter().map(|t| token_id(t)).collect::<Vec<_>>();
        type Case<'a> = (&'a str, Vec<&'a Token>, Vec<&'a Token>, Repeat, (Vec<&'a str>, bool));
        let cases: [Case<'_>; 6] = [
            (
                "only tokens not seen before are marked",
                vec![&over, &inbox],
                vec![&over],
                Repeat::Change,
                (vec!["1 overdue", "new: 3 inbox"], true),
            ),
            ("nothing new under change", vec![&over], vec![&over], Repeat::Change, (vec!["1 overdue"], false)),
            (
                "always never marks and always sends",
                vec![&over],
                vec![&over],
                Repeat::Always,
                (vec!["1 overdue"], true),
            ),
            (
                "an age in the text is not a change",
                vec![&aged.1],
                vec![&aged.0],
                Repeat::Change,
                (vec!["inbox 1 pending (oldest 23d)"], false),
            ),
            (
                "a cleared token is a change, the rest go unmarked",
                vec![&gone],
                vec![&over, &gone],
                Repeat::Change,
                (vec!["2 gone quiet"], true),
            ),
            ("all clear: nothing to send", vec![], vec![&over, &gone], Repeat::Change, (vec![], false)),
        ];
        for (name, tokens, seen, repeat, (want, send)) in cases {
            let (got, got_send) = lines(&tokens, &ids(&seen), repeat);
            assert_eq!((got.iter().map(String::as_str).collect::<Vec<_>>(), got_send), (want, send), "{name}");
        }
    }

    #[test]
    fn a_token_id_is_its_key_and_count() {
        assert_ne!(token_id(&tok(Key::Overdue, 1, "1 overdue")), token_id(&tok(Key::Overdue, 2, "2 overdue")));
        let aged = token_id(&tok(Key::Inbox, 1, "inbox 1 pending (oldest 22d)"));
        assert_eq!(aged, token_id(&tok(Key::Inbox, 1, "inbox 1 pending (oldest 23d)")));
        // brain's hashlib.sha256(b"inbox\x001").hexdigest()[:16]
        assert_eq!(aged, "1d1f51f9d7c6fa51");
    }

    /// A ledger in memory, or one that cannot be used.
    struct Memory(RefCell<Result<Ledger, LedgerError>>);

    impl NotifyLedger for Memory {
        fn path(&self) -> PathBuf {
            PathBuf::from("/state/pinax/notify.json")
        }

        fn read(&self) -> Result<Ledger, LedgerError> {
            self.0.borrow().clone()
        }

        fn update(&self, change: &mut dyn FnMut(&mut Ledger) -> bool) -> Result<(), LedgerError> {
            let mut held = self.0.borrow_mut();
            let ledger = held.as_mut().map_err(|e| e.clone())?;
            let mut copy = ledger.clone();
            if change(&mut copy) {
                *ledger = copy;
            }
            Ok(())
        }
    }

    #[test]
    fn a_claim_records_the_slot_and_a_first_one_records_it_even_when_not_due() {
        let ledger = Memory(RefCell::new(Ok(Ledger::default())));
        let mon10 = schedule(&["mon"], "10:00");
        assert_eq!(claim(&ledger, "/s", &mon10, at("2026-12-08T11:00")), Ok(false));
        let entry = ledger.read().expect("a ledger").stores["/s"].clone();
        assert_eq!(entry.claimed_slot, Some(at("2026-12-07T10:00")));
        assert_eq!(claim(&ledger, "/s", &mon10, at("2026-12-14T10:01")), Ok(true));
        assert_eq!(claim(&ledger, "/s", &mon10, at("2026-12-14T10:02")), Ok(false));
        assert_eq!(ledger.read().expect("a ledger").stores["/s"].claimed_at, Some(at("2026-12-14T10:01")));
        let off = Schedule { enabled: false, ..mon10 };
        assert_eq!(claim(&ledger, "/t", &off, at("2026-12-14T10:01")), Ok(false));
        assert!(!ledger.read().expect("a ledger").stores.contains_key("/t"));
    }

    #[test]
    fn a_notification_remembers_its_set_and_an_unusable_ledger_fails_only_change() {
        let tokens = [tok(Key::VersionDrift, 1, "drift"), tok(Key::Overdue, 1, "1 overdue")];
        let ledger = Memory(RefCell::new(Ok(Ledger::default())));
        assert_eq!(
            notification(&ledger, "/s", &tokens, Repeat::Change),
            Ok(vec!["new: 1 overdue".into(), "new: drift".into()])
        );
        assert_eq!(notification(&ledger, "/s", &tokens, Repeat::Change), Ok(vec![]));
        assert_eq!(ledger.read().expect("a ledger").stores["/s"].sent.as_ref().map(Vec::len), Some(2));
        let broken = LedgerError { path: PathBuf::from("/n"), kind: LedgerErrorKind::NotALedger };
        let bad = Memory(RefCell::new(Err(broken.clone())));
        assert_eq!(notification(&bad, "/s", &tokens, Repeat::Always), Ok(vec!["1 overdue".into(), "drift".into()]));
        assert_eq!(notification(&bad, "/s", &tokens, Repeat::Change), Err(broken));
    }

    #[test]
    fn the_status() {
        let entry = Entry { claimed_slot: Some(at("2026-12-07T10:00")), claimed_at: None, sent: None };
        let lines = status_lines(
            Path::new("/s"),
            &schedule(&["mon", "thu"], "09:30"),
            Some("bad"),
            Some(&entry),
            Path::new("/n.json"),
            at("2026-12-08T12:00"),
        );
        assert_eq!(
            lines,
            [
                "store:         /s",
                "notifications: enabled",
                "schedule:      mon thu at 09:30 (local time), repeat always",
                "config:        bad — see `pinax config --check`",
                "last claimed:  2026-12-07T10:00",
                "due now:       no",
                "next slot:     2026-12-10T09:30",
                "state file:    /n.json",
            ]
        );
    }
}
