# EP19: Tasks are Pinax's own

## When it is done

A person or an agent adds, finds, changes and finishes tasks through `pinax` alone, and Pinax keeps them itself, in the store
(D-045, D-060). Nothing names another task program, but what is still read of before: the old reference `dstask:<id>`, and the old
lines Pinax generated in a meeting and a review (D-072).

## Acceptance criteria

- **AC1** `test`: every task an agent needs to add, find, change, finish or reopen is reached through `pinax task`.
- **AC2** `test`: the manual, the skill, the help, the page fields, the settings and the contracts name no task program.

## Stories

### ST129: Tasks through pinax

`pinax task` adds, lists, changes, finishes and reopens tasks, so an agent need not run the program that keeps them.

Every command here is a page reader, since people, pages and the tags' settings are in the store: a locked store or none refuses
it as it refuses any. None writes the store. An id is the permanent one, or a start of it of eight characters or more, with `task:`
before it or not; printed, it is `task:` and its first eight characters. Each refusal below is `pinax: <message>` on stderr, exit
1, with nothing changed but where AC129c says so: an id no task has, `no task <ID>` (NotFound); one that starts several, `ambiguous task <ID>:` and each (Ambiguous);
tasks off, no task repository, or a program that fails, `tasks <state>: <why>` and its remedy (ContextOff for off, BadValue for the others).

- **AC129a** `test`: `pinax task add TEXT [--owed|--waiting] [--with PERSON] [--page P] [--due DATE] [--tag T]…` adds one task and prints
  `added task:<id> <text>`. `--owed` and `--waiting` put the tag its setting names; `--with` puts that person's tag; `--page` ties the
  task to the page. The text is kept as given: `Send +5 seats, P1 project:x` adds no tag, no priority and no project, and a
  context set in the task program adds nothing. Refused: `--owed` or `--waiting` with no `--with`, `<flag> needs --with <person>`
  (MissingArgument); one whose setting is empty, as it is by default, `<setting> is not set in pinax.toml: name the tag it puts` (BadValue), in `list` and
  `set` too; an empty text or one of several lines (BadValue).
- **AC129b** `test`: `pinax task list [--owed] [--waiting] [--with PERSON] [--page P] [--tag T] [--json]` gives the open tasks every filter keeps, oldest
  first, then by id. The text is one line each, `task:<id>  <text>`, then ` · ` before each it has of: `owed to <name>`, `waiting on <name>` or
  `with <name>`, `due <date>`, `<page's title>`; and `no open tasks` when none is kept. `--json` is `pinax.tasks/1`: the head, then `tasks`,
  each with `id` (whole), `text`, `state` (open, started or stopped), `owed`, `waiting`, `with` and `page` (PageRefs), `tags`, `due`, `created`
  and `age_days`.
- **AC129c** `test`: `pinax task done ID`, `start ID` and `stop ID` change that task and no other, and print `done task:<id> <text>`, `started …` and
  `stopped …`. One already so is said so (`task:<id> is done already`, `is started already`, `is not started`), exit 0; `start`, `stop` and
  `set` of a finished one are refused, `task:<id> is done: reopen it first` (BadValue). When another program changes the tasks between
  the look-up and the change, the command checks what it changed: a wrong one is put back and the right one changed, or, when it cannot be, the command
  is refused with that task changed, `task:<other> was changed instead of task:<id>, and could not be put back (<why>)` (BadValue). Example: a task is finished and another added since carries the number it had; finishing the first again leaves the other open.
- **AC129d** `test`: `pinax task reopen ID` makes a finished task open again as it was before it was finished, prints `reopened task:<id> <text>`, and keeps every other
  change to any task, those made since included. One that is open is said so, exit 0; one changed since it was finished is
  refused, `task:<id> changed since it was finished` (BadValue).
- **AC129e** `test`: `pinax task set ID` takes the flags of `add` and `--untag T`…, `none` clearing `--due`, `--page` or `--with`, and prints `changed task:<id> <text>`.
  `--with` replaces the person it was with, `--owed` and `--waiting` each other. No flag is refused (MissingArgument), and the text cannot be changed (D-045).

