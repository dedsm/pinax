use std::fmt;
use std::sync::LazyLock;

use pinax_kernel::date::CADENCE;
use pinax_kernel::manual_table::{ManualTable, Table};
use regex::Regex;
use strum::{VariantArray, VariantNames};

use crate::reports::WANTED;
use crate::switches::{ContextSwitch, Switch};
use crate::value::Value;

#[derive(Debug)]
pub struct ConfigKey {
    pub key: &'static str,
    pub rule: Rule,
    pub default: Value,
    pub scope: Scope,
    pub overridable_by: &'static str,
    pub doc: &'static str,
    pub note: Option<&'static str>,
}

impl ConfigKey {
    fn noted(self, note: &'static str) -> ConfigKey {
        ConfigKey { note: Some(note), ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Store,
    Machine,
    LocalOnly,
}

#[derive(Debug)]
pub enum Rule {
    Int { lo: i64, hi: i64 },
    Bool,
    Choice { choices: &'static [&'static str] },
    Text { pattern: Pattern, allow_empty: bool },
    Date,
    List(ListRule),
}

#[derive(Debug)]
pub struct ListRule {
    pub nonempty: bool,
    pub items: Items,
}

#[derive(Debug)]
pub enum Items {
    Subset(&'static [&'static str]),
    Matching(Pattern),
    FieldName(Pattern),
    Label,
}

pub const OWN_LABEL: &str = "pinax.";

pub const LABEL_FORM: &str = "<name>=<value>, the name none that starts pinax.";

pub fn label(text: &str) -> Option<(&str, &str)> {
    text.split_once('=').filter(|(name, _)| !name.is_empty() && !name.starts_with(OWN_LABEL))
}

#[derive(Debug)]
pub struct Pattern {
    source: &'static str,
    whole: Regex,
}

impl Pattern {
    fn new(source: &'static str) -> Pattern {
        let whole = Regex::new(&format!(r"\A(?:{source})\z")).expect("a registry pattern is a valid regex");
        Pattern { source, whole }
    }

    pub fn matches(&self, text: &str) -> bool {
        self.whole.is_match(text)
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.source)
    }
}

pub fn keys() -> &'static [ConfigKey] {
    &REGISTRY
}

pub fn key(name: &str) -> Option<&'static ConfigKey> {
    REGISTRY.iter().find(|k| k.key == name)
}

pub fn children(prefix: &str) -> Vec<&'static str> {
    below(prefix, REGISTRY.iter().map(|k| k.key))
}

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

pub const WORK_KINDS: &[&str] = &["goal", "initiative", "project", "area"];
pub const REPEATS: &[&str] = &["always", "change"];
pub const DAYS: &[&str] = &["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const TAG: &str = r"[A-Za-z0-9_.-]+";
const QUIET_OVER: &str = "page or ancestor `quiet_days`";
const LOCAL: &str = "local.toml";
const TAG_NOTE: &str = "letters, digits, _ . -";

pub const CLEARED_OF_STORE: &[&str] = &["ui", "tasks.timeout_seconds"];
pub const CLEARED_OF_MACHINE: &[&str] = &["ui", "session"];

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
    let rule = Rule::List(ListRule { nonempty: true, items: Items::Subset(of) });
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

fn switch(context: ContextSwitch) -> ConfigKey {
    choice(context.key(), Switch::Auto.into(), Switch::VARIANTS, Scope::Store, "", context.doc())
}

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
        text("tasks.owed_tag", TAG, true, "owed", "", "the tag of a task you owe someone; empty = off").noted(TAG_NOTE),
        int(
            "tasks.owed_alert_days",
            3,
            0,
            90,
            "person `owed_alert_days`",
            "days an owed task may age before it alerts; 0 = never alert",
        ),
        text("tasks.waiting_tag", TAG, true, "waiting", "", "the tag of a task you wait on; empty = off")
            .noted(TAG_NOTE),
        int(
            "verify.grace_days",
            0,
            0,
            90,
            "",
            "days after `created` before live work never verified is flagged; 0 = at once",
        ),
        int(
            "pages.max_characters",
            12_000,
            1,
            1_000_000,
            "",
            "most characters a page may hold under its frontmatter before `pinax review` lists it, unless it has `kept_long: true`",
        ),
        ConfigKey {
            key: WANTED,
            rule: Rule::Bool,
            default: Value::Bool(false),
            scope: Scope::Store,
            overridable_by: "",
            doc: "agents write down what goes wrong with Pinax, for `pinax report` to list (`--on` and `--off` set it)",
            note: None,
        },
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
            rule: Rule::List(ListRule { nonempty: false, items: Items::FieldName(Pattern::new(r"[a-z][a-z0-9_]*")) }),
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
                "seconds the activity clock may spend on one read before it dates every page by its created date; 0 = no limit",
            )
        },
        choice(
            "hooks.warm",
            "detach",
            &["detach", "inline", "off"],
            Scope::Machine,
            LOCAL,
            "how a commit of Pinax's warms the activity cache: detach (in the background), inline (before it returns) or off",
        ),
        ConfigKey {
            key: "tasks.enabled",
            rule: Rule::Bool,
            default: Value::Bool(true),
            scope: Scope::LocalOnly,
            overridable_by: "local.toml only",
            doc: "read the tasks on this machine (false = they are off here)",
            note: None,
        },
        ConfigKey {
            key: "web.agent",
            rule: Rule::Text { pattern: Pattern::new(r"[A-Za-z0-9_][A-Za-z0-9_.+-]*"), allow_empty: false },
            default: Value::Str("claude".to_owned()),
            scope: Scope::LocalOnly,
            overridable_by: "local.toml only",
            doc: "the program a session started in the web app runs, by its name",
            note: None,
        },
        ConfigKey {
            key: "web.labels",
            rule: Rule::List(ListRule { nonempty: false, items: Items::Label }),
            default: list(&[]),
            scope: Scope::LocalOnly,
            overridable_by: "local.toml only",
            doc: "labels hc gives each session started in the web app, `<name>=<value>` each, beside Pinax's own",
            note: None,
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
    fn nothing_about_encryption_or_a_cleared_name_is_a_key() {
        let cleared = |k: &ConfigKey| CLEARED_OF_MACHINE.iter().any(|c| k.key.split('.').next() == Some(c));
        assert!(keys().iter().all(|k| !k.key.starts_with("encrypt.") && !cleared(k)));
    }

    #[test]
    fn the_local_only_keys_and_the_machine_keys_are_these() {
        let of = |scope| keys().iter().filter(|k| k.scope == scope).map(|k| k.key).collect::<Vec<_>>();
        assert_eq!(of(Scope::LocalOnly), ["tasks.enabled", "web.agent", "web.labels"]);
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
        assert!(top.contains(&"limits") && !top.contains(&"session") && !top.contains(&"ui"));
        assert!(children("limit").is_empty());
    }

    #[test]
    fn a_label_is_a_name_not_pinax_s_own_and_a_value() {
        assert_eq!(label("a=b=c"), Some(("a", "b=c")));
        assert_eq!(label("pinaxed="), Some(("pinaxed", "")));
        for wrong in ["", "a", "=b", "pinax.store=/x", "pinax.=x"] {
            assert_eq!(label(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn every_pattern_is_whole() {
        let p = Pattern::new(TAG);
        assert!(p.matches("owed.me-1"));
        assert!(!p.matches("has space") && !p.matches("") && !p.matches("x\n"));
        assert_eq!(p.to_string(), TAG);
    }
}
