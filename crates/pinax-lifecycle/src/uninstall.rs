use std::path::{Path, PathBuf};

use pinax_kernel::relpath::RelPath;
use serde::Deserialize;

use crate::notes::Installed;
use crate::ports::PersonHome;
use crate::setup::Said;

pub const QUESTION: &str = "Take all this away?";

pub const AGAIN: &str = "Pinax itself was not taken off: run `pinax uninstall` again once that is mended";

pub const DONE: &str = "Pinax is taken off";

pub const PROGRAM: RelPath = RelPath::from_static("pinax");

const NOTES: RelPath = RelPath::from_static("pinax-cli");

// D-108
pub const KEPT_BESIDE: RelPath = RelPath::from_static(".pinax-before");

pub(crate) const RECEIPT: RelPath = RelPath::from_static("pinax-cli/pinax-cli-receipt.json");

const ENV: RelPath = RelPath::from_static("pinax-cli/env.sh");

const ENV_OF_FISH: RelPath = RelPath::from_static("pinax-cli/env.fish");

const OF_ZSH: [RelPath; 2] = [RelPath::from_static(".zshrc"), RelPath::from_static(".zshenv")];

const OF_SH: [RelPath; 4] = [
    RelPath::from_static(".profile"),
    RelPath::from_static(".bashrc"),
    RelPath::from_static(".bash_profile"),
    RelPath::from_static(".bash_login"),
];

const OF_FISH: RelPath = RelPath::from_static(".config/fish/conf.d/pinax-cli.env.fish");

static FOLDERS_OF_FISH: [RelPath; 2] =
    [RelPath::from_static(".config/fish/conf.d"), RelPath::from_static(".config/fish")];

pub fn not_the_installers(program: &str) -> String {
    format!(
        "{program}: Pinax's installer did not put this one there, so nothing was taken away: whatever installed it \
         takes it off"
    )
}

pub fn store_stays(store: &Path, has_key: bool, hooks: &[PathBuf]) -> String {
    let key = if has_key { ", with its key in it" } else { "" };
    let stays = format!("store: {} — stays{key}", store.display());
    if hooks.is_empty() {
        return stays;
    }
    let hooks: Vec<String> = hooks.iter().map(|hook| hook.display().to_string()).collect();
    format!(
        "{stays}. git commits and pushes there again once Pinax is installed again, or once you delete its hooks: {}",
        hooks.join(" and ")
    )
}

pub fn settings_stay(local: &Path) -> String {
    format!("settings: {} — stays: it holds your settings", local.display())
}

#[derive(Deserialize)]
pub(crate) struct Receipt {
    pub(crate) install_prefix: PathBuf,
    #[serde(default)]
    pub(crate) version: String,
}

pub(crate) fn receipt(config: &dyn PersonHome) -> Option<Receipt> {
    serde_json::from_slice(&config.read(&RECEIPT).ok()??).ok()
}

// D-106
pub fn installed(is_with_nix: bool, config: Option<&dyn PersonHome>, runs: &dyn Fn(&Path) -> bool) -> Installed {
    if is_with_nix {
        return Installed::WithNix;
    }
    let folder = config
        .and_then(receipt)
        .map(|receipt| receipt.install_prefix)
        .filter(|folder| runs(&folder.join(PROGRAM.as_str())));
    folder.map_or(Installed::ByNeither, |folder| Installed::ByTheScript { folder })
}

#[derive(Clone, Copy)]
pub struct Places<'h> {
    pub root: &'h Path,
    pub home: &'h dyn PersonHome,
    pub config: &'h dyn PersonHome,
    pub zsh: Option<&'h dyn PersonHome>,
    pub program: &'h dyn PersonHome,
}

enum Taken {
    Rest(Vec<u8>),
    File,
    Folder(Vec<RelPath>),
}

struct Step<'h> {
    what: &'static str,
    home: &'h dyn PersonHome,
    path: RelPath,
    taken: Taken,
    leaves_empty: &'static [RelPath],
}

pub struct Plan<'h> {
    steps: Vec<Step<'h>>,
    config: &'h dyn PersonHome,
    receipt: Option<Vec<u8>>,
}

fn lines(places: &Places<'_>) -> Vec<Vec<u8>> {
    let written = |path: &RelPath| {
        let path = places.config.shown(path).display().to_string();
        path.replacen(&*places.root.to_string_lossy(), "$HOME", 1)
    };
    let sources =
        |path: &RelPath| [".", "source"].map(|sources| format!("{sources} \"{}\"", written(path)).into_bytes());
    [ENV, ENV_OF_FISH].iter().flat_map(sources).collect()
}

fn without(held: &[u8], lines: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut rest: Vec<&[u8]> = Vec::new();
    let mut is_found = false;
    let mut held = held.split_inclusive(|byte| *byte == b'\n').peekable();
    while let Some(line) = held.next() {
        if !lines.iter().any(|one| one == line.strip_suffix(b"\n").unwrap_or(line)) {
            rest.push(line);
            continue;
        }
        is_found = true;
        if rest.last() == Some(&&b"\n"[..]) {
            rest.pop();
        } else if held.peek().is_none()
            && let Some(last) = rest.last_mut()
        {
            *last = last.strip_suffix(b"\n").unwrap_or(last);
        }
    }
    is_found.then(|| rest.concat())
}

