---
status: accepted
date: 2026-12-31
---

# D-109: What Pinax is built with has its updates proposed each week, and a person merges them

## Context

The flake's inputs, the crates, the npm packages and the actions were each brought up to date when a person asked, by a build. On 2026-12-31 it was asked that they be proposed each week, in groups, after seven days, and merged by a person.

## Decision

1. **Dependabot proposes them**, by `.github/dependabot.yml`. It is GitHub's own and does all four, the flake's lock file among them. Nothing is installed and no key is stored. GitHub starts the checks on its pull requests as on any other, which it does not on one that a workflow's default token opens (D-077).
2. **One pull request a week for each of the four**, with all its updates in it: one run of CI in place of one for each, and versions that fit together arrive together. The crates and the packages have a second one, with all the new versions that may break something, since those most often need work and would hold the others back: a new major version, and for a crate below 1.0 a new second number, which Dependabot counts as one (`cargo/version.rb`). Asked for on 2027-01-01: until then each of these came by itself, which made 9 of the first round's 11 pull requests. While the one of what breaks nothing is open, Dependabot takes each crate or package as seen to and proposes none that may break something (seen in its log of 2027-01-01): that one comes with the first run after the other is merged.
3. **Seven days after a version came out, at the soonest.** A version that means harm, or that is broken, is most often found and taken back within days, and Dependabot takes the next one then. For the flake it is seven days after its branch came to a commit.
4. **A person merges them.** One that passes every check may still be bad: the checks see what they test, and computers install Pinax from `main`. No workflow merges one, the build loop does not either, and GitHub's own setting for merging by itself (`allow_auto_merge`) is off.
5. **A change of nothing but which versions are used asks for no note.** The check `notes` leaves out a lock file of npm's that takes its packages from the places it did, and a `package.json` or a `Cargo.toml` in which nothing but versions differs. All else of what a release holds is asked for its note as before. What is written to mend such a pull request has no story of its own: its note is named by the one that set this up, ST278, and by the number of the pull request, `ST278.<kind>.<number>.md`, so that no two have one name, by which a store knows what it was told (D-091).
6. **What moves only together with something else is in none of them**, so that it holds no other update back. Each is left out in the settings, and moved by a story or by the hand of who brings the other up to date. A new pair is added to this table and to the settings:

| Left out | Moves with |
|---|---|
| `playwright-core` | the flake's browser, whose build it looks for by number: the version of `playwright-driver` in nixpkgs |
| `eslint` | `eslint-plugin-import` and `eslint-plugin-jsx-a11y`, when its first number moves: their newest (2.32.0 and 6.10.2, on 2027-01-01), which `eslint-plugin-primer-react` brings, take ESLint up to 9 |
| `typescript` | `typescript-eslint`, when its first number moves: its newest (8.77.0, on 2027-01-01) takes TypeScript below 6.1 alone |
| `playwright-rs` | the flake's browser too, through its driver: the crate speaks to the Playwright it was made for (D-058) |
| `@primer/primitives` | `web/src/ui/colours.css`, `site/src/styles/colours.css` and `app/colours.css`, which are made from it (D-090): `scripts/dev conform colours --write` |
| `jiff` | `tools/archcheck/src/clippy.rs`, whose bans list each public way into its clock and its zone database as the pinned version has them |
| `age` | `tools/archcheck/src/clippy.rs` too, when its second number moves: the bans name its public ways in, and one that a new version renamed bans nothing and says nothing |
| `axum` | `tools/archcheck/src/clippy.rs` too, when its second number moves: the bans name its public ways in, and one that a new version renamed bans nothing and says nothing |
| `getrandom` | `tools/archcheck/src/clippy.rs` too, when its second number moves: the bans name its public ways in, and one that a new version renamed bans nothing and says nothing |
| `rand` | `tools/archcheck/src/clippy.rs` too, when its second number moves: the bans name its public ways in, and one that a new version renamed bans nothing and says nothing |
| `rusqlite` | `tools/archcheck/src/clippy.rs` too, when its second number moves: the bans name its public ways in, and one that a new version renamed bans nothing and says nothing |
| `.github/workflows/release.yml` | `dist-workspace.toml`, whose `github-action-commits` names its actions: `nix develop -c dist generate` writes it (D-077) |
| `.github/workflows/release-rehearsal.yml` | `dist-workspace.toml` too, through `release.yml`: `scripts/dev conform rehearsal --write` |
| a newer release of nixpkgs or of Home Manager (`nixos-27.05`, `release-27.05`) | each other, and all that a new release changes. Dependabot would propose each as soon as its branch is there, with no wait |

ESLint and TypeScript are left out for as long as a package in the web app's lock file does not take their next major version. A test reads that there, and fails in the pull request in which the last of them does, saying to take the exception out (2027-01-01).

The last row is the builder's choice, found in Dependabot's source on 2026-12-31: it reads `nixos-26.11` as a release and goes to a newer one with no regard for the days to wait (`versioned_branch_finder.rb`). So are `jiff`, which the manifest already pinned for that reason, and the five crates below 1.0 that the same list names. Their third number moves with the rest, and 1.0 is left out as their second number is. A new major version of any other crate on that list comes with those that may break something, and the list is held against it then. The two workflows are left out by their path and not by the names of their actions, so that the other workflows, which use some of the same, are still brought up to date.

The flake was brought up to date once with this, without the seven days, as asked for on 2026-12-31: nixpkgs and crane of 2026-12-30, Home Manager of 2026-12-29. Nothing that follows it had moved: Electron stayed 45.8.2, the browser's driver 1.65.2, and node, hc, shfmt and bash as they were. So their sums stand as they stood, and no note tells of it.

## Rejected

- **Renovate**: it does all four and more, as an app of a third party with leave to write here, or as a program we would run with a key of our own.
- **A workflow of our own for the flake** (`nix flake update` on a timer): it needs the App's key for GitHub to start the checks, and Dependabot does it.
- **The build loop, each week**: a build costs dollars and an hour for what is most often a change of numbers.
- **A pull request for each update**, or for each that may break something: each costs a run of CI, and each merge puts the others behind `main`.
- **To merge by itself what passes**: point 4.
- **To leave the actions of the release's workflow out by name**: `actions/checkout` and those for artifacts would then stand still in every workflow.

## Costs

Each pull request is a run of CI, and once more each time it is brought up to `main`. A person looks at some four a week. What such a change alters for who uses Pinax is told nowhere, unless who merges it adds a note.

One version that breaks something turns the pull request of those that may red, and the others in it wait until the code is mended or that one is taken out. Dependabot brings up to date what our manifests name. What those crates bring with them moves only as they ask for it.

A fix of a fault that is already known waits its seven days too. GitHub's security updates would not, but they are off in this repository, and its alerts too (seen on 2026-12-31): whether to turn them on is a person's to decide.

## Reversal

A week's pull requests come red more often than not, for a reason the settings cannot say; or a bad version gets past the seven days and the checks into `main`.
