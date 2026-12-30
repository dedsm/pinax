// review-brief.mjs: each reviewer's brief. A script, so the reviewers get their facts first and the same facts every time
// (AC24).
import fs from 'node:fs'
import path from 'node:path'
import { againstLines, drawBoth, drawnOf, pictureLines } from './design.mjs'
import {
  LEVELS,
  SEVERE,
  SEVERITIES,
  SIZES,
  base,
  changeOf,
  classAt,
  declarationTable,
  fixNow,
  git,
  head,
  isSpec,
  matches,
  namedFor,
  now,
  projectDir,
  readJson,
  readLines,
  readerEffort,
  recordAt,
  recordsOf,
  redHeadIn,
  refuse,
  riskNow,
  sameChange,
  specChange,
  testsCommitOf,
  testsOnly,
  writeJson,
} from './lib.mjs'
import { calledAgain, calledBy, ciAt, commitIds, filesOf, findingsOf, fixedSince, heldAs, lastWith, latest, lowFixes, notedOf, openOf, pastFindings, readsOwed, rebasesOf, reratingOf, reviewRecords, roundOf, sentAt, state, touchesDocs, unreadOf } from './review-state.mjs'
import { addedTimeOf, builds, reports } from './tally.mjs'

// The contexts of the declaration the paths reach, by name, in the declaration's order.
export const contextsOf = (table, paths) =>
  (table?.contexts || []).filter((c) => paths.some((p) => matches(c.paths || [], p))).map((c) => c.name)

// The glossary gap, on the diff (AGENTS.md rule 7, D-010): each changed path in a published part of a context of the
// table, with the part's words and the context's name, when the change leaves the glossary unchanged; none when it
// changes the glossary. A fact for the reviewer, never a refusal: a refactor inside a published file changes no
// published word.
export const glossaryGap = (table, paths) => {
  if (!table?.glossary || paths.includes(table.glossary)) return []
  return paths.flatMap((p) =>
    (table.contexts || []).flatMap((c) =>
      (c.published || []).filter((row) => matches(row.paths || [], p)).map((row) => ({ path: p, what: row.what, context: c.name })),
    ),
  )
}
// The gap in words, each path with its part and context.
export const gapText = (gap) => gap.map((g) => `${g.path} (${g.what}, ${g.context})`).join(', ')
// A finding as a brief lists it: its answer's fix named by the commit that holds it now (AC95).
const findingLine = (root, list, f, noted) =>
  `- ${f.id} (${f.severity}) ${f.title} at ${f.where}${f.picture ? `, seen in ${f.picture}` : ''}: ${f.answer ? (f.answer.fixed ? `fixed in ${fixNow(root, list, f.answer) || `${f.answer.fixed}, which the branch no longer holds (stale)`}` : `answered: ${f.answer.rejected}`) : noted.includes(f) ? 'noted' : 'open'}`

// A reviewer's brief, written by the script from the story, its criteria, the records and the diff, never by the
// builder: the agent is told to read it and nothing else of the builder's.
// The general reviewer maps the criteria's clauses to their assertions only when no tests reviewer did (a refactor with no
// red, a change before D-028): MAPPED in its focus becomes UNMAPPED.
const MAPPED =
  '; the tests reviewer judged the tests red proved against the criteria, so judge that each test changed since still proves its criterion, by file and line, or name the criterion it no longer proves.'
const UNMAPPED =
  '. Then map each clause of each criterion below (its given, its when, its then and each and) to the assertion that proves it, by file and line, or mark it unproven.'
// What the spec and the general reviewers are both asked of what is built where a tool does the job, and of what is
// built for a case nobody meets (AGENTS.md rule 10 and "Who it is for").
const OWN_CODE =
  "A tool, a library or a feature of either turned down for a rare case passes only with a person's answer that names the case, dated, in the decision record. Without it, it is a high finding. A record written with the change is not that answer (AGENTS.md rule 10). Then ask what is there only for a case the use does not meet (AGENTS.md, \"Who it is for\"): each such thing is a finding."
