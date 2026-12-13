//! The registry: every configuration key, declared once (brain.py's `CONFIG_KEYS`, `LOCAL_ONLY_KEYS` and
//! `ALL_CONFIG_KEYS`, renamed). Its rule validates a value, its default is the value in force when no file sets it,
//! and its scope says which file may set it. Validation, and later `config`, its JSON and the scaffold, all come from
//! this one table.
//!
//! Brain's `ui.order`, `ui.show` and `ui.hide` are retired keys, which E05 accepts with a warning; until then they
//! are unknown, like any name the registry lacks.

use std::fmt;
use std::sync::LazyLock;

use regex::Regex;

use crate::value::Value;

/// One configuration key.
#[derive(Debug)]
pub struct ConfigKey {
    /// Its dotted name: `quiet.focus`.
    pub key: &'static str,
    /// What a value must be.
    pub rule: Rule,
    /// The value in force when no file sets it.
    pub default: Value,
    /// Which file may set it.
    pub scope: Scope,
    /// What overrides it below a command-line flag, or empty (brain's `overridable_by`).
    pub overridable_by: &'static str,
    /// One line on what it does.
    pub doc: &'static str,
}

/// Which file may set a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// pinax.toml: the store's own setting, the same on every machine.
    Store,
    /// pinax.toml, and the store's table in a machine's local.toml (brain's `notify.*`).
    Machine,
    /// A machine's local.toml alone: refused in pinax.toml (brain's `LOCAL_ONLY_KEYS`).
    LocalOnly,
}

/// What a key's value must be.
#[derive(Debug)]
pub enum Rule {
    /// An integer from `lo` to `hi`, both included.
    Int { lo: i64, hi: i64 },
    /// `true` or `false`.
    Bool,
    /// A string, one of `choices`.
    Choice { choices: &'static [&'static str] },
    /// A string matching `pattern` (the empty string too, when `allow_empty`).
    Text { pattern: Pattern, allow_empty: bool },
    /// A TOML date, unquoted.
    Date,
    /// An array of strings.
    List(ListRule),
}

/// What a list key's value must be.
#[derive(Debug)]
pub struct ListRule {
    /// Whether it must hold at least one item.
    pub nonempty: bool,
    /// Whether an item of whitespace alone is refused.
    pub nonblank: bool,
    /// What each item must be.
    pub items: Items,
}

/// What each item of a list must be.
#[derive(Debug)]
pub enum Items {
    /// Any string.
    Any,
    /// One of these.
    Subset(&'static [&'static str]),
    /// A string matching this.
    Matching(Pattern),
}

/// A regular expression a whole value must match (Python's `re.fullmatch`), shown in messages as written.
#[derive(Debug)]
pub struct Pattern {
    source: &'static str,
    whole: Regex,
}

impl Pattern {
    /// The pattern `source`, which must be a valid regular expression: the registry's own, so a typo fails its
    /// first test.
    fn new(source: &'static str) -> Pattern {
        let whole = Regex::new(&format!(r"\A(?:{source})\z")).expect("a registry pattern is a valid regex");
        Pattern { source, whole }
    }

    /// Whether all of `text` matches.
    pub fn matches(&self, text: &str) -> bool {
        self.whole.is_match(text)
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.source)
    }
}

/// Every key, in brain's order.
pub fn keys() -> &'static [ConfigKey] {
    &REGISTRY
}

/// The key named `name`, if the registry has it.
pub fn key(name: &str) -> Option<&'static ConfigKey> {
    REGISTRY.iter().find(|k| k.key == name)
}

