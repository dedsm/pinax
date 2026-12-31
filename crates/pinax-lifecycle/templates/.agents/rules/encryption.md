---
trigger: model_decision
description: "How the store is encrypted (git-crypt, every file but three), the three states (unlocked, locked, plain), generated commit messages, undoing a commit, the first commit, a new machine, the look at what a push sends, and a page changed on the remote too. Read when a command says the store is locked or not encrypted, a commit or push is refused, git cannot merge, or `pinax commit` says 'not pushed'."
---

# Encryption

Every file in the store is committed **encrypted with git-crypt**, except three that git and
git-crypt must read first: `.gitattributes`, `.gitignore` and `.git-crypt/`. Their bytes are fixed
(the CLI writes them; `pinax sync` restores them), so **never edit them**. A pattern of your own
for something to ignore goes in `$(git -C <store> rev-parse --git-path info/exclude)`. The
encrypted text is readable only on a machine holding the store's key. **Paths are not hidden** (names
of pages, folders and `raw/` files are public on the remote), so a file name must say nothing
confidential; a sensitive page has a neutral ID (`meetings-and-reviews.md`).

## What opens the store

`pinax encrypt --status` says it. A store may have several:

| What | How a store gets it | What it risks |
|---|---|---|
| a GPG key | `pinax init --gpg-key K` | whoever loses that key loses the store: a copy of it is kept off this computer |
| a password | `pinax init --password`, or `pinax encrypt --password` in a store that is open | who gets a copy of the store can try passwords for as long as they like, and nobody can set a forgotten one again. Take the six words it offers; keep them in a password manager or on paper |
| a key file alone | `pinax init --no-gpg`, then `git -C <store> crypt export-key <file>` | whoever has the file opens the store, and without a copy of it nobody opens it elsewhere |

**The password is typed by the person alone**, in a terminal or on `pinax web`: never ask for it, or put it in a
command, a file or a message. The key it locks is `.git-crypt/password.age`: after `pinax encrypt --password`,
`pinax commit .git-crypt/password.age`. Copies made before still open with the old one.

## The three states

`pinax encrypt --status` names the state and why.

| State | Means | Allowed |
|---|---|---|
| unlocked | the key is in this clone and the filter names git-crypt | everything |
| locked | a fresh clone, or after `--lock`: every file, this manual included, is ciphertext | `pinax encrypt --unlock` (it says what it needs), `--repoint`, `hooks --install`, `version`. Nothing else: **do not run `git add` or edit a file** |
| plain | a repository that was never encrypted | reading. Every writer, `commit` and `sync` refuse: create an encrypted store with `pinax init` and copy the content in |

A `locked` message that starts with `pinax hooks --install` means the clone has no hooks (a plain
`git clone`): install them first. Never `git clone` a store.

**Unlocking by itself.** A writer or page read (`q`, `review`, `new`, `log`, `commit`, `sync`...)
that finds the store locked for want of the key runs `pinax encrypt --unlock` first, when the question
can reach the user (a terminal; for a GPG key, their display too): gpg asks them for the PIN, or Pinax for the password, the CLI says
"unlocked (N files decrypted); carrying on" and the command runs. Two commands at once: one asks,
the other waits for it and never asks again; after two minutes it refuses, saying another
command is asking for the PIN or the password (ask the user to answer or cancel it). A command started while an
unlock is still decrypting waits for it to finish. It never happens for `day`, `health`, `check`,
a `--json` read or anything a hook runs, nor when the key
is here but the filter is not (that is `--repoint`). When no prompt can appear, or the user
cancels it, the command refuses as before: ask the user to run `pinax encrypt --unlock` in a terminal of their own, and do
not retry it yourself.

**A new machine**, in this order: bring its Pinax to the current version first (`maintaining.md`; an older CLI with an
unlocked clone stages plaintext and pushes it); then
`pinax clone <url> <store>` and `pinax encrypt --unlock`.

## Commits: generated messages only