const FOCUS = {
  general:
    `Correctness, acceptance, architecture and docs. Read the changed tests first: every test path changed since the red commit is listed below, a fixture and the harness among them, and a test changed after it needs a reason in its commit; the tests reviewer judged the tests red proved against the criteria, so judge that each test changed since still proves its criterion, by file and line, or name the criterion it no longer proves. Then the code: wrong behaviour, missed cases, broken error paths, tests that pass without proving the criterion. Then the architecture: AGENTS.md and the rules it imports, layers and adapters, one purpose per change. Then ask: what here does a tool, the standard library or a maintained crate already do? Code the diff adds that git, git-crypt, gpg, dstask, the standard library, a crate the workspace has or a maintained crate already does is a finding, unless the decision record cited where it is written says why none does the job: a rare case is no such reason without a person's answer (AGENTS.md rule 10). ${OWN_CODE} Name in \`own\` each thing the change adds of our own for a job a tool, a library or a feature of one does, with that tool and the reason it was not taken, whether a decision record says it or not, a finding or not. A second mechanism beside one the context already has for the same job (a second source, provider, parser, id scheme or date routine where the crate or its context has one) is a finding (AGENTS.md rule 4). A setting the change adds that a variable alone sets, with no place in a configuration file, or a program's path written in one, is a finding (AGENTS.md rule 4). Of each check, guard and fallback the change adds or touches, ask who meets its case and what it costs each command that does not: one whose case nobody meets, or that costs the others more than it saves, is a finding. Each dependency the change adds, as the gate lists them below, is judged: one whose job a crate the workspace already has does is a finding (AGENTS.md rule 10). Then the docs: every behaviour, command or file the change adds or alters is described where the docs keep it, and nothing documented is now false. Then the site: read the pages under site/src/content/docs/ that name what the change alters for a person, the ones it leaves alone too, and ask whether a page now says something untrue. No check can see that: each such sentence is a finding. Then the release (AGENTS.md, "Commits"): a change of what a release holds, or of the root's manifest, lock file or flake that who uses Pinax meets, has its note in changelog.d/, of the right kind, true and in the words of who uses Pinax, and one marked \`internal\` is met by nobody who uses it; and a change that breaks a command, a file or a contract has a commit marked \`!\`. A note or a mark that is missing or wrong is a finding.`,
  docs: 'Docs alone: every behaviour, command or file the change adds or alters is described where the docs keep it (AGENTS.md, the glossary for the published language, the store manual), every link resolves, and nothing documented is now false. Do not judge the code.',
  security:
    'Security, on the triggered paths below alone (or, when none is triggered, or the risk is high by more than them, as declared, by the spec or by the general reviewer\'s re-rating, on the whole change, by the reason the facts below give), by their kind: secrets, keys or store content printed, logged or passed where they should not be; commands built from untrusted input; files read or written outside the store or the sandbox; a real store, home or GnuPG agent reachable from a test; file, process, network or environment calls outside the adapter crates the declaration names; plaintext that could reach git where git-crypt should have encrypted it; anything that would let a branch change what judges it, or let a change land without its gate and review.',
  tests:
    "The tests commits alone, while their code is written: after the change the tests are the story's specification, so judge them as one. 1. Each `test` criterion naming the story is proven by a black-box test, named for it (`ac<n>_…`), that failed at red for the right reason: map each clause of each criterion (its given, its when, its then and each and) to the assertion that proves it, by file and line, or mark it unproven; the tests red found failing and already passing are named below. 2. No test is weaker than its criterion: for each criterion, name a wrong implementation that would pass these tests (one that skips a case, hard-codes an output, ignores a flag, or answers only the example), and make each one you find a finding. 3. The tests assert the published language alone: what a command prints, its exit and refusal codes, the store files it writes, its `--json`; an assertion that fixes a structure (a crate, a type, a file layout behind the published language) is a finding. 4. The glossary's cases: for each command on the story's Commands line, read the glossary's entry and the black-box tests it has, and name each case the criteria reach that no test covers; a contract's golden is an `insta` snapshot. 5. The text the tests assert matches the glossary's entries of the commands, or what the story says changes in them.",
  closing:
    'The commits below, which no reviewer has read, against the findings and the answers listed below. Is each fixed finding fixed, as its answer says, without breaking anything else? A commit among them that answers no finding is judged as new work: whether it is right, tested and within the story. What is left of an earlier finding answered as fixed is a finding: report it with that finding\'s id in its title and at that finding\'s severity, lower only when its why says why what is left matters less.',
  architecture:
    'The architecture alone, as the change touches the declaration (docs/design/architecture/architecture.toml), its check (tools/archcheck, the generated clippy.toml files) or a decision record (docs/design/decisions/). When this brief says you read a change again, judge the fixes since your last review, in the commits named below. Judge it by AGENTS.md rules 1 to 5: contexts own facts, read only through the owner\'s public API and the `reads` the declaration allows; the domain is pure, the outside world reached through ports and adapters alone; one adapter per outside program; every fact has one source, a generated file derived, never kept by hand; invalid states cannot be written. Then the declaration against the code as it stands: each context\'s paths, the facts it owns, what it reads, the outside systems it uses and the published parts it owns are true of the crates, their dependencies and the glossary, and nothing was weakened to make a change pass. Then the generated files: every clippy.toml and the loop\'s declaration.json regenerated from the declaration (`scripts/dev cargo run -q -p archcheck -- --write`) in the same change, none edited by hand. Then the decision record: a change to the map has one in docs/design/decisions/ in the same change, saying why, as rule 1 asks. Do not judge anything else.',
  design:
    "The screens alone, by looking at them: open the pictures listed below and judge what a person sees, never the code. Judge by the guide's checklist, each point of it on each screen that changed, against the approved pictures when the story has them and else against the base's. Look at a whole screen first and say what draws the eye and in what order; then at each part: whether its words, its place and its weight say what it is and what to do with it. A fault the base already had on a screen this change draws is a finding too, its why saying so: the screen is what lands. Each finding names the one picture it shows best in (`picture`, its file name as listed), says where on the screen, and in `where` the file that draws it when you can tell. high: a person would misread the screen or miss what matters most; medium: a point of the checklist broken, or a difference from an approved picture; low: polish.",
  spec: `The specs alone: the epics and docs this change touches, judged by the epic format (docs/design/epics/index.md) and AGENTS.md. Each epic, story and done check states outcomes, criteria and the seam where each is observed, never internals (function names, schema fields, prompt text, file layout) nor the tests to write; each \`test\` criterion can be proven by a test at a seam (a command, a check, a public API, a report), and each \`person\` criterion says what the owner checks; each story is one purpose within size M, split only as the loop's README says (.claude/skills/pinax/README.md, "What makes a story one or two"), a size being what it risks and holds, never its lines, its dependencies and open decisions stated, and a constraint that was decided is kept. Judge slicing by the epic format's "Slicing": each story a vertical slice, ending with something run through \`pinax\` and seen (a command, its output, its exit code, a store file, a contract, a hook), its done check the black-box tests that show it and \`scripts/dev check\`, never a crate's own tests; no story of plumbing alone; each of its tests specifies behaviour through the harness and names no crate's internals (the build loop's own stories, whose black box is the loop's scripts, are the one exception). Each story it adds or changes declares its size and its risk, each with a reason: its size on its Size line, its reason after a colon when it shows a sign of holding too much, and its risk on its Risk line, the level, a colon, then the reason. Judge both calls and their reasons against the epics index (docs/design/epics/index.md, Format: the size's guidelines and the signs one reviewer may not hold a story, weighed, never counted; the risk table's triggers as known risk factors, and the logic of Gate, Encryption or Commits high): a call or a reason the index does not bear out is a finding. Each docs page it changes is true of the code as it stands, and its links resolve. Of each story ask: what here does a tool, the standard library or a maintained crate already do? A story that asks for code of our own where git, git-crypt, gpg, dstask, the standard library or a maintained crate does the job is a finding (AGENTS.md rule 10). ${OWN_CODE} Of each story ask which commands would have two ways to go (an option, a fallback or a mode is one), and who asked for the second: one with no person's answer, dated, in the story's \`Agreed\` line or an accepted decision record is a finding (AGENTS.md rules 4 and 12). Ask of each story and decision record whether something simpler would do what was asked, and what in it nobody asked for: either is a finding, naming what to drop or what would do. The change holds no code: do not judge any.`,
}