/// The names one level below `prefix` (every top-level name for an empty one), sorted: `limits` → `active`,
/// `focus`, `tracking`.
pub fn children(prefix: &str) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = REGISTRY
        .iter()
        .filter_map(|k| {
            let rest = if prefix.is_empty() { Some(k.key) } else { k.key.strip_prefix(prefix)?.strip_prefix('.') };
            rest.and_then(|r| r.split('.').next())
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

const WORK_KINDS: &[&str] = &["goal", "initiative", "project", "area"];
const DAYS: &[&str] = &["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const TAG: &str = r"[A-Za-z0-9_.-]+";
/// A zero count never moves a date on: refused.
const CADENCE: &str = r"[1-9]\d*[dwm]";
const QUIET_OVER: &str = "page or ancestor `quiet_days`";

fn list(items: &[&str]) -> Value {
    Value::List(items.iter().map(|s| (*s).to_owned()).collect())
}

fn int(key: &'static str, default: i64, lo: i64, hi: i64, over: &'static str, doc: &'static str) -> ConfigKey {
    ConfigKey {
        key,
        rule: Rule::Int { lo, hi },
        default: Value::Int(default),
        scope: Scope::Store,
        overridable_by: over,
        doc,
    }
}

fn subset(
    key: &'static str,
    default: &[&str],
    of: &'static [&'static str],
    scope: Scope,
    over: &'static str,
    doc: &'static str,
) -> ConfigKey {
    let rule = Rule::List(ListRule { nonempty: true, nonblank: false, items: Items::Subset(of) });
    ConfigKey { key, rule, default: list(default), scope, overridable_by: over, doc }
}

fn choice(
    key: &'static str,
    default: &str,
    choices: &'static [&'static str],
    scope: Scope,
    over: &'static str,
    doc: &'static str,
) -> ConfigKey {
    let rule = Rule::Choice { choices };
    ConfigKey { key, rule, default: Value::Str(default.to_owned()), scope, overridable_by: over, doc }
}

fn text(
    key: &'static str,
    pattern: &'static str,
    allow_empty: bool,
    default: &str,
    over: &'static str,
    doc: &'static str,
) -> ConfigKey {
    ConfigKey {
        key,
        rule: Rule::Text { pattern: Pattern::new(pattern), allow_empty },
        default: Value::Str(default.to_owned()),
        scope: Scope::Store,
        overridable_by: over,
        doc,
    }
}

/// A group of work-in-progress limits (brain's `_limit_keys`): its keys' names are written out, so each is found
/// by a search for it.
fn limits(names: [&'static str; 5], kinds: &[&str], statuses: &[&str], attentions: &[&str]) -> [ConfigKey; 5] {
    let [max, kinds_key, statuses_key, attentions_key, owner] = names;
    [
        int(max, 0, 0, 50, "", "most pages this group may hold at once; 0 = no limit"),
        subset(kinds_key, kinds, WORK_KINDS, Scope::Store, "", "which kinds of page count toward it"),
        subset(statuses_key, statuses, &["active", "blocked"], Scope::Store, "", "which statuses count"),
        subset(
            attentions_key,
            attentions,
            &["focus", "tracking", "none"],
            Scope::Store,
            "",
            "which `attention` values count (`none` = no attention set)",
        ),
        choice(owner, "any", &["any", "me", "other"], Scope::Store, "", "whose pages count: any, me, or other"),
    ]
}

static REGISTRY: LazyLock<Vec<ConfigKey>> = LazyLock::new(|| {
    let mut keys = Vec::new();
    keys.extend(limits(
        [
            "limits.focus.max",
            "limits.focus.kinds",
            "limits.focus.statuses",
            "limits.focus.attentions",
            "limits.focus.owner",
        ],
        &["goal", "initiative", "project"],
        &["active", "blocked"],
        &["focus"],
    ));
    keys.extend(limits(
        [
            "limits.active.max",
            "limits.active.kinds",
            "limits.active.statuses",
            "limits.active.attentions",
            "limits.active.owner",
        ],
        &["initiative", "project"],
        &["active"],
        &["focus", "none"],
    ));
    keys.extend(limits(
        [
            "limits.tracking.max",
            "limits.tracking.kinds",
            "limits.tracking.statuses",
            "limits.tracking.attentions",
            "limits.tracking.owner",
        ],
        &["goal", "initiative", "project"],
        &["active", "blocked"],
        &["tracking"],
    ));
    keys.extend([
        int("quiet.focus", 21, 0, 365, QUIET_OVER, "days without activity before `focus` work is quiet; 0 = never"),
        int("quiet.ordinary", 21, 0, 365, QUIET_OVER, "the same for work with no `attention`; 0 = never"),
        int("quiet.tracking", 21, 0, 365, QUIET_OVER, "the same for `tracking` work; 0 = never"),
        int("quiet.blocked", 0, 0, 365, "", "the same for blocked pages; 0 = blocked pages are never quiet"),
        int(
            "quiet.goal_stall",
            14,
            1,
            365,
            "",
            "days a goal and all its live children may sit still before the goal is stalled",
        ),
        int("due.window_days", 14, 0, 365, "", "how far ahead the dated-items window looks"),
        int(
            "due.lead_days",
            0,
            0,
            180,
            "page or ancestor `lead_days`",
            "days before a due date that a page counts as due soon; 0 = off",
        ),
        text("tasks.owed_tag", TAG, true, "", "", "dstask tag marking a task you owe someone; empty = off"),
        int(
            "tasks.owed_alert_days",
            3,
            0,
            90,
            "person `owed_alert_days`",
            "days an owed task may age before it alerts; 0 = never alert",
        ),
        text("tasks.waiting_tag", TAG, true, "", "", "dstask tag marking a task you wait on; empty = off"),
        int("tasks.timeout_seconds", 3, 1, 10, "", "how long a dstask call may take"),
        int(
            "verify.grace_days",
            0,
            0,
            90,
            "",
            "days after `created` before live work never verified is flagged; 0 = at once",
        ),
        ConfigKey {
            key: "notify.enabled",
            rule: Rule::Bool,
            default: Value::Bool(true),
            scope: Scope::Machine,
            overridable_by: "local.toml",
            doc: "send the periodic desktop notification",
        },
        subset("notify.days", &["mon"], DAYS, Scope::Machine, "local.toml", "weekdays the notification may fire"),
        ConfigKey {
            key: "notify.at",
            rule: Rule::Text { pattern: Pattern::new(r"(?:[01]\d|2[0-3]):[0-5]\d"), allow_empty: false },
            default: Value::Str("10:00".to_owned()),
            scope: Scope::Machine,
            overridable_by: "local.toml",
            doc: "time of day it fires (HH:MM, local time)",
        },
        choice(
            "notify.repeat",
            "always",
            &["always", "change"],
            Scope::Machine,
            "local.toml",
            "`always` sends every slot with something to say; `change` only when it changed",
        ),
        int(
            "meetings.grace_days",
            0,
            0,
            30,
            "series `grace_days`",
            "days a series may run past its next meeting before it is overdue",
        ),
        int("meetings.lead_days", 1, 0, 30, "", "days before a planned meeting that it shows as upcoming"),
        int("reviews.lead_days", 14, 0, 90, "", "days before a review that preparing it is flagged"),
        text(
            "reviews.cycle",
            CADENCE,
            true,
            "",
            "person `review_cycle`",
            "how often your own review comes round (Nd, Nw, Nm); empty = off",
        ),
        ConfigKey {
            key: "reviews.anchor",
            rule: Rule::Date,
            default: Value::Date(None),
            scope: Scope::Store,
            overridable_by: "person `review_anchor`",
            doc: "the date your own review cycle counts from (set with `cycle`)",
        },
        ConfigKey {
            key: "schema.extra_fields",
            rule: Rule::List(ListRule {
                nonempty: false,
                nonblank: false,
                items: Items::Matching(Pattern::new(r"[a-z][a-z0-9_]*")),
            }),
            default: list(&[]),
            scope: Scope::Store,
            overridable_by: "",
            doc: "frontmatter keys this store adds to the built-in fields",
        },
        int("day.pick_max", 7, 1, 20, "", "most items in the day view's pick list"),
        int("day.focus_reserve", 2, 0, 5, "", "pick-list places kept for `focus` work (at most `pick_max`)"),
        ConfigKey {
            key: "tasks.enabled",
            rule: Rule::Bool,
            default: Value::Bool(true),
            scope: Scope::LocalOnly,
            overridable_by: "local.toml only",
            doc: "read dstask on this machine (false = the task source is off here)",
        },
        ConfigKey {
            key: "session.agent",
            rule: Rule::List(ListRule { nonempty: true, nonblank: true, items: Items::Any }),
            default: list(&["claude"]),
            scope: Scope::LocalOnly,
            overridable_by: "local.toml only",
            doc: "the agent command a session runs, with PINAX_DIR set to this store",
        },
    ]);
    keys
});

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_key_is_unique_documented_and_two_levels_or_three_deep() {
        let names: BTreeSet<&str> = keys().iter().map(|k| k.key).collect();
        assert_eq!(names.len(), keys().len(), "a key declared twice");
        for k in keys() {
            assert!(!k.doc.trim().is_empty(), "{}", k.key);
            assert!(matches!(k.key.split('.').count(), 2 | 3), "{}", k.key);
            assert_eq!(key(k.key).map(|found| found.key), Some(k.key));
        }
    }

    #[test]
    fn nothing_about_encryption_or_the_retired_views_is_a_key() {
        assert!(keys().iter().all(|k| !k.key.starts_with("encrypt.") && !k.key.starts_with("ui.")));
    }

    #[test]
    fn the_local_only_and_machine_keys_are_brains() {
        let of = |scope| keys().iter().filter(|k| k.scope == scope).map(|k| k.key).collect::<Vec<_>>();
        assert_eq!(of(Scope::LocalOnly), ["tasks.enabled", "session.agent"]);
        assert_eq!(of(Scope::Machine), ["notify.enabled", "notify.days", "notify.at", "notify.repeat"]);
    }

    #[test]
    fn the_children_of_a_prefix_are_one_level_down_and_sorted() {
        assert_eq!(children("limits"), ["active", "focus", "tracking"]);
        assert_eq!(children("limits.focus"), ["attentions", "kinds", "max", "owner", "statuses"]);
        let top = children("");
        assert!(top.windows(2).all(|w| w[0] < w[1]), "{top:?}");
        assert!(top.contains(&"limits") && top.contains(&"session") && !top.contains(&"ui"));
        assert!(children("limit").is_empty());
    }

    #[test]
    fn every_pattern_is_whole() {
        let p = Pattern::new(TAG);
        assert!(p.matches("owed.me-1"));
        assert!(!p.matches("has space") && !p.matches("") && !p.matches("x\n"));
        assert_eq!(p.to_string(), TAG);
    }
}
