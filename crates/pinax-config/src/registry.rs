//! The registry: every configuration key, declared once (brain.py's `CONFIG_KEYS`, `LOCAL_ONLY_KEYS` and
//! `ALL_CONFIG_KEYS`, renamed). Its rule validates a value, its default is the value in force when no file sets it,
//! and its scope says which file may set it. Validation, and later `config`, its JSON and the scaffold, all come from
//! this one table, and so does the manual's table of the keys (`KeysTable`).
//!
//! Brain's `ui.order`, `ui.show` and `ui.hide` are retired keys (`retired`): a file may still hold them, with a
//! warning, and they set nothing. Pinax adds the context switches (`contexts.*`, from `switches`) and two machine keys
//! that replace brain's test switches (`activity.budget_seconds`, `hooks.warm`).

use std::fmt;
use std::sync::LazyLock;

use pinax_kernel::manual_table::{ManualTable, Table};
use regex::Regex;
use strum::{VariantArray, VariantNames};

use crate::switches::{ContextSwitch, Switch};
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
    /// What a value may be, in words, where the rule alone would not say it well (brain's `note`).
    pub note: Option<&'static str>,
}

impl ConfigKey {
    /// The same key, with `note` saying what a value may be.
    fn noted(self, note: &'static str) -> ConfigKey {
        ConfigKey { note: Some(note), ..self }
    }
}

/// A key brain had and Pinax retired: accepted in a file with a warning, setting nothing.
#[derive(Debug, PartialEq, Eq)]
pub struct RetiredKey {
    /// Its dotted name: `ui.order`.
    pub key: &'static str,
    /// Why it is gone, and what to do about it.
    pub why: &'static str,
}

/// Which file may set a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// pinax.toml: the store's own setting, the same on every machine.
    Store,
    /// pinax.toml, and the store's table in a machine's local.toml (brain's `notify.*`, and Pinax's
    /// `activity.budget_seconds` and `hooks.warm`).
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
    /// A frontmatter field's name: a string matching this, and not a field built into the CLI (which the caller
    /// names: the field registry is the Pages context's).
    FieldName(Pattern),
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

/// The retired keys, in brain's order.
pub fn retired_keys() -> &'static [RetiredKey] {
    RETIRED
}

/// The retired key named `name`, if it is one.
pub fn retired(name: &str) -> Option<&'static RetiredKey> {
    RETIRED.iter().find(|k| k.key == name)
}

/// The names one level below `prefix` (every top-level name for an empty one), sorted: `limits` → `active`,
/// `focus`, `tracking`. A retired key's names are among them, so a file that holds one is not told it is unknown.
pub fn children(prefix: &str) -> Vec<&'static str> {
    below(prefix, REGISTRY.iter().map(|k| k.key).chain(RETIRED.iter().map(|k| k.key)))
}

/// The names one level below `prefix` that lead to a key in force, sorted: the near-miss suggestions, which never
/// point at a retired key.
pub fn live_children(prefix: &str) -> Vec<&'static str> {
    below(prefix, REGISTRY.iter().map(|k| k.key))
}

