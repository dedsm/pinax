export const meta = {
  name: 'feat',
  description: 'Builds one ready epic of a story: a triage sizes it and rates its risk from the code, a test author writes failing tests at the seam, one implementer makes them and the checks pass without touching them or objects to one, then review and the fix rounds its size and risk allow, and its done check runs on the branch',
  whenToUse: 'Called by /pinax:feat once the story and epic are ready; not run directly.',
  phases: [{ title: 'Triage' }, { title: 'Tests' }, { title: 'Red' }, { title: 'Build' }, { title: 'Objection' }, { title: 'Review' }, { title: 'Fix' }, { title: 'Done check' }, { title: 'Report' }],
}

// args: {checkout, runDir, story, epic, criteria, reviewScript}
//   checkout, runDir, story, reviewScript: absolute paths; runDir exists and is empty.
//   epic: the story command's epic ({id, title, size, done_when, files, ...}); criteria: its criteria.
// There is no plan and no approval here: the design is settled in the story before feat runs, and the skill refuses
// an epic that is not ready. A bootstrap exception: M3.7 compiles the same build from a neutral definition, with this
// file as its golden target. Its rules are tested in tests/bootstrap/test_skills.py, which reads the top-level pure
// literals below (SIZES, RISKS, TRIAGE, SEAM, TESTS, RUNS, COMMAND, NOT_RED, OBJECTION, RULING, OBJECTION_ROUNDS,
// MEASURE, BASE, UNBASE, TREE_HASH, CAUSES) with a JavaScript parser, and the prompts each agent(…) call writes. The
// result is the run's report: the skill writes it to <runDir>/result.json, where the retro (retro.js) reads it.

const ATTEMPTS = 3
const RED_ATTEMPTS = 2
// Size and risk each set their own knobs (M0.01d). By the epic's size, the larger of the declared one and the
// triage's: the fix rounds it adds to its risk's (one more for M) and review's lenses (review.js's LENSES). files and
// lines are a size's bound, from the stories index (docs/design/stories/index.md#epic-sizes): the actual size is
// reported against the declared size's.
const SIZES = {
  XS: { rounds: 0, files: 3, lines: null },
  S: { rounds: 0, files: 10, lines: 400 },
  M: { rounds: 1, files: 25, lines: 1200 },
}
// By the risk the triage rates: the implementer's and the fixers' effort, the fix rounds after review (the size's
// added), and the severities of a fixed finding that send the fix to review again. Any trigger the triage finds also
// adds review's security lens (review.js's RISK_LENSES).
const RISKS = {
  low: { effort: 'medium', rounds: 1, again: ['critical'] },
  medium: { effort: 'high', rounds: 1, again: ['critical', 'high'] },
  high: { effort: 'xhigh', rounds: 2, again: ['critical', 'high', 'medium'] },
}
// The triage's report, from the code it read before anything is built: the size from evidence (the files it must touch
// and those the files list misses, fixtures and docs aside; the lines of code and of tests it expects, apart; the
// modules and layers it crosses), the risk with each trigger it found, from the fixed list its enum holds, and whether
// the done check can hold against the code, with the commands that prove it on the branch at the end. Bigger than M, a
// missed file or a done check that cannot hold stops the build.
const TRIAGE = {
  type: 'object',
  properties: {
    size: { type: 'string', enum: ['XS', 'S', 'M', 'bigger than M'] },
    files: { type: 'array', items: { type: 'string' } },
    missing: { type: 'array', items: { type: 'string' } },
    code_lines: { type: 'integer' },
    test_lines: { type: 'integer' },
    modules: { type: 'array', items: { type: 'string' } },
    size_evidence: { type: 'string' },
    risk: { type: 'string', enum: ['low', 'medium', 'high'] },
    triggers: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          trigger: {
            type: 'string',
            enum: [
              'secrets or tokens',
              'secrets or keys (gpg, git-crypt)',
              'writes outside the repository (a real store, the home directory, the forge)',
              'git config or history',
              'deletions or anything irreversible',
              'encryption, the commit gate or the hooks',
              'the build workflows themselves',
              'the Nix package or module',
              'code no test covers',
            ],
          },
          where: { type: 'string' },
        },
        required: ['trigger', 'where'],
      },
    },
    risk_evidence: { type: 'string' },
    done_check: {
      type: 'object',
      properties: {
        holds: { type: 'boolean' },
        why: { type: 'string' },
        commands: { type: 'array', items: { type: 'string' } },
      },
      required: ['holds', 'why', 'commands'],
    },
    start: { type: 'string' },
    end: { type: 'string' },
  },
  required: ['size', 'files', 'missing', 'code_lines', 'test_lines', 'modules', 'size_evidence', 'risk', 'triggers', 'risk_evidence', 'done_check', 'start', 'end'],
}
// The causes, a fixed list (M0.01e): the report gives every retried attempt, escalation (or blocked triage),
// objection and kept review finding one of them, with its evidence, named by an agent at the end of the run. The retro
// (retro.js) counts them across runs and proposes a guardrail for what repeats; it names them as this list does.
const CAUSES = {
  'spec gap': 'the story or its epic lacks what the build needs: missing information, a files list that misses a file, a done check the code cannot meet',
  'test defect': 'a frozen test that is wrong: it pins down what the story does not ask, or no right build can pass it',
  implementation: "the builder's own mistake: the implementer's or a fixer's code, or what a review finding found in it",
  environment: 'the machine, not the change: load, a timeout, a hung run, a dirty tree, a tool that failed',
  runner: 'the workflow itself: a runner that did not report, a rule or a prompt of feat or review that sent the build wrong',
}
// One round of objections to the tests per build, the implementer's and the fixers' together.
const OBJECTION_ROUNDS = 1
// A test command: the project's dev script by its path, `test <paths>` (cargo test on test files, crates, or a test by
// path::name) or `check` (the full check), each alone. Only the path runs a copy's own (cd <copy> && <command>, which
// the workflow writes itself). The workflow runs each through watch.sh (WATCH),
// by its path: `watch.sh start <dir> -- <test command>`, then `watch.sh poll <dir>`, <dir> under the worktree's tmp/.
const COMMAND = /^(?:\.claude\/skills\/pinax\/workflows\/watch\.sh poll tmp(?:\/(?!\.\.?(?:\/|$))[A-Za-z0-9_.-]+)+|(?:\.claude\/skills\/pinax\/workflows\/watch\.sh start tmp(?:\/(?!\.\.?(?:\/| ))[A-Za-z0-9_.-]+)+ -- )?scripts\/dev (?:test( [A-Za-z0-9_.\/][A-Za-z0-9_.\/:-]*)+|check))$/
// The checks, as the build and its fixes must pass them.
const CHECK = 'scripts/dev check'
// A long run (the full check, a test command) is started detached through watch.sh and polled to a verdict: done, or
// hung (neither its output nor its CPU time moved for 5 minutes, or its processes ended with no exit status) or timed
// out (past 30 minutes), which watch.sh stops and which are never red and never a pass. Each poll waits 9 minutes at
// most, in the foreground, well inside the Bash tool's 10, so no load fails a run; a run no poll saw to a verdict ends
// at its own limit, a minute past 30, and the next run stops it first (watch.sh stop). Its directory: under the run
// directory's watch/ in the checkout, under tmp/watch/ in a copy of the code; start refuses one already there.
const WATCH = '.claude/skills/pinax/workflows/watch.sh'
// A run reached an assertion only when cargo test's summary, on a line of its own, counts at least one failed test.
// Anything else that fails never reached one: a compile error, a test target that does not exist, a run that selected
// no test, a dev script or a watch.sh that did not start or poll the run.
const NOT_RED = /^(?![\s\S]*(?:^|\n)test result: FAILED\. \d+ passed; [1-9]\d* failed)|error(?:\[E\d+\])?: could not compile|(?:^|\n)error\[E\d+\]/
// Every command an agent runs, runs in the foreground. The workflow's own test runs and full check go through
// watch.sh, whose overall limit is 30 minutes. Under timeout: a test or a check an agent runs itself (the test author,
// the implementer, the fixers, the review) for 30 minutes, anything else (the hashes, the copy of the code, the measure,
// watch.sh stop) for 5; a minute past its limit, a command that ignored it is killed. timeout exits 124 when it stopped
// the command, 137 when it had to kill it: a failed run, never a red one.
const TEST_LIMIT = '30m'
const LIMIT = '5m'
const TIMED_OUT = [124, 137]
// The Bash tool stops a foreground call at a limit of its own (2 minutes unless the call asks for more, 10 at most),
// which a test or a check can outlast: each call asks for the most, and a call the tool stopped before its command
// exited is reported as timed out (124), never with the status the tool showed, which could pass for a red run.
const TOOL_TIMEOUT =
  'Give each Bash tool call the longest timeout the tool allows (600000 ms), so the tool stops no command before its own `timeout` does; if the tool still stops a call before its command exits, report that run with exit 124, a run that timed out, whatever status the tool showed.'