- **Size**: M: a declared bundle, the life of one task: adding, finding, finishing, reopening and changing one, bound by the one outside program and the one
  look-up by permanent id they all stand on. Any of them could be reverted alone; none is worth a build alone.
- **Risk**: medium: it changes the person's tasks, outside the store, each change one that can be reverted.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs` passes, then `scripts/dev check`
- **Contexts**: Promises; Views; dstask adapter; Command line (composition root)
- **Commands**: `pinax task`

### ST130: The last two places that send a person to the task program

A renamed person's tasks follow them, and tasks reach the person's other machine, both through `pinax`. A declared bundle: these are the two
things left for which one still runs the task program by hand.

- **AC130a** `test`: `pinax mv` of a person or a series with no tag of its own, whose stem the move changes, puts the new stem's tag in place of the old one on each open
  task that carries it, once the move is written, and prints `<n> task(s) now tagged +<new>` where it printed lines to be run; none, nothing.
- **AC130b** `test`: a move never waits on the tasks: when they cannot be read or one cannot be changed, the move stands, exit 0, and stderr says
  `note: <n> task(s) still tagged +<old> (<why>)`, or `tasks tagged +<old> could not be read (<why>)`, then how to finish: `pinax task list --tag <old>`, and for each
  `pinax task set <id> --untag <old> --tag <new>`. With tasks off or no repository, nothing.
- **AC130c** `test`: `pinax task sync` exchanges the tasks with the remote their repository has and prints `tasks synced`; no other command of Pinax does, and its help says that tasks leave
  this machine unencrypted. No remote is refused with how to set one, and a conflict with where it stands and how to settle it, exit 1 (BadValue each); no
  task is lost in either. `tasks.timeout_seconds` is not its limit: it is stopped after two minutes, `tasks not synced: the remote took more than 120 s: run it again`
  (BadValue), and running it again after that, or after an interruption at any point, goes on from where it stood.
- **AC130d** `test`: the manual says what `pinax mv` does with tasks now, in place of the lines it told an agent to run.

