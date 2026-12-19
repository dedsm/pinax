//! The context switches: `contexts.meetings` and `contexts.workspaces`, each `auto`, `on` or `off` (decision 6 of
//! the architecture notes). The names and the contexts are declared here once; the registry's keys and their rule
//! come from them. Configuration only parses and shows a switch: what `auto` means for a store (brain's detection of
//! series, perf and evidence pages, or of workspaces.md) is the switched context's to work out.

use strum::{EnumString, IntoStaticStr, VariantArray, VariantNames};

use crate::resolved::Resolved;

/// A switch's setting, named in lower case as a file writes it: its names are `Switch::VARIANTS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantNames, IntoStaticStr, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum Switch {
    /// On when the store holds what the context keeps.
    Auto,
    /// Always on.
    On,
    /// Off: its commands, findings and files are hidden.
    Off,
}

/// A context that a switch turns on and off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray)]
pub enum ContextSwitch {
    /// Meetings and reviews.
    Meetings,
    /// Workspaces.
    Workspaces,
}

impl ContextSwitch {
    /// Its switch's key.
    pub fn key(self) -> &'static str {
        match self {
            ContextSwitch::Meetings => "contexts.meetings",
            ContextSwitch::Workspaces => "contexts.workspaces",
        }
    }

    /// One line on its switch.
    pub fn doc(self) -> &'static str {
        match self {
            ContextSwitch::Meetings => {
                "the meetings and reviews commands: auto = on when the store has series, perf or evidence pages; \
                 off = hidden"
            }
            ContextSwitch::Workspaces => {
                "the workspace commands (where, track, ignore, snooze): auto = on when the store has workspaces.md; \
                 off = hidden"
            }
        }
    }
}

impl Resolved {
    /// The setting of `context`'s switch in force.
    pub fn switch(&self, context: ContextSwitch) -> Switch {
        // A value in force has passed its rule, whose choices are `Switch::VARIANTS`.
        self.value(context.key()).as_str().and_then(|name| name.parse().ok()).unwrap_or(Switch::Auto)
    }
}