// A test entry may carry a note after its path; only the path is frozen. A path may be a directory (a fixture
// case): every file under it is hashed, in a stable order, so one changed file shows.
const PATH_OF = /^\S+/
const HASH = '.claude/skills/pinax/workflows/bin/hash.sh {paths}'
// The code before the build, for a narrowed test's red run: a detached worktree at HEAD beside the checkout, under
// work/ as every worktree is. It holds the test files, and its own target/ directory.
const BASE = '.claude/skills/pinax/workflows/bin/base.sh {dir} {paths}'
const UNBASE = '.claude/skills/pinax/workflows/bin/unbase.sh {dir}'
// The working tree's hash, printed as one sha256 line: every tracked file and every untracked one git does not ignore,
// by its path and content, tmp/ aside (scratch files, the run directories); a deleted tracked file drops out of it, and
// the index plays no part. It only reads. Taken before and after each full check, it goes with a check that passed
// when both agree, and feat hands review the last one: review, which changes nothing, takes it the same way and runs
// the full check again only when it differs (M0.01g). review.js holds the same command. It runs under pipefail, so a
// failed stage (git outside a repository, a file it cannot read) fails the run instead of hashing what got through.
const TREE_HASH = '.claude/skills/pinax/workflows/bin/tree-hash.sh'
// The change's actual size against HEAD, untracked files included (tmp/ aside): the files changed and the lines added
// plus deleted, of code and of tests (anything under tests/) apart, printed as `code files <n> lines <n> tests files
// <n> lines <n>`. Fixtures (anything under a fixtures/ directory), docs (anything under docs/) and Cargo.lock count in neither. A
// moved file counts once, by its new path, with only the lines it changed, whether git mv or mv moved it: the working
// tree is staged into a throwaway index (a file of its own in the git directory, removed on exit), so git's rename
// detection sees a deleted file and an untracked one as a move. It changes nothing: HEAD, the index, the stashes and
// the working tree stay as they were.
const MEASURE = '.claude/skills/pinax/workflows/bin/measure.sh'
// The time and the load, stamped by an agent since the Workflow runtime refuses a clock (M0.01e): the UTC time on its
// first line, the load average (1, 5 and 15 minutes) from /proc/loadavg on its second. Each step of the report has the
// start and the end its agent stamped; each run of the check or a test, the load the stamp after it read.
const STAMP = '.claude/skills/pinax/workflows/bin/stamp.sh'
// The test author's brief on where to test (sdlc.test-at-the-seam) and what to stand in for an outside system
// (sdlc.weigh-each-stand-in).
const SEAM =
  "Test at the seam the story names, what a user of the code can observe: the pinax binary run as a program (the binary named by PINAX_BIN, its output, exit code and the files it writes in a store), or a crate's public API. Use the real tools wherever they run locally (git, gnupg, git-crypt), not a mock of them, through the shared fixture in tests/support. A test of an internal function, a call order or a private file settles the design before anyone has built it: write one only for an edge no outside test reaches, and say which edge. For each outside system the tests touch, choose a stand-in (an emulator, the real service in a container, or a fake we keep) by weighing what it costs to build, run and keep current against the proof it adds; where a cheaper route proves the same behaviour (a plan that cannot apply, a read-back, a probe against the real system), take that route. Report each outside system with the stand-in or the route you chose and why."

const str = { type: 'string' }
const strs = { type: 'array', items: str }
const obj = (properties, required = Object.keys(properties)) => ({ type: 'object', properties, required })
const HASHES = obj({ hashes: { type: 'array', items: obj({ path: str, hash: str }) } })
// One agent runs a list of commands and reports each run: its verdict (done, hung or timed out, never running or
// slow), the load average it ran under (the one a hung or timed-out run was seen under, else the stamp's after it),
// and its start and end, which the agent stamps (STAMP) before the first command and after each.
const RUNS = {
  type: 'object',
  properties: {
    runs: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          command: { type: 'string' },
          verdict: { type: 'string', enum: ['done', 'hung', 'timed out'] },
          exit: { type: 'integer' },
          load: { type: 'string' },
          output: { type: 'string' },
          start: { type: 'string' },
          end: { type: 'string' },
        },
        required: ['command', 'verdict', 'exit', 'load', 'output', 'start', 'end'],
      },
    },
  },
  required: ['runs'],
}
// A pure literal, so tests/bootstrap/test_skills.py can read it: one command per run, each in a form COMMAND allows,
// and the stand-in chosen for each outside system.
const TESTS = {
  type: 'object',
  properties: {
    tests: { type: 'array', items: { type: 'string' } },
    commands: { type: 'array', items: { type: 'string' } },
    criteria: {
      type: 'array',
      items: {
        type: 'object',
        properties: { criterion: { type: 'string' }, proven_by: { type: 'string' } },
        required: ['criterion', 'proven_by'],
      },
    },
    not_tested: {
      type: 'array',
      items: {
        type: 'object',
        properties: { what: { type: 'string' }, why: { type: 'string' } },
        required: ['what', 'why'],
      },
    },
    stand_ins: {
      type: 'array',
      items: {
        type: 'object',
        properties: { system: { type: 'string' }, choice: { type: 'string' }, why: { type: 'string' } },
        required: ['system', 'choice', 'why'],
      },
    },
    start: { type: 'string' },
    end: { type: 'string' },
  },
  required: ['tests', 'commands', 'criteria', 'not_tested', 'stand_ins', 'start', 'end'],
}
// An implementer's or a fixer's objection to one test, and the arbiter's ruling on it.
const OBJECTION = {
  type: 'object',
  properties: {
    test: { type: 'string' },
    constraint: { type: 'string' },
    why_not_required: { type: 'string' },
    simpler_design: { type: 'string' },
  },
  required: ['test', 'constraint', 'why_not_required', 'simpler_design'],
}
const RULING = {
  type: 'object',
  properties: { test: { type: 'string' }, upheld: { type: 'boolean' }, why: { type: 'string' } },
  required: ['test', 'upheld', 'why'],
}
const OBJECTIONS = { type: 'array', items: OBJECTION }
// Every agent that does a step of the build stamps its own start and end (STAMPING).
const RULINGS = obj({ rulings: { type: 'array', items: RULING }, start: str, end: str })
const BUILT = obj({ summary: str, files: strs, uncertainties: strs, objections: OBJECTIONS, start: str, end: str })
const FIXED = obj({
  answers: { type: 'array', items: obj({ id: str, outcome: { type: 'string', enum: ['fixed', 'wrong'] }, how: str }) },
  files: strs,
  objections: OBJECTIONS,
  start: str,
  end: str,
})
// One cause from CAUSES for each item the run gives to explain, by its id, with the evidence the agent read.
const CAUSED = obj({
  causes: { type: 'array', items: obj({ id: str, cause: { type: 'string', enum: Object.keys(CAUSES) }, evidence: str }) },
  start: str,
  end: str,
})

