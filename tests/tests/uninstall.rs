use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use pinax_spec::release::{Release, SHELLS};
use pinax_spec::{APP, ENTRY, PROGRAM, Run, Sandbox, WINDOW, bin, reminders_files, resolved};

const NOW: &str = "2026-12-07T10:05:00Z";

const QUESTION: &str = "[y/N]";

const NOT_TAKEN: &str = "nothing was taken away";

const CLAUDE: &str = ".claude/skills/pinax";

const ANTIGRAVITY: &str = ".gemini/config/plugins/pinax";

const NOTES: &str = ".config/pinax-cli";

const FISH: &str = ".config/fish/conf.d/pinax-cli.env.fish";

const RECORD: &str = ".local/state/pinax/notify.json";

const LINE: &str = ". \"$HOME/.config/pinax-cli/env.sh\"\n";

type Files = BTreeMap<String, (u32, Vec<u8>)>;

fn sandbox() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_pinax_installed().with_timers();
    s.home_dir(".gemini");
    s
}

#[track_caller]
fn uses_all_of_it(s: &Sandbox) {
    s.installed_pinax().run(&["setup", "--yes"]).ok();
    s.installed_pinax().run(&["notify", "--claim"]);
    assert!(s.home().join(RECORD).is_file(), "Pinax keeps which reminders it showed");
}

fn files(s: &Sandbox) -> Files {
    s.files_of_home().into_iter().filter(|(path, _)| !s.home().join(path).is_dir()).collect()
}

fn texts(s: &Sandbox) -> Vec<(String, String)> {
    let text = |(path, (_, held)): (String, (u32, Vec<u8>))| (path, held.escape_ascii().to_string());
    files(s).into_iter().map(text).collect()
}

fn owned<T: AsRef<[u8]>>(files: &[(&str, T)]) -> Vec<(String, String)> {
    let text = |(path, held): &(&str, T)| ((*path).to_owned(), held.as_ref().escape_ascii().to_string());
    let mut files: Vec<_> = files.iter().map(text).collect();
    files.sort();
    files
}

fn taken_away(s: &Sandbox) -> Vec<PathBuf> {
    let settings = SHELLS.map(|(file, _)| file).into_iter().chain([".profile", ".zshrc"]);
    let ours = settings.chain([CLAUDE, ANTIGRAVITY, ".local/state/pinax", NOTES, FISH]).map(|path| s.home().join(path));
    reminders_files(s).into_iter().chain(ours).chain([s.installed()]).collect()
}

#[track_caller]
fn names_each(said: &str, s: &Sandbox) {
    for path in taken_away(s) {
        assert!(said.contains(path.to_str().expect("UTF-8")), "it names {}:\n{said}", path.display());
    }
}

fn uninstall(s: &Sandbox) -> Run {
    s.installed_pinax().run(&["uninstall", "--yes"])
}

fn stands(s: &Sandbox) -> (Files, Option<String>) {
    let held = taken_away(s).into_iter().map(|path| path.strip_prefix(s.home()).expect("of the home").to_path_buf());
    let held: Vec<_> = held.collect();
    let is_ours = |path: &str| held.iter().any(|ours| Path::new(path).starts_with(ours));
    (files(s).into_iter().filter(|(path, _)| is_ours(path)).collect(), s.timers().running())
}

