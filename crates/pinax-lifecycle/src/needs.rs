#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    pub name: &'static str,
    pub does: &'static str,
}

pub const GIT: Need = Need { name: "git", does: "It keeps every version of your pages." };

pub const GIT_CRYPT: Need =
    Need { name: "git-crypt", does: "It encrypts what leaves this computer, so that only you can open it." };

const INSTALLERS: [(&str, &str); 5] = [
    ("apt", "sudo apt install"),
    ("dnf", "sudo dnf install"),
    ("pacman", "sudo pacman -S"),
    ("zypper", "sudo zypper install"),
    ("apk", "sudo apk add"),
];

const HOMEBREW: &str = "brew";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    pub line: String,
    pub needs_homebrew: bool,
}

pub fn install(missing: &[&str], is_mac: bool, is_on_path: &dyn Fn(&'static str) -> bool) -> Option<Install> {
    if missing.is_empty() {
        return None;
    }
    let of = |installs: &str| format!("{installs} {}", missing.join(" "));
    if is_mac {
        return Some(Install { line: of("brew install"), needs_homebrew: !is_on_path(HOMEBREW) });
    }
    let (_, installs) = INSTALLERS.into_iter().find(|(program, _)| is_on_path(program))?;
    Some(Install { line: of(installs), needs_homebrew: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mac_is_given_homebrew_s_line_and_told_to_get_it_when_it_is_not_there() {
        let line = |missing: &[&str], here: bool| install(missing, true, &|_| here);
        let of = |line: &str, needs_homebrew| Some(Install { line: line.to_owned(), needs_homebrew });
        assert_eq!(line(&["git-crypt"], true), of("brew install git-crypt", false));
        assert_eq!(line(&["git", "git-crypt"], false), of("brew install git git-crypt", true));
        assert_eq!(line(&[], true), None);
        assert_eq!(install(&["git"], false, &|_| false), None, "a system Pinax does not know");
    }
}
