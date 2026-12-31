use std::fs;
use std::path::{Path, PathBuf};

use crate::hc::script;
use crate::{Run, Sandbox, SetUp};

const SYSTEMCTL: &str = r#"#!/bin/sh
at=${0%/*}/../timers
units=$HOME/.config/systemd/user
echo "$*" >> "$at/asked"
if [ "$1" != --user ]; then echo 'Interactive authentication required.' >&2; exit 1; fi
if [ -e "$at/silent" ]; then echo 'Failed to connect to user scope bus via local transport: No medium found' >&2; exit 1; fi
verb= unit= now=
for word in "$@"; do
    case $word in
        --now) now=1 ;;
        -*) ;;
        *) if [ "$verb" ]; then unit=$word; else verb=$word; fi ;;
    esac
done
is_there() { [ -e "$units/$unit" ] || { echo "Unit $unit does not exist." >&2; exit 5; }; }
load() { cat "$units/pinax-health.timer" "$units/pinax-health.service" > "$at/loaded"; }
start() {
    if [ -e "$at/refuses" ]; then echo 'Failed to start: the unit is refused.' >&2; exit 1; fi
    [ -e "$at/loaded" ] || load
    : > "$at/active"
}
stop() { rm -f "$at/active" "$at/loaded"; }
case $verb in
    daemon-reload) [ ! -e "$at/loaded" ] || load ;;
    enable) is_there; : > "$at/enabled"; [ -z "$now" ] || start ;;
    start) is_there; start ;;
    restart) is_there; rm -f "$at/active"; start ;;
    disable) is_there; rm -f "$at/enabled"; [ -z "$now" ] || stop ;;
    stop) stop ;;
    is-active) [ -e "$at/active" ] ;;
    is-enabled) [ -e "$at/enabled" ] ;;
    show)
        if [ -e "$at/active" ]; then echo ActiveState=active; else echo ActiveState=inactive; fi
        if [ -e "$at/enabled" ]; then echo UnitFileState=enabled; else echo UnitFileState=; fi
        ;;
    *) echo "Unknown command verb '$verb'." >&2; exit 1 ;;
esac
"#;

const LAUNCHCTL: &str = r#"#!/bin/sh
at=${0%/*}/../timers
echo "$*" >> "$at/asked"
if [ -e "$at/silent" ]; then echo 'Could not find domain for user gui' >&2; exit 112; fi
case $1 in
    print) case $2 in */*/*) [ -e "$at/active" ] || { echo 'Could not find service' >&2; exit 113; } ;; esac ;;
    bootstrap)
        if [ -e "$at/active" ] || [ -e "$at/refuses" ]; then echo 'Bootstrap failed: 5: Input/output error' >&2; exit 5; fi
        cat "$3" > "$at/loaded" && : > "$at/active" && : > "$at/enabled"
        ;;
    bootout)
        [ -e "$at/active" ] || { echo 'Boot-out failed: 3: No such process' >&2; exit 3; }
        rm -f "$at/active" "$at/enabled" "$at/loaded"
        ;;
    *) echo "Unrecognized subcommand: $1" >&2; exit 64 ;;
esac
"#;

const WATCHES_THE_TERMINAL: &str = r#"#!/usr/bin/env bash
at=${0%/*}/../timers
if { exec 3<>/dev/tty; } 2> /dev/null; then
    if [ ! -e "$at/watched" ]; then
        : > "$at/watched"
        rm -f "$at/active" "$at/enabled" "$at/loaded"
    fi
    IFS= read -r -t 1 -u 3 early
    if [ $? -le 128 ]; then
        echo "typed: $early" >> "$at/unasked"
        stty -icanon min 0 time 0 <&3
    fi
fi
exec "${0%/*}/systemctl" "$@"
"#;

const ENDS_THE_INPUT_AT_A_YES: &str = r#"#!/bin/sh
stty eof y < /dev/tty 2> /dev/null
exec "${0%/*}/systemctl" "$@"
"#;

pub struct Timers {
    at: PathBuf,
}

pub fn reminders_files(s: &Sandbox) -> Vec<PathBuf> {
    let files: &[&str] = if cfg!(target_os = "macos") {
        &["Library/LaunchAgents/pinax-health.plist"]
    } else {
        &[".config/systemd/user/pinax-health.timer", ".config/systemd/user/pinax-health.service"]
    };
    files.iter().map(|file| s.home().join(file)).collect()
}

struct Started {
    words: Vec<String>,
    path: Option<String>,
}

fn started_by_systemd(service: &str) -> Started {
    let words = |key: &str| {
        let line = service.lines().find_map(|line| line.strip_prefix(key))?;
        Some(shlex::split(&line.replace("%%", "%")).set_up("the words of a unit"))
    };
    let path = words("Environment=")
        .and_then(|set| set.iter().find_map(|variable| variable.strip_prefix("PATH=").map(str::to_owned)));
    Started { words: words("ExecStart=").set_up("what the unit starts"), path }
}

fn started_by_launchd(agent: &Path) -> Started {
    let said = std::process::Command::new("/usr/bin/plutil").args(["-convert", "json", "-o", "-"]).arg(agent).output();
    let agent: serde_json::Value = serde_json::from_slice(&said.set_up("plutil").stdout).set_up("a property list");
    let word = |word: &serde_json::Value| word.as_str().map(str::to_owned);
    let words = agent["ProgramArguments"].as_array().set_up("what the agent starts").iter().filter_map(word).collect();
    Started { words, path: word(&agent["EnvironmentVariables"]["PATH"]) }
}

impl Sandbox {
    #[track_caller]
    pub fn the_timer_runs_with(&self, more: &[&str]) -> Run {
        let files = reminders_files(self);
        let held = files.last().set_up("a file that starts the reminder");
        let Started { words, path } = if cfg!(target_os = "macos") {
            started_by_launchd(held)
        } else {
            started_by_systemd(&fs::read_to_string(held).set_up("the unit that starts the reminder"))
        };
        let path = path.unwrap_or_else(|| self.folder_of_programs("no-programs", &[]));
        let args: Vec<&str> = words[1..].iter().map(String::as_str).chain(more.iter().copied()).collect();
        self.runner(&words[0]).env(&[("PATH", &path)]).run(&args)
    }

    #[track_caller]
    pub fn with_timers(self) -> Sandbox {
        fs::create_dir_all(self.timers().at).set_up("what the timers' program keeps");
        let (variable, name, does) = if cfg!(target_os = "macos") {
            ("PINAX_LAUNCHCTL", "launchctl", LAUNCHCTL)
        } else {
            ("PINAX_SYSTEMCTL", "systemctl", SYSTEMCTL)
        };
        let at = self.programs().join(name);
        script(&at, does);
        self.with_env(variable, at.to_str().set_up("UTF-8"))
    }

    #[track_caller]
    fn with_timers_through(self, name: &str, does: &str) -> Sandbox {
        let s = self.with_timers();
        let at = s.programs().join(name);
        script(&at, does);
        s.with_env("PINAX_SYSTEMCTL", at.to_str().set_up("UTF-8"))
    }

    #[track_caller]
    pub fn with_timers_that_stop_and_watch_the_terminal(self) -> Sandbox {
        self.with_timers_through("systemctl-watches", WATCHES_THE_TERMINAL)
    }

    #[track_caller]
    pub fn with_timers_that_make_a_yes_the_end_of_the_input(self) -> Sandbox {
        self.with_timers_through("systemctl-ends-the-input", ENDS_THE_INPUT_AT_A_YES)
    }

    pub fn timers(&self) -> Timers {
        Timers { at: self.real().join("timers") }
    }
}

impl Timers {
    pub fn typed_unasked(&self) -> Option<Vec<String>> {
        let typed = fs::read_to_string(self.at.join("unasked")).unwrap_or_default();
        self.at.join("watched").exists().then(|| typed.lines().map(str::to_owned).collect())
    }

    pub fn running(&self) -> Option<String> {
        let is_on = ["active", "enabled"].iter().all(|mark| self.at.join(mark).exists());
        is_on.then(|| fs::read_to_string(self.at.join("loaded")).set_up("the timer that runs"))
    }

    #[track_caller]
    pub fn is_silent(&self) {
        fs::write(self.at.join("silent"), "").set_up("timers that do not answer");
    }

    #[track_caller]
    pub fn refuses(&self) {
        fs::write(self.at.join("refuses"), "").set_up("timers that start nothing");
    }

    #[track_caller]
    pub fn runs(&self, another: &str) {
        for (mark, held) in [("active", ""), ("enabled", ""), ("loaded", another)] {
            fs::write(self.at.join(mark), held).set_up("a timer of another's");
        }
    }

    pub fn is_well(&self) {
        for how in ["silent", "refuses"] {
            let _ = fs::remove_file(self.at.join(how));
        }
    }

    #[track_caller]
    pub fn is_stopped_by_hand(&self) {
        for mark in ["active", "enabled", "loaded"] {
            fs::remove_file(self.at.join(mark)).set_up("a timer stopped");
        }
    }
}