// What the closing reviewer reads once, beside the commits: the builder's trail against the records.
const TRAIL =
  "Then the builder's trail: its words and the commands it ran, from its own transcript (below), against what the loop's records show, never the code's design. Look for four things, each a finding: verification claimed but never run (a test, a check, a command said to pass that the trail never ran, or ran and saw fail); a test changed after red (a test path changed since the red commit, below, whose change weakens what red proved: an assertion loosened, a case removed, an expected value moved to the code's answer); an answer whose fix does not do what the answer says (read each fixed finding's commit with `git show <commit>` against its finding); a check skipped or weakened (a lint allowed, a test ignored or deleted, a done command or a gate step worked around, a bound or a threshold moved to pass). Report only what the trail or the records show; a claim the trail does not reach (a command run before the story's first brief) is no finding."

// What a reviewer of a story that reshapes the tests alone judges besides its focus: it had no red to prove anything.
const RESHAPE =
  'This story reshapes the tests alone and changes no behaviour, so it had no red. Judge, for each criterion its tests proved before the change (read them at the base), that it is still proven after it, by file and line, or name the criterion no test proves any more; and that no assertion was weakened to pass.'

// What the general reviewer of a refactor judges besides its focus (index.md, Refactor): what its field says it keeps
// and deletes, checked against the diff.
const refactorLine = (field) =>
  `This story is a refactor: it changes no behaviour a person or an agent can see through \`pinax\`, and its Refactor field says what it keeps and what it deletes: "${field}". Check the deletion it names against the diff: the code it names is gone, a tool, the standard library or a maintained crate in its place, or for a structural change the code reshaped as the field says, and nothing else changed: nothing published (an output, a refusal, a store file, a contract) moved; it had no red unless a test of its tests commit failed (a fix the swap makes), and the gate refused any edit to a black-box test or a golden it did not add, naming a test file it only added lines to: judge that each such line tests the fix the swap makes and weakens nothing.`

// The files the change leaves in a context with published parts that no part of it names (P31): a file behind the
// published language that no part names is a drift the glossary gap cannot see, and naming it is rule 7's bookkeeping,
// fixed in the story whose finding asks for it (AGENTS.md rule 1, D-005). From the loop's table of the declaration.
const unnamedLine = (root, from, tip) => {
  const table = declarationTable()
  const paths = (git(['diff', '--no-renames', '--name-only', '--diff-filter=d', '-z', `${from}..${tip}`], { cwd: root, allow: true }) || '').split('\0').filter(Boolean)
  const unnamed = (table?.contexts || [])
    .filter((c) => (c.published || []).length)
    .flatMap((c) => paths.filter((p) => matches(c.paths || [], p) && !c.published.some((row) => matches(row.paths || [], p))).map((p) => `\`${p}\` (${c.name})`))
  return `- Changed files of a context with published parts that no part of it names: ${unnamed.join(', ') || 'none'}.${unnamed.length ? ' Each one that holds published language (a command, a message, text or JSON output, a store file, a contract) is a finding: naming it in its context\'s published part is rule 7\'s bookkeeping, done in this story (AGENTS.md rules 1 and 7, D-005).' : ''}`
}

// The glossary gap on the diff (AGENTS.md rule 7, D-010): each file the change touches in a published part while it
// leaves the glossary unchanged, a fact for the reviewer to judge, never a refusal.
const gapLine = (root, from, tip) => {
  const table = declarationTable()
  const paths = (git(['diff', '--no-renames', '--name-only', '-z', `${from}..${tip}`], { cwd: root, allow: true }) || '').split('\0').filter(Boolean)
  const gap = glossaryGap(table, paths)
  return `- Published files the change touches with the glossary (${table?.glossary || 'none named'}) unchanged: ${gap.map((g) => `\`${g.path}\` (${g.what}, ${g.context})`).join(', ') || 'none'}.${gap.length ? ' Each one whose change alters a published word (a command, flag, exit or refusal code, store file, contract, output, message or the hook protocol) is a finding: the glossary says what changes (AGENTS.md rule 7); a change behind the published words needs none.' : ''}`
}

// What the general reviewer is asked of the time a change adds: what the code alone shows, since the suites run in CI
// while it reads (D-069).
const TIME = [
  '## The time it adds',
  '',
  'Does the change add CI time that can be read in it: a dependency, a job or a step? A dependency is built again on every cold cache. Added time is a finding like any other, its severity by what it adds against what it buys. The time of its tests is no question of yours: the closing reviewer is given it, measured.',
]
// What the closing reviewer is asked of it (AC75): the tests the change adds and each job, from CI's first run of it, as
// far as that run had come when the fixes replaced it (D-069), and the unit costs the config records, each with what measured it.
export const CI_FIRST = 'ci-first.json'
const timeLines = (root, cfg, dir, mine) => {
  const first = readJson(path.join(dir, CI_FIRST))
  const { tests, jobs } = first ? addedTimeOf(cfg, builds(root, cfg).landed, first, classAt(root, cfg, first.head, mine)) : { tests: null, jobs: [] }
  const total = Math.round((tests || []).reduce((n, t) => n + t.seconds, 0) * 1000) / 1000
  const SHOWN = 20
  const left = (first?.runs || []).flatMap((r) => r.jobs || []).filter((j) => !Number.isFinite(j.wall_seconds) && j.conclusion !== 'skipped')
  return [
    '## The time it adds',
    '',
    'Say whether the change adds time to CI, by what its first run measured: the tests it adds, in all and the slowest, and each job against its median. Added time is a finding like any other, its severity by what it adds against what it buys.',
    '',
    ...(!first
      ? ["- CI's first run of the change: no job of it is known, so nothing is measured, and the time of its jobs is no question of yours: health sets it against its baseline once the story lands."]
      : [
          !tests
            ? '- The tests it adds: not known: that run kept no test, or no landed build did to tell a new one from.'
            : `- The tests it adds: ${tests.length ? `${tests.length} ${tests.length === 1 ? 'test' : 'tests'}, ${total} s in all${tests.length > SHOWN ? `, the ${SHOWN} slowest` : ''}:` : 'none.'}`,
          ...(tests || []).slice(0, SHOWN).map((t) => `  - ${t.name}: ${t.seconds} s`),
          `- Its jobs${left.length ? ' that had ended' : ''}:${jobs.length ? '' : ' none.'}`,
          ...jobs.map((j) => `  - ${j.name}: ${j.seconds} s${j.cache ? ` (cache ${j.cache})` : ''}${j.idle ? ', ran no test, or kept no record of one: set against none' : j.median === null ? ', no median yet' : `, its median over ${j.runs} warm ${j.runs === 1 ? 'run' : 'runs'} ${j.median} s`}`),
          ...(left.length ? [`- Its jobs that had not ended when the fixes replaced it: ${left.map((j) => j.name).join(', ')}. The time they add, their tests' too, is no question of yours: health sets it against its baseline once the story lands.`] : []),
        ]),
    ...(cfg.costs?.units || []).map((u) => `- A unit cost: ${u.what}: ${u.cost} (measured on ${u.platform}, ${u.at || 'undated'}${u.from ? `, by ${u.from}` : ''})`),
  ]
}

