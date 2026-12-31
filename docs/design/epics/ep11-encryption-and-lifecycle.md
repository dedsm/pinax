# EP11: Encryption verbs and starting a store

## When it is done

`pinax encrypt` unlocks, locks, re-points and verifies keys; `pinax init` and `clone` make an encrypted store with its manual.

## Acceptance criteria

- **AC1** `test`: (ST22, ST23) git-crypt is found here, by PINAX_GITCRYPT > baked path > PATH (ST40 found git the same way). unlock (the adapter holds .git/pinax/unlock.lock for up to 120 s; every command waits for an unlock in progress), re-smudge (temp file + replace + re-adding the files whose ciphertext was their index blob: git takes a size change as a change without reading the file, so `update-index --refresh` would not do), --lock (refused with cachetextconv), --repoint, --key-file. Auto-unlock for writers and page readers when a pinentry can ask (GPG_TTY/DISPLAY/WAYLAND_DISPLAY).
- **AC2** `test`: (ST23) the gpg adapter decrypts a recipient file and does nothing else. The unlock with a GPG recipient's key. `--verify-key` (the key opens the store key).
- **AC3** `test`: (ST24, ST44) embedded templates with generated tables (fields, statuses, config keys, verbs; contributors register ManualTable). `pinax init [DIR] [--gpg-key K|--no-gpg]`: templates minus examples, git init -b main, git-crypt init, add-gpg-user --no-commit, filters (absolute, required), normalize, stamp, hooks, roll back on failure. `pinax clone URL [DIR] [--key-file F]`.
- **AC4** `test`: (ST55) `pinax encrypt --deep`: the gate's deep findings over every ref (P1's blob check over every local ref, refs/stash and refs/notes/* included, its message check over branches and remote-tracking refs, G5), each naming its ref; a locked store or a missing repository is a finding of its own, never a clean check.

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports); the hard parts `docs/design/architecture/notes.md`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST22: Encryption II: git-crypt adapter, unlock, --key-file, auto-unlock

`pinax encrypt --unlock [--key-file F]`: unlock (the adapter holds .git/pinax/unlock.lock for up to 120 s with std File::lock/try_lock; every command waits for an unlock in progress), re-smudge through the git adapter, --key-file, auto-unlock for writers and page readers when a pinentry can ask (GPG_TTY/DISPLAY/WAYLAND_DISPLAY). --lock, --repoint and --deep move to ST23; procedures to ST44.

The git-crypt adapter's crate begins here; the re-smudge's index work is the git adapter's (`update-index --stdin` of the files whose ciphertext was their index blob; `--refresh` would take each size change as a change). The harness gains a locked clone and its key files (export, a foreign key, a linked worktree); the passphrase-less GnuPG key goes with the recipient key, ST23.

Brain's behaviour (brain.py lines): 12918–13019 (re-smudge), 13071–13170 (the unlock lock), 13171–13248 (unlock), 14262–14296 (auto-unlock).

Brain tests to cover: test_fast_encryption (unlock), test_slow_encryption (unlock, re-smudge, --key-file, auto-unlock).

- **Size**: M: one outcome, the unlock, with the lock and the auto-unlock that only exist to serve it; split, neither half could be shown working alone.
- **Risk**: high: it is the Encryption context: the git-crypt adapter, unlock and auto-unlock, holding the unlock lock every command waits on.
- **Status**: done
- **Depends on**: ST21
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/unlock.rs && scripts/dev test tests/tests/auto_unlock.rs && scripts/dev check`
- **Contexts**: Encryption; git adapter; git-crypt adapter; Command line (composition root)
- **Commands**: `pinax encrypt`

### ST23: Encryption III: --lock, --repoint, --verify-key, the unlock with gpg

Three outcomes, bundled as modes of the `encrypt` command over the encryption state: `--lock`, `--repoint` and `--verify-key`, with the gpg adapter, which also gives the unlock its GPG recipient's key. The reviewers judge each, and a revert takes them whole. `--deep` is ST55: it changes the gate's logic and ships alone.

--lock (refused with diff.cachetextconv), --repoint (filters absolute, required=true), --verify-key (each recipient file decrypted, compared with this checkout's key), and the unlock's key from a GPG recipient when no key is to be had here. The gpg adapter runs `gpg --decrypt` on a recipient file and nothing else: no key listing, no recipient resolution, no check that a key can encrypt (decided 2026-12-19). Where brain resolves or checks a key before `git-crypt add-gpg-user` (ST24's `--gpg-key`), pinax passes the key through and reports git-crypt's own failure. gpg is found here, by PINAX_GPG > baked path > PATH; PINAX_GPG is new in pinax (brain runs git's `gpg.program`, else the gpg on PATH) and joins the glossary's tool row.

Brain's behaviour (brain.py lines): 13020–13070 (key sample, recipient key), 13289–13338 (lock, verify-key, repoint).

Brain tests to cover: test_fast_encryption (the modes' refusals), test_slow_encryption (lock, repoint, verify-key, the unlock with gpg).

- **Size**: M: three modes and the unlock's gpg key over one encryption state, each small; the epic bundles them so a revert takes them whole.
- **Risk**: high: it locks and re-points a store's encryption and installs the key gpg decrypts, where a wrong step leaves a store unreadable or a checkout holding a key that decrypts nothing.
- **Status**: done
- **Depends on**: ST22
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt.rs && scripts/dev test tests/tests/verify_key.rs && scripts/dev check`
- **Contexts**: Encryption; git-crypt adapter; gpg adapter; Command line (composition root)
- **Commands**: `pinax encrypt`

### ST55: Encryption IV: encrypt --deep, the gate's deep findings over history

`pinax encrypt --deep` shows the gate's deep findings, the one verb that does: P1's blob check over every local ref (refs/stash and refs/notes/* included), its message check over branches and remote-tracking refs, plus G5, each finding naming the ref it came from; a locked store or a missing repository is a finding of its own, never a clean check. The gate reads history through a port the git adapter implements here.

Brain's behaviour (brain.py lines): 3084–3106 (deep findings), 13249–13258 (deep).

Brain tests to cover: test_slow_encryption (deep).

- **Size**: S: one mode that runs P1's checks, already built, over each ref's range.
- **Risk**: high: it is the one check that says whether plaintext ever reached history, so a false clean hides a leak.
- **Status**: done
- **Depends on**: ST22, ST18
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt_deep.rs && scripts/dev check`
- **Contexts**: Gate; git adapter; Command line (composition root)
- **Commands**: `pinax encrypt`

### ST24: Lifecycle II: the manual and init

embedded templates with generated tables (fields, statuses, config keys, verbs; contributors register ManualTable). `pinax init [DIR] [--gpg-key K|--no-gpg]`: templates minus examples, git init -b main, git-crypt init, add-gpg-user --no-commit (K, else git's user.signingkey, passed as given: pinax resolves and checks no key, ST23; a key git-crypt refuses is its failure, reported, and the store rolled back), filters (absolute, required), normalize, stamp, hooks, roll back on failure. (`pinax clone` is ST44.)

Config's registry implements ManualTable for the config keys; lifecycle builds the field and status tables itself from pages' schema (it reads kernel::manual_table and pages::schema), and the root only registers the contributors. The templates are embedded with `include_dir` (or `include_str!`) (D-003). The new store's pinax.toml is `config::scaffold::text()` (ST05), the text `config --defaults` prints, never a template kept beside it. The Encryption context's GitCrypt port gains init and add-gpg-user, and the harness gains an initialised store.

Brain's behaviour (brain.py lines): 12732–12898, 13785–13830 (manual constants), templates/.

Brain tests to cover: test_fast_manual, test_fast_docs (manual part), test_fast_placeholders, init cases of test_slow_encryption and test_slow_hooks, and test_fast_contracts' day-minimal golden (`tests/fixtures/golden/day-minimal.snap`: a day of the minimal seed store the templates build, which ST27 leaves here).

Also: docs: crates/pinax-lifecycle/templates/**

- **Size**: M
- **Risk**: high: init sets up a new store's encryption (git-crypt init, the gpg user, the filters) and its hooks, so a wrong setup leaves a store that commits plaintext.
- **Status**: done
- **Depends on**: ST23, ST21
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/init.rs && scripts/dev test tests/tests/manual.rs && scripts/dev check`
- **Contexts**: Kernel; Encryption; Configuration; Store lifecycle (manual and versions); git adapter; git-crypt adapter; Command line (composition root)
- **Commands**: `pinax init`

### ST44: Lifecycle III: clone and the shipped procedures

`pinax clone URL [DIR] [--key-file F]`. The procedures the shipped manual describes (encryption.md's conflict procedure), run against the templates ST24 ships.

Brain's behaviour (brain.py lines): 12899–12917.

Brain tests to cover: clone cases of test_slow_encryption and test_slow_hooks, test_slow_procedures.

- **Size**: S: one verb composed of steps ST22 and ST24 built (the clone itself the only new step), and a rehearsal of the manual's own blocks
- **Risk**: medium: clone brings a store to a new machine through ST22's unlock and ST24's setup, changing neither, but a wrong step leaves the clone locked or without hooks; the table rates its git adapter change (`setup.rs`) high, and medium is the call because clone runs ST24's setup rather than defining it.
- **Status**: done
- **Depends on**: ST24
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/clone.rs && scripts/dev test tests/tests/procedures.rs && scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); git adapter; Command line (composition root)
- **Commands**: `pinax clone`

### ST262: A password opens a store

Who has no GPG key opens their store with a password, here after a lock and on another computer with the store's address alone.

Today such a store is made with `--no-gpg`, and only a file with its key, exported by hand and kept somewhere, opens it elsewhere. Here the store's key is locked with a password, and the locked key is a file of the store, so it travels with it. A GPG key and a key file stay as they are, and a store may have several of the three.

- **AC262a** `test`: `pinax init --password` makes a store with no GPG key that a password opens. At a terminal it offers six words chosen at random and takes them or a password of the person's own, typed twice, never shown as it is typed. The locked key is in `.git-crypt/`, in the files of the first commit. Its last lines say that the password opens the store on any computer, and that nobody can set it again for who forgets it. `--password` with `--gpg-key` or `--no-gpg` is a usage error.
- **AC262b** `test`: `pinax encrypt --password` gives an unlocked store a password, or another one, and leaves its GPG keys. It names the file to commit, and says that a copy of the store from before still opens with the old one. A locked store refuses it.
- **AC262c** `test`: `pinax encrypt --unlock`, and a command that unlocks by itself, ask for the password at the terminal when the store has one and no GPG key here opens it. A wrong one is said and asked for again, three times in all, and nothing is changed. The key is then kept as after any unlock, so it is not asked for again until a lock.
- **AC262d** `test`: `pinax clone` of a store with a password says that its password opens it. So does every line that says today that a locked store needs a GPG key: each names what opens the store at hand, a GPG key, a password or a key file.
- **AC262e** `test`: with no terminal to ask at, each of these is refused and says to run it in one. A password is never taken as an argument, from a variable or from a pipe, and neither it nor the six words is in what is printed to anything but the terminal.
- **AC262f** `test`: a password that is easy to guess is told so in one line, with what it risks: who gets a copy of the store can try passwords for as long as they like. It is taken all the same, with no second question.
- **AC262g** `test`: the look before a push, which judges the keys GPG locked, judges this file too: under its name nothing is sent but a key locked with a password, and a key in the clear is refused.
- **AC262h** `test`: `pinax encrypt --lock` says, in one line, when `~/pinax.key`, the file `pinax init` proposes for a copy, is there and is this store's key: whoever has it opens the store. It looks nowhere else, and locks all the same.
- **AC262i** `test`: `pinax encrypt --status` says what opens the store: GPG keys, a password, or a key file alone, in text and in `--json`.
- **AC262j** `doc`: the manual, the guide on keys and the glossary say how a store is given a password, where to keep it, and what each of the three ways risks. The text an agent follows says that the password is typed by the person alone.

Locking a key with a password needs an adapter of its own, which D-099 names and the build declares.

The six words are of the English long list of the Electronic Frontier Foundation, by the system's source of randomness.

- **Agreed**: 2026-12-30: a password for who has no GPG key, its locked key kept in the store, strong ones suggested and a weak one warned of once; and a line at a lock while the copy of the key is still in the home
- **Design**: none: a terminal's questions. The screens are ST238's
- **Size**: M: one capability, a password, set and asked for. Setting one that nothing asks for, or asking for one that nothing sets, serves nobody.
- **Risk**: high: it is what keeps a store shut.
- **Status**: done
- **Build**: 2026-12-30
- **Depends on**: ST261
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/init.rs tests/tests/clone.rs tests/tests/encrypt.rs tests/tests/unlock.rs tests/tests/auto_unlock.rs tests/tests/encrypt_status.rs tests/tests/push_rules.rs tests/tests/health.rs` passes, then `scripts/dev check`
- **Contexts**: Gate; Encryption; Attention (day, health, review); Store lifecycle (manual and versions); Views; File system adapter; Command line (composition root); Site
- **Commands**: `pinax init`, `pinax clone`, `pinax encrypt`

### ST266: Opening a store without Pinax leaves its key in no file

Who opens a store with a password without Pinax leaves its key in no file.

It also mends two small faults ST238 left: a sentence of the text an agent follows, and what a test of the first start stopped looking at.

- **AC266a** `doc`: the page "Why plain files" opens a store with a password without Pinax and leaves its key in no file that others can read or that stays after. Today it writes the key to `~/pinax.key` and says nothing more of it. The simplest way is taken that was tried with the real programs: git-crypt is said to take a key from its standard input, and then no file is written.
- **AC266b** `doc`: in the text an agent follows, the note for who comes from an older one stands in a paragraph of its own. It stands today between two sentences about the remote, so `It holds only encrypted text` reads as said of the guide.
- **AC266c** `check`: on the four screens of the first start where a password is chosen or typed, the look for faults of accessibility fails again when it leaves something undecided, but for the contrast of the one control it cannot judge. Since ST238 nothing undecided fails there, so a contrast nobody could judge on the six words or on the warning would pass. It is shown on a tree made for it and thrown away, where a contrast that cannot be judged is put on the six words and the test fails, and on the control alone it does not; the change's description says so.

A lock whose old folder of tasks cannot be removed, which ST261's last reviewer named, is left as it is (2026-12-31): it needs a store never moved, locked by another program, and a folder somebody locked by hand.

- **Agreed**: follow-up: ST262 and ST238, what their last reviewers left
- **Design**: none: two passages and a test
- **Size**: XS: two passages of two pages, and one look of a test.
- **Risk**: low: text, and a test that asks for more.
- **Status**: open
- **Depends on**: ST238, ST262
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/site.rs tests/tests/web_first_start.rs` passes, then `scripts/dev check`
- **Contexts**: Site
- **Build**: 2026-12-31