const epic = args.epic
const where = `in the checkout ${args.checkout} (absolute paths; scratch files only in ${args.checkout}/tmp/scratch/, never /tmp)`
const rules = `Read AGENTS.md there first and follow it. Never commit, push, or start other agents. Run each command directly, from the checkout: never through \`bash -c\` or \`sh -c\`, never after a \`cd … &&\`, and put anything longer than one command in a script file under tmp/scratch/ and run that, since a shell -c or a cd chain asks the person at the desk for approval and this build runs unattended. Run every shell command in the foreground under \`timeout\` (\`timeout 30m\` for a test or a check, \`timeout 5m\` for anything else that could hang) and never in the background, where a shell can leave you waiting for good. ${TOOL_TIMEOUT}`
const brief = `Story ${args.story}. Epic ${epic.id}: ${epic.title} (size ${epic.size}).\nDone when: ${epic.done_when}\nFiles it changes: ${epic.files.join('; ')}\nThe story's criteria: ${args.criteria.map((c) => `${c.label} [${c.tag}] ${c.text}`).join(' | ')}`
const forms = `one per run and each in one of these forms, alone and never joined (\`scripts/dev test <paths>\` for test files, crates, or one test as path::name; never through watch.sh, which the workflow adds itself)`
// A command under timeout: as it is when it is one simple command with nothing a shell expands, else in its own bash
// (a pipeline, a list), so the limit covers all of it whatever shell the agent has.
const quote = (s) => `'${String(s).split("'").join("'\\''")}'`
// Every command is one plain command (a script under bin/ for anything longer), never through bash -c: a shell -c
// asks the person at the desk for approval, and an unattended build must not.
const timed = (limit, cmd) => {
  if (!/^[A-Za-z0-9_.\/:= -]+$/.test(cmd)) throw new Error(`not one plain command: ${cmd}`)
  return `timeout -k 1m ${limit} ${cmd}`
}

// A copy of the code before the build that could not be removed: the result names it, for David to remove.
const leftovers = []
// Each run of the full check: its verdict (done, hung or timed out), exit status and load, for the report.
const checkRuns = []
// The last full check that passed, with the tree's hash it passed on ({label, hash}), for review; null when the last
// run did not pass or the tree's hash was not the same before and after it. A fix always runs the check again.
let lastPass = null
// The watched runs a runner was given but never reported to a verdict ({dir, cd}): each may still be going, detached,
// until its own limit. The next run stops them first; the result names those still unstopped.
const unsettled = []
// The triage's report, once it answered: every result names it.
let triaged = null
// The objections raised and their rulings, the reviews and the fixes that answered them, as the build goes.
let objectionRounds = 0
const objections = []
const reviews = []
const fixes = []
// Each step's start and end, as its agent stamped them ({step, phase, start, end}, and a run's verdict, exit and
// load): the test author, the triage, each red run, each build attempt, each run of the check, the arbiter, each fix,
// each review's lenses, verifier and checks, the done check, the measure and the causes. The time of each is known from
// them, and the run's wall time from the first start to the last end.
const timing = []
const clock = (step, phase, r, extra = {}) => {
  if (r && (r.start || r.end)) timing.push({ step, phase, start: r.start || null, end: r.end || null, ...extra })
}
// Every retried attempt ({step, phase, what, detail, start, end}): a round of tests that was not red, a build or a fix
// attempt that did not pass, a runner whose report did not match, each with another try after it. Each gets its cause
// at the end. The last try, which nothing retries, is no retry: it is `lastFailed`, which the stop that follows carries
// (its step, what failed and its time), so the failure that ended the run is named once, as the escalation.
const retries = []
let lastFailed = null
const tail = (s, n = 1500) => {
  const t = String(s === undefined || s === null ? '' : s)
  return t.length > n ? `…${t.slice(-n)}` : t
}
const failed = (step, phase, what, detail, start, end) => ({ step, phase, what, detail: tail(detail), start: start || null, end: end || null })
const retry = (...xs) => {
  lastFailed = null
  retries.push(failed(...xs))
}
const lastTry = (...xs) => {
  lastFailed = failed(...xs)
}
// The time a set of steps took, from timing's entries at [from, to): their first start and their last end (the stamps
// are UTC times in one format, so they sort as text). An objection's arbiter and narrowed tests, and a fix round, are
// timed so, for the cost of what they answered.
const spanOf = (from, to = timing.length) => {
  const steps = timing.slice(from, to)
  const starts = steps.map((t) => t.start).filter(Boolean).sort()
  const ends = steps.map((t) => t.end).filter(Boolean).sort()
  return { start: starts.length ? starts[0] : null, end: ends.length ? ends[ends.length - 1] : null }
}
// Where in timing each objection round and each fix round began and ended ([from, to]; to unset while it runs).
const objectionSpans = []
const fixSpans = []
const STAMPING = `Stamp your own time, since the workflow cannot read a clock: first of all, run \`${timed(LIMIT, STAMP)}\` with the Bash tool, in the foreground under its \`timeout\` and never in the background, and report the time it prints as start; last of all, once everything else is done, run it again and report the time it prints as end.`
// The causes (CAUSES): one agent names one for each retried attempt, objection, kept review finding and the stop that
// ended the run (`ended`), with its evidence; an item it did not answer for keeps a null cause, which the retro counts
// apart. Each item gives the time it cost (start and end): a retry its attempt's, an objection its round's (the arbiter
// and the narrowed tests), a kept finding its fix round's (shared by the findings that round answered), a stop the
// last try's that ended the run, or the triage's that blocked it.
const account = async (ended) => {
  const items = [
    ...retries.map((r) => ({ kind: 'retry', ...r })),
    ...objections.flatMap((o, i) =>
      o.objections.map((x) => ({
        kind: 'objection',
        step: o.by,
        what: `${x.test}: ${x.constraint}`,
        detail: tail(JSON.stringify({ objection: x, ruling: (o.rulings || []).find((r) => r.test === x.test) || null })),
        ...(objectionSpans[i] ? spanOf(...objectionSpans[i]) : { start: null, end: null }),
      })),
    ),
    ...reviews.flatMap((r, i) =>
      r && r.findings
        ? r.findings
            .filter((f) => f.kept)
            .map((f) => {
              const fix = fixes[i]
              const answer = fix && fix.built ? fix.built.answers.find((a) => a.id === f.id) || null : null
              const cost = fixSpans[i] ? spanOf(...fixSpans[i]) : { start: null, end: null }
              return { kind: 'finding', step: `review-${i + 1}:${f.id}`, lens: f.lens, severity: f.severity, what: f.what, detail: tail(JSON.stringify({ file: f.file, line: f.line, why: f.why, answer })), ...cost }
            })
        : [],
    ),
    ...ended,
  ].map((item, i) => ({ id: `C${i + 1}`, ...item }))
  if (!items.length) return []
  const named = await agent(
    `You name the cause of each thing that went wrong or took another try in one build of an epic, ${where}. ${rules} You only read: never edit, create or delete a file, and run nothing that changes the worktree, the index or a branch.\n\n${brief}\n\n${STAMPING}\n\nFor each item below give one cause, from this fixed list only (CAUSES): ${Object.entries(CAUSES).map(([name, what]) => `${name} (${what})`).join('; ')}. Read what the item gives and, where that is not enough, the story, the tests, the code and the run directory ${args.runDir}; then give the evidence for the cause you name: what you read that shows it (a file:line, a line of output, the story's words), never the item restated. When two causes played a part, name the one whose fix would have prevented the item. Answer every id once.\n\n${JSON.stringify(items, null, 2)}`,
    { label: 'causes', phase: 'Report', schema: CAUSED, effort: 'medium', model: 'sonnet' },
  )
  clock('causes', 'Report', named)
  const by = new Map((named ? named.causes : []).map((c) => [c.id, c]))
  return items.map((item) => {
    const c = by.get(item.id)
    return { ...item, cause: c ? c.cause : null, evidence: c ? c.evidence : 'no cause named: the agent that names them did not answer for it' }
  })
}
// A stop (escalate or blocked) reports, as the done report does, the cause of each item and the timing so far. Its
// own item is the last try that ended the run, with that try's time, when one did; a blocked triage's is the triage's.
const stop = async (status, why, extra = {}) => {
  const kind = status === 'escalate' ? 'escalation' : status
  const last = lastFailed
  lastFailed = null
  const blocker = status === 'blocked' && triaged ? triaged : {}
  const ending = last
    ? { kind, step: last.step, phase: last.phase, what: why, detail: tail(`${last.what}: ${last.detail}`), start: last.start, end: last.end }
    : { kind, step: status, what: why, start: blocker.start || null, end: blocker.end || null }
  const causes = await account([ending])
  return {
    status,
    why,
    epic: epic.id,
    ...(triaged ? { triage: triaged } : {}),
    ...extra,
    checkRuns,
    causes,
    timing,
    ...(leftovers.length ? { leftovers } : {}),
    ...(unsettled.length ? { unsettled } : {}),
  }
}
const words = (s) => String(s).replace(/\s+/g, ' ').trim()
const pathOf = (p) => p.match(PATH_OF)[0]
const prefix = `${args.checkout}/`
// A long run: a test command or the check, through watch.sh, from the checkout or (cd) from a copy of the code.
const watched = (cmd, cd = null) => ({ watch: cmd, cd })
// Where the checkout's watched runs keep their files: the run directory's watch/, by its path under the checkout's
// tmp/ (the skill makes it there), or else a directory of its own name there.
const runRel = args.runDir.replace(/\/+$/, '')
const watchRoot = `${runRel.startsWith(`${prefix}tmp/`) ? runRel.slice(prefix.length) : `tmp/pinax/${runRel.split('/').pop()}`}/watch`
// The commands as the runner is given them: a plain one as it is; a watched one as its start command and the poll that
// follows it, each run in a directory of its own, named after the try, so a second try never meets the first's run.
// A start command COMMAND does not allow is never given.
const given = (label, commands) =>
  commands.map((c, i) => {
    if (typeof c === 'string') return { command: c, poll: null, allowed: true }
    const rel = `${c.cd ? 'tmp/watch' : watchRoot}/${commands.length === 1 ? label : `${label}-${i + 1}`}`
    const start = `${WATCH} start ${rel} -- ${c.watch}`
    // In a copy of the code: the run directory inside the copy, the command run from it (--cd), no cd of the shell.
    const dir = c.cd ? `${c.cd}/${rel}` : rel
    const command = c.cd ? `${WATCH} start ${dir} --cd ${c.cd} -- ${c.watch}` : start
    return { command, poll: `${WATCH} poll ${dir}`, allowed: COMMAND.test(start), dir, cd: c.cd }
  })
