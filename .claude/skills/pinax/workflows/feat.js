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
// an epic that is not ready. Its rules are tested offline by workflows/test/run.mjs, which runs this file with the
// Workflow runtime's hooks stubbed, scripted answers for the agents that judge or build, and the relays' commands run
// for real through run.sh in a throwaway repository; it reads the top-level pure literals below (SIZES, RISKS, ROLES)
// too. The result is the run's report: the skill writes it to <runDir>/result.json, where the retro (retro.js) reads
// it.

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
// By the risk the triage rates: the implementer's and the fixers' model and effort, the fix rounds after review (the
// size's added), and the severities of a fixed finding that send the fix to review again. Any trigger the triage finds
// also adds review's security lens (review.js's RISK_LENSES).
const RISKS = {
  low: { model: 'opus', effort: 'medium', rounds: 1, again: ['critical'] },
  medium: { model: 'opus', effort: 'high', rounds: 1, again: ['critical', 'high'] },
  high: { model: 'opus', effort: 'xhigh', rounds: 2, again: ['critical', 'high', 'medium'] },
}
// Each other agent role's model and effort (Proofhouse's M0.01i): opus where judgment matters (the triage, the test
// author, the arbiter), sonnet for the causes, which name one of a fixed list from evidence, and sonnet for the relay,
// which only starts run.sh, polls it and reads its runs' output (the hashes' and the comparisons' runs too): haiku did
// not recover when a command-output filter cut what it read, sonnet did. Every agent(…) call reads its own from here or
// from RISKS; each step of the timing and the report's knobs record them. review.js's ROLES give review's.
const ROLES = {
  triage: { model: 'opus', effort: 'high' },
  author: { model: 'opus', effort: 'high' },
  arbiter: { model: 'opus', effort: 'high' },
  causes: { model: 'sonnet', effort: 'medium' },
  runner: { model: 'sonnet', effort: 'low' },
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
// The sizes, as the stories index gives them (docs/design/stories/index.md#epic-sizes), which the triage sizes an epic
// by; SIZES holds their bounds.
const SIZE_RULE =
  "XS: one behaviour, up to 3 files, in one context's crates. S: up to 10 files, about 400 changed lines of code and tests, in one context's crates. M: up to 25 files, about 1,200 lines, and at most two contexts' crates. Bigger than M otherwise. The kernel types they add, the adapters implementing their ports, the composition root's wiring of their verbs (crates/pinax-cli) and the harness do not count as more."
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
// path::name) or `check [--nix]` (the full check, with the Nix package's build when --nix), each alone. In a copy of the code the workflow runs the copy's own dev
// script by its absolute path (<copy>/scripts/dev …), which enters the copy itself: no cd. The workflow runs each as a
// long run of run.sh (RUN), which takes it on through watch.sh: no test command names either.
const COMMAND = /^scripts\/dev (?:test( [A-Za-z0-9_.\/][A-Za-z0-9_.\/:-]*)+|check( --nix)?)$/
// The checks, as the build and its fixes must pass them.
const CHECK = 'scripts/dev check'
// Every list of commands the workflow runs goes through run.sh, by its path: `run.sh start <dir> -- <command>…`
// starts them, detached, and returns at once; `run.sh poll <dir>` waits 9 minutes at most, in the foreground, well
// inside the Bash tool's 10, and prints one compact JSON result in RUNS's shape, final once every command ended, with
// no output text in it, so it stays far under the ~2,000 characters this machine's command-output filter (rtk) keeps;
// `run.sh tail <dir> <n>` prints a run's output as the workflow reads it, under 1,800 characters (READ). run.sh runs
// the commands in order, every one even after one fails, stamps the time and the load before the first and after each,
// and gives each run's command as it was given, its exit status, its verdict and the file that keeps its whole output.
// A command after --long (the full check, a test command) it takes on through watch.sh, beside it, to a verdict: done,
// or hung (neither its output nor its CPU time moved for 5 minutes, or its processes ended with no exit status) or
// timed out (past 30 minutes), which watch.sh stops and which are never red and never a pass. Its directory: under the
// run directory's runs/ in the checkout, one per label; start is idempotent on a directory that holds the same command
// list (a relay that died, a resumed workflow), and moves aside one that holds another. A run no relay saw to the end
// is stopped by the next run first (`run.sh stop`), its long runs too.
const RUN = '.claude/skills/pinax/workflows/run.sh'
// A poll ends on its own within 9 minutes; its timeout only guards one that would not, inside the Bash tool's 10.
const POLL_LIMIT = '570s'
// A relay that gave no valid result (none, one not final, one whose runs or reads do not match what run.sh wrote) is
// followed by another relay on the same run directory, whose start starts nothing again, at most this many times,
// before the run counts as lost: a relay's failure never costs an implementer's attempt.
const RELAYS = 2
// A run reached an assertion only when cargo test's summary, on a line of its own, counts at least one failed test.
// Anything else that fails never reached one: a compile error, a test target that does not exist, a run that selected
// no test, a dev script or a watch.sh that did not start or poll the run. A red run's output is read with KEEP (an
// extended regular expression run.sh's tail takes): the lines NOT_RED judges by, wherever they are in the output, then
// its last lines.
const NOT_RED = /^(?![\s\S]*(?:^|\n)test result: FAILED\. \d+ passed; [1-9]\d* failed)|error(?:\[E\d+\])?: could not compile|(?:^|\n)error\[E\d+\]/
const KEEP = '^(test result: FAILED|error(\\[E[0-9]+\\])?: could not compile|error\\[E[0-9]+\\])'
// Every command an agent runs, runs in the foreground. The workflow's own commands go through run.sh, its test runs
// and full check on through watch.sh, whose overall limit is 30 minutes. Under timeout: a test or a check an agent runs
// itself (the test author, the implementer, the fixers, the review) for 30 minutes, anything else (run.sh start and
// tail, the hashes, the copy of the code, the measure, run.sh stop) for 5; a minute past its limit, a command that
// ignored it is killed. timeout exits 124 when it stopped the command, 137 when it had to kill it: a failed run, never
// a red one.
const TEST_LIMIT = '30m'
const LIMIT = '5m'
const TIMED_OUT = [124, 137]
// The Bash tool stops a foreground call at a limit of its own (2 minutes unless the call asks for more, 10 at most),
// which a test or a check can outlast: each call asks for the most, and a call the tool stopped before its command
// exited is reported as timed out (124), never with the status the tool showed, which could pass for a red run.
const TOOL_TIMEOUT =
  'Give each Bash tool call the longest timeout the tool allows (600000 ms), so the tool stops no command before its own `timeout` does; if the tool still stops a call before its command exits, report that run with exit 124, a run that timed out, whatever status the tool showed.'
// A test entry may carry a note after its path; only the path is frozen. A path may be a directory: every file under
// it is hashed, in a stable order, so one changed file shows. The freeze keeps HASH's output in its run's output file;
// COMPARE later sets the files against it, by path and hash and in no order, and prints `same` or each file that
// differs, so no relay copies a hash.
const PATH_OF = /^\S+/
const HASH = '.claude/skills/pinax/workflows/bin/hash.sh {paths}'
const COMPARE = '.claude/skills/pinax/workflows/bin/compare.sh {frozen} {paths}'
// The code before the build, for a narrowed test's red run: a detached worktree at HEAD beside the checkout, under
// work/ as every worktree is. It holds the test files, and its own target/ directory, where its own dev script builds.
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
// start and the end its agent stamped; each run of a command, those run.sh stamped, and the load its stamp after it
// read.
const STAMP = '.claude/skills/pinax/workflows/bin/stamp.sh'
// The test author's brief on where to test (sdlc.test-at-the-seam) and what to stand in for an outside system
// (sdlc.weigh-each-stand-in).
const SEAM =
  "Test at the seam the story names, what a user of the code can observe: the pinax binary run as a program (the binary named by PINAX_BIN, its output, exit code and the files it writes in a store), or a crate's public API. Use the real tools wherever they run locally (git, gnupg, git-crypt), not a mock of them, through the harness (pinax_spec::Sandbox in tests/src/lib.rs). A test of an internal function, a call order or a private file settles the design before anyone has built it: write one only for an edge no outside test reaches, and say which edge. For each outside system the tests touch, choose a stand-in (an emulator, the real service in a container, or a fake we keep) by weighing what it costs to build, run and keep current against the proof it adds; where a cheaper route proves the same behaviour (a plan that cannot apply, a read-back, a probe against the real system), take that route. Report each outside system with the stand-in or the route you chose and why."

const str = { type: 'string' }
const strs = { type: 'array', items: str }
const obj = (properties, required = Object.keys(properties)) => ({ type: 'object', properties, required })
// run.sh's result, which one agent relays verbatim: whether it is final (every command ended), the command list's
// count and digest and the runs' sig (which the workflow derives again), and each run: its number, its command, its
// verdict (done, hung or timed out, never running or slow), its exit status, the bytes of its whole output, the load
// average it ran under (the one a hung or timed-out run was seen under, else the stamp's after it), its start and end,
// which run.sh stamps before the first command and after each, and the file that keeps its output; then each read the
// workflow asked for (run.sh tail of a run), by the run's number, with what it printed. review.js declares the same.
const RUNS = {
  type: 'object',
  properties: {
    final: { type: 'boolean' },
    count: { type: 'integer' },
    digest: { type: 'string' },
    sig: { type: 'string' },
    runs: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          n: { type: 'integer' },
          command: { type: 'string' },
          verdict: { type: 'string', enum: ['done', 'hung', 'timed out'] },
          exit: { type: 'integer' },
          bytes: { type: 'integer' },
          load: { type: 'string' },
          start: { type: 'string' },
          end: { type: 'string' },
          output_file: { type: 'string' },
        },
        required: ['n', 'command', 'verdict', 'exit', 'bytes', 'load', 'start', 'end', 'output_file'],
      },
    },
    reads: {
      type: 'array',
      items: {
        type: 'object',
        properties: { n: { type: 'integer' }, text: { type: 'string' } },
        required: ['n', 'text'],
      },
    },
  },
  required: ['final', 'count', 'digest', 'sig', 'runs', 'reads'],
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
const forms = `one per run and each in one of these forms, alone and never joined (\`scripts/dev test <paths>\` for test files, crates, or one test as path::name; never through run.sh or watch.sh, which the workflow adds itself)`
const quote = (s) => `'${String(s).split("'").join("'\\''")}'`
// Every command under timeout is one plain command (a script under bin/ for anything longer), never through bash -c:
// an agent's own bash -c asks the person at the desk for approval, and an unattended build must not. run.sh runs each
// command line it is given with bash itself, which asks nobody.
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
// The run.sh directories of the runs a relay was given but never relayed to a final result: each may still be going,
// detached. The next run stops them first (run.sh stop); the result names those still unstopped.
const unsettled = []
// The triage's report, once it answered: every result names it.
let triaged = null
// The objections raised and their rulings, the reviews and the fixes that answered them, as the build goes.
let objectionRounds = 0
// The build's attempts so far, for every report, a stopped one's too.
let buildAttempts = null
const objections = []
const reviews = []
const fixes = []
// Each step's start and end, as its agent stamped them, with the model and the effort its agent ran on, its role's
// ({step, phase, model, effort, start, end}, and a run's verdict, exit and load; a run's model and effort are its
// relay's): the test author, the triage, each red run, each build attempt, each run of the check, the arbiter, each
// fix, each review's lenses, verifier and checks, the done check, the measure and the causes. The time of each is known
// from them, and the run's wall time from the first start to the last end.
const timing = []
const clock = (step, phase, r, role, extra = {}) => {
  if (r && (r.start || r.end)) timing.push({ step, phase, model: role.model, effort: role.effort, start: r.start || null, end: r.end || null, ...extra })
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
    { label: 'causes', phase: 'Report', schema: CAUSED, model: ROLES.causes.model, effort: ROLES.causes.effort },
  )
  clock('causes', 'Report', named, ROLES.causes)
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
    attempts: buildAttempts,
    ...(triaged ? { triage: triaged } : {}),
    ...extra,
    checkRuns,
    causes,
    timing,
    ...(leftovers.length ? { leftovers } : {}),
    ...(unsettled.length ? { unsettled } : {}),
  }
}
const pathOf = (p) => p.match(PATH_OF)[0]
const prefix = `${args.checkout}/`
// A command as run.sh is given it: plain, as it is (a string), under the timeout written into it; or long (watched),
// the full check or a test command, which COMMAND must allow alone, run from the checkout or, by its absolute path,
// from a copy of the code, and taken on through watch.sh. read says how the relay reads its output (run.sh tail):
// its last lines, and the lines matching keep wherever they are; none for a run whose output nobody reads.
const LONG = '--long'
const READ = { lines: 20 }
const plainRun = (cmd, read = READ) => ({ command: cmd, mark: null, allowed: true, read })
const watched = (cmd, cd = null, read = READ) => ({ command: cd ? `${cd}/${cmd}` : cmd, mark: LONG, allowed: COMMAND.test(cmd), read })
// A word for the shell: as it is when nothing in it is special, else quoted.
const arg = (s) => (/^[A-Za-z0-9_.\/:=@%+-]+$/.test(s) ? s : quote(s))
// Where the checkout's runs keep their files: the run directory's runs/, by its path under the checkout's tmp/ (the
// skill makes it there), or else a directory of its own name there.
const runRel = args.runDir.replace(/\/+$/, '')
const runsRoot = `${runRel.startsWith(`${prefix}tmp/`) ? runRel.slice(prefix.length) : `tmp/pinax/${runRel.split('/').pop()}`}/runs`
// A path run.sh gave, absolute: as it is, or under the checkout.
const absolute = (p) => (String(p).startsWith('/') ? String(p) : `${prefix}${p}`)
// The relay's own rule for a filter that cuts long output: run.sh's commands go through `rtk bypass` where rtk is.
const BYPASS =
  'This machine may filter command output: first run `command -v rtk` once with the Bash tool. When it prints a path, run each run.sh command below as `rtk bypass <the command>`, exactly as written after the `rtk bypass `, so nothing cuts what it prints; when it prints nothing, run each exactly as written.'
