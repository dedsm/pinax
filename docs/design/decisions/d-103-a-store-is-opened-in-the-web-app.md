---
status: accepted
date: 2026-12-31
---

# D-103: A locked store is opened on the page, and one kept online is brought here from it

Amends D-099, under which a password is typed at a terminal or as a store is made, and D-102, whose first start only made a store.

## Context

A locked store's page named a command, and a store came to a new computer by `pinax clone` alone. Who made theirs on the screens of the first start had a store they could open only in a terminal. The screens for both were approved
on 2026-12-30. They ask for three things `pinax web` did not do: run a fetch that takes minutes without holding up what else is asked, end one that is under way, and take what opens a store from a page.

## Decision

1. **The page of a locked store carries what opens it here** (`Closed.opens`), and the first start's feature draws it. A password is offered when the store holds its key locked with one. A GPG key is offered when the key of one of the store's
   recipients is on this computer (`keys_here`, D-102). A key file is offered beside either, and alone when the store has neither, but not for a store that was made with a password, whatever opens it since: no file of its key was ever offered to who made it so. That is read from the store's first commit.
2. **A store that nothing here opens keeps the page that names the command**: one with GPG recipients alone, none of whose keys is here, and one whose key is here and whose filter or git is not in order. Nothing in the first says that a key file was ever saved.
3. **The key file is chosen with the browser's own picker**, `<input type="file">`, in a browser and in the app alike. Its bytes are what an unlock needs and its path is not, so the app lends its page no third window (D-102). One file of the web app asks for it (`web/src/file.ts`), and its lint refuses another.
4. **What was given goes in the body of one request to the run's own address**, under the door, the Host, the Origin and the token every change is under (D-043), and only while the store is locked. It is handed to age, or to the unlock, in memory. No answer holds it, nor does a
   line Pinax prints or a file but the key an unlock installs, which `git-crypt` keeps in the repository. The page forgets it when the store opens, or the page goes.
5. **The unlock is the one of `pinax encrypt --unlock`**, under its lock, given the key in place of looking for it. When another command holds the lock the page says so at once and does not wait: a page that asked must not hold up the others. An unlock says itself how far it came: what was given is not the store's key, nothing was
   changed, or it stopped once the key was in place. While what is private is hidden, one that stopped names no page (D-076).
6. **A fetch runs on a thread of its own, in a process group of its own**, and the page follows it with a held request, as it follows changes. To stop it, or to end Pinax, the group is sent a SIGTERM, and a SIGCONT, without which a program that is suspended never meets it: git started ssh or another helper, and one signal to git alone can leave that running.
   What has not ended five seconds later is killed. Once git itself has ended, what a program it left talking still says is waited for five seconds in all, however often it speaks, and is not heard after. Until then a stop reaches that program too. So the fetch ends by itself, and neither `Stop` nor the end of Pinax can hang. What came is then removed, with the folders above it that were made for it. Until it is whole, nothing of that store is shown: a folder with a `.git` in it is not a store yet.
7. **Nobody is asked a question by git or ssh**: `GIT_TERMINAL_PROMPT=0`, and an empty `GIT_ASKPASS`, by which git passes over every program that asks (`GIT_ASKPASS`, `core.askPass` and `SSH_ASKPASS`), beside the `ssh -oBatchMode=yes` that every fetch has. On a page nobody would see the question, and the page would wait for ever.
   A credential helper that the person has set up is theirs, and may still open a window of its own. git's own words are shown when it fails, and the site has a guide on signing in.
8. **The hooks and the settings are written once the store has come**, by the run's own thread, and a failure of either takes the store away again, as when one is made (Store lifecycle, `first_start`).
9. **What is on its way, what became of it and what a stop takes away are Store lifecycle's** (`bringing`), behind a port for the fetch that the git adapter implements. The command line holds the one there is for the length of a run, since the run serves first without a store and then with it. Web says it to the page.
   Another is not started, nor a store made, before the one on its way is stopped or has come.

## Rejected

- **A window of the app's for the key file, as for a folder.** It gives a path, which the server would then read: one more thing the page can have read on this computer, for bytes the browser's picker gives.
- **An unlock on a thread too.** age takes about a second and gpg as long as its question. Both read and write the one checkout the other requests read.
- **`pinax clone` started as a second Pinax.** Its lines would be parsed for what is known in the process, and it would unlock or not by what it finds.
- **A clone in a folder beside, moved into place once whole.** The place a person chose may be on another disk, and git writes the folder's path nowhere that a stop would leave behind.
- **A crate for the group** (`process-wrap`, `command-group`). Its child is waited for through `&mut`, and here one thread waits while another stops it, so the handle would have to be shared and polled. The standard library starts a program in a group of its own, and `rustix`, which is used already, signals it.
- **How far a fetch has come, in percent.** git's progress is a text for people, each phase from 0 to 100 anew, and no output of git's is parsed outside its adapter. The approved screen says that it can take some minutes.
- **A key file offered to a store that only a GPG key opens, when that key is elsewhere.** It would name a file that most such stores do not have, on the page where a person looks for what they do have. `pinax encrypt --unlock --key-file` takes it.

## Costs

While gpg asks for the password of a key, every other page of the run waits. They are all locked, so there is nothing on them to read. A session that is open goes on, since its terminal is on a thread of its own.
A password typed on the page is in the memory of the browser and of Pinax for as long as it is needed, and neither can be made to forget it sooner. A SIGKILL while a store is on its way leaves what git had written, as it does with `pinax clone`: the place is then taken, and says so.

## Reversal

A store used from the page of another computer. What opens it would then cross a network, and this has no answer for that.