- **Size**: S: two small outcomes over what `pinax task` already does.
- **Risk**: medium: `task sync` sends the tasks, which are not encrypted, to another machine and merges what others wrote, and neither is undone by one revert.
- **Status**: done
- **Depends on**: ST129
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs tests/tests/dstask.rs tests/tests/neutral.rs tests/tests/manual.rs` passes, then `scripts/dev check`
- **Contexts**: Promises; Store lifecycle (manual and versions); dstask adapter; Command line (composition root)
- **Commands**: `pinax task`, `pinax mv`

### ST156: Tasks are kept in the store

Tasks are kept in the store's repository, encrypted, on a branch of their own, and those dstask kept are brought in. A declared bundle: once Pinax reads its own
tasks, those kept before are out of sight until they are brought over. A small third rides with them, in the same command: a task's text can be changed and a task has notes, since those it brings in have some. D-060 says why Pinax keeps them itself, and why there.

- **AC156a** `test`: `pinax task`, the day, health, the review, `pinax meet`, `pinax perf`, a capture's `item`, `pinax mv` and the web app read and change the tasks of the store they work on, and no command runs dstask. What
  they print, refuse and give as JSON is as before, but where a criterion here says otherwise. Nothing printed sends anyone to dstask: the remedy of tasks nobody's page has the tag of is `pinax task set <id> --untag <old> --tag <new>`; a store that never had a task has none, which is no state to report; and
  tasks that cannot be read are `tasks unavailable: <why>`, naming the file, with how to put it back. A task's id stays its permanent id.
- **AC156b** `test`: the tasks are on the branch `pinax-tasks`, which shares no commit with the store's own: `open/<permanent id>.toml` for each open task and `done/<permanent id>.toml` for each finished one, whose format the glossary holds. Finishing moves
  the file and reopening moves it back. The branch is checked out in a folder inside the repository's own directory, which Pinax makes when it needs it, with the store's `.gitattributes` in it, and where nothing that lists the store's files meets it. Each task is encrypted on the branch. No file's name and no commit's message says a word of a task, a person or a page, since those are not encrypted.
- **AC156c** `test`: a change of a task is one commit on that branch under a message Pinax generates. The store's checked-out files, what is staged there and its own branch are as they were. A change
  that cannot be committed changes nothing and says why, exit 1; one that finds git's lock taken says to run it again, as a page's does.
- **AC156d** `test`: `pinax task set <id> --text TEXT` changes what a task says, by the rules `add` has for a text. `--note TEXT`, of `add` and of `set`, writes its notes, several lines if need be, in place of those it had; an empty one takes them away. `pinax task show <id>` prints the line
  `list` prints for it, then `open`, `started`, `stopped` or `done <date>`, `created <date>`, each field an import brought, `<name>: <value>`, and after an empty line its notes. `--json` is the contract `pinax.task/1`: the head and `task`, what `pinax.tasks/1` gives of one, with `state`, `created`, `done`, `fields` and `notes`. Notes are
  shown there and nowhere else, and no other output or contract says a task has any.
- **AC156e** `test`: `reopen` moves a finished task back among the open ones, as started or stopped as it was when it was finished, and an imported one as open; no finished task is refused. A finished one cannot be changed otherwise, as now, so `changed since it was finished` is said only by the app's `Undo`, of a task reopened and finished again.
- **AC156f** `test`: a change is sent once made, as any commit of the store is, after the same look at what would leave in the clear; when that look stops a task, the way back it prints is for the tasks' branch and leaves the store's own alone, and the change is made again with `pinax task`. A change that was not sent says so. `pinax health` tells of it as `<n> unpushed task change(s)` in the detail of its `ahead`, with the remedy `git -C <store> push origin pinax-tasks`; the next change of a task sends it as well. A new clone, once unlocked, has the tasks with nothing to set up.
- **AC156g** `test`: `pinax encrypt --lock` takes the folder and its key away. While the store is locked, the day and health say of the tasks what they say of the store and count none, and `pinax task` is refused, or unlocks first, as a page reader or a writer is. Unlocked again, the tasks are as they were. `pinax task` in a store that is not encrypted lists none, and a change is refused as any writer is there.
- **AC156h** `test`: a page open in the web app shows a change of a task, made there or by any command, without being loaded again.
- **AC156i** `test`: `pinax task import <folder>` brings in every task of a dstask repository, open and finished, by reading its files: dstask need not be installed, and nothing there is changed. A task dstask holds in any state but resolved is open, with that state among its fields when Pinax has no such one. Ids, texts, tags, projects, states and dates are kept, and
  so are notes, priority, subtasks and any other field dstask holds, under names of their own. It is one commit, and prints `imported <n> task(s), <m> already here`. A task already in the store is left as it is, so running it again adds only what is new. A file
  it cannot read is named and nothing is imported, exit 1.
- **AC156j** `test`: `pinax task sync` is gone, refused as any unknown command.
- **AC156l** `check`: the code and the crates the sync alone needed are gone, the binary holds no path of dstask, and no check asks for one.
- **AC156k** `doc`: the manual and the skill say where tasks are, that they are encrypted and travel with the store, that `pinax task` alone changes them, with no line left that runs dstask or names where it keeps them, and how dstask's are brought in. A task's text still says what and never a judgment, nor a sensitive page's name, now because the day, a notice and the app show it where anyone may look; what more there is to say goes in its notes, which are encrypted and shown by `pinax task show` alone.

Not built, since a store is written on one machine (AGENTS.md, "Who it is for"; 2026-12-25): a way through a task changed on two machines, a count or a remedy of its own for one, and a look at each commit for a task in the clear, which the look before a push replaced (D-067).

- **Size**: M: one purpose, tasks that Pinax keeps. The lock, the key, the sending and the look before it each learn of one thing, a second checkout that holds no page, and left out of any of them tasks would be readable in a locked store, unreadable in a new clone, or unsent. Text, notes and `show` could follow, but work on the file this story
  shapes and would pay a build of their own for three flags and a print. Most of the other contexts only read tasks from where they are now, which their tests of today hold.
- **Risk**: high: it adds a checkout that holds plain text to what a lock must take away, commits and sends on a second branch, and brings in tasks that are kept nowhere else.
- **Status**: done
- **Depends on**: ST130, ST146, ST162
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs tests/tests/day_tasks.rs tests/tests/health.rs tests/tests/review.rs tests/tests/meet.rs tests/tests/perf.rs tests/tests/capture.rs tests/tests/encrypt.rs tests/tests/unlock.rs tests/tests/clone.rs tests/tests/dstask.rs tests/tests/neutral.rs tests/tests/notify.rs tests/tests/hook_post_commit.rs tests/tests/push_rules.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/web_change.rs tests/tests/web_live.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Kernel; Gate; Encryption; Commits; Attention (day, health, review); Capture; Promises; Store lifecycle (manual and versions); Meetings and reviews; Views; Web; File system adapter; git adapter; git-crypt adapter; dstask adapter; process toolkit; Command line (composition root); Build and verification
- **Design**: none: no screen looks different; the tasks on it come from elsewhere.
- **Commands**: `pinax task`, `pinax mv`, `pinax day`, `pinax health`, `pinax review`, `pinax meet`, `pinax perf`, `pinax capture`, `pinax encrypt`, `pinax web`

### ST131: Tasks are called tasks everywhere, and dstask is gone

What a person or an agent reads and writes about tasks says task, agents are told of `pinax task` alone, and nothing of Pinax installs, runs, configures or stands in for dstask. What is left of it is `pinax task import`, which reads its files. The context that keeps tasks takes their name.

- **AC131a** `test`: the field `dstask_tag` is `task_tag`, `--dstask-tag` is `--task-tag` and `--no-dstask` is `--no-tasks`; the old flags are
  refused as any unknown one is.
- **AC131b** `test`: `pinax sync` renames the field in each page that holds it, every other byte kept, a step `rename   dstask_tag → task_tag in <path>` for each in the
  plan and in `--dry-run`. Person pages go first, in a commit of their own, `pinax sync: the person pages' task tag (v<a> → v23)` with the mechanical trailer, printed `committed <n> person page(s)`,
  since the gate refuses a person page beside a page about them; the rest, and the log's one entry, go in the sync's commit as now. With no person page to rename there
  is one commit. When the second is refused the first stands and is named, `the store is as it was but for the person pages' commit <short id>`, and running `pinax sync` again finishes. Example: a person and their 1:1 series that both hold the field are synced in two commits, both through the gate.