#[test]
fn ac204a_it_says_what_it_would_take_away_then_asks_and_nothing_but_yes_does_it() {
    let s = sandbox().with_hc();
    let profile = s.home().join(".profile");
    let held = fs::read_to_string(&profile).expect("the settings hc's sessions read");
    fs::write(&profile, format!("{held}\n{LINE}")).expect("the installer's line in them");
    uses_all_of_it(&s);
    let before_it = stands(&s);
    for answer in ["yess", "n", ""] {
        let run = s.at_a_terminal(&s.installed(), &["uninstall"], &[answer]).ok();
        let (before, after) = run.stdout.split_once(QUESTION).unwrap_or_else(|| panic!("it asks: {}", run.stdout));
        names_each(before, &s);
        assert!(after.contains(NOT_TAKEN), "{answer:?}: {after}");
        assert_eq!(stands(&s), before_it, "{answer:?}");
    }
    let run = s.at_a_terminal(&s.installed(), &["uninstall"], &["Y"]).ok();
    assert_eq!(run.stdout.matches(QUESTION).count(), 1, "one question for all of it: {}", run.stdout);
    assert!(!run.stdout.contains(NOT_TAKEN), "{}", run.stdout);
    assert!(!s.installed().exists() && !s.home().join(NOTES).exists() && !s.home().join(CLAUDE).exists());
}

#[test]
fn ac204a_with_no_terminal_to_ask_on_nothing_changes_and_yes_is_named() {
    let s = sandbox();
    uses_all_of_it(&s);
    let before = (s.files_of_home(), s.timers().running());
    let run = s.installed_pinax().input(b"yes\n").run(&["uninstall"]).code(2);
    assert!(run.stderr.contains("--yes"), "{}", run.stderr);
    names_each(&run.stdout, &s);
    assert_eq!((s.files_of_home(), s.timers().running()), before);
}

#[test]
fn ac204a_yes_takes_all_of_it_away_the_program_last_and_what_the_person_wrote_stays() {
    let s = sandbox();
    let local = s.local_toml();
    s.write_local("# mine\n");
    uses_all_of_it(&s);
    let run = uninstall(&s).ok();
    assert!(!run.stdout.contains(QUESTION) && !run.stderr.contains(QUESTION), "{}{}", run.stdout, run.stderr);
    names_each(&run.stdout, &s);
    let place = |path: &Path| run.stdout.rfind(path.to_str().expect("UTF-8")).expect("named");
    assert_eq!(taken_away(&s).iter().max_by_key(|path| place(path)), Some(&s.installed()), "{}", run.stdout);
    let stays = |line: &str| line.contains(local.to_str().expect("UTF-8")) && line.contains("stays");
    assert!(run.stdout.lines().any(stays), "{}", run.stdout);
    assert_eq!(texts(&s), owned(&[&SHELLS[..], &[(".config/pinax/local.toml", "# mine\n")]].concat()));
    assert_eq!(s.timers().running(), None);
    for folder in [NOTES, ".local/state/pinax", ".config/fish"] {
        assert!(!s.home().join(folder).exists(), "{folder} goes with what was in it");
    }
}

#[test]
fn ac204a_a_pinax_nothing_was_set_up_with_is_taken_off_too() {
    let s = sandbox();
    let run = uninstall(&s).ok();
    assert_eq!(texts(&s), owned(&SHELLS));
    assert!(!run.stdout.contains(s.default_store().to_str().expect("UTF-8")), "there is no store: {}", run.stdout);
    assert!(!run.stdout.contains(CLAUDE) && !run.stdout.contains("local.toml"), "only what is there: {}", run.stdout);
}

#[test]
fn ac204a_the_program_stays_while_another_part_of_the_installer_s_cannot_be_taken_away() {
    let s = sandbox();
    let shut = s.home().join(".bashrc");
    let mode = |mode| fs::set_permissions(&shut, fs::Permissions::from_mode(mode)).expect("a file's mode");
    mode(0o444);
    let run = uninstall(&s).code(1);
    mode(0o644);
    let says = |line: &str| line.contains(shut.to_str().expect("UTF-8")) && line.contains("denied");
    assert!(run.stderr.lines().any(says), "{}", run.stderr);
    assert!(s.installed().is_file(), "the program goes last");
    uninstall(&s).ok();
    assert_eq!(texts(&s), owned(&SHELLS));
}