// One agent runs every command given, in order, and reports each run; a report that skips, adds or reorders a
// command counts as no report, and the commands are given to a second agent once before the run counts as lost. A
// watched run is polled until its verdict is neither running nor slow; a hung or timed-out one counts as exit 124, a
// plain command that timeout stopped as timed out. Each try first stops the watched runs no earlier report settled
// (watch.sh stop, under timeout), so no two runs of the check or the tests share the worktree.
const run = async (label, phase, commands) => {
  for (const tryLabel of [label, `${label}-again`]) {
    const list = given(tryLabel, commands)
    if (!list.every((c) => c.allowed)) return null
    const stops = unsettled.map((u) => ({ command: timed(LIMIT, `${WATCH} stop ${u.dir}`), poll: null }))
    const all = [...stops, ...list]
    const r = await agent(
      `From ${args.checkout}, run each numbered shell command below once, in this order, each as its own Bash tool call in the foreground, and run every one even when an earlier one fails. Never run one in the background, and never wait on a shell.\n\nA command with a \`then poll:\` line starts a long run through watch.sh: \`watch.sh start\` returns at once and leaves the run going, detached, in a session of its own. Then run its poll command exactly as written, again and again, each time as its own Bash tool call in the foreground, until the first line it prints begins with neither \`running\` nor \`slow\`. A poll waits 9 minutes at most and ends on its own, well inside the Bash tool's 10, and watch.sh ends a run past ${TEST_LIMIT} even when no poll sees it; give each poll call the tool's longest timeout (600000 ms), and if the tool still stops one before it exits, run the poll again: the run goes on regardless. Report such a command as its start command, exactly as written, with the verdict the last poll's first line begins with (\`done\`, \`hung\` or \`timed out\`), the last poll's exit code (the run's exit status when done, 124 when hung or timed out), the load average that line names (its three numbers, when it names one) and the last 80 lines of the last poll's output verbatim. When the start command itself exits non-zero, the run never started: do not poll it, and report the start command with the verdict \`done\`, its exit code and its output verbatim.\n\nEvery other command already runs under \`timeout\`, which ends it at its limit. ${TOOL_TIMEOUT} Report it exactly as written, with its exit code, the last 80 lines of its output verbatim and the verdict \`done\`, or \`timed out\` when it exited 124 or 137.\n\nStamp the time and the load around the commands, since the workflow cannot read a clock: run \`${timed(LIMIT, STAMP)}\` once before the first numbered command and once after each numbered command (after its last poll), each time as its own Bash tool call in the foreground. Report a command's start as the time the stamp before it printed, its end as the time the stamp after it printed, and its load as the three numbers the stamp after it printed, unless its last poll named a load average, which it keeps. A stamp is no numbered command: never report one as a run.\n\nRun nothing else but the stamps, change nothing beyond what the commands themselves do, and do not try to fix a failure.\n\n${all.map((c, i) => `${i + 1}. ${c.command}${c.poll ? `\n   then poll: ${c.poll}` : ''}`).join('\n')}`,
      { label: tryLabel, phase, schema: RUNS, effort: 'low', model: 'sonnet' },
    )
    if (r && r.runs.length === all.length && r.runs.every((x, i) => words(x.command) === words(all[i].command))) {
      unsettled.length = 0
      lastFailed = null
      const runs = r.runs.slice(stops.length).map((x, i) =>
        x.verdict !== 'done' ? { ...x, exit: 124 } : !list[i].poll && TIMED_OUT.includes(x.exit) ? { ...x, verdict: 'timed out' } : x,
      )
      runs.forEach((x, i) => clock(runs.length === 1 ? tryLabel : `${tryLabel}-${i + 1}`, phase, x, { command: x.command, verdict: x.verdict, exit: x.exit, load: x.load || null }))
      return runs
    }
    const reported = r ? r.runs : []
    // The first try is retried; the second, which nothing retries, is left to whoever stops the run on it.
    const record = tryLabel === label ? retry : lastTry
    record(
      tryLabel,
      phase,
      r ? "the runner's report skipped, added or reordered a command" : 'the runner did not answer',
      JSON.stringify(reported.map((x) => x.command)),
      reported.length ? reported[0].start : null,
      reported.length ? reported[reported.length - 1].end : null,
    )
    unsettled.push(...list.filter((c) => c.poll).map((c) => ({ dir: c.dir, cd: c.cd })))
  }
  return null
}
const sh = async (label, phase, cmd) => {
  const runs = await run(label, phase, [cmd])
  return runs ? runs[0] : null
}
// A run's outcome in words: its exit status when done; hung or timed out, with the load, otherwise.
const outcome = (r) =>
  !r
    ? 'gave no report'
    : r.verdict === 'done'
      ? `exited ${r.exit}`
      : `${r.verdict === 'hung' ? 'hung (neither its output nor its CPU time moved for 5 minutes, or its processes ended with no exit status)' : `timed out (past its ${TEST_LIMIT} limit)`} and was stopped${r.load ? `, under a load average of ${r.load}` : ''}: neither red nor a pass`