- **AC131c** `test`: until a page is synced its old field is read as the new one, and `pinax check` warns with the page and `pinax sync`.
- **AC131d** `test`: `task:<id>` is the reference in all that Pinax writes and prints. `dstask:<id>` names the same task wherever one is read: a page's text or
  `links`, an evidence line, a capture's `item`, `--item`. None is rewritten.
- **AC131e** `test`: the day, health, the review, a meeting's promises, the performance review and the hooks' lines say `tasks` where they said the
  program's name, in text, tokens and JSON keys (`dstask` is `tasks`, `dstask_unmatched` is `tasks_unmatched`, `dstask_open` is `tasks_open`); each contract whose
  keys or tokens change takes its next version. A task's `id` is its whole permanent id in every contract, in place of `uuid` and of the number that was `id`,
  and the review's text shows `task:<id>` where it showed the number.
- **AC131f** `test`: the manual and the skill a store and a machine get tell agents to use `pinax task` for all of it and hold dstask's
  name nowhere but where they say how its tasks are brought in, nor do any setting's help, the row `pinax config --page` prints for a person's or a series' tag, the
  other files `pinax init` writes, or the text `pinax new` starts a page with.
- **AC131g** `check`: the declaration holds nothing of dstask but what reads its files for the import.
- **AC131h** `check`: the package, the module and the dev shell install no dstask, CI downloads none and its pin is gone, and the tests have neither it nor a stand-in for it.
- **AC131i** `test`: `tasks.timeout_seconds` is a name that is no setting, ignored with the warning such names have and refusing no commit. `DSTASK_GIT_REPO`, `PINAX_DSTASK` and `PINAX_TASK_SYNC_TIMEOUT` change nothing.
- **AC131j** `doc`: the glossary, the README and AGENTS.md name dstask only where they say what an old reference, an old field and the import are.
- **AC131k** `check`: the declaration holds a context Tasks that owns what Promises owned, with the same surface, readers and port, and no context Promises; the glossary names Tasks as
  the owner of each term it gives to Promises.