#[test]
fn ac204a_run_again_once_mended_it_takes_off_a_program_or_a_folder_of_the_installer_s_that_stayed() {
    for shut in [".local/bin", ".config"] {
        let s = sandbox();
        fs::remove_dir_all(s.home().join(".config/fish")).expect("no fish on this machine");
        let shut = s.home().join(shut);
        let mode = |mode| fs::set_permissions(&shut, fs::Permissions::from_mode(mode)).expect("a folder's mode");
        mode(0o555);
        let run = uninstall(&s).code(1);
        mode(0o755);
        assert!(run.stderr.contains("run `pinax uninstall` again"), "{}", run.stderr);
        assert!(s.installed().is_file(), "{}: the program goes last", shut.display());
        uninstall(&s).ok();
        assert_eq!(texts(&s), owned(&SHELLS), "{}", shut.display());
    }
}

#[test]
fn ac204a_what_another_put_beside_the_installer_s_stays() {
    let s = sandbox();
    uses_all_of_it(&s);
    let theirs = [
        ".config/fish/config.fish",
        ".config/fish/conf.d/theirs.fish",
        ".local/bin/another",
        ".config/pinax-cli/theirs",
        ".local/state/pinax/theirs",
        ".claude/skills/pinax/theirs.md",
    ];
    for file in theirs {
        fs::write(s.home().join(file), "theirs").expect("a file of another's");
    }
    uninstall(&s).ok();
    assert_eq!(texts(&s), owned(&[&SHELLS[..], &theirs.map(|file| (file, "theirs"))].concat()));
}

#[test]
fn ac204b_of_a_shell_s_file_the_installer_s_own_line_goes_and_every_other_byte_stays() {
    let s = sandbox();
    let profile = s.home().join(".bash_profile");
    fs::set_permissions(&profile, fs::Permissions::from_mode(0o600)).expect("a mode of the person's");
    let written = |file: &str| fs::read_to_string(s.home().join(file)).expect("a shell's settings");
    for file in [".bashrc", ".bash_profile", ".profile", ".zshrc"] {
        assert!(written(file).ends_with(LINE), "the installer adds its line to {file}: {}", written(file));
    }
    let dotfiles = s.home_dir("dotfiles").join("bash_profile");
    fs::rename(&profile, &dotfiles).expect("the person's own folder of settings");
    symlink(&dotfiles, &profile).expect("a link to it");
    let like_it = format!("# {LINE}echo {LINE}");
    let edited: [(&str, Vec<u8>, Vec<u8>); 5] = [
        (".bashrc", format!("a\n{LINE}\n\nexport A=1").into(), b"a\n\n\nexport A=1".into()),
        ("dotfiles/bash_profile", format!("a\n{LINE}b\r\n").into(), b"a\nb\r\n".into()),
        (".profile", format!("{LINE}{like_it}").into(), like_it.clone().into()),
        (".bash_login", [b"# caf\xe9\n\n", LINE.as_bytes()].concat(), b"# caf\xe9\n".into()),
        (".zshenv", format!("a\n\n{LINE}").into(), b"a\n".into()),
    ];
    for (file, held, _) in &edited {
        fs::write(s.home().join(file), held).expect("a shell's settings, edited since");
    }
    uninstall(&s).ok();
    let link = dotfiles.to_str().expect("UTF-8").as_bytes().to_vec();
    let mut left: Vec<_> = edited.iter().map(|(file, _, left)| (*file, left.clone())).collect();
    left.push((".bash_profile", link));
    assert_eq!(texts(&s), owned(&left), "and .zshrc, which held nothing else, is gone");
    assert_eq!(fs::metadata(&dotfiles).expect("it stays").permissions().mode() & 0o777, 0o600);
}