A commit message is plaintext on the remote forever, so only generated ones are accepted
(`projects: 2 files, log`, `pinax sync: mechanical refresh (v23 → v24)`). `pinax commit <paths…>` with **no `-m`**
writes it; the narrative goes in `--log "<entry>"`, which lands in the encrypted `log.md`. A
`-m` with free text, a merge commit and git's own messages (a plain `git revert`'s) are refused:
rebase, never merge. **Every commit is `pinax commit`'s**: it alone checks the pages, and a
`git commit` made by hand is refused. **Never `--no-verify`** on a commit or a push, and never name
a sensitive page in a task, neither in its text nor in its notes, nor any page outside the store. The tasks are files of the store under
`tasks/`, encrypted as the pages are. `pinax task` and the app write them, and commit each change at once, alone.

In every block of this file `$STORE` is the store's path (`<store>`: set it first, `STORE=<path>`).

**Undoing a commit** is a new commit, never a force-push. `<sha>` is the commit to undo:

```sh
# undo
git -C "$STORE" revert --no-commit <sha>
git -C "$STORE" diff --cached --name-only -z | pinax commit --checked --paths-from-stdin
```

Between the two, look for pages that repeat what you take back: `--checked` says that you did, and without it a commit that
changes where a live page stands is refused (`capture-and-query.md`, "When a fact changes").

Git cannot merge encrypted files, so that stops when a later commit changed one of the same files, as `log.md` nearly
always is. Take it back with `git -C <store> revert --abort`. Look for pages that repeat what you take back, as above,
then put the pages back as they were before `<sha>`, the log, its archives and the catalog aside:

```sh
# take back an older one
changed() { git -C "$STORE" diff --name-only --no-renames -z <sha>~1 <sha> -- . ':!log.md' ':!log-archive' ':!index.md'; }
since="$(git -C "$STORE" status --short; changed | xargs -0 git -C "$STORE" log --oneline <sha>.. --)"
if [ -n "$since" ]; then
  echo "nothing taken back, this was written since: $since"
  false
else
  changed | git -C "$STORE" restore --source=<sha>~1 --pathspec-from-file=- --pathspec-file-nul
  changed | pinax commit --checked --log "Taken back: <what>" --paths-from-stdin
fi
```

It stops when anything is not committed, or a later commit changed one of the pages, since it would lose that. Wait for what is not
committed; mend by hand a page that changed since.

A plain `git revert` commits with nothing checked and with git's own message, so the push refuses it
(`pinax-gate: …: commit message is not generated`). To recover when that commit is the last one:
`git -C <store> reset --soft HEAD~1`, then `pinax commit --checked <the paths it staged>`, once you looked in the same way. **Never
cherry-pick**: the copy keeps a generated message, so nothing refuses it, though nothing checked it.
Replay a change with `git -C <store> cherry-pick --no-commit <sha>`, then `pinax commit --checked <the
paths it changed>`, in the same way.

**The first commit of a new store** (`pinax init` never commits):

```sh
# first
git -C "$STORE" ls-files -z --cached --others --exclude-standard | pinax commit --paths-from-stdin
```

It is one commit whatever the file count, so `git -C <store> rev-list --count HEAD` prints 1.

## What a push sends is looked at

Whether what is stored is encrypted is looked at once, before a push, whoever pushes; no commit looks at
it. A page in the clear among what would be sent stops the push, and nothing is sent. What it prints
names the page, the first commit that holds it, and the way back: put the encryption right (`pinax
encrypt --status` says what is wrong), take the commits back with the `git` command it prints (the
files stay as they are), then make them again with `pinax commit <paths>`, which may ask for `--checked` again. A task's file (`tasks/…`) is put right the same way. Until then the page is
readable in this computer's git, and nowhere else. `pinax encrypt --deep` looks at the whole history.

## Changed here and on the remote

Each store is written on one machine, so this is rare, and git cannot merge ciphertext. When `pinax
commit` prints `pinax: not pushed — <paths> changed here and on the remote`, it has taken its rebase
back already: your commit is safe, and here alone. **Do not merge it yourself**: tell the user which
paths it named and leave it to a person. When a rebase you started stops on a conflict (`git -C
<store> pull --rebase`), this prints the paths and takes the rebase back:

```sh
# abort
git -C "$STORE" diff --name-only --diff-filter=U
git -C "$STORE" rebase --abort
```

Then say which pages, and leave it to a person. Never force-push, and never take one side wholesale.
