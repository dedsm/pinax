//! The environment each run sees: the sandbox's variables, less the ones a test removes, in the time zone it picks.

use crate::Sandbox;

impl Sandbox {
    /// The same sandbox, with `key` removed from the environment of every later run: `without("PINAX_DIR")` is a run
    /// that names no store and so reaches the default one, `without("PINAX_NOW")` a run on the system clock.
    pub fn without(mut self, key: &str) -> Sandbox {
        self.extra.push((key.into(), None));
        self
    }

    /// The same sandbox, with every later run in the local time zone `tz`: a TZ value, as the C library reads it (a
    /// POSIX TZ string such as `<+14>-14` names a zone without depending on the machine's zone files). Runs are in
    /// UTC unless a test picks another.
    pub fn in_zone(self, tz: &str) -> Sandbox {
        self.with_env("TZ", tz)
    }
}