impl<'h> Plan<'h> {
    pub fn new(places: Places<'h>) -> Plan<'h> {
        let Places { home, config, program, .. } = places;
        let lines = lines(&places);
        let of_home = OF_SH.into_iter().chain(OF_ZSH).chain([OF_FISH]).map(|path| (home, path));
        let of_zsh = places.zsh.into_iter().flat_map(|zsh| OF_ZSH.map(|path| (zsh, path)));
        let shells = of_home.chain(of_zsh).filter_map(|(home, path)| {
            let rest = without(&home.read(&path).ok()??, &lines)?;
            let leaves_empty = if path == OF_FISH && rest.is_empty() { &FOLDERS_OF_FISH[..] } else { &[] };
            let taken = if rest.is_empty() { Taken::File } else { Taken::Rest(rest) };
            Some(Step { what: "shell", home, path, taken, leaves_empty })
        });
        let notes = Taken::Folder(vec![ENV, ENV_OF_FISH, RECEIPT]);
        let notes = Step { what: "installer", home: config, path: NOTES, taken: notes, leaves_empty: &[] };
        let program = Step { what: "program", home: program, path: PROGRAM, taken: Taken::File, leaves_empty: &[] };
        let beside =
            program.home.holds(&KEPT_BESIDE).then_some(Step { path: KEPT_BESIDE, taken: Taken::File, ..program });
        let steps = shells.chain([notes]).chain(beside).chain([program]).collect();
        Plan { steps, config, receipt: config.read(&RECEIPT).ok().flatten() }
    }

    pub fn proposed(&self) -> Vec<String> {
        let would = |step: &Step<'_>| match step.taken {
            Taken::Rest(_) => step.line("the installer's line would be taken out"),
            Taken::File | Taken::Folder(_) => step.line("would be taken away"),
        };
        self.steps.iter().map(would).collect()
    }

    pub fn carry_out(&self) -> Vec<Said> {
        let mut said = Vec::new();
        for step in &self.steps {
            match step.carry_out() {
                Ok(done) => said.push(Said::Out(step.line(done))),
                Err(why) => {
                    said.push(Said::LeftOut(step.line(&format!("left out: {why}"))));
                    said.extend(self.keep_the_receipt().err().map(Said::LeftOut));
                    break;
                }
            }
        }
        said
    }

    fn keep_the_receipt(&self) -> Result<(), String> {
        match &self.receipt {
            Some(receipt) if !self.config.holds(&RECEIPT) => self.config.write(&RECEIPT, receipt),
            _ => Ok(()),
        }
    }
}

impl Step<'_> {
    fn line(&self, what: &str) -> String {
        format!("{}: {} — {what}", self.what, self.home.shown(&self.path).display())
    }

    fn carry_out(&self) -> Result<&'static str, String> {
        let done = match &self.taken {
            Taken::Rest(rest) => {
                self.home.write(&self.path, rest)?;
                "the installer's line taken out"
            }
            Taken::File => {
                self.home.remove(&self.path)?;
                "taken away"
            }
            Taken::Folder(files) => {
                files.iter().try_for_each(|file| self.home.remove(file))?;
                self.home.remove_empty(&self.path)?;
                if self.home.holds(&self.path) {
                    "taken away, but for what the installer did not write"
                } else {
                    "taken away"
                }
            }
        };
        self.leaves_empty.iter().try_for_each(|folder| self.home.remove_empty(folder))?;
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_goes_with_what_the_installer_wrote_before_it_and_nothing_else_does() {
        let line = b". \"$HOME/.config/pinax-cli/env.sh\"".to_vec();
        let text = std::str::from_utf8(&line).expect("text").to_owned();
        for (before, after) in [("", ""), ("a", ""), ("a\n", ""), ("a\n\n", ""), ("a\n", "b"), ("\n", "\n")] {
            let held = format!("{before}\n{text}\n{after}");
            let rest = without(held.as_bytes(), std::slice::from_ref(&line)).expect("the line is there");
            assert_eq!(String::from_utf8(rest).expect("text"), format!("{before}{after}"), "{before:?} {after:?}");
        }
        for (held, rest) in [
            (format!("{text}\n"), ""),
            (text.clone(), ""),
            (format!("a\n{text}\nb\n"), "a\nb\n"),
            (format!("{text}\nb"), "b"),
        ] {
            let left = without(held.as_bytes(), std::slice::from_ref(&line)).expect("the line is there");
            assert_eq!(String::from_utf8(left).expect("text"), rest, "{held:?}");
        }
        for held in [String::new(), format!("# {text}\n"), format!("{text} # mine\n"), format!("  {text}\n")] {
            assert_eq!(without(held.as_bytes(), std::slice::from_ref(&line)), None, "{held:?}");
        }
    }
}