- **Size**: M: one purpose, no trace left of the program that kept the tasks: its name in what people and agents read, what installs and runs it, and the old name of the context. Many contexts are named, but
  each changes by a word or a deletion, and only the sync and the check gain behaviour.
- **Risk**: high: it renames a field in every store and a key in the contracts agents read, gives the sync a second commit, and works in the gate.
- **Status**: done
- **Depends on**: ST156
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs tests/tests/sync.rs tests/tests/check.rs tests/tests/day_tasks.rs tests/tests/new.rs tests/tests/set.rs tests/tests/health.rs tests/tests/review.rs tests/tests/meet.rs tests/tests/perf.rs tests/tests/capture.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/config_page.rs tests/tests/series_shape.rs tests/tests/day_state.rs tests/tests/init.rs tests/tests/config_check.rs tests/tests/fields.rs tests/tests/channel.rs tests/tests/archcheck.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Kernel; Pages; Links; Gate; Attention (day, health, review); Configuration; Capture; Tasks; Store lifecycle (manual and versions); Meetings and reviews; Views; git adapter; dstask adapter; Command line (composition root); Build and verification
- **Commands**: `pinax sync`, `pinax check`, `pinax day`, `pinax health`, `pinax review`, `pinax meet`, `pinax perf`, `pinax new`, `pinax set`, `pinax capture`, `pinax config`, `pinax init`

### ST182: The import of dstask's tasks and the old field's name are deleted

`pinax task import` and the renaming of `dstask_tag` serve one move, made once in each store. Once every store has made it, nothing needs them, and each change of the sync, the check, the gate, the tasks and the declaration would go on carrying them. This story takes the place of P95 (P99). Every machine has run `pinax sync` and then `pinax task import` (said on 2026-12-26).

One fix rides with it, in a commit of its own (`Fixes-story: ST135`) and with no criterion: the walk of `Find a page` over a store locked while its box is open failed a CI run with nothing it reads changed, since it goes on at a line an earlier letter's answer shows already. It rides because this is the next build, and any build may meet it.

