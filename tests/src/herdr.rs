use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::hc::script;
use crate::{Sandbox, SetUp};

const HERDR: &str = r#"#!/bin/sh
at="$HOME/${0##*/}"
{ for word in "$@"; do printf '%s|' "$word"; done; echo; } >> "$at/asked"
if [ -e "$at/closed" ]; then
    echo "herdr-app: no Herdr window at $at/herdr-app.sock: No such file or directory (os error 2)" >&2
    exit 2
fi
for word in "$@"; do [ -e "$at/hangs-at-$word" ] && exec sleep 60; done
if [ "$1" = ls ]; then
    if [ -e "$at/odd" ]; then echo '{"windows":3}'; exit 0; fi
    printf '{"spaces":['
    between=
    while IFS= read -r space; do printf '%s%s' "$between" "$space"; between=,; done < "$at/spaces"
    echo '],"recent":[]}'
    exit 0
fi
if [ "$1 $2" != "do space.new" ] || [ -e "$at/full" ]; then echo '{"error":"no such thing is done"}'; exit 1; fi
shift 2
focus=true
while [ $# -gt 1 ]; do
    case $1 in
        --name) name=$2 ;;
        --folder) folder=$2 ;;
        --focus) focus=$2 ;;
        *) echo '{"error":"unknown argument"}'; exit 1 ;;
    esac
    shift 2
done
id="made$(wc -l < "$at/spaces" | tr -d ' ')"
echo '{"id":"'"$id"'","name":"'"$name"'","folder":"'"$folder"'","machine":null,"active":'"$focus"',"tabs":[]}' >> "$at/spaces"
echo '{"space":"'"$id"'","tab":"tb1","pane":"p1","terminal":"t0"}'
"#;

pub const HERDR_ON_PATH: &str = "herdr-app";

pub struct Herdr {
    at: PathBuf,
}

impl Sandbox {
    #[track_caller]
    pub fn with_herdr(self) -> Sandbox {
        self.herdr_at(HERDR_ON_PATH);
        self.without("PINAX_HERDR")
    }

    #[track_caller]
    pub fn without_herdr(self) -> Sandbox {
        self.with_no(HERDR_ON_PATH, "PINAX_HERDR")
    }

    #[track_caller]
    pub fn herdr_at(&self, name: &str) -> PathBuf {
        let program = self.programs().join(name);
        script(&program, HERDR);
        fs::create_dir_all(self.home().join(name)).set_up("herdr's state");
        let herdr = self.herdr(name);
        herdr.has(&[
            json!({"id": "far", "name": "Brain", "folder": "/srv", "machine": "vps", "active": false, "tabs": []}),
            json!({"id": "work", "name": "Work", "folder": "/work", "machine": null, "active": true, "tabs": []}),
        ]);
        program
    }

    pub fn herdr(&self, name: &str) -> Herdr {
        Herdr { at: self.home().join(name) }
    }
}

impl Herdr {
    #[track_caller]
    fn has(&self, spaces: &[Value]) {
        let lines: String = spaces.iter().map(|space| format!("{space}\n")).collect();
        fs::write(self.at.join("spaces"), lines).set_up("herdr's spaces");
    }

    #[track_caller]
    pub fn spaces(&self) -> Vec<Value> {
        let held = fs::read_to_string(self.at.join("spaces")).set_up("herdr's spaces");
        held.lines().map(|line| serde_json::from_str(line).set_up("a space")).collect()
    }

    pub fn asked(&self) -> Vec<String> {
        let asked = fs::read_to_string(self.at.join("asked")).unwrap_or_default();
        asked.lines().map(str::to_owned).collect()
    }

    #[track_caller]
    fn is(&self, how: &str) {
        fs::write(self.at.join(how), "").set_up("how herdr is");
    }

    #[track_caller]
    pub fn is_closed(&self) {
        self.is("closed");
    }

    #[track_caller]
    pub fn lists_no_spaces(&self) {
        self.is("odd");
    }

    #[track_caller]
    pub fn makes_no_space(&self) {
        self.is("full");
    }

    #[track_caller]
    pub fn hangs_at(&self, word: &str) {
        self.is(&format!("hangs-at-{word}"));
    }

    pub fn is_well(&self) {
        for how in ["closed", "odd", "full", "hangs-at-ls", "hangs-at-space.new"] {
            let _ = fs::remove_file(self.at.join(how));
        }
    }
}
