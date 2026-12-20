//! The channel the flake builds Pinax and its tools from: the stable NixOS release and Home Manager release the
//! systems that install it run, so the tests and CI run on the tools those systems build it with, dstask's 1.0.1 among
//! them (the version brain baked in). The module's own facts, that it installs the dstask the package bakes in among
//! them, are the flake's checks (nix/checks.nix), which `scripts/dev check --nix` runs.

use std::fs;

use pinax_spec::{Sandbox, checkout};
use serde_json::{Value, json};

fn lock() -> Value {
    let text = fs::read_to_string(checkout().join("flake.lock")).expect("setting up the test: flake.lock");
    serde_json::from_str(&text).expect("setting up the test: flake.lock is JSON")
}

// The lock's node for one of the flake's own inputs.
fn input<'a>(lock: &'a Value, name: &str) -> &'a Value {
    let node =
        lock["nodes"]["root"]["inputs"][name].as_str().unwrap_or_else(|| panic!("the flake has no {name} input"));
    &lock["nodes"][node]
}

#[test]
fn ac91a_the_flake_locks_nixpkgs_from_nixos_26_11_and_home_manager_from_release_26_11() {
    let lock = lock();
    let nixpkgs = input(&lock, "nixpkgs");
    assert_eq!(nixpkgs["original"]["ref"], "nixos-26.11", "the nixpkgs input: {nixpkgs}");
    assert!(nixpkgs["locked"]["rev"].is_string(), "nixpkgs is locked to a revision: {nixpkgs}");
    let home_manager = input(&lock, "home-manager");
    assert_eq!(home_manager["original"]["ref"], "release-26.11", "the home-manager input: {home_manager}");
    assert!(home_manager["locked"]["rev"].is_string(), "home-manager is locked to a revision: {home_manager}");
    // The module's checks evaluate it with that Home Manager on the flake's own nixpkgs, never one of its own.
    assert_eq!(home_manager["inputs"]["nixpkgs"], json!(["nixpkgs"]), "home-manager follows the flake's nixpkgs");
    // Nothing builds from another nixpkgs or Home Manager: the lock holds no second one, whatever its input's name.
    for (repo, one) in [("nixpkgs", nixpkgs), ("home-manager", home_manager)] {
        let all: Vec<&Value> = lock["nodes"]
            .as_object()
            .expect("setting up the test: flake.lock's nodes")
            .values()
            .filter(|n| n["locked"]["repo"] == repo || n["locked"]["url"].as_str().is_some_and(|u| u.contains(repo)))
            .collect();
        assert_eq!(all, [one], "the lock holds one {repo}");
    }
}

#[test]
fn ac91b_ci_installs_the_channels_dstask_1_0_1() {
    // CI's jobs without Nix install the dstask release tools.env names, which scripts/check.d/tools holds to the dev
    // shell's.
    let env = fs::read_to_string(checkout().join(".github/tools.env")).expect("setting up the test: .github/tools.env");
    let dstask: Vec<&str> = env.lines().filter(|l| l.starts_with("DSTASK=")).collect();
    assert_eq!(dstask, ["DSTASK=1.0.1"], "{env}");
}

#[test]
fn ac91c_the_tests_drive_the_channels_dstask_1_0_1() {
    let run = Sandbox::new().shell("dstask version", &[]);
    assert_eq!(run.code, 0, "dstask version: {}", run.stderr);
    // The release binaries CI installs may print their tag, v1.0.1; the channel's build prints 1.0.1.
    let version =
        run.stdout.lines().next().and_then(|l| l.strip_prefix("Version: ")).map(|v| v.trim_start_matches('v'));
    assert_eq!(version, Some("1.0.1"), "the dstask on the tests' PATH:\n{}", run.stdout);
}
