//! The context switches: `contexts.meetings` and `contexts.workspaces`, each `auto`, `on` or `off` (decision 6 of
//! the architecture notes). The names and the contexts are declared here once; the registry's keys and their rule
//! come from them. Configuration only parses and shows a switch: what `auto` means for a store (brain's detection of
//! series, perf and evidence pages, or of workspaces.md) is the switched context's to work out.

use crate::resolved::Resolved;

/// A switch's setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    /// On when the store holds what the context keeps.
    Auto,
    /// Always on.
    On,
    /// Off: its commands, findings and files are hidden.
    Off,
}

impl Switch {
    /// Every setting's name, as a file writes it.
    pub const NAMES: &'static [&'static str] = &["auto", "on", "off"];

    /// The setting a file names, if it is one.
    pub fn parse(name: &str) -> Option<Switch> {
        match name {
            "auto" => Some(Switch::Auto),
            "on" => Some(Switch::On),
            "off" => Some(Switch::Off),
            _ => None,
        }
    }

    /// Its name, as a file writes it.
    pub fn name(self) -> &'static str {
        match self {
            Switch::Auto => "auto",
            Switch::On => "on",
            Switch::Off => "off",
        }
    }
}

/// A context that a switch turns on and off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSwitch {
    /// Meetings and reviews.
    Meetings,
    /// Workspaces.
    Workspaces,
}

impl ContextSwitch {
    /// Every switched context, in the registry's order.
    pub const ALL: [ContextSwitch; 2] = [ContextSwitch::Meetings, ContextSwitch::Workspaces];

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
        // A value in force has passed its rule, whose choices are `Switch::NAMES`.
        self.value(context.key()).as_str().and_then(Switch::parse).unwrap_or(Switch::Auto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_a_setting_and_back() {
        for name in Switch::NAMES {
            assert_eq!(Switch::parse(name).map(Switch::name), Some(*name));
        }
        assert_eq!(Switch::parse("maybe"), None);
    }
}