#[test]
fn ac204b_ac238b_the_line_is_found_where_the_person_keeps_settings_elsewhere_and_the_settings_stay() {
    let s = Sandbox::new().at(NOW);
    let (config, zsh, state) = (s.home().join("settings"), s.home().join("zsh"), s.home().join("state"));
    fs::create_dir_all(&zsh).expect("zsh's folder");
    fs::write(zsh.join(".zshrc"), "bindkey -v\n").expect("zsh's settings");
    let s = s.with_env("XDG_CONFIG_HOME", config.to_str().expect("UTF-8"));
    let s = s.with_env("ZDOTDIR", zsh.to_str().expect("UTF-8"));
    let s = s.with_env("XDG_STATE_HOME", state.to_str().expect("UTF-8"));
    Release::built(&s).install().ok();
    s.installed_pinax().run(&["notify", "--claim"]);
    assert!(state.join("pinax/notify.json").is_file(), "Pinax keeps which reminders it showed");
    let local = s.home_dir("settings/pinax").join("local.toml");
    fs::write(&local, "# mine\n").expect("the person's settings of this machine");
    assert!(fs::read_to_string(zsh.join(".zshrc")).expect("zsh's settings").contains("settings/pinax-cli/env.sh"));
    let run = uninstall(&s).ok();
    let stays = format!("settings: {} — stays: it holds your settings\n", local.display());
    assert!(run.stdout.contains(&stays), "it stays: {}", run.stdout);
    assert_eq!(texts(&s), owned(&[("zsh/.zshrc", "bindkey -v\n"), ("settings/pinax/local.toml", "# mine\n")]));
}

#[test]
fn ac204c_a_store_stays_with_its_key_and_goes_on_by_git_alone_once_the_hooks_it_names_are_gone() {
    let s = Sandbox::new().at(NOW).with_pinax_installed();
    s.committed_store();
    let store = s.default_store();
    fs::rename(s.store(), &store).expect("the store in its usual place");
    let hooks = PathBuf::from(resolved(&store)).join(".git/hooks");
    let in_it = |args: &[&str]| s.git_in(&store, args);
    in_it(&["config", "core.hooksPath", hooks.to_str().expect("UTF-8")]).ok();
    let remote = s.root().join("remote.git");
    s.git_in(s.root(), &["init", "-q", "--bare", remote.to_str().expect("UTF-8")]).ok();
    in_it(&["remote", "add", "origin", remote.to_str().expect("UTF-8")]).ok();

    let of_the_store = || files(&s).into_iter().filter(|(path, _)| path.starts_with("pinax/")).collect::<Files>();
    let before = of_the_store();
    let run = uninstall(&s).ok();
    assert_eq!(of_the_store(), before);
    let hooks = ["pre-commit", "pre-push"].map(|hook| hooks.join(hook));
    for named in hooks.iter().chain([&store]) {
        assert!(run.stdout.contains(named.to_str().expect("UTF-8")), "{}: {}", named.display(), run.stdout);
    }
    assert!(["stays", "key", "installed again"].iter().all(|word| run.stdout.contains(word)), "{}", run.stdout);

    fs::create_dir_all(store.join("raw/inbox")).expect("the inbox");
    fs::write(store.join("raw/inbox/note.md"), "written with no Pinax\n").expect("a note");
    in_it(&["add", "raw/inbox/note.md"]).ok();
    assert_ne!(in_it(&["commit", "-q", "-m", "a note"]).code, 0, "the hooks still ask for Pinax");
    for hook in &hooks {
        fs::remove_file(hook).expect("a hook it named");
    }
    in_it(&["commit", "-q", "-m", "a note"]).ok();
    in_it(&["push", "-q", "origin", "main"]).ok();
    let sent = s.git_bytes_in(&remote, &["cat-file", "blob", "main:raw/inbox/note.md"]);
    assert!(sent.starts_with(b"\0GITCRYPT\0"), "and what is sent is encrypted");
}

#[test]
fn ac204c_a_store_goes_on_with_its_hooks_once_pinax_is_installed_again() {
    let s = Sandbox::new().at(NOW).with_pinax_installed();
    s.committed_store();
    s.bare_remote();
    let program = fs::read(s.installed()).expect("the program");
    let run = uninstall(&s).ok();
    assert!(run.stdout.contains(s.store().to_str().expect("UTF-8")), "the store it was run for: {}", run.stdout);
    fs::write(s.installed(), program).expect("Pinax installed again");
    fs::set_permissions(s.installed(), fs::Permissions::from_mode(0o755)).expect("a program that runs");
    s.installed_pinax().run(&["new", "goal", "half-marathon", "--title", "Run a half marathon"]).ok();
    s.installed_pinax().run(&["commit", "goals/half-marathon.md"]).ok();
    s.git(&["push", "-q", "origin", "main"]).ok();
    assert_eq!(s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim());
}