// What run.sh writes, derived again from what a relay gives back, so a relay can neither drop, reorder nor invent a
// run, a stamp or a status, nor cut a read: the bytes of a string as UTF-8, and the first 16 hex digits of its sha256.
const utf8 = (s) => {
  const out = []
  for (const ch of String(s)) {
    const c = ch.codePointAt(0)
    if (c < 0x80) out.push(c)
    else if (c < 0x800) out.push(0xc0 | (c >> 6), 0x80 | (c & 63))
    else if (c < 0x10000) out.push(0xe0 | (c >> 12), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63))
    else out.push(0xf0 | (c >> 18), 0x80 | ((c >> 12) & 63), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63))
  }
  return out
}
const SHA_K = []
const SHA_H = []
for (let n = 2, found = 0; found < 64; n++) {
  let prime = true
  for (let d = 2; d * d <= n; d++) if (n % d === 0) prime = false
  if (!prime) continue
  if (found < 8) SHA_H.push((Math.pow(n, 1 / 2) % 1) * 4294967296 | 0)
  SHA_K.push((Math.pow(n, 1 / 3) % 1) * 4294967296 | 0)
  found++
}
const digest16 = (s) => {
  const bytes = utf8(s)
  const bits = bytes.length * 8
  bytes.push(0x80)
  while (bytes.length % 64 !== 56) bytes.push(0)
  for (let i = 7; i >= 0; i--) bytes.push(i >= 4 ? 0 : (bits >>> (i * 8)) & 255)
  const h = SHA_H.slice()
  const w = new Array(64)
  const rot = (x, n) => (x >>> n) | (x << (32 - n))
  for (let off = 0; off < bytes.length; off += 64) {
    for (let i = 0; i < 16; i++) w[i] = (bytes[off + 4 * i] << 24) | (bytes[off + 4 * i + 1] << 16) | (bytes[off + 4 * i + 2] << 8) | bytes[off + 4 * i + 3]
    for (let i = 16; i < 64; i++) {
      const s0 = rot(w[i - 15], 7) ^ rot(w[i - 15], 18) ^ (w[i - 15] >>> 3)
      const s1 = rot(w[i - 2], 17) ^ rot(w[i - 2], 19) ^ (w[i - 2] >>> 10)
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) | 0
    }
    let [a, b, c, d, e, f, g, hh] = h
    for (let i = 0; i < 64; i++) {
      const t1 = (hh + (rot(e, 6) ^ rot(e, 11) ^ rot(e, 25)) + ((e & f) ^ (~e & g)) + SHA_K[i] + w[i]) | 0
      const t2 = ((rot(a, 2) ^ rot(a, 13) ^ rot(a, 22)) + ((a & b) ^ (a & c) ^ (b & c))) | 0
      hh = g
      g = f
      f = e
      e = (d + t1) | 0
      d = c
      c = b
      b = a
      a = (t1 + t2) | 0
    }
    ;[a, b, c, d, e, f, g, hh].forEach((x, i) => (h[i] = (h[i] + x) | 0))
  }
  return h.map((x) => (x >>> 0).toString(16).padStart(8, '0')).join('').slice(0, 16)
}
// The digest of a command list as run.sh takes it (each mark and command, each followed by a NUL byte), and the sig of
// a runs array as run.sh prints it (each run's fields in its order).
const listDigest = (list) => digest16(list.map((c) => `${c.mark === LONG ? 'long' : 'plain'}\0${c.command}\0`).join(''))
const runsSig = (runs) =>
  digest16(
    `[${runs
      .map((x) => JSON.stringify({ n: x.n, command: x.command, verdict: x.verdict, exit: x.exit, bytes: x.bytes, load: x.load, start: x.start, end: x.end, output_file: x.output_file }))
      .join(',')}]`,
  )