// What a brief says of the change: the branch against the base, which its reader reads with git and no brief prints. The
// commits it reads are named only where the branch does not tell them (`commits`): the tests commits, whose code is written
// meanwhile, and those after an earlier read, none of them when nothing came. One a rebase changed since it was read is
// named with the commit it was and what the base brought to the same files, both sides of a conflict settled by hand (D-069).
const changeLines = (root, cfg, commits, rebased, whole) => {
  const id = (sha) => sha.slice(0, 12)
  const branch = `\`git diff ${cfg.base}...HEAD\`, its commits \`git log ${cfg.base}..HEAD\``
  const movedLines = (c) => {
    const was = rebased.get(c.sha)
    if (!was) return []
    const [from, to] = [was, heldAs(c)].map((sha) => git(['merge-base', cfg.base, sha], { cwd: root, allow: true }))
    const theirs = from && to ? git(['log', '--abbrev=12', '--format=%h %s', `${from}..${to}`, '--', ...filesOf(c)], { cwd: root, allow: true }) : null
    return [
      `  - A rebase changed it since it was read: it was ${id(was)}, and the base brought to the same files ${theirs ? theirs.split('\n').join('; ') : 'no commit'}. Judge it against both sides: whether what the story meant and what the base brought both stand.`,
    ]
  }
  return [
    '## The change',
    '',
    ...(!commits
      ? [`The branch against \`${cfg.base}\`: ${branch}. Read it with git.`]
      : [
          `The change is the branch against \`${cfg.base}\` (${branch}). ${commits.length ? `Of it you read these commits, each with \`git show <commit>\`. ${whole}` : 'No commit came after the round of reviews, which read all of it: you read none.'}`,
          ...(commits.length ? ['', ...commits.flatMap((c) => [`- ${id(heldAs(c))} ${c.subject}`, ...movedLines(c)])] : []),
        ]),
    '',
  ]
}

// The words every reviewer's brief ends with: the one answer the script reads from its transcript; the general
// reviewer's holds its re-rating flat beside its findings (D-007), with no object nested to close (P29), and what the change
// adds of our own where a tool does the job.
const FINDINGS = `"findings": [{"severity": "${SEVERITIES.join('|')}", "title": "one line", "where": "path:line", "why": "what is wrong and what would show it"}]`
const RERATING = `"size": "${[...SIZES, `past ${SIZES[SIZES.length - 1]}`].join('|')}", "size_reason": "one sentence", "risk": "${LEVELS.join('|')}", "risk_reason": "one sentence"`
const OWN = `"own": [{"what": "what the change adds of our own", "tool": "what does that job", "why": "the reason it was not taken"}]`
const PICTURE = ', "picture": "the file name of the picture it is seen in"}]'
const LOOK = ' The fixes change what is drawn: open the pictures below, after the fix and before it, and judge by the guide whether each finding seen in a picture is mended there, and whether the fix left a screen worse.'
const answerFor = (kind, looks = kind === 'design') => [
  `## Your answer`,
  '',
  'Say what you checked, briefly. Your answer is held to a schema: give it as the structured output your run asks for, in this shape:',
  '',
  '```json',
  `{${kind === 'design' ? FINDINGS.replace(/\}\]$/, PICTURE) : FINDINGS}${kind === 'general' ? `, ${OWN}, ${RERATING}` : ''}}`,
  '```',
  '',
  `An empty list when you find nothing. Report only what you can show in ${kind === 'design' ? 'a picture' : looks ? 'the code or a picture' : 'the code'}.${kind === 'general' ? ' The re-rating is always given, flat beside the findings, the same as the prediction or not, and so is `own`, where an empty list is your word that there is none: a review that lacks one of them is not recorded.' : ''}`,
]

// What the general reviewer re-rates the size and the risk by, once the code is in (D-007): the calls declared with
// their reasons, and the facts a script gives: the risk the diff's paths trigger and the spec's, its floors; the lines
// the gate measured; the contexts of the declaration the diff reaches.
const rerateLines = (cfg, said, mine, gate, risk) => {
  const declared = said.declared || {}
  const paths = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))]
  const contexts = contextsOf(declarationTable(), paths)
  const lines = gate?.size ? (gate.size.lines ?? gate.size.code + gate.size.tests) : null
  const because = (reason) => (reason ? `because "${reason}"` : 'with no reason given')
  return [
    `## Re-rate its size and its risk`,
    '',
    `The size and the risk were declared when the story was written. Judge both again from the code, each with a reason in a sentence: how close the call came, and why. Weigh them by the epics index (docs/design/epics/index.md, Format): what the story holds and the signs it holds too much, its lines a guide that bounds nothing; the risk table's triggers as known risk factors, the logic of Gate, Encryption or Commits high. The re-rating may be lower or higher than the call; whatever it says, the script never lets the risk go below its floors.`,
    '',
    `- Declared: size ${declared.size || said.story.size}, ${because(declared.size_reason)}; risk ${declared.risk || said.risk?.level || 'low'}, ${because(declared.risk_reason)}.`,
    `- The floors: the diff's paths trigger ${risk.diff}${(risk.triggers || []).length ? ` (${risk.triggers.map((t) => `${t.trigger} (${t.level})`).join('; ')})` : ' (no trigger)'}; the spec says ${risk.spec || 'nothing'}.`,
    `- Measured: ${lines === null ? 'not yet: the gate has not run at HEAD' : `${lines} lines, code and tests together`}.`,
    `- The contexts the diff reaches: ${contexts.join(', ') || 'none the declaration names'}.`,
  ]
}

