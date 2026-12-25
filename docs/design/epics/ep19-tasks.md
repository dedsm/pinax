# EP19: Tasks are Pinax's own

## When it is done

A person or an agent adds, finds, changes and finishes tasks through `pinax` alone, and nothing they read or write says which
program keeps them (D-045).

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

### ST131: Nothing outside the task domain names its program

What a person or an agent reads and writes about tasks says task, and agents are told of `pinax task` alone.

- **AC131a** `test`: the field `dstask_tag` is `task_tag`, `--dstask-tag` is `--task-tag` and `--no-dstask` is `--no-tasks`; the old flags are
  refused as any unknown one is.
- **AC131b** `test`: `pinax sync` renames the field in each page that holds it, every other byte kept, a step `rename   dstask_tag → task_tag in <path>` for each in the
  plan and in `--dry-run`. Person pages go first, in a commit of their own, `pinax sync: the person pages' task tag (v<a> → v23)` with the mechanical trailer, printed `committed <n> person page(s)`,
  since the gate refuses a person page beside a page about them; the rest, and the log's one entry, go in the sync's commit as now. With no person page to rename there
  is one commit. When the second is refused the first stands: `the store is as it was` then reads `the store is as it was but for the person pages' commit <short id>`, and
  running `pinax sync` again finishes. Example: a person and their 1:1 series that both hold the field are synced in two commits, both through the gate.
- **AC131c** `test`: until a page is synced its old field is read as the new one, and `pinax check` warns with the page and `pinax sync`. A page that holds both is an error.
- **AC131d** `test`: `task:<id>` is the reference in all that Pinax writes and prints. `dstask:<id>` names the same task wherever one is read: a page's text or
  `links`, an evidence line, a capture's `item`, `--item`. None is rewritten.
- **AC131e** `test`: the day, health, the review, a meeting's promises, the performance review and the hooks' lines say `tasks` where they said the
  program's name, in text, tokens and JSON keys (`dstask` is `tasks`, `dstask_unmatched` is `tasks_unmatched`, `dstask_open` is `tasks_open`); each contract whose
  keys or tokens change takes its next version. A task's `id` is its whole permanent id in every contract, in place of `uuid` and of the number that was `id`,
  and the review's text shows `task:<id>` where it showed the number.
- **AC131f** `test`: the manual and the skill a store and a machine get tell agents to use `pinax task` for all of it and hold the
  program's name nowhere, nor do any setting's help, the row `pinax config --page` prints for a person's or a series' tag, the
  other files `pinax init` writes, or the text `pinax new` starts a page with. That tasks are not encrypted, and so hold what and never a judgment, stays.
- **AC131g** `doc`: the glossary names the program in its Tools entry, and where it says what the old reference and the old field are.

- **Size**: M: one outcome, a name gone from the published language; half of it would leave two words for one thing. Many contexts are named, but one
  rule changes in each, the word, and only the sync and the check gain behaviour.
- **Risk**: high: it renames a field in every store and a key in the contracts agents read, gives the sync a second commit, and works in the gate.
- **Status**: open
- **Depends on**: ST130
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs tests/tests/sync.rs tests/tests/check.rs tests/tests/day_tasks.rs tests/tests/new.rs tests/tests/set.rs tests/tests/health.rs tests/tests/review.rs tests/tests/meet.rs tests/tests/perf.rs tests/tests/capture.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/config_page.rs tests/tests/series_shape.rs tests/tests/day_state.rs tests/tests/init.rs` passes, then `scripts/dev check`
- **Contexts**: Kernel; Pages; Links; Gate; Attention (day, health, review); Configuration; Capture; Promises; Store lifecycle (manual and versions); Meetings and reviews; Views; dstask adapter; Command line (composition root); Build and verification
- **Commands**: `pinax sync`, `pinax check`, `pinax day`, `pinax health`, `pinax review`, `pinax meet`, `pinax perf`, `pinax new`, `pinax set`, `pinax capture`, `pinax config`, `pinax init`

### ST132: The context of tasks is named Tasks

The declaration, its crate and what reads it say Tasks where they said Promises, so the map says what D-045 decided.

- **AC132a** `check`: the declaration holds a context Tasks that owns what Promises owned, with the same surface, readers and port, and no context Promises; the glossary names Tasks as
  the owner of each term it gives to Promises.

- **Size**: XS: one name.
- **Risk**: medium: it changes the declaration, by a name alone.
- **Status**: open
- **Depends on**: ST131
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/task.rs tests/tests/archcheck.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Promises; Meetings and reviews; Views; dstask adapter; Command line (composition root)
- **Refactor**: every command's output and every contract is kept; the name Promises goes from the declaration and the code, but for a meeting's Promises list, which is a word of its own.
