#![cfg(target_os = "linux")]

use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::net::TcpStream;
use std::path::Path;

use pinax_spec::Sandbox;

fn names_in(folder: &str) -> Vec<String> {
    let entries = std::fs::read_dir(folder).unwrap_or_else(|why| panic!("reading {folder}: {why}"));
    let mut names: Vec<String> =
        entries.map(|entry| entry.expect("an entry").file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

const GIVEN: [&str; 19] = [
    "PATH",
    "PWD",
    "SHLVL",
    "HOME",
    "TMPDIR",
    "TERM",
    "COLORTERM",
    "NO_COLOR",
    "LD",
    "LD_LIBRARY_PATH",
    "CC",
    "CXX",
    "_",
    "AR",
    "AS",
    "NM",
    "SIZE",
    "OLDPWD",
    "OUT_DIR",
];

const GIVEN_ALIKE: [&str; 18] = [
    "NEXTEST",
    "CARGO",
    "RUST",
    "PROPTEST_",
    "INSTA_",
    "PINAX_",
    "PLAYWRIGHT_",
    "NIX_",
    "GNU_BASH_",
    "NODE_SHA256_",
    "HC_SHA256_",
    "SHFMT_SHA256_",
    "SOURCE_DATE_EPOCH",
    "OBJ",
    "RANLIB",
    "READELF",
    "STRI",
    "CHECK_",
];

#[test]
fn ac154b_a_test_sees_an_empty_home_a_system_it_cannot_write_and_no_variable_the_check_does_not_read() {
    let home = std::env::var("HOME").expect("a home");
    assert_eq!(names_in(&home), Vec::<String>::new(), "the machine's home is not there");
    for folder in ["/etc", "/bin", "/nix/store"] {
        let written = std::fs::write(Path::new(folder).join("written-by-a-test"), "x");
        assert!(written.is_err(), "a test wrote in {folder}");
    }
    let unread =
        |name: &String| !GIVEN.contains(&name.as_str()) && !GIVEN_ALIKE.iter().any(|alike| name.starts_with(alike));
    let others: BTreeSet<String> = std::env::vars().map(|(name, _)| name).filter(unread).collect();
    assert_eq!(others, BTreeSet::new(), "variables of the caller's that the check does not read");
}

#[test]
fn ac154b_a_test_reaches_no_address_outside() {
    let outside = TcpStream::connect("192.0.2.1:80").expect_err("an address outside is out of reach");
    assert_eq!(outside.kind(), ErrorKind::NetworkUnreachable, "refused at once, with no network: {outside}");
    let named = TcpStream::connect("pinax.example:80").expect_err("a name outside is out of reach");
    assert!(![ErrorKind::ConnectionRefused, ErrorKind::TimedOut].contains(&named.kind()), "{named}");
}

#[test]
fn ac154c_all_a_test_sees_of_the_machine_s_settings_is_who_its_user_is() {
    assert_eq!(names_in("/etc"), ["passwd"]);
    assert_eq!(names_in("/bin"), ["sh"]);
    assert_eq!(names_in("/usr/bin"), ["env"]);
    assert!(!Path::new("/run").exists(), "no profile of the machine's, no socket of its programs");
    let cargo_home = std::env::var("CARGO_HOME").expect("a cargo home");
    let crates = ["git", "registry"];
    let own = |name: &String| !name.starts_with('.') && !crates.contains(&name.as_str());
    let set = names_in(&cargo_home).into_iter().filter(own).collect::<Vec<_>>();
    assert_eq!(
        set,
        Vec::<String>::new(),
        "cargo's settings and the person's tokens, of which only the crates are shown"
    );
    let s = Sandbox::new().with_env("GIT_CONFIG_NOSYSTEM", "0");
    let set = s.runner("git").run(&["config", "--list", "--show-scope"]);
    let of_the_machine = set.stdout.lines().filter(|line| line.starts_with("system")).collect::<Vec<_>>();
    assert_eq!(of_the_machine, Vec::<&str>::new(), "a system-wide setting of git's reaches a test");
}
