use strum::{EnumString, IntoStaticStr, VariantArray, VariantNames};

use crate::resolved::Resolved;

#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantNames, IntoStaticStr, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum Switch {
    Auto,
    On,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray)]
pub enum ContextSwitch {
    Meetings,
    Workspaces,
}

impl ContextSwitch {
    pub fn key(self) -> &'static str {
        match self {
            ContextSwitch::Meetings => "contexts.meetings",
            ContextSwitch::Workspaces => "contexts.workspaces",
        }
    }

    pub fn doc(self) -> &'static str {
        match self {
            ContextSwitch::Meetings => "the meetings and reviews commands: auto = on; off = hidden",
            ContextSwitch::Workspaces => {
                "the workspace commands (where, track, ignore, snooze): auto = on when the store has workspaces.md; \
                 off = hidden"
            }
        }
    }
}

impl Resolved {
    pub fn switch(&self, context: ContextSwitch) -> Switch {
        self.value(context.key()).as_str().and_then(|name| name.parse().ok()).unwrap_or(Switch::Auto)
    }
}
