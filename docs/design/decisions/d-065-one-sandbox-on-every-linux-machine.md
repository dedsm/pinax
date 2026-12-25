---
status: accepted
date: 2026-12-25
---

# D-065: One sandbox on every Linux machine, which CI grants to its program alone

## Context

`scripts/dev` ran the tests and the check in a bubblewrap sandbox at a desk, and without one in CI or where bubblewrap was missing. So a build that passed at a desk failed in CI for what only
one of the two saw: the machine's fonts, its git configuration, a variable of the job's. Bubblewrap starts from a user namespace, which Ubuntu, on CI's machines, forbids to every program with no privileges
(AppArmor's `apparmor_restrict_unprivileged_userns`), since namespaces have opened many of the kernel's faults to any program.

## Decision

1. **Every Linux machine runs the same sandbox, and none runs without it.** Where it cannot start, `scripts/dev` says why and runs nothing. It shows the Nix store, the checkout, the cargo home's crates and, of the
   machine's own settings, a short list. It has no network, a fresh home, the caller's variables the check reads and no other, and lets no program in it start a namespace of its own.
2. **On CI's machines a step grants the namespace to bubblewrap alone** (`scripts/sandbox-grant`), by an AppArmor profile for its path in the Nix store. It is loaded as root into the running kernel and written to no
   file, so it ends with the job's machine. The restriction stays on for every other program.
3. **The step proves both**: that the sandbox starts, and that a copy of bubblewrap at another path is refused what bubblewrap itself was just given, asked in the same words.
4. The declaration names bubblewrap and AppArmor among what the tooling context uses.

## Rejected

- **Turning the restriction off for the machine** (`sysctl`): one line, and every program of the job could then start a namespace, a package's build among them.
- **The profile Ubuntu's package `apparmor-profiles` holds for `/usr/bin/bwrap`**: it is for the machine's own bubblewrap, and what the check runs in would no longer be the flake's.
- **A container for the job**: it is another sandbox than a desk's, which is what this removes, and starting ours in it needs the same grant.
- **Bubblewrap installed setuid**: it then runs as root, and Nix's store holds no setuid program.

## Costs

A command as root in CI, on a machine that is thrown away. A step of a few seconds in each Linux check job. macOS has no such sandbox and stays without.

## Reversal

If CI's machines stop forbidding the namespace, the step goes. If AppArmor's profile language changes under us, the step fails and names it, and the profile follows.