// Why the security reviewer reads a story (AC124b): what makes its risk high before any re-rating (declared so, a high
// row its diff's paths trigger, the spec's own word), and the general reviewer's re-rating when that says high.
const securityLine = (said, risk, rerating) => {
  const declared = risk.declared || said.risk?.level
  const why = [
    ...(declared === 'high' ? [`declared high${said.declared?.risk_reason ? `, because "${said.declared.risk_reason}"` : ''}`] : []),
    ...(risk.triggers || []).filter((t) => t.level === 'high').map((t) => `the diff's paths trigger high: ${t.trigger}: ${t.paths.join(', ')}`),
    ...(risk.spec === 'high' ? ['the spec says high'] : []),
    ...(rerating?.risk === 'high' ? [`re-rated high by the general reviewer, because "${rerating.risk_reason}"`] : []),
  ]
  return `- Why the security reviewer reads it: ${why.join('; ') || `asked for by hand, the risk ${risk.level}`}.`
}

// One brief per kind and commit, its record beside it: the review it gets is that commit's, whatever is committed or
// briefed again while it runs.
const writeBrief = (cfg, dir, kind, of, lines, more) => {
  const name = `review-brief-${kind}-${of.slice(0, 12)}`
  const file = path.join(dir, `${name}.md`)
  const text = `${lines.join('\n')}\n`
  fs.mkdirSync(dir, { recursive: true })
  // A brief already written with these very words stands: the gate wrote it, and the reviewer reads it as it was.
  const kept = fs.existsSync(file) && fs.readFileSync(file, 'utf8') === text && fs.existsSync(path.join(dir, `${name}.json`))
  if (!kept) {
    fs.writeFileSync(file, text)
    writeJson(path.join(dir, `${name}.json`), { kind, head: of, at: now(), ...more })
  }
  return { file, model: cfg.models.reviewers[kind] }
}

// The brief of a reviewer of a change to the specs alone: the spec reviewer, or one its paths call (the architecture
// reviewer, on the declaration): the change's commits and paths, its gate, the findings so far.
const specBrief = (root, cfg, story, kind) => {
  const spec = specChange(root, cfg)
  if (!spec || spec.id !== story || spec.others.length) refuse(`the branch is not the change to the specs ${story}`)
  const kinds = ['spec', ...calledBy(cfg, spec.paths)]
  if (!kinds.includes(kind)) refuse(`${story} is a change to the specs alone: its reviewers are ${kinds.join(', ')}, not ${kind}`)
  const dir = recordsOf(root, cfg, story)
  const from = base(root, cfg)
  const tip = head(root)
  const records = reviewRecords(root, cfg, story)
  // A reviewer the paths call again reads the fixes since its last review, while HEAD still holds it.
  const again = calledAgain(root, cfg, from, spec.commits, records, lowFixes(root, spec.commits, records)).find((a) => a.kind === kind)
  // The spec reviewer called by commits that go past its findings reads those alone; owed a fixed critical or high
  // finding's re-read too, the whole change.
  const past = kind === 'spec' && !fixedSince(root, from, spec.commits, records, lastWith(records, 'spec'), (f) => SEVERE.has(f.severity)) ? pastFindings(root, cfg, from, spec.commits, records) : []
  const commits = past.length ? past.map((x) => x.commit) : again ? unreadOf(root, from, spec.commits, latest(records, kind)) : null
  const gate = recordAt(dir, 'gate', root, tip)
  const findings = findingsOf(records)
  const lines = [
    `# Review of ${story}: a change to the specs alone (${kind})`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file.`,
    '',
    `## Your focus`,
    '',
    FOCUS[kind],
    '',
    ...changeLines(root, cfg, commits, rebasesOf(root, spec.commits, records), 'You read the rest before.'),
    `## The facts`,
    '',
    `- The commits: ${spec.commits.map((c) => `${c.sha.slice(0, 12)} ${c.subject}`).join('; ')}.`,
    `- The paths it changes: ${spec.paths.join(', ')}.`,
    `- Gate at HEAD ${tip.slice(0, 12)}: ${gate ? (gate.ok ? 'passed' : 'failed') : 'not run'}.`,
    ...(again ? [`- Read again: the ${kind} reviewer read this change at ${again.head.slice(0, 12)}, and a fix since changes ${again.paths.join(', ')}: judge the fixes since.`] : []),
    ...(past.length
      ? [
          `- Read again, these commits alone: ${past.map((x) => `${x.sha.slice(0, 12)} ${x.why}`).join('; ')}.`,
          `- The stories they touch: ${[...new Set(past.flatMap((x) => x.stories.map((y) => `${y.id} (${y.state})`)))].join(', ') || 'none'}: read each whole in its epic.`,
        ]
      : []),
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => findingLine(root, spec.commits, f, notedOf(records)))] : []),
    '',
  ]
  lines.push(...answerFor(kind))
  return writeBrief(cfg, dir, kind, tip, lines, { commits: commitIds(spec.commits), ...(commits ? { read: commitIds(commits) } : {}) })
}