- **AC182a** `test`: `pinax task import` is no command, and the manual, the skill, the help and the README do not speak of it.
- **AC182b** `test`: `dstask_tag` is a key like any other that is no field: it is not read as `task_tag`, `pinax check` and the gate say of it what they say of any near miss, `did you mean 'task_tag'`, and `pinax sync` renames nothing and makes one commit.
- **AC182c** `test`: what a store's history and pages already hold is read as today. A push whose commits hold `pinax sync: the person pages' task tag (v<a> → v<b>)` is not refused for it. `dstask:<id>` names its task wherever one is read. The old lines in a meeting's and an evidence page's generated blocks are still told from a person's own.
- **AC182d** `check`: the declaration holds nothing of dstask, and no code reads a dstask repository.
- **AC182e** `doc`: a decision record says so and amends D-042, D-045, D-060 and D-068 where they keep the import and the old name; the glossary and this epic's own "When it is done" and AC2 follow.

- **Design**: none: no screen changes.
- **Size**: S: deletions, and the one commit the sync goes back to.
- **Risk**: high: it works in the sync, the check and the gate, and a store that has not made the move would have its tags refused.
- **Status**: done
- **Depends on**: ST131
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs tests/tests/dstask.rs tests/tests/sync.rs tests/tests/check.rs tests/tests/set.rs tests/tests/day_tasks.rs tests/tests/meet.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/archcheck.rs tests/tests/web_find.rs tests/tests/web_meeting.rs tests/tests/web_reviews.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Gate; Tasks; Store lifecycle (manual and versions); dstask adapter; Command line (composition root); Build and verification
- **Commands**: `pinax task`, `pinax sync`, `pinax check`

### ST261: Tasks are files of the store, and their branch goes

Who keeps tasks has them beside their pages, in one history, and nothing of them is kept apart.

Since D-060 the tasks have a branch of their own, checked out in a folder inside the repository's own directory, with a copy of the key. That second checkout has to be made, locked, unlocked and sent by itself, and ST248 is a fault of it: tasks that could not be read after an unlock. Here the tasks become ordinary files of the store, in the format they have, and the branch, its folder and what served them alone are deleted. A task's text, its commands, its contracts and its screens stay as they are.

- **AC261a** `test`: a task is `tasks/open/<permanent id>.toml` in the store, and `tasks/done/<permanent id>.toml` once it is finished, encrypted as a page is. Every command and screen that reads or changes tasks prints and shows what it does today.
- **AC261b** `test`: a change of a task, in a terminal and in the app, is committed at once, alone, with the message it has today, and is sent as any commit of the store is. What else is changed or staged in the store stays as it was. Example: with a page half written and another one staged, `pinax task done <id>` makes one commit of that task's files, and the two pages are as before.
- **AC261c** `test`: a task's file is no page: it is in no list of pages, no index, no `What changed`, no activity of a page and no search, and it makes no line of the log, as today.
- **AC261d** `test`: the store's format is 24. `pinax sync` on a store of 23 moves the tasks there are, open and finished, with the bytes they have, and the stamp, in one commit. Until then what reads or changes tasks says that they wait to be moved, names `pinax sync` and changes nothing. A store with no tasks is stamped alone.
- **AC261e** `test`: before the move is committed each task is there once, with the bytes it had. When one is not, when the store's own `tasks` folder holds anything already, when the branch here and on `origin` cannot be joined, or when git refuses the commit, nothing is changed, the tasks are where they were, and what stopped it is said.
- **AC261f** `test`: once the move is committed the folder in the repository's own directory, its key and the local branch `pinax-tasks` are gone. The branch on `origin` is deleted by a `pinax sync` that finds the move's commit on `origin`, the same one or a later one, and never before. When `origin` cannot be reached it is left, and the next sync does it.
- **AC261g** `test`: a clone of a store that was moved elsewhere loses its own folder, key and local branch at its next `pinax sync`. When that branch, or `origin`'s, holds changes that the move did not have, the sync says how many and the command that shows them, and leaves that branch.
- **AC261h** `test`: a lock leaves no task readable, and after an unlock the tasks are readable by the open page, with nothing done to it, and by `pinax day`, whenever in the unlock they were asked for.
- **AC261i** `test`: `pinax health` counts the commits not sent once, a task's among them.
- **AC261j** `doc`: the manual, the site and the glossary say where tasks are, and name the branch only where the move is told.

What it changes of what landed: ST156's branch, folder and key, and the push of its own; the second count of ST156 in `pinax health`; the way back of a task in the clear, which becomes that of any file. ST248 is dropped, its fault being AC261h. The stamp of 24 is what makes a Pinax of before refuse to commit there, as it refuses any newer store today.

- **Agreed**: 2026-12-30, tasks are ordinary files of the store, moved by Pinax itself, and the branch and its folder are removed
- **Design**: none: every screen shows what it shows today
- **Size**: M: one thing, where a task's file is, with the move of what there is. The move and the new place cannot land apart: either alone would leave tasks nobody reads.
- **Risk**: high: it moves every task a person has, deletes a branch on the remote, and changes what a lock does and what is committed.
- **Status**: done
- **Build**: 2026-12-30
- **Depends on**: ST156
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs tests/tests/sync.rs tests/tests/encrypt.rs tests/tests/unlock.rs tests/tests/health.rs tests/tests/clone.rs tests/tests/version_stamp.rs tests/tests/find.rs tests/tests/reindex.rs tests/tests/asks_changed.rs tests/tests/asks_change_tasks.rs tests/tests/web_live.rs` passes, then `scripts/dev check`
- **Contexts**: Encryption; Commits; Attention (day, health, review); Tasks; Store lifecycle (manual and versions); Web; git adapter; Command line (composition root); Site
- **Commands**: `pinax task`, `pinax sync`, `pinax health`

