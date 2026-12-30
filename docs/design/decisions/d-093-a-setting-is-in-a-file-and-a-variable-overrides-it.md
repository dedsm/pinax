---
status: accepted, amended by D-100
date: 2026-12-30
---

# D-093: A setting is in a file, and a variable overrides it

## Context

Where the store is could be said by `--store` and by `PINAX_DIR` alone. A variable is set in the files a shell reads, so what no terminal starts, the app (D-092) and the reminders' timer, did not see it, and opened `~/pinax`. How long a
fetch may take was a variable's alone too.

## Decision

Decided on 2026-12-30: every setting of Pinax's is in the configuration file, and an environment variable overrides it.

1. **`store` and `fetch_timeout` stand in `local.toml`**, before the stores' tables, since they are of the machine and of no one store. `PINAX_DIR` and `PINAX_FETCH_TIMEOUT` override them when set, and `--store` overrides both.
2. **A file that cannot be read, or whose `store` is no path, is refused when nothing else names the store.** To go on with `~/pinax` would open, or write in, another store than the one the person named.
3. **The programs Pinax runs are no settings.** git, git-crypt, gpg, hc and herdr's are found as before: their variable, what the build has, `PATH`. Decided the same day: a path is no setting of Pinax's.
4. **What is said of one run or by Pinax itself stays a variable's alone**: the fixed clock (`PINAX_NOW`), `SKIP_PINAX_HOOK`, and what a session is told of its page.

The map says so in two contexts' `owns`: Configuration has what `local.toml` says of the machine, and the command line chooses the store by it, after `--store` and `PINAX_DIR`. No context reads another it did not.

## Rejected

- **The store in a file of the app's**: a second place for one fact.
- **A warning when `PINAX_DIR` names another store than the file**: that is what an override is for.

## Costs

Pinax reads `local.toml` before it knows its store, once, and hands on what it read. A fault in that file stops every command of who names the store nowhere else, with the line that is wrong. The Home Manager module
looks after the store the file names too, and sets a `PINAX_DIR` of the terminal that rebuilds aside.

## Reversal

If a machine came to have several stores in use at once, `store` would be the first of a list.