// The line that starts a reviewer on a brief the script wrote, as the gate prints it for each reviewer then due.
const briefLine = (root, made, kind) => {
  const file = path.relative(root, made.file)
  const effort = readerEffort(root)
  return {
    file,
    effort,
    text: `the ${kind} reviewer's brief: ${file}, for pinax-reader on ${made.model}${effort ? ` at effort ${effort}` : ''}; review run starts it and records its answer`,
  }
}

// The briefs of the reviewers the next step starts, written when they are due (the gate's passing): each kind's lines to
// start it, in the order `next` names them. None for a step that starts no reviewer.
export const dueBriefs = (root, cfg, story) => {
  const s = state(root, cfg, story)
  if (!s.kinds || !['review-tests', 'review'].includes(s.step)) return []
  // A reviewer who looks at the screens is briefed once they are drawn, which the gate never does (D-047).
  return s.kinds.map((kind) => {
    const made = reviewBrief(root, cfg, story, kind, { draws: false })
    return made.undrawn ? `the ${kind} reviewer: review run draws the screens, then briefs and starts it` : briefLine(root, made, kind).text
  })
}

// `draws` false gives `undrawn` in place of a brief that needs the screens drawn.
export const reviewBrief = (root, cfg, story, kind, { draws = true } = {}) => {
  if (!FOCUS[kind]) refuse(`no reviewer ${kind}: one of ${Object.keys(FOCUS).join(', ')}`)
  if (isSpec(story)) return specBrief(root, cfg, story, kind)
  if (kind === 'spec') refuse(`the spec reviewer reads a change to the specs alone, and ${story} is a story's build`)
  const dir = recordsOf(root, cfg, story)
  const said = readJson(path.join(dir, 'brief.json'))
  if (!said) refuse(`no brief of ${story}: run brief first`)
  const from = base(root, cfg)
  const mine = changeOf(root, cfg, from, story)
  if (!mine.length) refuse(`no commit of ${story} to review`)
  const tip = head(root)
  const proven = testsCommitOf(cfg, mine, dir, (r, sha) => sameChange(root, from, r, sha))
  const testsCommit = proven.sha
  const records = reviewRecords(root, cfg, story)
  // A refactor with no tests commit opens with its code: every review of it is after (ST82's fault).
  const leading = proven.tests ? mine.slice(0, proven.count) : []
  const after = records.filter((r) => !leading.some((c) => sameChange(root, from, r, c.sha)))
  const rerating = reratingOf(after)
  const risk = riskNow(root, cfg, said, mine, rerating)
  const rebased = rebasesOf(root, mine, records)
  const round = roundOf(root, cfg, said, from, mine, after, rebased)
  const owed = kind === 'tests' ? null : readsOwed(root, cfg, from, mine, after, round, rebased)
  // The commits a reviewer is given: the tests reviewer, those red proved; the closing one, those no other read; and one the
  // paths call again, those that do. Any other reads the whole change.
  const closing = kind === 'closing'
  // It reads the builder's trail once, so it reads last: after every reviewer of the round and every answer.
  if (closing) {
    const read = new Set(after.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
    const missing = [...round.kinds.filter((k) => !read.has(k)), ...owed.called.filter((a) => a.before).map((a) => `${a.kind}, of ${a.commits.map((c) => heldAs(c).slice(0, 12)).join(', ')}`)]
    if (missing.length) refuse(`the closing reviewer reads last: no review yet by ${missing.join(', ')}`)
    const open = openOf(records).map((f) => f.id)
    if (open.length) refuse(`the closing reviewer reads last: findings open: ${open.join(', ')}`)
  }
  const again = owed?.called.find((a) => a.kind === kind) || null
  const commits = kind === 'tests' ? (leading.length ? leading : null) : closing ? owed.commits : again ? again.commits : null
  const paths = [...new Set((commits || []).flatMap(filesOf))]
  // What the reviewers the round had none of would ask of these commits, and the architecture's question whenever they
  // touch what its reviewer guards (D-062).
  const done = new Set(after.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  const asks = closing && commits.length
    ? [
        ...(!done.has('docs') && touchesDocs(cfg, paths) ? ['docs'] : []),
        ...(!done.has('security') && risk.level === 'high' ? ['security'] : []),
        ...calledBy(cfg, paths),
      ]
    : []
  // The design reviewer looks at the change's screens beside the base's; the closing reviewer at a fix's beside those the
  // design reviewer saw, when it changes what is drawn (D-047).
  const looks = kind === 'design' || (closing && drawnOf(cfg, paths).length > 0)
  if (looks && !draws) return { undrawn: true }
  const drawn = looks ? drawBoth(root, cfg, story, { tip, base: from, before: closing ? lastWith(after, 'design')?.head : null }) : null
  const redAt = closing ? redHeadIn(dir, mine, tip, root) : null
  const only = testsOnly(cfg, mine, said.epic_path)
  const red = only ? null : proven.red
  const gate = recordAt(dir, 'gate', root, tip)
  const triggers = risk.triggers || []
  const findings = findingsOf(records)
  const lines = [
    `# Review of ${story}: ${said.story.title} (${kind})`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file. Read the change with git, and the code around it.`,
    '',
    `## Your focus`,
    '',
    kind === 'general' && !records.some((r) => (r.reviews || []).some((v) => v.kind === 'tests')) ? FOCUS.general.replace(MAPPED, UNMAPPED) : `${FOCUS[kind]}${looks && closing ? LOOK : ''}`,
    ...(closing && owed.first ? ['', TRAIL] : []),
    ...asks.flatMap((k) => ['', `Then, of these commits, what the ${k} reviewer asks. ${FOCUS[k]}`]),
    ...(only ? ['', RESHAPE] : []),
    ...(said.story.refactor && kind === 'general' ? ['', refactorLine(said.story.refactor)] : []),
    '',
    ...changeLines(root, cfg, commits, rebased, kind === 'tests' ? 'Their code is written while you read: none of it is yours to judge.' : 'The rest was read.'),
    `## The story`,
    '',
    `${said.story.id}, size ${said.story.size}, risk ${risk.level} (${risk.declared ? `declared ${risk.declared}` : `briefed ${said.risk?.level || 'low'}`}${rerating ? `, re-rated ${rerating.risk}` : ''}, from the diff ${risk.diff}${risk.spec ? `, the spec ${risk.spec}` : ''}); the contexts it declares: ${(said.contexts || []).join(', ') || 'none'}.`,
    '',
    `Done when: ${said.story.done_when}`,
    '',
    `The story's whole section, its done check's every clause included, is \`### ${said.story.id}\` in ${said.epic_path || `the epic ${said.epic}`}: read it there.`,
    '',
    ...((said.story.commands || []).length ? [`Commands: ${said.story.commands.map((v) => `\`pinax ${v}\``).join(', ')}`, ''] : []),
    `## The criteria naming it`,
    '',
    ...said.criteria.map((c) => `- **${c.label}** \`${c.tag}\`: ${c.text}`),
    '',
    ...(drawn ? ['## The pictures', '', ...againstLines(cfg, said.story.design, drawn), '', ...pictureLines(root, drawn), ''] : []),
    `## The facts`,
    '',
    `- The commits: ${mine.map((c) => `${c.sha.slice(0, 12)} ${c.subject}`).join('; ')}. The tests commit is ${testsCommit.slice(0, 12)}.`,
    `- Red: ${only ? 'none: the story changes the tests alone, its epic aside, so no test should fail' : said.story.refactor && !proven.tests ? 'none: a refactor with no tests commit' : red?.refactor ? `none: a refactor whose tests passed on the code as it was at ${testsCommit.slice(0, 12)} (${red.passed.length})` : red ? `${red.ok ? 'red' : 'not red'} at ${testsCommit.slice(0, 12)}: failed on an assertion ${red.failed.filter((f) => f.assertion).map((f) => f.test).join(', ') || 'none'}; already passing ${red.passed.length ? `${red.passed.length} (${red.passed.join(', ')})` : 'none'}` : 'not run'}.`,
    `- Gate at HEAD ${tip.slice(0, 12)}: ${gate && !gate.size ? 'failed, nothing run' : gate ? `${gate.ok ? 'passed' : 'failed'}, the whole suites CI's; size ${gate.size.lines ?? gate.size.code + gate.size.tests} lines, code and tests together (${gate.size.deleted} deleted); test paths changed since the red commit: ${gate.tests_changed.join(', ') || 'none'}` : 'not run'}.`,
    ...triggers.map((t) => `- Risk trigger: ${t.trigger} (${t.level}): ${t.paths.join(', ')}`),
    ...(rerating ? [`- Re-rated by the general reviewer: size ${rerating.size}, because "${rerating.size_reason}"; risk ${rerating.risk}, because "${rerating.risk_reason}".`] : []),
    ...(redAt ? [`- CI failed at ${redAt.slice(0, 12)}, the story's pushed head: ${(readJson(path.join(dir, 'ci.json'))?.why || []).join('; ') || 'its record names no run'}. Judge whether the commits since fix what failed.`] : []),
    ...(kind === 'general' ? [unnamedLine(root, from, tip), gapLine(root, from, tip), dependencyLine(gate)] : []),
    ...(kind === 'security' || asks.includes('security') ? [securityLine(said, risk, rerating)] : []),
    ...(kind === 'tests' ? testsLines(root, cfg, said, red) : []),
    ...(closing && owed.first ? trailLines(root, cfg, story, dir) : []),
    ...contextLines(root, cfg, said),
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => findingLine(root, mine, f, notedOf(records)))] : []),
    ...(kind === 'general' ? ['', ...TIME, '', ...rerateLines(cfg, said, mine, gate, risk)] : []),
    ...(closing && owed.first ? ['', ...timeLines(root, cfg, dir, mine)] : []),
    '',
  ]
  lines.push(...answerFor(kind, looks))
  return writeBrief(cfg, dir, kind, kind === 'tests' ? testsCommit : tip, lines, {
    // A commit the closing read is spared is none it read: one no longer spared (its answer names another) is owed.
    commits: commitIds(kind === 'tests' ? leading : closing ? mine.filter((c) => !owed.spared.includes(c)) : mine),
    ...(commits ? { read: commitIds(commits) } : {}),
    ...(drawn ? { pictures: drawn.pictures.map((p) => p.name) } : {}),
  })
}

