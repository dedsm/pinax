//! Meetings and reviews: the pages about people and what keeps their names out of the store's paths (brain.py
//! 5213–5331, 4785–5048 and 6043–6133). A series (a recurring 1:1 or group meeting), each meeting page under one, and
//! a perf-review or evidence page whose `subject` is a person are *sensitive*: git never hides a path, so each is named
//! by a neutral id from its first commit on (`neutral`, `sensitive`). `new --series` names a series so (`series`),
//! `mv` never gives a sensitive page a readable stem and `mv --neutral` gives a readable one its id (`relocate`), and
//! N1 and N2 (`check` and the gate) refuse a sensitive page away from its neutral path, or committed together with a
//! person it names (`rules`).
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles and is given the files git sees and
//! the clock's reading; what to write comes back as a value.

pub mod neutral;
pub mod relocate;
pub mod rules;
pub mod sensitive;
pub mod series;

use pinax_config::switches::{ContextSwitch, Switch};
use pinax_kernel::refusal::{Refusal, RefusalCode};

/// Whether the meetings and reviews commands run, `setting` being `contexts.meetings` in force: refused with
/// ContextOff when it is `off`. `auto` turns the context on when the store has series, perf or evidence pages, and
/// every command here works on one (a series `new` creates, a sensitive page `mv --neutral` renames, the sensitive
/// pages N1 and N2 judge), so under `auto` they run, and with no such page they find nothing.
pub fn switched_on(setting: Switch) -> Result<(), Refusal> {
    match setting {
        Switch::Off => Err(Refusal::new(
            RefusalCode::ContextOff,
            format!(
                "meetings and reviews are switched off ({} = off): set it to auto or on to use series, meetings and \
                 neutral IDs",
                ContextSwitch::Meetings.key()
            ),
        )),
        Switch::Auto | Switch::On => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_is_refused_and_auto_and_on_run() {
        assert_eq!(switched_on(Switch::Off).map_err(|r| r.code()), Err(RefusalCode::ContextOff));
        assert!(switched_on(Switch::Auto).is_ok() && switched_on(Switch::On).is_ok());
    }
}