// A read as run.sh tail printed it: its text and its last line, `-- run <n>: <shown> of <total> bytes`; null when that
// line is missing or does not match the text before it or the run's whole output (a read cut on its way).
const readOf = (text, run) => {
  const t = String(text).replace(/\n+$/, '')
  const m = t.match(/(?:^|\n)-- run (\d+): (\d+) of (\d+) bytes$/)
  if (!m || Number(m[1]) !== run.n || Number(m[3]) !== run.bytes) return null
  const body = t.slice(0, t.length - m[0].length).replace(/\n+$/, '')
  return utf8(body).length === Number(m[2]) ? body : null
}
// One relay: start (idempotent: it starts nothing when the directory already holds the same list), poll until final,
// then each read; it returns what they printed, verbatim, and never writes a stamp, a status or a line of its own.
const relay = (start, poll, reads, label, phase) =>
  agent(
    `From ${args.checkout}, run the run.sh commands below with the Bash tool, each as its own call, in the foreground and never in the background. ${BYPASS}\n\nFirst run this start command once. It runs under \`timeout\` and returns at once: it starts the workflow's commands through run.sh, detached, and they go on without you; when an earlier agent started them already it starts nothing and says so, which is fine.\n\n${start}\n\nThen run \`${poll}\` again and again, each time as its own call, until the JSON it prints says "final": true. Each poll waits 9 minutes at most and ends on its own, under its own \`timeout\`; give each Bash tool call the tool's longest timeout (600000 ms), and poll again whenever it prints "final": false or nothing at all, or the tool stopped it: the commands go on regardless.${
      reads.length
        ? ` Then run each of these reads once, in this order, each as its own call:\n\n${reads.map((x) => `${x.n}. ${x.command}`).join('\n')}\n\nReturn final, count, digest, sig and runs exactly as the last poll printed them, every field of every run unchanged, and in reads one entry per read: its number (n) and everything it printed, its last line (\`-- run …\`) included, verbatim.`
        : ' Return final, count, digest, sig and runs exactly as the last poll printed them, every field of every run unchanged, and reads empty.'
    } Add, drop or change nothing: never write a time, a status or a line yourself. Run nothing else, change nothing, and do not try to fix a failure.`,
    { label, phase, schema: RUNS, model: ROLES.runner.model, effort: ROLES.runner.effort },
  )
// Checks a relay's result against what run.sh wrote: {runs, texts} when it is final and whole, else {why}.
const checked = (r, all, reads) => {
  if (!r) return { why: 'the relay did not answer' }
  if (r.final !== true) return { why: "the relay's result was not final" }
  if (!Array.isArray(r.runs) || (r.count === 0 && !r.runs.length)) return { why: 'the run directory held no run: the start never ran', none: true }
  if (r.count !== all.length || r.digest !== listDigest(all)) return { why: "the relay's result is not this command list's (count or digest)" }
  if (r.runs.length !== all.length || !r.runs.every((x, i) => x.n === i + 1 && x.command === all[i].command)) return { why: "the relay's result skipped, added or reordered a command" }
  if (r.sig !== runsSig(r.runs)) return { why: "the relay changed a run's field (its sig does not match)" }
  const given = new Map((Array.isArray(r.reads) ? r.reads : []).map((x) => [x.n, x.text]))
  const texts = new Map()
  for (const x of reads) {
    const body = given.has(x.n) ? readOf(given.get(x.n), r.runs[x.n - 1]) : null
    if (body === null) return { why: given.has(x.n) ? `read ${x.n} was cut or changed on its way (its byte counts do not match)` : `the relay's result lacked read ${x.n}` }
    texts.set(x.n, body)
  }
  return { runs: r.runs, texts }
}
// An environment verdict: the run never got to its end on its own (hung, timed out, killed). Such a run is run again
// once, under a label of its own, before it counts: a slow machine never costs an implementer's attempt.
const environmental = (x) => x.verdict !== 'done' || x.exit === 137
// One list of commands through run.sh, in a directory of its own named after the label. A relay only starts run.sh as
// the workflow wrote it, polls it until the result is final, runs the reads and relays what they printed; the workflow,
// not the agent, checks it (checked). A result that is not valid is followed by another relay on the same directory,
// at most RELAYS times: its start starts nothing when the run is there already (a relay that died, a resumed
// workflow), so the commands never run twice, and its poll is idempotent on a run that ended. Each failed relay is a
// retry (a runner cause), never an implementer's attempt; when none gave a valid result, the run counts as lost (null)
// and its directory is left to be stopped by the next run first (run.sh stop, under timeout), so no two runs of the
// check or the tests share the worktree. A run with an environment verdict is run again once (environmental). A
// hung or timed-out run counts as exit 124, a plain command that timeout stopped as timed out. A long command COMMAND
// does not allow is never given. Each run returned carries its output as read (output) and the absolute path of its
// whole output (log); the stamps are run.sh's.
const runOnce = async (label, phase, list) => {
  const stops = unsettled.map((dir) => plainRun(timed(LIMIT, `${RUN} stop ${dir}`), null))
  const all = [...stops, ...list]
  const dir = `${runsRoot}/${label}`
  const start = `timeout -k 1m ${LIMIT} ${RUN} start ${arg(dir)} -- ${all.map((c) => `${c.mark ? `${c.mark} ` : ''}${quote(c.command)}`).join(' ')}`
  const poll = `timeout -k 10s ${POLL_LIMIT} ${RUN} poll ${arg(dir)}`
  const reads = all
    .map((c, i) => ({ n: i + 1, read: c.read }))
    .filter((x) => x.read)
    .map((x) => ({ n: x.n, command: `timeout -k 1m ${LIMIT} ${RUN} tail ${arg(dir)} ${x.n} --lines ${x.read.lines}${x.read.keep ? ` --keep ${quote(x.read.keep)}` : ''}` }))
  for (let k = 0; k <= RELAYS; k++) {
    const relayLabel = k === 0 ? label : `${label}-relay-${k + 1}`
    const r = await relay(start, poll, reads, relayLabel, phase)
    const v = checked(r, all, reads)
    if (v.runs) {
      unsettled.length = 0
      lastFailed = null
      const runs = v.runs.slice(stops.length).map((x, i) => {
        const one = { ...x, output: v.texts.get(x.n) || '', log: absolute(x.output_file) }
        return one.verdict !== 'done' ? { ...one, exit: 124 } : list[i].mark !== LONG && TIMED_OUT.includes(one.exit) ? { ...one, verdict: 'timed out' } : one
      })
      runs.forEach((x, i) => clock(runs.length === 1 ? label : `${label}-${i + 1}`, phase, x, ROLES.runner, { command: x.command, verdict: x.verdict, exit: x.exit, load: x.load || null }))
      return runs
    }
    const reported = r && Array.isArray(r.runs) ? r.runs : []
    const record = k < RELAYS ? retry : lastTry
    record(relayLabel, phase, v.why, JSON.stringify(reported.map((x) => x.command)), null, null)
  }
  unsettled.push(dir)
  return null
}
const run = async (label, phase, commands) => {
  const list = commands.map((c) => (typeof c === 'string' ? plainRun(c) : c))
  if (!list.every((c) => c.allowed)) return null
  const runs = await runOnce(label, phase, list)
  if (!runs || !runs.some(environmental)) return runs
  const why = runs.filter(environmental).map((x) => `${x.command} ${outcome(x)}`).join('; ')
  retry(label, phase, `an environment verdict, run again once: ${why}`, JSON.stringify(runs.map((x) => ({ command: x.command, verdict: x.verdict, exit: x.exit }))), runs[0].start, runs[runs.length - 1].end)
  return await runOnce(`${label}-rerun`, phase, list)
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
// A run's output as the workflow read it, and where the whole of it is.
const shown = (r) => (r ? `${r.output}${r.log ? `\n(its whole output: ${r.log})` : ''}` : '')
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
// The test files' frozen hashes: one run of HASH through run.sh, its output kept in its run's output file ({file,
// paths}); null when the run did not end done with exit 0.
const hashCommand = (paths) => plainRun(timed(LIMIT, HASH.replace('{paths}', paths.map(pathOf).join(' '))), { lines: 1 })
const frozenOf = (r, paths) => (r && r.verdict === 'done' && r.exit === 0 && r.output_file ? { file: r.output_file, paths: paths.map(pathOf) } : null)
// The test files against their frozen hashes, by path and hash and in no order (COMPARE): {same, diffs: [{kind, path}]}
// when it ran (exit 0 same, 1 different), else null, which counts as changed.
const compareCommand = (against, paths) =>
  plainRun(timed(LIMIT, COMPARE.replace('{frozen}', against.file).replace('{paths}', paths.map(pathOf).join(' '))), { lines: 40 })
const compared = (r) => {
  if (!r || r.verdict !== 'done' || (r.exit !== 0 && r.exit !== 1)) return null
  const lines = String(r.output).split('\n')
  const diffs = lines.map((l) => l.match(/^(changed|gone|new) (.+)$/)).filter(Boolean).map((m) => ({ kind: m[1], path: m[2] }))
  return { same: r.exit === 0 && lines.includes('same'), diffs }
}
// The sha256 TREE_HASH printed, from a run that exited 0; else null.
const treeHash = (r) => {
  const m = r && r.verdict === 'done' && r.exit === 0 ? String(r.output).match(/\b[0-9a-f]{64}\b/) : null
  return m ? m[0] : null
}
// A run that was hung or timed out failed, but never on an assertion: it is not red.
const isRed = (runs) => !!runs && runs.every((r) => r.verdict === 'done' && r.exit !== 0 && !TIMED_OUT.includes(r.exit) && !NOT_RED.test(r.output))
// How a red run's output is read: the lines NOT_RED judges by, then the last lines.
const RED_READ = { lines: 20, keep: KEEP }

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
    const runs = await run(label, 'Red', written.commands.map((c) => watched(c, null, RED_READ)))
    return runs ? { runs } : { error: 'the runner did not report each command it was given' }
  }
  const rel = [...new Set(written.tests.map(norm))]
  const outside = rel.filter((p) => p.startsWith('/') || p.split('/').includes('..'))
  if (outside.length) return { error: `a test path is outside the checkout: ${outside.join(', ')}` }
  const paths = rel
  const dir = `${args.checkout.replace(/\/+$/, '')}-${args.runDir.replace(/\/+$/, '').split('/').pop()}-${label}`
  const fill = (t) => t.split('{dir}').join(dir).split('{paths}').join(paths.join(' '))
  const runs = await run(label, 'Red', [
    plainRun(timed(LIMIT, fill(BASE)), { lines: 10 }),
    ...scope.commands.map((c) => watched(c, dir, RED_READ)),
    plainRun(timed(LIMIT, fill(UNBASE)), { lines: 10 }),
  ])
  if (!runs) return { error: `the runner did not report each command it was given; ${dir} may be left` }
  const removed = runs[runs.length - 1]
  if (removed.exit !== 0) leftovers.push({ worktree: dir, output: shown(removed) })
  if (runs[0].exit !== 0) return { error: `the copy of HEAD at ${dir} could not be made (exit ${runs[0].exit}): ${shown(runs[0])}` }
  return { runs: runs.slice(1, -1) }
}