// What the closing reviewer's first read holds beside the commits (D-030, D-062): the builder's trail since the story's first brief, from the transcripts
// of every session that briefed it and this one (each thing it said, each command it ran with the first lines of what came back and whether it
// failed, each file it wrote), bounded by the config's `trail` bytes, its latest entries kept when it is too long; and the gate's
// records of the done check's commands.
const trailLines = (root, cfg, story, dir) => {
  // Every session that briefed the story, and this one: a build resumed in another session is read whole.
  const session = process.env.CLAUDE_CODE_SESSION_ID || null
  const briefs = readLines(path.join(dir, 'events.jsonl')).filter((e) => e.step === 'brief' && e.exit === 0)
  const sessions = [...new Set([...briefs.map((e) => e.session).filter(Boolean), ...(session ? [session] : [])])]
  const transcripts = sessions.map((s) => path.join(projectDir(root, s), `${s}.jsonl`)).filter((f) => fs.existsSync(f))
  const transcript = transcripts.length ? transcripts : null
  const since = Date.parse(briefs[0]?.at || '')
  const one = (t, n) => {
    const x = String(t || '').replace(/\s+/g, ' ').trim()
    return x.length > n ? `${x.slice(0, n)}…` : x
  }
  const results = new Map()
  const entries = []
  const all = (transcript || []).flatMap((f) => readLines(f)).sort((x, y) => (Date.parse(x.timestamp) || 0) - (Date.parse(y.timestamp) || 0))
  for (const line of all) {
    const t = Date.parse(line.timestamp)
    if (Number.isFinite(since) && !(t >= since)) continue
    const content = Array.isArray(line.message?.content) ? line.message.content : []
    if (line.type === 'user') {
      for (const b of content) {
        if (b?.type !== 'tool_result') continue
        const text = typeof b.content === 'string' ? b.content : Array.isArray(b.content) ? b.content.map((x) => x?.text || '').join('') : ''
        results.set(b.tool_use_id, { error: Boolean(b.is_error), text })
      }
      continue
    }
    if (line.type !== 'assistant') continue
    for (const b of content) {
      if (b?.type === 'text' && b.text.trim()) entries.push({ kind: 'said', text: one(b.text, 600) })
      if (b?.type === 'tool_use' && b.name === 'Bash') entries.push({ kind: 'ran', id: b.id, text: one(b.input?.command, 300) })
      if (b?.type === 'tool_use' && ['Edit', 'Write', 'MultiEdit', 'NotebookEdit'].includes(b.name)) entries.push({ kind: 'wrote', text: String(b.input?.file_path || b.input?.notebook_path || '') })
    }
  }
  const rendered = entries.map((e) => {
    if (e.kind !== 'ran') return `- ${e.kind}: ${e.text}`
    const r = results.get(e.id)
    const tail = r ? `${r.error ? 'failed' : 'returned'}: ${one(r.text.split('\n').filter((l) => l.trim()).slice(-3).join(' | '), 300) || 'nothing'}` : 'no result in the transcript'
    return `- ran: \`${e.text}\` (${tail})`
  })
  const most = cfg.trail
  const kept = []
  let size = 0
  for (let i = rendered.length - 1; i >= 0; i--) {
    size += Buffer.byteLength(rendered[i]) + 1
    if (size > most) break
    kept.unshift(rendered[i])
  }
  const gate = recordAt(dir, 'gate', root, head(root))
  const sent = sentAt(dir, head(root))
  const ci = sent && ciAt(dir, sent)
  return [
    '',
    "## The builder's trail",
    '',
    transcript
      ? `From ${transcript.join(', ')}, since the story's first brief${Number.isFinite(since) ? ` (${new Date(since).toISOString()})` : ''}: ${rendered.length} entries${kept.length < rendered.length ? `, the last ${kept.length} of them here (the rest within ${most} bytes did not fit: read the transcript for them)` : ''}.`
      : `No transcript of a session that briefed the story (${sessions.join(', ') || 'none named'}) was found: judge the records alone.`,
    '',
    ...kept,
    '',
    `- The done check: the gate at HEAD ${gate ? `${gate.ok ? 'passed' : 'failed'}, its check exit ${gate.check?.exit ?? 'not run'}, the tests it ran by name ${(gate.tests || []).join(', ') || 'none'}` : 'has not run'}; ${(gate?.left || []).map((c) => `\`${c}\``).join(', ') || 'the whole suites'} left to CI, which ${!ci ? 'has not answered at HEAD yet' : ci.ok ? 'passed at HEAD' : ci.ok === false ? `failed at HEAD: ${ci.why.join('; ')}` : 'runs at HEAD'}, and lands nothing it has not passed.`,
  ]
}

// What the tests reviewer reads beside the commits (D-028): each `test` criterion with the tests red found failing on an
// assertion that are named for it; the tests already passing, by name; the glossary.
const testsLines = (root, cfg, said, red) => {
  const failed = (red?.failed || []).filter((f) => f.assertion).map((f) => f.test)
  const criteria = (said.criteria || []).filter((c) => c.tag === 'test')
  const glossary = declarationTable()?.glossary || null
  return [
    ...(said.story?.refactor ? ["- A refactor: red holds none of its criteria to a failing test; judge each failing test against the criterion it proves."] : []),
    ...(said.story?.refactor ? [] : criteria).map((c) => {
      const named = failed.filter((t) => namedFor(c.label, t))
      const passed = (red?.passed || []).filter((t) => namedFor(c.label, t))
      return `- ${c.label}: ${named.length ? `failed at red: ${named.join(', ')}` : passed.length ? `none failed at red, its tests pass already: ${passed.join(', ')}: judge whether it was true before this story, or its tests assert nothing new` : 'no test named for it failed at red'}.`
    }),
    `- Already passing at red: ${(red?.passed || []).join(', ') || 'none'}.`,
    `- The glossary and its entries of the story's commands: ${glossary || 'none named'}.`,
  ]
}

// The dependencies the change adds, as the gate found them in the lock file (D-028): a fact the general reviewer judges.
const dependencyLine = (gate) => {
  const added = gate?.dependencies_added
  if (!Array.isArray(added)) return '- Dependencies the change adds: not recorded (no gate at HEAD listed them).'
  return `- Dependencies the change adds (the lock file's packages from outside the workspace, new since the base): ${added.join(', ') || 'none'}.`
}

// Each context the story declares, with its paths and the stories built in it before, from the declaration and the
// reports (D-010): what a reviewer weighs the change against.
const contextLines = (root, cfg, said) => {
  const past = reports(root, cfg).filter((r) => r.story !== said.story.id)
  return (declarationTable()?.contexts || [])
    .filter((c) => (said.contexts || []).includes(c.name))
    .map((c) => {
      const before = past.filter((r) => (r.contexts || []).includes(c.name)).map((r) => r.story)
      return `- Context ${c.name}: ${(c.paths || []).join(', ')}; ${before.length} past ${before.length === 1 ? 'story' : 'stories'}${before.length ? ` (the last: ${before.slice(-5).join(', ')})` : ''}.`
    })
}
