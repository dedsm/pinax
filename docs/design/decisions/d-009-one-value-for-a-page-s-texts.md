---
status: accepted, amended by D-082 (the dates of activity take a page's working copy from the run's one reading)
date: 2026-12-19
---

# D-009: One value for a page's texts, built by Links' blanking; the Gate weighs milestones

## Context

The lints of what the author wrote (Pages' state lint and milestone reader) read a page in three forms: as written
(for a line's marks: `~~`, `<!-- state-ok -->`), with its generated regions blanked (for a milestone's words), and
with its verbatim spans blanked too (where a rule matches). Generated regions and verbatim spans are Links' facts
(D-008). Since E10 the Gate built the blanked forms itself, from Links' `region`, and chose which form each rule got;
it chose wrong once, and ST10's 2edd885 fixed a milestone reading words from text brain blanks first.

ST16 brings the commit gate: the same rules over the staged tree, judging the lines a commit adds. A second caller
picking forms per rule would be a second place to choose wrong. The milestone rule also worded its findings as
warnings, while under `--staged` a near miss on an added line is an error and one already committed a warning
(brain.py 3229–3244): how much a milestone weighs depends on the tree, which is the Gate's to decide, as it already
decides for the state lint's readings.

## Decision

- **Pages holds the value** `texts::PageTexts`: the text as written, its generated regions blanked, and its verbatim
  spans blanked too, each line kept. The state lint (`readings`) and the milestone reader (`scan`, `near_misses`) take
  it as one argument.
- **Links builds it**, in one place: `blanking::texts`, from its own `region::blank` and `verbatim::lintable`. Links
  reads Pages' `texts`; `region::authored` is gone.
- **The Gate reads `blanking`** (no longer `region`), and passes the value it builds in both trees, never building one
  itself (it does not read Pages' `texts`); `q` builds it the same way for its milestones.
- **The Gate weighs milestones.** Milestones hands back its near misses (`NearMiss`, as the state lint hands back
  `Reading`s), each with `finding(path, severity)`; the working tree's check makes them warnings, the staged check an
  error on a line the commit adds and a warning elsewhere.

- **The git adapter's staged reads use the file system twice more**, declared in its `uses`: the working copy of a
  page the commit leaves unchanged is read instead of decrypting its blob, when git lists no difference before and
  after the read (brain's `_staged_texts`), when it is a regular file, and the git directories are resolved to match
  a commit hook's repository against the store's, whose GIT_INDEX_FILE is then kept.
- **The store version's verdicts on a commit stay the Store lifecycle context's** (`skew`), worded there; the root
  hands their words to the Gate, which makes them errors of its own rule and orders them in its verdict, as it does
  for an unreadable staged tree.

## Rejected

- **Each caller blanking for itself.** It is what E10 did and what ST10 had to fix; the staged gate would have doubled
  it.
- **`PageTexts` in Links.** The rules that take it are Pages', and Pages may not read Links (Links reads Pages): the
  value would have had to cross the boundary the wrong way.
- **Milestones wording its own severity from a flag.** A `staged: bool` in a Pages rule would put the gate's policy
  in the rule's owner; the state lint already left it to the Gate.

## Costs

Links now reads one more Pages module (`texts`); the Gate reads as many modules of each as before, `blanking` in place
of `region`. A rule that needs another form of the
text changes the value, and with it every caller's build.

## Reversal

If a lint came to need a form only one caller can build (say, the staged diff's own hunks), the value would grow a
constructor of the Gate's, or the rules would go back to taking strings, with a check that each caller builds them
from `blanking`.
