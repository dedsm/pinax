---
status: superseded by D-024 (its computed Read list; its declared Contexts stand)
date: 2026-12-19
---

# D-010: An epic declares the contexts it works in, and the brief computes what the builder reads

## Context

Every epic lists its **Files**, "every file the epic adds or changes" (the stories index's Format), written when the
epic is, often weeks before its build. The loop reads them in four places: the brief's fact sheet per domain and the
contexts it reports beside the size (E49, E50), the glossary gap (AGENTS.md rule 7: published-part paths in the Files
and no glossary, E48 and D-005), the risk triggers the Files' paths raise, facts beside the declared call (D-007),
and the reviewers those paths call before any code exists. E62 (landed in 6f34c49) adds a fifth: the builder's facts
file prints each listed file's current text.

The lists do not hold. The S4 retro's P24 (2026-12-16) counted, for each build to E08, the paths its commits changed outside its
Files, story files and fixtures aside: E03 3, E05 10, E54 6, E41 13, E08 12; E04 is the one product build that matched.
The same count for S5 gives E09 20, E10 16, E53 3, E11 4 and E43 5, and in each of the five a path its list named
(`crates/pinax-cli/src/root.rs`) was never changed; over the fourteen product builds from E01 to E43, thirteen changed
files their lists left out (the paths of the commits carrying each epic's `Epic:` trailer, against its story's Files
at the parent of its first commit). The builds that missed the most were among the most expensive: E09 missed 20
($32.09), E10 16 ($20.48), E41 14 ($28.85; P24 counted 13), E08 12 ($32.42) and E05 10 ($14.03), where the five reported builds that
missed five or fewer (E03, E04, E53, E11, E43) cost $2.98 to $12.42 (each build's report); and E08's misses, not its list, set its
floor at high. Files also move between
drafting and building: E10 created a file E11's list said E11 would add, and E43 moved page resolution out of where
later lists expect it. A list of files to change is a prediction, and once in the brief it reads as an instruction:
it says where the code lands, which is the architecture declaration's job and the builder's judgement, and it can
steer the builder into a module the code no longer has. P24 proposed to measure the misses: it would have kept the
lists and added a report of how wrong they are.

What the builder needs before it writes is to read: the crate roots and ports of the contexts the epic works in, the
files that hold their published language, the command it extends and its glossary section, the brain.py lines it
ports. All of that is known when the build starts, from `origin/main` and the declaration, and none of it needs a
guess made weeks before. The tooling context (Build and verification) is the exception: it has no crate, no ports
and no published parts, so the loop's own epics and the tools' would get nothing from it, though the files they extend
(the loop's scripts, the story reader) are as known as a crate root.

## Decision

David's decision of 2026-12-19. He accepted this record on 2026-12-19, when he decided that epics stop listing the
files they will change.

- **An epic declares design-level facts only.** The Files field goes. Each open epic carries `- **Contexts**: <name>;
  <name>…`: the runtime contexts of the declaration it works in (each with a crate), by their declared names, separated
  by semicolons (a name may hold a comma). Acceptance tests and Documentation are every epic's and are not named; Build
  and verification is named when the epic changes the loop, the story reader, archcheck, the dev commands, Nix or CI,
  never for a dependency alone. The commands the epic adds or extends come from its optional ``- **Commands**: `pinax
  <verb>`, …`` line, never from its prose. Anything a Files entry said beyond its path that the spec needs (a harness
  helper, a fixture, a library, a crate's own tests, a Nix input) is said in the epic's prose. Done epics keep their
  Files as history.
- **The brief computes a Read list when the build starts.** From `origin/main`, deterministically: for each declared
  context, its crate root, the file declaring each port the declaration gives it (wherever the port's `defined_in`
  places it) and the files of its published parts; for each command on the epic's Commands line, the verb's module under
  `crates/pinax-cli/src/cmd/` when it has one (a helper module such as `json.rs` is never a command) and its glossary
  text: the verb's entry in the Command-line surface and the paragraphs naming it; the brain.py lines its `Ports
  (brain.py lines):` cite. Each is given only if it exists at `origin/main`, bounded as E62 bounds the facts file, and
  E62's facts file prints this list in place of the Files' text. The list says what to read, never what to change, and
  it is never stale, since it is computed from the tree it describes.
- **An epic may name files worth reading.** An optional `- **Read**: `path` — why; `path` — why…` line names existing
  files worth reading as context, each with its reason: the loop scripts a loop epic extends, a module a command
  shares. It says what to read, never what to change: nothing holds the build to change a file it names or to leave
  one alone, and it never names a file that does not exist yet. The brief prints them
  with the computed list, under the same bound, and refuses the epic as not ready when a Read path does not exist at
  `origin/main`, so an entry gone stale is caught when the build starts, not trusted.
- **Risk before the code is the declared call alone.** The Risk with its reason (D-007) sets what runs before the
  code; the brief no longer computes triggers from a list of paths to set beside it. Once code exists, the diff's
  paths set the floor and call the reviewers they call, as they already do.
- **A story's own Contexts are its declaration, which a floor may read.** David's decision of 2026-12-21: the brief
  refuses a story declared below high whose Contexts name a context whose crate a high row of the risk table holds
  whole, as it refuses one that creates a crate below the level the generated `clippy.toml` raises. Three stories
  declared medium were re-rated high from their code, each because its diff reached a crate such a row holds whole,
  and one of them named that crate in its own Contexts line. A Contexts line is not a prediction of the paths a
  story changes: a story's own Contexts are its declaration, which a floor may read, while no list of paths predicts
  a trigger before the code, and the brief still computes none.
- **The glossary gap is checked on the diff.** A changed file in a published part, in a change that leaves
  `docs/design/architecture/glossary.md` unchanged, is a gap the gate and the general reviewer's brief name. It is a
  fact for the reviewer, never a refusal: a refactor inside a published file changes no published word.
-  **The story reader holds the field to the declaration.** It returns `contexts`, `commands` and `read` in place of
  `files`, and an open epic with no Contexts, with a name the declaration does not hold, or still listing Files, is a
  problem of its story.
- **The size guideline that counts contexts reads the Contexts line.** The brief reports the declared contexts beside
  the size; the general reviewer is still given the contexts the diff reaches (D-007).
- **P24 is dropped**, superseded: there are no lists left to measure against the diff (`retro decide P24 --drop`,
  2026-12-19).

It lands in two steps, so no brief ever meets a story it cannot read. First a change to the specs, reviewed as
any is against the story format: every open epic gains its Contexts line, and a Read line where useful, and the words
its Files entries said beyond their paths move into its prose, while it keeps its Files list. The story reader on
`origin/main` ignores a field it does not know, so every brief still reads the Files as before. Then E65 (S16) teaches
the reader and the brief the new fields and, once they no longer read Files, removes the open epics' Files lines and
the Files rule from the stories index and the template.
E65 amends D-005 and D-007 where they rely on Files, each with a line pointing here: D-005's "the contexts an epic's
Files reach" (the table it derives also gives each context's crate and ports), and D-007's "the Files' triggers stay,
as facts beside the call" and its Reversal, "the Files' triggers return as the prediction", which can no longer
happen: a prediction that returns is computed from what the tree holds (see Reversal), never from a list of files.

## Rejected

- **Keep Files, and measure the misses (P24, now dropped).** It records how wrong the lists are without making them right, and
  keeps the instruction a list carries. Thirteen of fourteen product builds missed; the measure would confirm it
  every build and cost a field in every report.
- **Drop the list with nothing in its place.** The builder would open every file itself, the reads E62 removes
  (280 of the builder's 685 requests over ten builds only read facts, $1.74 a build, P16), and the brief would lose
  the contexts it reports beside the size and the declaration's crate roots and ports it can give for nothing.
- **A hand-written Read list in place of the computed one.** It is a prediction of the same kind, made at the same
  time, and goes stale as Files did when a file moves or a crate is split. What the builder should read follows from
  the contexts and commands, which the declaration and the tree already say. The optional Read line is kept narrow
  instead: it adds to the computed list, names files that exist (the brief refuses one that does not), and says why
  each is worth reading, so it can neither steer where the code lands nor go stale unseen.
- **Contexts named by their ids (`pages`, `cli`).** The ids are archcheck's keys; the names are what the stories, the
  glossary and the reviewers read. The reader checks either against the same table, so the readable one is kept.
- **Name every context a path falls in, Acceptance tests and Documentation included.** Every epic has black-box tests
  and most touch the glossary: the names would carry no information and inflate any count of contexts.

## Costs

E65 changes the story reader, the brief, the facts file, the gate, the review brief, the report and the tally, the
skills and the README, and archcheck's derived table gains each context's crate and ports (a change to archcheck, so
the architecture reviewer reads it). Converting the open epics moves each Files entry's words into prose by hand, once,
in a change to the specs of its own. Between that change and E65, every open epic carries both its Files and its
Contexts: the brief still reads only the Files, an epic written in that window is written with both, and the spec
reviewer holds the two to the same story format; E65's own loop tests, written against the Files, change in a commit
of their own.
A Contexts line is coarser than a list of files: a context's Read list is its crate root, ports and published files,
not the modules the epic will touch, so the builder still explores inside a crate (grep, ls), which E62 already leaves
to it. The brief's per-domain fact sheet covers the domains a context's paths reach, whole crates, where it covered
the files listed. The tally's trigger misses (S16's AC22) have no prediction left to compare from E65 on; the declared
risk against its re-rating (AC27) remains. A published file changed with no glossary change is now found after the
code, not before it; the reviewer sees it, and the builder learns it from the gate rather than the brief. The Read
line is hand-written, so it can still name a file that has moved: the brief then refuses the epic until a change to
the specs fixes the line, a build's delay rather than a wrong read; and the spec reviewer judges that each entry is a
file worth reading, not a prediction of what changes.

## Reversal

If, over ten builds after E65, builders read a context's Read list and still open most of the files a hand list would
have named before writing (the tally's reads per build do not fall, or rise), or the glossary gap found on the diff
misses published changes the Files-based gap caught, a list returns, computed from something the tree holds (the
modules a command reaches, say), never written ahead by hand.