/// The names one level below `prefix` among `names`, sorted and once each.
fn below(prefix: &str, names: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = names
        .filter_map(|name| {
            let rest = if prefix.is_empty() { Some(name) } else { name.strip_prefix(prefix)?.strip_prefix('.') };
            rest.and_then(|r| r.split('.').next())
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// The manual's table of the keys (`config`): each key in the registry's order, its default, and what it sets, with
/// the file that may set it when that is not pinax.toml alone.
pub struct KeysTable;

impl ManualTable for KeysTable {
    fn name(&self) -> &'static str {
        "config"
    }

    fn table(&self) -> Table {
        keys().iter().fold(Table::new(&["Key", "Default", "What it sets"]), |table, key| {
            let file = match key.scope {
                Scope::Store => "",
                Scope::Machine => " (also local.toml)",
                Scope::LocalOnly => " (local.toml only)",
            };
            table.row(vec![format!("`{}`", key.key), format!("`{}`", key.default.toml()), format!("{}{file}", key.doc)])
        })
    }
}

/// The kinds of page that hold work: what a work-kind key may name, and the pages whose milestones a check reads.
pub const WORK_KINDS: &[&str] = &["goal", "initiative", "project", "area"];
/// What `notify.repeat` may be: every slot with something to say, or only when it changed.
pub const REPEATS: &[&str] = &["always", "change"];
/// The weekdays a day-list key (`notify.days`) may name, Monday first.
pub const DAYS: &[&str] = &["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const TAG: &str = r"[A-Za-z0-9_.-]+";
/// A zero count never moves a date on: refused.
const CADENCE: &str = r"[1-9]\d*[dwm]";
const QUIET_OVER: &str = "page or ancestor `quiet_days`";
/// What overrides a machine key.
const LOCAL: &str = "local.toml";
/// What a tag may be, in words.
const TAG_NOTE: &str = "letters, digits, _ . -";

/// Brain's views, retired with the brain space they were tabs of.
const VIEWS_GONE: &str = "brain's views are not part of Pinax; delete it";

static RETIRED: &[RetiredKey] = &[
    RetiredKey { key: "ui.order", why: VIEWS_GONE },
    RetiredKey { key: "ui.show", why: VIEWS_GONE },
    RetiredKey { key: "ui.hide", why: VIEWS_GONE },
];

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
        note: None,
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
    ConfigKey { key, rule, default: list(default), scope, overridable_by: over, doc, note: None }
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
    ConfigKey { key, rule, default: Value::Str(default.to_owned()), scope, overridable_by: over, doc, note: None }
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
        note: None,
    }
}

/// A context's switch (`switches`): auto, on or off.
fn switch(context: ContextSwitch) -> ConfigKey {
    choice(context.key(), Switch::Auto.into(), Switch::VARIANTS, Scope::Store, "", context.doc())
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
        text("tasks.owed_tag", TAG, true, "", "", "dstask tag marking a task you owe someone; empty = off")
            .noted(TAG_NOTE),
        int(
            "tasks.owed_alert_days",
            3,
            0,
            90,
            "person `owed_alert_days`",
            "days an owed task may age before it alerts; 0 = never alert",
        ),
        text("tasks.waiting_tag", TAG, true, "", "", "dstask tag marking a task you wait on; empty = off")
            .noted(TAG_NOTE),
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
            overridable_by: LOCAL,
            doc: "send the periodic desktop notification",
            note: None,
        },
        subset("notify.days", &["mon"], DAYS, Scope::Machine, LOCAL, "weekdays the notification may fire"),
        ConfigKey {
            key: "notify.at",
            rule: Rule::Text { pattern: Pattern::new(r"(?:[01]\d|2[0-3]):[0-5]\d"), allow_empty: false },
            default: Value::Str("10:00".to_owned()),
            scope: Scope::Machine,
            overridable_by: LOCAL,
            doc: "time of day it fires (HH:MM, local time)",
            note: Some("HH:MM"),
        },
        choice(
            "notify.repeat",
            "always",
            REPEATS,
            Scope::Machine,
            LOCAL,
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
        )
        .noted("Nd, Nw or Nm, N at least 1"),
        ConfigKey {
            key: "reviews.anchor",
            rule: Rule::Date,
            default: Value::Date(None),
            scope: Scope::Store,
            overridable_by: "person `review_anchor`",
            doc: "the date your own review cycle counts from (set with `cycle`)",
            note: None,
        },
        ConfigKey {
            key: "schema.extra_fields",
            rule: Rule::List(ListRule {
                nonempty: false,
                nonblank: false,
                items: Items::FieldName(Pattern::new(r"[a-z][a-z0-9_]*")),
            }),
            default: list(&[]),
            scope: Scope::Store,
            overridable_by: "",
            doc: "frontmatter keys this store adds to the built-in fields",
            note: Some("lowercase names, not built-in fields"),
        },
        int("day.pick_max", 7, 1, 20, "", "most items in the day view's pick list"),
        int("day.focus_reserve", 2, 0, 5, "", "pick-list places kept for `focus` work (at most `pick_max`)"),
    ]);
    keys.extend(ContextSwitch::VARIANTS.iter().copied().map(switch));
    keys.extend([
        ConfigKey {
            scope: Scope::Machine,
            overridable_by: LOCAL,
            ..int(
                "activity.budget_seconds",
                2,
                0,
                600,
                "",
                "seconds the activity clock may spend on one read before it gives a partial result; 0 = no limit",
            )
        },
        choice(
            "hooks.warm",
            "detach",
            &["detach", "inline", "off"],
            Scope::Machine,
            LOCAL,
            "how post-commit warms the activity cache: detach (in the background), inline (before it returns) or off",
        ),
        ConfigKey {
            key: "tasks.enabled",
            rule: Rule::Bool,
            default: Value::Bool(true),
            scope: Scope::LocalOnly,
            overridable_by: "local.toml only",
            doc: "read dstask on this machine (false = the task source is off here)",
            note: None,
        },
        ConfigKey {
            key: "session.agent",
            rule: Rule::List(ListRule { nonempty: true, nonblank: true, items: Items::Any }),
            default: list(&["claude"]),
            scope: Scope::LocalOnly,
            overridable_by: "local.toml only",
            doc: "the agent command a session runs, with PINAX_DIR set to this store",
            note: Some("a command and its arguments, none blank"),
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
        let names: Vec<&str> = retired_keys().iter().map(|k| k.key).collect();
        assert_eq!(names, ["ui.order", "ui.show", "ui.hide"]);
        assert!(names.iter().all(|k| key(k).is_none() && retired(k).is_some()));
    }

    #[test]
    fn the_local_only_keys_are_brains_and_the_machine_keys_brains_and_pinaxs() {
        let of = |scope| keys().iter().filter(|k| k.scope == scope).map(|k| k.key).collect::<Vec<_>>();
        assert_eq!(of(Scope::LocalOnly), ["tasks.enabled", "session.agent"]);
        assert_eq!(
            of(Scope::Machine),
            ["notify.enabled", "notify.days", "notify.at", "notify.repeat", "activity.budget_seconds", "hooks.warm"]
        );
        assert!(keys().iter().filter(|k| k.scope == Scope::Machine).all(|k| k.overridable_by == LOCAL));
    }

    #[test]
    fn each_context_has_its_switch() {
        for &context in ContextSwitch::VARIANTS {
            let k = key(context.key()).expect("a switch key");
            assert!(matches!(k.rule, Rule::Choice { choices } if choices == Switch::VARIANTS), "{}", k.key);
            assert_eq!(k.default, Value::Str("auto".into()));
            assert_eq!(k.scope, Scope::Store);
        }
    }

    #[test]
    fn the_children_of_a_prefix_are_one_level_down_and_sorted() {
        assert_eq!(children("limits"), ["active", "focus", "tracking"]);
        assert_eq!(children("limits.focus"), ["attentions", "kinds", "max", "owner", "statuses"]);
        let top = children("");
        assert!(top.windows(2).all(|w| w[0] < w[1]), "{top:?}");
        assert!(top.contains(&"limits") && top.contains(&"session") && top.contains(&"ui"));
        assert_eq!(children("ui"), ["hide", "order", "show"]);
        assert!(!live_children("").contains(&"ui") && live_children("ui").is_empty());
        assert_eq!(live_children("limits"), children("limits"));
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