### ST279: The move of the tasks out of their branch is deleted

What each store needed once is no longer carried by every change of the sync, the lock and the tasks.

ST261 made tasks files of the store, and `pinax sync` moves there what a store of format 23 had on a branch. Every store in use was synced by 2026-12-31, and the releases from 0.7.0 to 0.8.0 make the move. So the move goes, with all that served it alone: the reading of the branch, and what is counted and said of what another computer had not sent. One thing of it stays, since a locked store is shut: the lock still takes away the folder the tasks were in.

- **AC279a** `test`: `pinax sync`, with `--dry-run` and from the app's page too, on a store of format 23 changes nothing and exits as a store of 22 does today (VersionSkew), saying `pinax: store is v23, and pinax sync starts at v24: sync it once with Pinax 0.8.0`. An older store, which 0.8.0 does not take either, is told the first half alone, with its own number.
- **AC279e** `test`: on a store of 23 what reads or changes tasks, the day and the review among it, still says that they are unavailable and changes nothing, never that there are none: `tasks unavailable: store is v23: sync it once with Pinax 0.8.0`. `pinax version --stamp` refuses there with the same remedy.
- **AC279g** `test`: whatever else says of a store below 24 that `pinax sync` is to be run (`pinax health`, the day, `pinax check` and the app's page) gives the remedy the sync gives there, and the page has no `Sync…` for it. Nothing sends a person to a sync that refuses.
- **AC279f** `test`: where the folder the tasks were in is still there, `pinax encrypt --lock` takes it away with its key, as today, and no task is readable after it.
- **AC279b** `test`: on a store of 24 every command and screen prints and shows what it does today, and `pinax sync` neither asks `origin` for the branch `pinax-tasks` nor names it.
- **AC279c** `test`: what a store's history holds is read as today: a push whose commits hold the move and its message is not refused for it.
- **AC279d** `doc`: D-098 says that the move is gone and since when, D-060 that nothing reads its branch any more, and D-042 what is left of the folder the tasks were in: that the lock removes it; the glossary, the manual and the site no longer tell of the move, and say what a store of 23 meets.

What it gives up: a store, or a copy of one, that was not synced since 0.7.0 has to be synced once by 0.8.0 first. One that was never stamped, or a copy that still holds tasks on the branch, is no longer told so: the branch stays in git as it is, unread.

What it changes of what landed: AC261d, AC261e, AC261f and AC261g go, with their tests, and the day's words of AC268g for tasks that wait become those of AC279e. The skill, which names the oldest store a sync takes, names 24.

- **Agreed**: proposal: P135
- **Design**: none: no screen changes but by the words of one refusal
- **Size**: S: deletions, and the format a sync begins at.
- **Risk**: high: it works in the sync, the lock and the git adapter.
- **Status**: open
- **Depends on**: ST261
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sync.rs tests/tests/version_stamp.rs tests/tests/task.rs tests/tests/encrypt.rs tests/tests/meet.rs tests/tests/perf.rs tests/tests/review.rs tests/tests/asks_change_tasks.rs tests/tests/asks_computer.rs tests/tests/asks_day.rs tests/tests/skill.rs tests/tests/health.rs tests/tests/check.rs` passes, then `scripts/dev check`
- **Contexts**: Kernel; Encryption; Attention (day, health, review); Tasks; Store lifecycle (manual and versions); Web; git adapter; Command line (composition root); Site
- **Commands**: `pinax sync`, `pinax task`, `pinax version`, `pinax health`, `pinax check`, `pinax day`, `pinax encrypt`