// A path relative to the checkout, without its note, a test name (::name), a leading ./ or a trailing /.
const norm = (p) => {
  const q = pathOf(String(p)).split('::')[0].replace(/\/+$/, '')
  return (q.startsWith(prefix) ? q.slice(prefix.length) : q).replace(/^\.\//, '')
}
// A path's shell brace lists expanded, innermost first: `a/{b,c/{d,e}}` is a/b, a/c/d and a/c/e.
const braces = (p) => {
  const m = String(p).match(/^(.*)\{([^{}]*)\}(.*)$/s)
  return m ? m[2].split(',').flatMap((x) => braces(`${m[1]}${x}${m[3]}`)) : [String(p)]
}
const hashes = (label, phase, paths) =>
  agent(
    `From ${args.checkout}, run exactly \`${timed(LIMIT, HASH.replace('{paths}', paths.map(pathOf).join(' ')))}\` once with the Bash tool, in the foreground under its \`timeout\` and never in the background. ${TOOL_TIMEOUT} Report each file with the hash printed on its line, in order. Run nothing else and change nothing.`,
    { label, phase, schema: HASHES, effort: 'low', model: 'haiku' },
  )
// The sha256 TREE_HASH printed, from a run that exited 0; else null.
const treeHash = (r) => {
  const m = r && r.verdict === 'done' && r.exit === 0 ? r.output.match(/\b[0-9a-f]{64}\b/) : null
  return m ? m[0] : null
}
// The same files with the same hashes, in whatever order the agent listed them.
const keyed = (r) => JSON.stringify(r.hashes.map((h) => `${norm(h.path)}\0${h.hash}`).sort())
const same = (a, b) => !!a && !!b && keyed(a) === keyed(b)
// A run that was hung or timed out failed, but never on an assertion: it is not red.
const isRed = (runs) => !!runs && runs.every((r) => r.verdict === 'done' && r.exit !== 0 && !TIMED_OUT.includes(r.exit) && !NOT_RED.test(r.output))

// A test as a ruling names it, relative to the checkout: its path, and its test name (::name) when it has one.
const testId = (p) => {
  const [path, ...node] = pathOf(String(p)).split('::')
  return [norm(path), ...node].join('::')
}
// Under one of the paths named (a path itself, or a file or case under a directory).
const opens = (named, f) => named.some((n) => f === n || f.startsWith(`${n}/`))
// The one command that runs the test a ruling names: the dev script's test on its file, crate or test name. Null when
// it is none of these.
const alone = (test) => {
  const id = testId(test)
  const path = norm(test)
  const command = /\.rs$/.test(path) || !/\.[^/]*$/.test(path) ? `scripts/dev test ${id}` : null
  return command && COMMAND.test(command) ? command : null
}

// The red runs of a test author's tests, as {runs} or, when they could not be made, {error}. Before the build: the
// author's commands, in the checkout. Once the build has begun (scope given): only the narrowed tests, each run on
// its own by scope.commands, in a detached worktree at HEAD (the code before the build) holding the test files as they
// are now.
const redRuns = async (label, written, scope) => {
  if (!scope) {
    const runs = await run(label, 'Red', written.commands.map((c) => watched(c)))
    return runs ? { runs } : { error: 'the runner did not report each command it was given' }
  }
  const rel = [...new Set(written.tests.map(norm))]
  const outside = rel.filter((p) => p.startsWith('/') || p.split('/').includes('..'))
  if (outside.length) return { error: `a test path is outside the checkout: ${outside.join(', ')}` }
  const paths = rel
  const dir = `${args.checkout.replace(/\/+$/, '')}-${args.runDir.replace(/\/+$/, '').split('/').pop()}-${label}`
  const fill = (t) => t.split('{dir}').join(dir).split('{paths}').join(paths.join(' '))
  const runs = await run(label, 'Red', [
    timed(LIMIT, fill(BASE)),
    ...scope.commands.map((c) => watched(c, dir)),
    timed(LIMIT, fill(UNBASE)),
  ])
  if (!runs) return { error: `the runner did not report each command it was given; ${dir} may be left` }
  const removed = runs[runs.length - 1]
  if (removed.exit !== 0) leftovers.push({ worktree: dir, output: removed.output })
  if (runs[0].exit !== 0) return { error: `the copy of HEAD at ${dir} could not be made (exit ${runs[0].exit}): ${runs[0].output}` }
  return { runs: runs.slice(1, -1) }
}

// A test author writes tests until every run fails on an assertion; RED_ATTEMPTS rounds at most. A red run that could
// not be made stops it with its own reason: the tests are not to blame.
const author = async (stage, ask, scope = null) => {
  let written = null
  let runs = null
  for (let round = 1; round <= RED_ATTEMPTS; round++) {
    const again = written ? `\n\nYour last tests were not red on an assertion in every run. Their runs:\n${JSON.stringify(runs)}` : ''
    written = await agent(`${ask}\n\n${STAMPING}${again}`, { label: `${stage}-${round}`, phase: 'Tests', schema: TESTS, effort: 'high', model: 'opus' })
    if (!written) return { why: 'the test author did not answer' }
    clock(`${stage}-${round}`, 'Tests', written)
    // A path written with a shell brace list (dir/{a,b}.rs) is one path per item: the freeze hashes plain paths only.
    written.tests = [...new Set(written.tests.flatMap(braces))]
    // A test command alone: the workflow runs it through watch.sh itself.
    const odd = written.commands.filter((c) => !COMMAND.test(c) || c.startsWith(`${WATCH} `))
    if (odd.length) return { why: `a test command is not one the workflow runs: ${odd.join(' | ')}`, tests: written }
    if (!written.tests.length) return { tests: written, red: null }
    if (!written.commands.length) return { why: 'the test author gave no command for its tests', tests: written }
    // Red only when every run fails, each on an assertion: a run that passes proves nothing new.
    const made = await redRuns(`red-${stage}-${round}`, written, scope)
    if (made.error) return { why: `the red run could not be made: ${made.error}`, tests: written }
    runs = made.runs
    if (isRed(runs)) return { tests: written, red: runs }
    const record = round < RED_ATTEMPTS ? retry : lastTry
    record(
      `${stage}-${round}`,
      'Tests',
      'the tests were not red on an assertion in every run',
      JSON.stringify(runs.map((x) => ({ command: x.command, verdict: x.verdict, exit: x.exit, output: tail(x.output, 400) }))),
      written.start,
      runs.length ? runs[runs.length - 1].end : written.end,
    )
  }
  return { why: 'the tests never failed on an assertion', tests: written, redRun: runs }
}

if (!SIZES[epic.size]) return await stop('escalate', `the epic's size must be one of ${Object.keys(SIZES).join(', ')}, not ${epic.size}`)

// The triage reads the epic, the code its files list names and the code around it, and reports the size and the risk
// from that evidence. It stops the build, naming why, when the epic is bigger than M, its files list misses a file it
// must change, or its done check cannot hold against the code: each is the story's to settle, not the build's.
phase('Triage')
const TRIGGERS = TRIAGE.properties.triggers.items.properties.trigger.enum
const triage = await agent(
  `You triage one epic before anyone builds it, ${where}. ${rules} You only read: never edit, create or delete a file, and run nothing that changes the worktree, the index or a branch.\n\n${brief}\n\nRead the epic, the code its files list names and the code around it (what calls it, what it calls, its tests, the docs that describe it), then report from that evidence, never from the declared size alone:\n\n- The size. The files the change must touch, fixtures and docs aside as the stories index counts them (docs/design/stories/index.md#epic-sizes); each file it must change that its files list misses (none when the list names them all); the lines of code and the lines of tests it should change, apart; the crates and modules it crosses (crates/<name>, nix/, the skills). Then the size they make: XS (one behaviour, at most 3 files), S (one module, at most 10 files or about 400 changed lines of code and tests), M (at most two modules or layers, 25 files or about 1,200 lines), or bigger than M. Say why in size_evidence.\n- The risk: low, medium or high, by the harm a mistake in this change could do and how hard it would be to see or undo. Report each trigger you found, from this fixed list only, with where you found it: ${TRIGGERS.join('; ')}. Say why in risk_evidence.\n- The done check: whether it can hold against the code once this epic is built (holds false, with why, when it names something this change cannot make true: a command that does not exist and that the epic does not add, a file outside its reach, a state of another epic), and the commands that prove it on the branch at the end, one per run, each in one of these forms, alone and never joined: \`scripts/dev test <paths>\` or \`scripts/dev check\` (the full check), with a command for each dev test or check run the done check names (a build whose commands leave one out stops); none only when the done check names no command (a person check).\n\n${STAMPING}`,
  { label: 'triage', phase: 'Triage', schema: TRIAGE, effort: 'high', model: 'opus' },
)
if (!triage) return await stop('escalate', 'the triage did not answer')
triaged = triage
clock('triage', 'Triage', triage)
if (!SIZES[triage.size]) {
  return await stop('blocked', `the triage finds ${epic.id} bigger than M (${triage.files.length} files, about ${triage.code_lines} lines of code and ${triage.test_lines} of tests, across ${triage.modules.join(', ') || 'no module named'}): split it in the story. ${triage.size_evidence}`)
}
if (triage.missing.length) {
  return await stop('blocked', `${epic.id}'s files list misses ${triage.missing.join(', ')}, which the change must touch: add them to the story`)
}
if (!triage.done_check.holds) return await stop('blocked', `${epic.id}'s done check cannot hold against the code: ${triage.done_check.why}`)
const oddDone = triage.done_check.commands.filter((c) => !COMMAND.test(c) || c.startsWith(`${WATCH} `))
if (oddDone.length) return await stop('escalate', `a done check command is not one the workflow runs: ${oddDone.join(' | ')}`)
// Each kind of run the epic's done check names (dev test or check) is among the triage's commands, so the
// end runs what the epic says proves it: a triage that drops one, or lists none for a done check that names a command,
// stops the build before anything is built. An empty list is left only to a done check that names no command.
const doneKind = (text) => [...String(text).matchAll(/\bdev (test|check)\b/g)].map((m) => m[1])
const doneKinds = new Set(triage.done_check.commands.flatMap(doneKind))
const unlisted = [...new Set(doneKind(epic.done_when))].filter((k) => !doneKinds.has(k))
if (unlisted.length) {
  return await stop('escalate', `the triage's done check commands (${triage.done_check.commands.join(' | ') || 'none'}) leave out the dev ${unlisted.join(', ')} run(s) ${epic.id}'s done check names`)
}
if (!RISKS[triage.risk]) return await stop('escalate', `the triage's risk must be one of ${Object.keys(RISKS).join(', ')}, not ${triage.risk}`)

// The knobs. The triage may raise the declared size freely; a smaller size it finds is reported and drops nothing, so
// no lens or round the declared size calls for is lost. The effort, the rounds' base and what sends a fix to review
// again follow the risk; M adds a round.
const sizes = Object.keys(SIZES)
const sized = sizes[Math.max(sizes.indexOf(epic.size), sizes.indexOf(triage.size))]
const risk = RISKS[triage.risk]
const effort = risk.effort
const rounds = risk.rounds + SIZES[sized].rounds
const triggers = triage.triggers.map((t) => `${t.trigger} (${t.where})`)

phase('Tests')
const first = await author(
  'test-author',
  `You are the test author for one epic, ${where}. ${rules}\n\n${brief}\n\nWrite the tests that prove this epic's done check and the story's \`test\` criteria this epic delivers, where the repository keeps them: black-box tests in tests/tests/<name>.rs, a crate's own tests for an edge no command reaches.\n\n${SEAM}\n\nWrite no implementation: the tests must fail now, on an assertion or an expected failure, not on a compile error: drive the binary as a program, so a test of a command that does not exist yet still compiles and fails on what it asserts. Once red, your test files are frozen: the implementer may not touch them, so they must already pass the formatters and the static checks the project runs on tests (lint, types), every helper included; only the failures that wait on the implementation may remain. Report the test files you wrote, the commands that run exactly them, ${forms}, which criterion each proves, what you could not test and why (person criteria), and each stand-in you chose.`,
)
if (first.why) return await stop('escalate', first.why, { tests: first.tests, redRun: first.redRun })
let tests = first.tests
const red = first.red
phase('Red')
let frozen = tests.tests.length ? await hashes('freeze-tests', 'Red', tests.tests) : { hashes: [] }
if (!frozen) return await stop('escalate', 'the test files could not be hashed', { tests })

// An objection to a test: an arbiter that wrote neither the tests nor the code rules on each against the story; an
// upheld one sends the test back to its author, whose narrowed test must be red against the code before the build,
// and is frozen again. One round per build; it returns what the next attempt is told, or why the build stops.
const object = async (label, raised) => {
  objectionRounds++
  phase('Objection')
  const from = timing.length
  const ruled = await agent(
    `You are the arbiter of objections to an epic's tests, ${where}. ${rules} You wrote neither the tests nor the code, and you only read: never edit, create or delete a file.\n\n${brief}\n\nThe tests are ${tests.tests.join(', ')}. ${label.startsWith('fix') ? 'A fixer' : 'The implementer'} objects to some of them:\n${JSON.stringify(raised, null, 2)}\n\nRule on each against the story and its epic: uphold an objection only when the story does not require what the test pins down and the simpler design it names would still meet every criterion and the done check; otherwise reject it. When unsure, reject: the tests stand. Give one ruling per objection, naming its test exactly as the objection does (its path, or path::name), with why.\n\n${STAMPING}`,
    { label: `arbiter-${label}`, phase: 'Objection', schema: RULINGS, effort: 'high', model: 'opus' },
  )
  clock(`arbiter-${label}`, 'Objection', ruled)
  const record = { by: label, objections: raised, rulings: ruled ? ruled.rulings : null }
  objections.push(record)
  objectionSpans.push([from])
  const upheld =ruled ? ruled.rulings.filter((r) => r.upheld) : []
  if (!upheld.length) {
    const why = ruled ? `The arbiter rejected your objections:\n${JSON.stringify(ruled.rulings, null, 2)}` : 'Your objections got no ruling.'
    return { note: `\n\n${why}\nThe tests stand as they are, and objections are closed for this build: make the code pass them.` }
  }
  // Each upheld ruling names one of the epic's tests that a command can run on its own: the narrowed test's red run
  // is that command alone, so a test the narrowing left unchanged, still red at HEAD, cannot stand in for it.
  const named = upheld.map((r) => norm(r.test))
  const stray = upheld.filter((r) => !tests.tests.some((p) => opens([norm(p)], norm(r.test)))).map((r) => r.test)
  if (stray.length) return { stop: await stop('escalate', `the arbiter upheld an objection to ${stray.join(', ')}, which is not one of the epic's tests`, { tests, objections }) }
  const lone = upheld.filter((r) => !alone(r.test)).map((r) => r.test)
  if (lone.length) return { stop: await stop('escalate', `the arbiter upheld an objection to ${lone.join(', ')}, which no command runs on its own`, { tests, objections }) }
  const scope = { named, commands: [...new Set(upheld.map((r) => alone(r.test)))] }
  const narrowed = await author(
    `narrow-${label}`,
    `You are the test author for one epic, ${where}. ${rules}\n\n${brief}\n\n${SEAM}\n\nThe tests ${tests.tests.join(', ')} are yours; the commands ${tests.commands.join(' | ')} run them. Someone building the epic objected to some of them, and an arbiter that wrote neither the tests nor the code upheld these objections against the story:\n${JSON.stringify(upheld.map((r) => ({ ...r, objection: raised.find((o) => o.test === r.test) })), null, 2)}\n\nNarrow each test a ruling names so it still proves what the story requires without the constraint it was upheld against, keeping it at the path and under the name the ruling gives; change no other test file and drop none: a test file outside the upheld rulings that differs from its frozen copy, or an earlier test missing from your list, stops the build. Write no implementation. The working tree may already hold part of the build: each narrowed test is run on its own (${scope.commands.join(' | ')}) against the code before the build, in a copy of HEAD, and must fail there on an assertion, not on a compile error. They are then frozen again, so hand them over passing the formatters and the static checks. Report every test file of the epic (the unchanged ones too), the commands that run them, ${forms}, which criterion each proves, what you could not test and why, and each stand-in you chose.`,
    scope,
  )
  record.narrowed = narrowed.tests ? { tests: narrowed.tests, red: narrowed.red || narrowed.redRun || null } : null
  if (narrowed.why) return { stop: await stop('escalate', `the narrowed tests: ${narrowed.why}`, { tests, objections }) }
  // Only the tests a ruling upheld may change: every earlier test path is still there, and every frozen file outside
  // the upheld rulings' paths still has its frozen hash.
  const listed = new Set(narrowed.tests.tests.map(norm))
  const dropped = tests.tests.filter((p) => !listed.has(norm(p)))
  if (dropped.length) {
    return { stop: await stop('escalate', `the narrowed tests dropped ${dropped.map(norm).join(', ')}`, { tests, objections, narrowed: narrowed.tests }) }
  }
  const refrozen = narrowed.tests.tests.length ? await hashes(`refreeze-${label}`, 'Objection', narrowed.tests.tests) : { hashes: [] }
  if (!refrozen) return { stop: await stop('escalate', 'the narrowed test files could not be hashed', { tests, objections }) }
  const after = new Map(refrozen.hashes.map((h) => [norm(h.path), h.hash]))
  const touched = frozen.hashes.filter((h) => !opens(named, norm(h.path)) && after.get(norm(h.path)) !== h.hash).map((h) => norm(h.path))
  if (touched.length) {
    return { stop: await stop('escalate', `the narrowed tests changed ${touched.join(', ')}, which no upheld ruling names`, { tests, objections, narrowed: narrowed.tests }) }
  }
  tests = narrowed.tests
  frozen = refrozen
  return {
    note: `\n\nThe arbiter ruled on the objections:\n${JSON.stringify(ruled.rulings, null, 2)}\nThe upheld ones went back to the test author, who narrowed them. The tests are now ${tests.tests.join(', ')}, frozen again; the work so far is in the working tree. Objections are closed for this build: make the code pass them.`,
  }
}

// Build until the checks pass with the tests unchanged; the same rule after every fix. An attempt that objects
// instead, with the tests unchanged, does not count against ATTEMPTS.
const settle = async (label, task) => {
  const fixing = label.startsWith('fix')
  let failure = ''
  let attempt = 1
  while (attempt <= ATTEMPTS) {
    const open = objectionRounds < OBJECTION_ROUNDS
    const challenge = open
      ? ` If a test imposes a constraint the story does not require, and blocks a simpler design that would meet it, you may object instead of bending the code to it, without changing any test: report in objections the test (its path, or path::name), the constraint it imposes, why the story does not require it, and the simpler design it blocks, and stop there, leaving your work in place. An arbiter that wrote neither the tests nor the code rules on it against the story. There is one round of objections per build; otherwise report none.`
      : ' Objections are closed for this build: report none, and make the code pass the tests as they are.'
    const built = await agent(
      `${task}\n\n${where}. ${rules} The test files ${tests.tests.join(', ') || '(none)'} are fixed: do not change them in any way.${challenge} Docs go in the same change. Work until \`${CHECK}\` passes with no failure.\n\n${STAMPING}${failure}`,
      { label: `${label}-${attempt}`, phase: fixing ? 'Fix' : 'Build', schema: fixing ? FIXED : BUILT, effort, model: 'opus' },
    )
    const step = `${label}-${attempt}`
    const stage = fixing ? 'Fix' : 'Build'
    clock(step, stage, built)
    if (open && built && built.objections.length) {
      // An objection is ruled on only against the tests as they were frozen: an attempt that also changed them counts
      // as a failed attempt, so no edit of its own can ride into the next freeze.
      const before = tests.tests.length ? await hashes(`objected-${label}-${attempt}`, 'Objection', tests.tests) : { hashes: [] }
      if (tests.tests.length && !same(frozen, before)) {
        const record = attempt < ATTEMPTS ? retry : lastTry
        record(step, stage,'the attempt objected and changed the test files too', JSON.stringify(built.objections), built.start, built.end)
        failure = '\n\nYou objected and changed the test files too: restore them exactly (git diff shows how) before anything else; an objection is ruled on only against the tests as they were frozen.'
        attempt++
        continue
      }
      const ruled = await object(`${label}-${attempt}`, built.objections)
      if (ruled.stop) return ruled
      objectionSpans[objectionSpans.length - 1][1] = timing.length
      failure = ruled.note
      phase(fixing ? 'Fix' : 'Build')
      continue
    }
    // The tree's hash before and after the full check: a check that passed goes to review with it when both agree.
    lastPass = null
    const ran = await run(`check-${label}-${attempt}`, fixing ? 'Fix' : 'Build', [timed(LIMIT, TREE_HASH), watched(CHECK), timed(LIMIT, TREE_HASH)])
    const checks = ran ? ran[1] : null
    const hashed = ran && treeHash(ran[0]) === treeHash(ran[2]) ? treeHash(ran[0]) : null
    checkRuns.push({ label: step, ...(checks ? { verdict: checks.verdict, exit: checks.exit, load: checks.load || null, start: checks.start || null, end: checks.end || null } : { verdict: null }) })
    const now = tests.tests.length ? await hashes(`tests-${label}-${attempt}`, 'Build', tests.tests) : { hashes: [] }
    const changed = tests.tests.length && !same(frozen, now)
    if (built && checks && checks.verdict === 'done' && checks.exit === 0 && !changed) {
      lastPass = hashed ? { label: `${label}-${attempt}`, hash: hashed } : null
      return { built, checks, attempts: attempt }
    }
    failure = changed
      ? '\n\nThe test files were changed: restore them exactly (git diff shows how) and make the code pass them instead.'
      : `\n\nThe last attempt did not pass. \`${CHECK}\` ${outcome(checks)}:\n${checks ? checks.output : ''}`
    const record = attempt < ATTEMPTS ? retry : lastTry
    record(
      step,
      stage,
      !built ? `the ${fixing ? 'fixer' : 'implementer'} did not answer` : changed ? 'the attempt changed the frozen test files' : `\`${CHECK}\` ${outcome(checks)}`,
      checks ? checks.output : '',
      built ? built.start : null,
      checks && checks.end ? checks.end : built ? built.end : null,
    )
    attempt++
  }
  return null
}

phase('Build')
const build = await settle(
  'build',
  `You implement one epic. ${brief}\n\nThe failing tests ${tests.tests.join(', ') || '(none: say how the done check holds)'} were written by someone else; make them pass by building what the epic describes, and only that. Report what you built, every file you changed, and anything you were unsure of.`,
)
if (build && build.stop) return build.stop
if (!build) return await stop('escalate', `${ATTEMPTS} attempts did not pass the checks with the tests unchanged`, { tests, objections })

const review = async (n) => {
  try {
    return await workflow(
      { scriptPath: args.reviewScript },
      { checkout: args.checkout, runDir: `${args.runDir}/review-${n}`, size: sized, risk: { level: triage.risk, triggers }, target: 'local', story: args.story, passed: lastPass },
    )
  } catch (e) {
    return { error: String(e) }
  }
}

// Review, then at most `rounds` fix rounds (the risk's, one more for M); a fix is reviewed again only when it fixed a
// finding of a severity the risk's `again` names. A review after the last round whose checks fail, or that still keeps a critical or high finding,
// stops the build; a lesser finding it keeps is reported as open, for whoever lands the change.
phase('Review')
for (let n = 1; ; n++) {
  const r = await review(n)
  reviews.push(r)
  // Review's own timing (its lenses, its verifier, its checks), in the run's, under the Review phase.
  if (r && Array.isArray(r.timing)) r.timing.forEach((t) => timing.push({ ...t, step: `review-${n}:${t.step}`, phase: 'Review', part: t.phase }))
  if (!r || r.error || !r.findings) return await stop('escalate', `review ${n} did not complete: ${r && r.error}`, { tests, build, reviews, fixes, objections })
  const kept = r.findings.filter((f) => f.kept)
  if (!kept.length && r.checks && r.checks.exit === 0) break
  if (n > rounds) {
    const serious = kept.filter((f) => f.severity === 'critical' || f.severity === 'high')
    if (serious.length || !r.checks || r.checks.exit !== 0) {
      return await stop('escalate', `review ${n} still keeps ${serious.length} critical or high finding(s)${r.checks && r.checks.exit === 0 ? '' : ' and the checks fail'} after ${rounds} fix round(s), the most a size ${sized} epic of ${triage.risk} risk gets`, { tests, build, reviews, fixes, objections })
    }
    break
  }
  phase('Fix')
  // The fix round's time is the cost of the findings it answers: set where it begins before it can stop the run.
  fixSpans[n - 1] = [timing.length]
  const fixed = await settle(
    `fix-${n}`,
    `You answer a review of the epic you can find in the working tree. ${brief}\n\nFor each finding below, fix it, or show it is wrong with the evidence you read; answer every id. ${r.checks && r.checks.exit !== 0 ? `The checks failed too; make them pass:\n${r.checks.output}\n\n` : ''}${JSON.stringify(kept, null, 2)}`,
  )
  if (fixed && fixed.stop) return fixed.stop
  fixSpans[n - 1][1] = timing.length
  fixes.push(fixed)
  if (!fixed) return await stop('escalate', `the fixes for review ${n} did not pass the checks`, { tests, build, reviews, fixes, objections })
  const fixedIds = new Set(fixed.built.answers.filter((a) => a.outcome === 'fixed').map((a) => a.id))
  if (!kept.some((f) => fixedIds.has(f.id) && risk.again.includes(f.severity))) break
  phase('Review')
}

// The done check, proven on the branch itself: each command the triage named (every run the epic's done check names
// among them, as the triage was held to), run in the checkout as it now is, and each run reported; none only for a
// done check that names no command, which the report leaves to David. One that fails, hangs or times out stops the build: the change does not land on a done check
// that did not hold.
phase('Done check')
const doneCheck = triage.done_check.commands.length ? await run('done-check', 'Done check', triage.done_check.commands.map((c) => watched(c))) : []
if (!doneCheck) return await stop('escalate', `the done check's runner did not report each of ${triage.done_check.commands.join(' | ')}`, { tests, build, reviews, fixes, objections })
const unproven = doneCheck.filter((r) => r.verdict !== 'done' || r.exit !== 0)
if (unproven.length) {
  return await stop('escalate', `the done check did not hold on the branch: ${unproven.map((r) => `${r.command} ${outcome(r)}`).join('; ')}`, { tests, build, reviews, fixes, objections, doneCheck })
}

// The change's actual size, code and tests apart, fixtures and docs aside and a moved file once, against the bound of
// its declared size.
phase('Report')
const bound = SIZES[epic.size]
const measured = await sh('measure', 'Report', timed(LIMIT, MEASURE))
const counted = measured && measured.exit === 0 ? measured.output.match(/code files (\d+) lines (\d+) tests files (\d+) lines (\d+)/) : null
const actual = counted
  ? { code: { files: Number(counted[1]), lines: Number(counted[2]) }, tests: { files: Number(counted[3]), lines: Number(counted[4]) } }
  : null
const over = actual
  ? actual.code.files + actual.tests.files > bound.files || (bound.lines !== null && actual.code.lines + actual.tests.lines > bound.lines)
  : null

// Findings the last review kept with no round left to fix them: none above medium, or the build would have stopped.
const unfixed = reviews.length > fixes.length ? reviews[reviews.length - 1].findings.filter((f) => f.kept) : []

const files = [...new Set([...build.built.files, ...fixes.flatMap((f) => (f ? f.built.files : [])), ...tests.tests])]
// The cause of each retried attempt, objection and kept finding, with its evidence (CAUSES), and every step's timing.
const causes = await account([])
return {
  status: 'done',
  epic: epic.id,
  tests,
  red,
  build: build.built,
  attempts: build.attempts,
  objections,
  reviews,
  fixes: fixes.map((f) => f && f.built),
  triage,
  size: {
    declared: epic.size,
    triage: triage.size,
    built: sized,
    risk: triage.risk,
    triggers: triage.triggers,
    bound: { files: bound.files, lines: bound.lines },
    actual,
    over,
  },
  knobs: { effort, rounds, again: risk.again },
  doneCheck,
  files,
  uncertainties: build.built.uncertainties,
  unfixed,
  checkRuns,
  causes,
  timing,
  leftovers,
  unsettled,
}