#[test]
fn ac204d_a_pinax_the_installer_did_not_put_there_is_not_taken_off() {
    let refused = |s: &Sandbox, pinax: &Path, named: &str| {
        let before = (s.files_of_home(), s.timers().running());
        let run = s.runner(pinax).run(&["uninstall", "--yes"]).code(1);
        assert!(run.stderr.contains("whatever installed it"), "{}", run.stderr);
        assert!(run.stderr.contains(named), "it names itself: {}", run.stderr);
        assert_eq!((s.files_of_home(), s.timers().running()), before);
    };
    let alone = Sandbox::new().at(NOW).with_timers();
    alone.pinax(&["setup", "--yes"]).ok();
    let another = bin();
    let another = another.to_str().expect("UTF-8");
    refused(&alone, &bin(), another);

    let beside = sandbox();
    refused(&beside, &bin(), another);
    fs::remove_file(beside.installed()).expect("the installer's taken away");
    symlink(bin(), beside.installed()).expect("another's linked in its place");
    refused(&beside, &beside.installed(), another);

    let by_hand = sandbox();
    fs::remove_dir_all(by_hand.home().join(NOTES)).expect("the installer's notes taken away");
    refused(&by_hand, &by_hand.installed(), ".local/bin/pinax");
}

#[test]
fn ac204d_what_of_setup_s_cannot_be_taken_away_is_named_and_the_same_command_is_run_again() {
    let s = sandbox();
    uses_all_of_it(&s);
    let of_the_installer = || {
        let is_its_own = |path: &str| {
            !path.starts_with(".claude") && !path.starts_with(".gemini") && !path.starts_with(".local/state")
        };
        files(&s).into_iter().filter(|(path, _)| is_its_own(path) && !path.contains("pinax-health")).collect::<Files>()
    };
    let before = of_the_installer();
    s.timers().is_silent();
    let run = uninstall(&s).code(1);
    let names = |path: &Path| run.stderr.contains(path.to_str().expect("UTF-8"));
    assert!(reminders_files(&s).iter().all(|file| names(file)), "{}", run.stderr);
    assert!(run.stderr.contains("does not answer"), "{}", run.stderr);
    assert!(reminders_files(&s).iter().all(|file| file.exists()), "a timer that may still run keeps its files");
    assert_eq!(of_the_installer(), before);
    s.timers().is_well();

    s.installed_pinax().run(&["setup", "--yes"]).ok();
    let folder = s.home().join(CLAUDE);
    let is_shut = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).expect("a folder's mode");
    is_shut(0o555);
    let run = uninstall(&s).code(1);
    is_shut(0o755);
    let says = |line: &str| line.contains(folder.to_str().expect("UTF-8")) && line.contains("denied");
    assert!(run.stderr.lines().any(says), "{}", run.stderr);
    assert_eq!(of_the_installer(), before);

    uninstall(&s).ok();
    assert_eq!(texts(&s), owned(&SHELLS));
}

type Made = fn(&str) -> String;