// A test author writes tests until every run fails on an assertion; RED_ATTEMPTS rounds at most. A command in a form
// the workflow does not run (a brace list, a filter flag, an odd id) goes back to the author once, with the forms,
// apart from the rounds; a second one stops it. A red run that could not be made stops it with its own reason: the
// tests are not to blame.
const author = async (stage, ask, scope = null) => {
  let written = null
  let runs = null
  let again = ''
  let formsAsked = false
  for (let round = 1; round <= RED_ATTEMPTS; round++) {
    const label = formsAsked === round ? `${stage}-${round}-forms` : `${stage}-${round}`
    written = await agent(`${ask}\n\n${STAMPING}${again}`, { label, phase: 'Tests', schema: TESTS, model: ROLES.author.model, effort: ROLES.author.effort })
    if (!written) return { why: 'the test author did not answer' }
    clock(label, 'Tests', written, ROLES.author)
    // A path written with a shell brace list (dir/{a,b}.rs) is one path per item: the freeze hashes plain paths only.
    written.tests = [...new Set(written.tests.flatMap(braces))]
    // A test command alone: the workflow runs it through run.sh, and on through watch.sh, itself.
    const odd = written.commands.filter((c) => !COMMAND.test(c))
    if (odd.length && formsAsked === false) {
      formsAsked = round
      retry(label, 'Tests', 'a test command is not in a form the workflow runs', odd.join(' | '), written.start, written.end)
      again = `\n\nThese commands are not in a form the workflow runs: ${odd.join(' | ')}. Give your commands ${forms}: a plain path per test file, no brace list, no filter flag; one test as path::name.`
      round--
      continue
    }
    if (odd.length) return { why: `a test command is not one the workflow runs: ${odd.join(' | ')}`, tests: written }
    if (!written.tests.length) return { tests: written, red: null }
    if (!written.commands.length) return { why: 'the test author gave no command for its tests', tests: written }
    // Red only when every run fails, each on an assertion: a run that passes proves nothing new.
    const made = await redRuns(`red-${stage}-${round}`, written, scope)
    if (made.error) return { why: `the red run could not be made: ${made.error}`, tests: written }
    runs = made.runs
    if (isRed(runs)) return { tests: written, red: runs }
    again = `\n\nYour last tests were not red on an assertion in every run. Their runs:\n${JSON.stringify(runs.map((x) => ({ command: x.command, verdict: x.verdict, exit: x.exit, output: x.output, log: x.log })))}`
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
  `You triage one epic before anyone builds it, ${where}. ${rules} You only read: never edit, create or delete a file, and run nothing that changes the worktree, the index or a branch.\n\n${brief}\n\nRead the epic, the code its files list names and the code around it (what calls it, what it calls, its tests, the docs that describe it), then report from that evidence, never from the declared size alone:\n\n- The size. The files the change must touch, fixtures and docs aside as the stories index counts them (docs/design/stories/index.md#epic-sizes); each file it must change that its files list misses (none when the list names them all); the lines of code and the lines of tests it should change, apart; the contexts' crates and the other parts it crosses (crates/<name>, nix/, the skills). Then the size they make, by these rules: ${SIZE_RULE} Say why in size_evidence.\n- The risk: low, medium or high, by the harm a mistake in this change could do and how hard it would be to see or undo. Report each trigger you found, from this fixed list only, with where you found it: ${TRIGGERS.join('; ')}. Say why in risk_evidence.\n- The done check: whether it can hold against the code once this epic is built (holds false, with why, when it names something this change cannot make true: a command that does not exist and that the epic does not add, a file outside its reach, a state of another epic), and the commands that prove it on the branch at the end, one per run, each in one of these forms, alone and never joined: \`scripts/dev test <paths>\`, \`scripts/dev check\` (the full check) or \`scripts/dev check --nix\` (the full check and the Nix package's build), with a command for each dev test or check run the done check names (a build whose commands leave one out stops); none only when the done check names no command (a person check).\n\n${STAMPING}`,
  { label: 'triage', phase: 'Triage', schema: TRIAGE, model: ROLES.triage.model, effort: ROLES.triage.effort },
)
if (!triage) return await stop('escalate', 'the triage did not answer')
triaged = triage
clock('triage', 'Triage', triage, ROLES.triage)
if (!SIZES[triage.size]) {
  return await stop('blocked', `the triage finds ${epic.id} bigger than M (${triage.files.length} files, about ${triage.code_lines} lines of code and ${triage.test_lines} of tests, across ${triage.modules.join(', ') || 'no module named'}): split it in the story. ${triage.size_evidence}`)
}
if (triage.missing.length) {
  return await stop('blocked', `${epic.id}'s files list misses ${triage.missing.join(', ')}, which the change must touch: add them to the story`)
}
if (!triage.done_check.holds) return await stop('blocked', `${epic.id}'s done check cannot hold against the code: ${triage.done_check.why}`)
const oddDone = triage.done_check.commands.filter((c) => !COMMAND.test(c))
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
// no lens or round the declared size calls for is lost. The implementer's and the fixers' model and effort, the rounds'
// base and what sends a fix to review again follow the risk; M adds a round.
const sizes = Object.keys(SIZES)
const sized = sizes[Math.max(sizes.indexOf(epic.size), sizes.indexOf(triage.size))]
const risk = RISKS[triage.risk]
const model = risk.model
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
// The frozen hashes ({file, paths}), or null when there are no tests to freeze.
let frozen = null
if (tests.tests.length) {
  frozen = frozenOf(await sh('freeze-tests', 'Red', hashCommand(tests.tests)), tests.tests)
  if (!frozen) return await stop('escalate', 'the test files could not be hashed', { tests })
}

// An objection to a test: an arbiter that wrote neither the tests nor the code rules on each against the story; an
// upheld one sends the test back to its author, whose narrowed test must be red against the code before the build,
// and is frozen again. One round per build; it returns what the next attempt is told, or why the build stops.
const object = async (label, raised) => {
  objectionRounds++
  phase('Objection')
  const from = timing.length
  const ruled = await agent(
    `You are the arbiter of objections to an epic's tests, ${where}. ${rules} You wrote neither the tests nor the code, and you only read: never edit, create or delete a file.\n\n${brief}\n\nThe tests are ${tests.tests.join(', ')}. ${label.startsWith('fix') ? 'A fixer' : 'The implementer'} objects to some of them:\n${JSON.stringify(raised, null, 2)}\n\nRule on each against the story and its epic: uphold an objection only when the story does not require what the test pins down and the simpler design it names would still meet every criterion and the done check; otherwise reject it. When unsure, reject: the tests stand. Give one ruling per objection, naming its test exactly as the objection does (its path, or path::name), with why.\n\n${STAMPING}`,
    { label: `arbiter-${label}`, phase: 'Objection', schema: RULINGS, model: ROLES.arbiter.model, effort: ROLES.arbiter.effort },
  )
  clock(`arbiter-${label}`, 'Objection', ruled, ROLES.arbiter)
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
  // One run sets the narrowed tests against the old freeze (COMPARE), then freezes them again (HASH).
  const narrowedPaths = narrowed.tests.tests
  const refrozenRuns = narrowedPaths.length
    ? await run(`refreeze-${label}`, 'Objection', [...(frozen ? [compareCommand(frozen, narrowedPaths)] : []), hashCommand(narrowedPaths)])
    : []
  const refrozen = narrowedPaths.length ? frozenOf(refrozenRuns && refrozenRuns[refrozenRuns.length - 1], narrowedPaths) : null
  if (narrowedPaths.length && !refrozen) return { stop: await stop('escalate', 'the narrowed test files could not be hashed', { tests, objections }) }
  const against = frozen && narrowedPaths.length ? compared(refrozenRuns[0]) : { same: true, diffs: [] }
  if (!against) return { stop: await stop('escalate', 'the narrowed test files could not be compared with their frozen copies', { tests, objections }) }
  // A frozen file changed or gone outside the upheld rulings' paths; a new file is no frozen one.
  const touched = against.diffs.filter((d) => d.kind !== 'new' && !opens(named, norm(d.path))).map((d) => norm(d.path))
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
      { label: `${label}-${attempt}`, phase: fixing ? 'Fix' : 'Build', schema: fixing ? FIXED : BUILT, model, effort },
    )
    const step = `${label}-${attempt}`
    const stage = fixing ? 'Fix' : 'Build'
    if (!fixing) buildAttempts = attempt
    clock(step, stage, built, { model, effort })
    if (open && built && built.objections.length) {
      // An objection is ruled on only against the tests as they were frozen: an attempt that also changed them counts
      // as a failed attempt, so no edit of its own can ride into the next freeze.
      // A comparison that gave no result (its relays all failed, or it could not run) is the runner's failure: it
      // stops the build as such, and never passes for changed tests, which would burn the attempt and drop the
      // objection.
      const before = frozen ? compared(await sh(`objected-${label}-${attempt}`, 'Objection', compareCommand(frozen, tests.tests))) : { same: true }
      if (!before) return { stop: await stop('escalate', `the test files could not be compared with their frozen copies before ${step}'s objection was ruled on`, { tests, objections }) }
      if (!before.same) {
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
    // One run: the tree's hash, the full check, the tree's hash again, then the test files against their freeze.
    const ran = await run(`check-${label}-${attempt}`, fixing ? 'Fix' : 'Build', [
      plainRun(timed(LIMIT, TREE_HASH), { lines: 1 }),
      watched(CHECK),
      plainRun(timed(LIMIT, TREE_HASH), { lines: 1 }),
      ...(frozen ? [compareCommand(frozen, tests.tests)] : []),
    ])
    const checks = ran ? ran[1] : null
    const hashed = ran && treeHash(ran[0]) === treeHash(ran[2]) ? treeHash(ran[0]) : null
    checkRuns.push({ label: step, ...(checks ? { verdict: checks.verdict, exit: checks.exit, load: checks.load || null, start: checks.start || null, end: checks.end || null } : { verdict: null }) })
    // A run with no valid result after its relays, or a comparison that could not run, is the runner's failure: it
    // stops the build as such, and never counts as an attempt that failed or changed the tests.
    if (!ran) return { stop: await stop('escalate', `the relays of ${step}'s check gave no valid result`, { tests, objections }) }
    const now = frozen ? compared(ran[3]) : { same: true }
    if (!now) return { stop: await stop('escalate', `the test files could not be compared with their frozen copies after ${step}`, { tests, objections }) }
    const changed = !now.same
    if (built && checks && checks.verdict === 'done' && checks.exit === 0 && !changed) {
      lastPass = hashed ? { label: `${label}-${attempt}`, hash: hashed } : null
      return { built, checks, attempts: attempt }
    }
    failure = changed
      ? '\n\nThe test files were changed: restore them exactly (git diff shows how) and make the code pass them instead.'
      : `\n\nThe last attempt did not pass. \`${CHECK}\` ${outcome(checks)}:\n${shown(checks)}`
    const record = attempt < ATTEMPTS ? retry : lastTry
    record(
      step,
      stage,
      !built ? `the ${fixing ? 'fixer' : 'implementer'} did not answer` : changed ? 'the attempt changed the frozen test files' : `\`${CHECK}\` ${outcome(checks)}`,
      checks ? shown(checks) : '',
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

const reviewOnce = async (dir) => {
  try {
    return await workflow(
      { scriptPath: args.reviewScript },
      { checkout: args.checkout, runDir: `${args.runDir}/${dir}`, size: sized, risk: { level: triage.risk, triggers }, target: 'local', story: args.story, passed: lastPass },
    )
  } catch (e) {
    return { error: String(e) }
  }
}
// A review whose checks gave no result (its relays failed) or an environment verdict (hung, timed out, killed) is run
// again once, in a directory of its own: that is the machine's or the runner's, never the change's, and never a fix
// round. A review still without a result for its checks stops the build as such.
const unchecked = (r) => !!r && !r.error && !!r.findings && (!r.checks || (!r.checks.reused && (r.checks.verdict !== 'done' || r.checks.exit === 137)))
const review = async (n) => {
  const r = await reviewOnce(`review-${n}`)
  if (!unchecked(r)) return r
  retry(`review-${n}`, 'Review', "the review's checks gave no result, or an environment verdict: the review runs again once", JSON.stringify(r.checks || null), null, null)
  if (Array.isArray(r.timing)) r.timing.forEach((t) => timing.push({ ...t, step: `review-${n}:${t.step}`, phase: 'Review', part: t.phase }))
  const again = await reviewOnce(`review-${n}-again`)
  return unchecked(again) ? { ...again, error: `review ${n}'s checks gave no result twice: ${JSON.stringify(again.checks || null)}` } : again
}

// Review, then at most `rounds` fix rounds (the risk's, one more for M); a fix is reviewed again only when it fixed a
// finding of a severity the risk's `again` names. A review after the last round whose checks fail, or that still keeps a critical or high finding,
// stops the build; a lesser finding it keeps is reported as open, for whoever lands the change. Every kept finding ends
// in exactly one of: fixed or answered as wrong (a fixer's reasoned no-change, in the fix round's answers), or unfixed
// in the result: one the fix round did not answer, or one the last review kept with no round left. An unfixed finding
// of a severity the risk's `again` names stops the build (escalate) before the done check: it never lands as done.
const unfixed = []
phase('Review')
for (let n = 1; ; n++) {
  const r = await review(n)
  reviews.push(r)
  // Review's own timing (its lenses, its verifier, its checks, each with the model and the effort it ran on), in the
  // run's, under the Review phase.
  if (r && Array.isArray(r.timing)) r.timing.forEach((t) => timing.push({ ...t, step: `review-${n}:${t.step}`, phase: 'Review', part: t.phase }))
  if (!r || r.error || !r.findings) return await stop('escalate', `review ${n} did not complete: ${r && r.error}`, { tests, build, reviews, fixes, objections })
  const kept = r.findings.filter((f) => f.kept)
  if (!kept.length && r.checks && r.checks.exit === 0) break
  if (n > rounds) {
    unfixed.push(...kept.map((f) => ({ review: n, ...f, why: 'no fix round was left' })))
    const serious = kept.filter((f) => f.severity === 'critical' || f.severity === 'high')
    if (serious.length || !r.checks || r.checks.exit !== 0) {
      return await stop('escalate', `review ${n} still keeps ${serious.length} critical or high finding(s)${r.checks && r.checks.exit === 0 ? '' : ' and the checks fail'} after ${rounds} fix round(s), the most a size ${sized} epic of ${triage.risk} risk gets`, { tests, build, reviews, fixes, objections, unfixed })
    }
    break
  }
  phase('Fix')
  // The fix round's time is the cost of the findings it answers: set where it begins before it can stop the run.
  fixSpans[n - 1] = [timing.length]
  const fixed = await settle(
    `fix-${n}`,
    `You answer a review of the epic you can find in the working tree. ${brief}\n\nFor each finding below, fix it, or show it is wrong with the evidence you read; answer every id. ${r.checks && r.checks.exit !== 0 ? `The checks failed too; make them pass:\n${shown(r.checks)}\n\n` : ''}${JSON.stringify(kept, null, 2)}`,
  )
  if (fixed && fixed.stop) return fixed.stop
  fixSpans[n - 1][1] = timing.length
  fixes.push(fixed)
  if (!fixed) return await stop('escalate', `the fixes for review ${n} did not pass the checks`, { tests, build, reviews, fixes, objections, unfixed })
  const fixedIds = new Set(fixed.built.answers.filter((a) => a.outcome === 'fixed').map((a) => a.id))
  // A kept finding the fix round did not answer (neither fixed nor shown wrong) is unfixed, whatever comes next.
  const answered = new Set(fixed.built.answers.filter((a) => a.outcome === 'fixed' || a.outcome === 'wrong').map((a) => a.id))
  unfixed.push(...kept.filter((f) => !answered.has(f.id)).map((f) => ({ review: n, ...f, why: `fix-${n} did not answer it` })))
  if (!kept.some((f) => fixedIds.has(f.id) && risk.again.includes(f.severity))) break
  phase('Review')
}

// An unfixed finding at or above the risk's threshold (a severity its `again` names) never lands as done.
const blocking = unfixed.filter((f) => risk.again.includes(f.severity))
if (blocking.length) {
  return await stop('escalate', `${blocking.length} kept finding(s) at or above ${triage.risk} risk's threshold (${risk.again.join(', ')}) were never fixed or answered: ${blocking.map((f) => `review ${f.review} ${f.id} (${f.severity}, ${f.lens})`).join('; ')}`, { tests, build, reviews, fixes, objections, unfixed })
}

// The done check, proven on the branch itself: each command the triage named (every run the epic's done check names
// among them, as the triage was held to), run in the checkout as it now is, and each run reported; none only for a
// done check that names no command, which the report leaves to David. One that fails, hangs or times out stops the build: the change does not land on a done check
// that did not hold.
// The full check among them is not run again while the tree's hash is still the one the last passing check ran on
// (as review reuses it): it is reported as reused.
phase('Done check')
let reusedCheck = null
if (lastPass && triage.done_check.commands.includes(CHECK)) {
  const now = treeHash(await sh('done-tree-hash', 'Done check', plainRun(timed(LIMIT, TREE_HASH), { lines: 1 })))
  if (now && now === lastPass.hash) reusedCheck = { command: CHECK, verdict: 'done', exit: 0, reused: true, from: lastPass.label, hash: now }
}
const doneCommands = triage.done_check.commands.filter((c) => !(reusedCheck && c === CHECK))
const doneRan = doneCommands.length ? await run('done-check', 'Done check', doneCommands.map((c) => watched(c))) : []
const doneCheck = doneRan && triage.done_check.commands.map((c) => (reusedCheck && c === CHECK ? reusedCheck : doneRan[doneCommands.indexOf(c)]))
if (!doneCheck) return await stop('escalate', `the done check's runner did not report each of ${triage.done_check.commands.join(' | ')}`, { tests, build, reviews, fixes, objections })
const unproven = doneCheck.filter((r) => r.verdict !== 'done' || r.exit !== 0)
if (unproven.length) {
  return await stop('escalate', `the done check did not hold on the branch: ${unproven.map((r) => `${r.command} ${outcome(r)}`).join('; ')}`, { tests, build, reviews, fixes, objections, doneCheck })
}

// The change's actual size, code and tests apart, fixtures and docs aside and a moved file once, against the bound of
// its declared size.
phase('Report')
const bound = SIZES[epic.size]
const measured = await sh('measure', 'Report', plainRun(timed(LIMIT, MEASURE), { lines: 2 }))
const counted = measured && measured.exit === 0 ? String(measured.output).match(/code files (\d+) lines (\d+) tests files (\d+) lines (\d+)/) : null
const actual = counted
  ? { code: { files: Number(counted[1]), lines: Number(counted[2]) }, tests: { files: Number(counted[3]), lines: Number(counted[4]) } }
  : null
const over = actual
  ? actual.code.files + actual.tests.files > bound.files || (bound.lines !== null && actual.code.lines + actual.tests.lines > bound.lines)
  : null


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
  // The implementer's and the fixers' model and effort (their risk's), and each other role's (ROLES); review's are in
  // each of its steps in the timing.
  knobs: { model, effort, roles: ROLES, rounds, again: risk.again },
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