#[test]
fn ac204d_what_is_another_s_is_left_and_named_and_holds_nothing_back() {
    let home_manager_s: (Made, &str) = (|held| held.replace("pinax setup", "Home Manager"), "Home Manager wrote it");
    let by_hand: (Made, &str) = (|_| "of the person's own".to_owned(), "did not write it");
    let count = reminders_files(&sandbox()).len();
    for ((made, why), units) in [(home_manager_s, count), (by_hand, count), (by_hand, 1)] {
        let s = sandbox();
        s.installed_pinax().run(&["setup", "--yes"]).ok();
        let folder = s.home().join(CLAUDE);
        let units = &reminders_files(&s)[..units];
        for file in units.iter().chain([&folder.join(".claude-plugin/plugin.json")]) {
            let written = fs::read_to_string(file).expect("what setup wrote");
            assert_ne!(made(&written), written, "{}", file.display());
            fs::write(file, made(&written)).expect("another's");
        }
        let is_another_s = |path: &str| path.starts_with(".claude") || path.contains("pinax-health");
        let held = || files(&s).into_iter().filter(|(path, _)| is_another_s(path)).collect::<Files>();
        let before = (held(), s.timers().running());
        let run = uninstall(&s).ok();
        for path in units.iter().chain([&folder]) {
            let says = |line: &str| line.contains(path.to_str().expect("UTF-8")) && line.contains(why);
            assert!(run.stderr.lines().any(says), "{}: {}", path.display(), run.stderr);
        }
        assert_eq!((held(), s.timers().running()), before, "{why}");
        let rest: Vec<_> = texts(&s).into_iter().filter(|(path, _)| !is_another_s(path)).collect();
        assert_eq!(rest, owned(&SHELLS), "{why}");
    }
}

fn elsewhere(path: &'static str) -> String {
    let folders = [(".local/share", "data"), (".config", "settings")];
    let moved = |(usual, own): (&str, &str)| path.strip_prefix(usual).map(|rest| format!("{own}{rest}"));
    folders.into_iter().find_map(moved).unwrap_or_else(|| path.to_owned())
}

#[test]
fn ac225d_the_app_goes_with_the_rest_wherever_the_person_keeps_their_files_and_that_is_said() {
    let s = Sandbox::new().at(NOW).with_timers().with_hc().with_curl();
    let [data, settings] = ["data", "settings"].map(|folder| s.home().join(folder).to_string_lossy().into_owned());
    let s = s.with_env("XDG_DATA_HOME", &data).with_env("XDG_CONFIG_HOME", &settings);
    let before = s.files_but_hc_s();
    Release::built(&s).install().ok();
    s.at_a_terminal(&s.installed(), &["setup"], &["yes", "yes", "yes"]).ok();
    let app = [APP, WINDOW].into_iter().chain(ENTRY).map(|path| s.home().join(elsewhere(path)));
    let app: Vec<_> = app.collect();
    assert!(app[0].join(PROGRAM).is_file() && app[2..].iter().all(|entry| entry.is_file()), "the app is there");
    fs::create_dir_all(&app[1]).expect("a folder");
    fs::write(app[1].join("window.json"), "{}").expect("where its window was");
    let run = s.installed_pinax().run(&["uninstall"]).code(2);
    let run_of_it = uninstall(&s).ok();
    for path in &app {
        let named = path.to_str().expect("UTF-8");
        assert!(run.stdout.contains(named), "it names {named}: {}", run.stdout);
        let says = |line: &str| line.starts_with("app: ") && line.contains(named) && line.contains("taken away");
        assert!(run_of_it.stdout.lines().any(says), "it says {named} is gone: {}", run_of_it.stdout);
    }
    assert_eq!(s.files_but_hc_s(), before, "nothing is left");
    assert_eq!(s.curl().asked().len(), 1, "it was fetched once, by setup");
}

#[test]
fn ac225d_an_app_that_setup_did_not_write_is_left_and_named_and_holds_nothing_back() {
    let s = sandbox();
    let file = s.home_dir(APP).join("mine");
    fs::write(&file, "of the person's own").expect("a file of the person's");
    let run = uninstall(&s).ok();
    let folder = s.home().join(APP).to_str().expect("UTF-8").to_owned();
    let says = |line: &str| line.contains(&folder) && line.contains("did not write it");
    assert!(run.stderr.lines().any(says), "{}", run.stderr);
    assert_eq!(fs::read_to_string(&file).expect("it stays"), "of the person's own");
    assert!(!s.installed().exists());
}
