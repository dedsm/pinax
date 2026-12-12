export const meta = {
  name: 'feat',
  description: 'Builds one ready epic of a story: a triage sizes it and rates its risk from the code, a test author writes failing tests at the seam, one implementer makes them and the checks pass without touching them or objects to one, then review and the fix rounds its size and risk allow, and its done check runs on the branch',
  whenToUse: 'Called by /pinax:feat once the story and epic are ready; not run directly.',
  phases: [{ title: 'Triage' }, { title: 'Tests' }, { title: 'Red' }, { title: 'Build' }, { title: 'Objection' }, { title: 'Review' }, { title: 'Fix' }, { title: 'Done check' }, { title: 'Report' }],
}
// The project's specifics (config.js, beside this script: args.configScript, by its absolute path): the dev command,
// the test and check forms, the red rule, the risk triggers, the size rules, the seam, the copy of the code before
// the build, the CPU source. Nothing below names the project.
const CONFIG = await workflow({ scriptPath: args.configScript })

// args: {checkout, runDir, story, epic, criteria, configScript}
//   checkout, runDir, story, configScript: absolute paths. The skill copies the loop into <runDir>/loop/ first
//   (bin/freeze.sh) and launches <runDir>/loop/feat.js with configScript <runDir>/loop/config.js, the first time and on
//   a resume alike, so the args and every prompt are the same both times and the run uses that copy throughout.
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
// lines are a size's bound, from the stories index (CONFIG.sizeWhere): the actual size is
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
            enum: CONFIG.triggers,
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
// The sizes, as the stories index gives them (CONFIG.sizeRule, CONFIG.sizeWhere), which the triage sizes an epic
// by; SIZES holds their bounds.
const SIZE_RULE = CONFIG.sizeRule
// The causes, a fixed list (M0.01e): the report gives every retried attempt, escalation (or blocked triage),
// objection and kept review finding one of them, with its evidence, named by an agent at the end of the run. The retro
// (retro.js) counts them across runs and proposes a guardrail for what repeats; it names them as this list does.
const CAUSES = {
  'spec gap': 'the story or its epic lacks what the build needs: missing information, a files list that misses a file, a done check the code cannot meet',
  'test defect': 'a frozen test that is wrong: it pins down what the story does not ask, or no right build can pass it',
  implementation: "the builder's own mistake: the implementer's or a fixer's code, or what a review finding found in it",
  environment: 'the machine, not the change: load, a timeout, a hung run, a dirty tree, a tool that failed',
  runner: 'the runner: a relay that did not report, a rule or a prompt of feat or review that sent the build wrong',
  workflow: 'the workflow script itself: an error it threw, a state it cannot handle (an empty change after a passing build, a command it will not give)',
}
// One round of objections to the tests per build, the implementer's and the fixers' together.
const OBJECTION_ROUNDS = 1
// A test or check command: one of the project's forms (CONFIG.command), each alone. In a copy of the code the
// workflow runs the copy's own dev command by its absolute path (<copy>/<dev> …): no cd. The workflow runs each as a
// long run of run.sh (RUN), which takes it on through watch.sh: no test command names either.
const COMMAND = new RegExp(CONFIG.command)
// The checks, as the build and its fixes must pass them.
const CHECK = CONFIG.check
// Every list of commands the workflow runs goes through run.sh, by its path: `run.sh start <dir> -- <command>…`
// starts them, detached, and returns at once; `run.sh poll <dir>` waits 9 minutes at most, in the foreground, well
// inside the Bash tool's 10, and prints one compact JSON result in RUNS's shape, final once every command ended, with
// no command and no output text in it, so it stays under the ~2,000 characters this machine's command-output filter
// (rtk) keeps, even for 25 runs. run.sh runs the commands in order, every one even after one fails, stamps the time
// and the load before the first and after each, and gives each run's exit status, its verdict and its fact: whether a
// red run is red (RED_PATTERNS, which it is given), or its output's last line (a hash, a count, a comparison). No
// output passes through an agent: an implementer or a fixer is given the file that keeps a run's whole output, and
// reads it.
// A command after --long (the full check, a test command) it takes on through watch.sh, beside it, to a verdict: done,
// or hung (neither its output nor its CPU time moved for 5 minutes, or its processes ended with no exit status) or
// timed out (past 30 minutes), which watch.sh stops and which are never red and never a pass. Its directory: under the
// run directory's runs/ in the checkout, one per label; start is idempotent on a directory that holds the same command
// list (a relay that died, a resumed workflow), and moves aside one that holds another. A run no relay saw to the end
// is stopped by the next run first (`run.sh stop`), its long runs too.
// The copy of the build loop this run uses from its start to its end (LOOP, in the run directory, where config.js is):
// every command names the copy's run.sh, watch.sh and bin/ scripts, and review runs the copy's review.js, so a build
// that changes the loop's own files never loads them mid-run. Every path in a command the workflow writes is absolute:
// an agent's Bash tool may run anywhere (a session's directory, not the checkout), and run.sh runs the commands it is
// given from the checkout (-C) itself.
const CHECKOUT = args.checkout.replace(/\/+$/, '')
const RUN_DIR = args.runDir.replace(/\/+$/, '')
const LOOP = String(args.configScript).replace(/\/[^/]*$/, '')
const RUN = `${LOOP}/run.sh`
// A poll ends on its own within 9 minutes; its timeout only guards one that would not, inside the Bash tool's 10.
const POLL_LIMIT = '570s'
// A relay that gave no valid result (none, one not final, one whose runs or reads do not match what run.sh wrote) is
// followed by another relay on the same run directory, whose start starts nothing again, at most this many times,
// before the run counts as lost: a relay's failure never costs an implementer's attempt.
const RELAYS = 2
// A run reached an assertion only when a test runner's summary says a test failed, and nothing says the run never
// reached one: the project's red rule (CONFIG.red), extended regular expressions run.sh applies to each red run's whole
// output (its fact, red or no). Anything else that fails is not red, nor is a hung or timed-out run. No output reaches
// the workflow.
const RED_PATTERNS = CONFIG.red
// Every command an agent runs, runs in the foreground. The workflow's own commands go through run.sh, its test runs
// and full check on through watch.sh, whose overall limit is 30 minutes (WATCH_LIMIT). Under timeout: a test or a check
// an agent runs itself (the test author, the implementer, the fixers) for 9 minutes, killed 10 seconds later, below the
// Bash tool's own 10-minute cap, so the tool never has to stop one (GNU timeout moves itself to a process group of its
// own, and a command the tool stopped could outlive the call and collide with the workflow's next check); anything
// longer is the workflow's to run, through run.sh. Anything else (run.sh start and stop, the hashes, the copy of the
// code, the measure) runs for 5 minutes, killed a minute later. timeout exits 124 when it stopped the command, 137 when
// it had to kill it: a failed run, never a red one.
const AGENT_TEST_LIMIT = '-k 10s 9m'
const WATCH_LIMIT = '30m'
const LIMIT = '5m'
const TIMED_OUT = [124, 137]
const TOOL_TIMEOUT =
  "Give each Bash tool call the longest timeout the tool allows (600000 ms), which is longer than any `timeout` you run a command under, so the tool stops no command itself. A test or a check that its `timeout -k 10s 9m` stops took longer than an agent's call may: say so and go on with what you know, and never run it again for longer, nor in the background; the workflow runs the full check and the long runs itself, through run.sh, and tells you their results."
// A test entry may carry a note after its path; only the path is frozen. A path may be a directory: every file under
// it is hashed, in a stable order, so one changed file shows. The freeze keeps HASH's output in its run's output file;
// COMPARE later sets the files against it, by path and hash and in no order, and prints `same` or each file that
// differs, so no relay copies a hash.
const PATH_OF = /^\S+/
const HASH = `${LOOP}/bin/hash.sh {paths}`
const COMPARE = `${LOOP}/bin/compare.sh {named} {frozen} {paths}`
// The code before the build, for a narrowed test's red run: a detached worktree at HEAD beside the checkout (CONFIG.base). It holds the test files, and its own target/ directory, where its own dev script builds.
const BASE = CONFIG.base.split('{loop}').join(LOOP)
const UNBASE = CONFIG.unbase.split('{loop}').join(LOOP)
// The working tree's hash, printed as one sha256 line: every tracked file and every untracked one git does not ignore,
// by its path and content, each ignored path aside (CONFIG.ignore: scratch, the run directories); a deleted tracked
// file drops out of it, and
// the index plays no part. It only reads. Taken before and after each full check, it goes with a check that passed
// when both agree, and feat hands review the last one: review, which changes nothing, takes it the same way and runs
// the full check again only when it differs (M0.01g). review.js holds the same command. It runs under pipefail, so a
// failed stage (git outside a repository, a file it cannot read) fails the run instead of hashing what got through.
const TREE_HASH = `${LOOP}/bin/tree-hash.sh${CONFIG.ignore.map((p) => ` ${p}`).join('')}`
// The change's actual size against HEAD, untracked files included (the ignored paths aside): the files changed and the
// lines added plus deleted, of code and of tests (CONFIG.measureRules.tests) apart, printed as `code files <n> lines <n>
// tests files <n> lines <n>`. A path CONFIG.measureRules.skip matches (fixtures, docs, lock files) counts in neither. A
// moved file counts once, by its new path, with only the lines it changed, whether git mv or mv moved it: the working
// tree is staged into a throwaway index (a file of its own in the git directory, removed on exit), so git's rename
// detection sees a deleted file and an untracked one as a move. It changes nothing: HEAD, the index, the stashes and
// the working tree stay as they were.
const MEASURE = CONFIG.measure.split('{loop}').join(LOOP)
const MEASURE_ARGS = ['--tests', CONFIG.measureRules.tests, '--skip', CONFIG.measureRules.skip, ...CONFIG.ignore.flatMap((p) => ['--ignore', p])]
// The CPU source watch.sh reads, when the project names one (else the run's process tree), and the project's teardown
// after a run is stopped (none when empty).
const CPU = (CONFIG.cpu || '').split('{loop}').join(LOOP)
const ON_STOP = (CONFIG.onStop || '').split('{loop}').join(LOOP)
// The time and the load, stamped by an agent since the Workflow runtime refuses a clock (M0.01e): the UTC time on its
// first line, the load average (1, 5 and 15 minutes) from /proc/loadavg on its second. Each step of the report has the
// start and the end its agent stamped; each run of a command, those run.sh stamped, and the load its stamp after it
// read.
const STAMP = `${LOOP}/bin/stamp.sh`
// The test author's brief on where to test (sdlc.test-at-the-seam) and what to stand in for an outside system
// (sdlc.weigh-each-stand-in).
const SEAM = CONFIG.seam

const str = { type: 'string' }
const strs = { type: 'array', items: str }
const obj = (properties, required = Object.keys(properties)) => ({ type: 'object', properties, required })
// run.sh's poll result, which one agent relays verbatim: whether it is final (every command ended), the command list's
// count and digest, t0 (when the run started), the runs' sig (which the workflow derives again), and each run as an
// array: its number, its verdict (done, hung or timed out), its exit status, its start and end (seconds after t0), the
// load average it ran under and its fact (red or no for a red run, the last line of its output for one that asked).
// No command and no output passes through the relay. review.js declares the same.
const RUNS = {
  type: 'object',
  properties: {
    final: { type: 'boolean' },
    count: { type: 'integer' },
    digest: { type: 'string' },
    t0: { type: 'string' },
    moved: { type: 'integer' },
    sig: { type: 'string' },
    runs: { type: 'array', items: { type: 'array' } },
  },
  required: ['final', 'count', 'digest', 't0', 'moved', 'sig', 'runs'],
}
// The test author's report: one command per run, each in a form COMMAND allows, and the stand-in chosen for each
// outside system.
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
// Every agent that does a step of the build stamps its own start and end (stamping()).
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
// Where the checkout is, for an agent whose Bash tool may run elsewhere.
const CHECKOUT_NOTE = `Your checkout is ${CHECKOUT}. The Bash tool's working directory may be elsewhere: never cd. Run project commands by absolute path (\`${CHECKOUT}/${CONFIG.dev} test …\`, ${CONFIG.devNote}), use \`git -C ${CHECKOUT}\` for git, and read and edit files by absolute path.`
const where = `in the checkout ${args.checkout} (absolute paths; scratch files only in ${args.checkout}/${CONFIG.scratch}/, never /tmp)`
const rules = `${CONFIG.rules} Never commit, push, or start other agents. ${CHECKOUT_NOTE} Never run a command through \`bash -c\` or \`sh -c\` or after a \`cd … &&\`, and put anything longer than one command in a script file under ${CHECKOUT}/${CONFIG.scratch}/ and run that by its absolute path, since a shell -c or a cd chain asks the person at the desk for approval and this build runs unattended. Run every shell command in the foreground under \`timeout\` (\`timeout ${AGENT_TEST_LIMIT}\` for a test or a check, \`timeout ${LIMIT}\` for anything else that could hang) and never in the background, where a shell can leave you waiting for good. ${TOOL_TIMEOUT}`
const brief = `Story ${args.story}. Epic ${epic.id}: ${epic.title} (size ${epic.size}).\nDone when: ${epic.done_when}\nFiles it changes: ${epic.files.join('; ')}\nThe story's criteria: ${args.criteria.map((c) => `${c.label} [${c.tag}] ${c.text}`).join(' | ')}`
// The forms the test author reports its commands in stay as typed at the checkout's root: you run them by their absolute
// path, and the workflow runs them from the checkout.
const forms = `${CONFIG.forms}; report each as typed at the checkout's root, without the checkout's path in front (you run them by their absolute path, the workflow runs them from the checkout)`
// A stop the top of the workflow turns into a report, with its cause named: an environment verdict twice, a state the
// workflow cannot handle.
const halt = (cause, why) => {
  throw { stopCause: cause, why }
}
const quote = (s) => `'${String(s).split("'").join("'\\''")}'`
// Every command under timeout is one plain command (a script under bin/ for anything longer), never through bash -c:
// an agent's own bash -c asks the person at the desk for approval, and an unattended build must not. run.sh runs each
// command line it is given with bash itself, which asks nobody.
// Data a command takes (a pattern from config.js) goes after it, each word quoted: the plain part is still checked.
const timed = (limit, cmd, data = []) => {
  if (!/^[A-Za-z0-9_.\/:=+@,%~^ -]+$/.test(cmd)) halt('workflow', `not one plain command, which the workflow will not give an agent: ${cmd}`)
  return `timeout -k 1m ${limit} ${cmd}${data.map((d) => ` ${quote(d)}`).join('')}`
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
// A function, not a constant: its command names the checkout, which main checks first, so a path the workflow will not
// give an agent stops the build with a report instead of failing before it starts.
const stamping = () => `Stamp your own time, since the workflow cannot read a clock: first of all, run \`${timed(LIMIT, STAMP)}\` with the Bash tool, in the foreground under its \`timeout\` and never in the background, and report the time it prints as start; last of all, once everything else is done, run it again and report the time it prints as end.`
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
  // An item whose cause the workflow knows (an environment verdict twice, its own error) keeps it; the agent names
  // the rest.
  const known = items.filter((item) => item.cause)
  if (known.length === items.length) return items.map((item) => ({ ...item, evidence: item.evidence || item.what }))
  const named = await ask(
    `You name the cause of each thing that went wrong or took another try in one build of an epic, ${where}. ${rules} You only read: never edit, create or delete a file, and run nothing that changes the worktree, the index or a branch.\n\n${brief}\n\n${stamping()}\n\nFor each item below give one cause, from this fixed list only (CAUSES): ${Object.entries(CAUSES).map(([name, what]) => `${name} (${what})`).join('; ')}. Read what the item gives and, where that is not enough, the story, the tests, the code and the run directory ${args.runDir}; then give the evidence for the cause you name: what you read that shows it (a file:line, a line of output, the story's words), never the item restated. When two causes played a part, name the one whose fix would have prevented the item. Answer every id once.\n\n${JSON.stringify(items.filter((item) => !item.cause), null, 2)}`,
    { label: 'causes', phase: 'Report', schema: CAUSED, model: ROLES.causes.model, effort: ROLES.causes.effort },
  )
  clock('causes', 'Report', named, ROLES.causes)
  const by = new Map((named ? named.causes : []).map((c) => [c.id, c]))
  return items.map((item) => {
    if (item.cause) return { ...item, evidence: item.evidence || item.what }
    const c = by.get(item.id)
    return { ...item, cause: c ? c.cause : null, evidence: c ? c.evidence : 'no cause named: the agent that names them did not answer for it' }
  })
}
// A stop (escalate or blocked) reports, as the done report does, the cause of each item and the timing so far. Its
// own item is the last try that ended the run, with that try's time, when one did; a blocked triage's is the triage's.
// The loop's section of the result, on every stop: its faults, their counts by kind, the minutes they cost (from
// their stamps: a rerun's runs, a retried author's answer), the agents they cost, the tokens (null: the session fills
// usage after the run), every relay's label, and a one-line summary, which the run also logs.
const minutesOf = (f) => (f.at && f.end ? Math.max(0, new Date(f.end).getTime() - new Date(f.at).getTime()) / 60000 : 0)
const loopReport = () => {
  const counts = {}
  faults.forEach((f) => (counts[f.kind] = (counts[f.kind] || 0) + 1))
  const byKind = {}
  faults.forEach((f) => (byKind[f.kind] = Math.round(((byKind[f.kind] || 0) + minutesOf(f)) * 10) / 10))
  const minutes = Math.round(faults.reduce((m, f) => m + minutesOf(f), 0) * 10) / 10
  const summary = faults.length ? `loop: ${Object.entries(counts).map(([k, n]) => `${k} ${n}`).join(', ')}; ${minutes} min` : 'loop: clean'
  log(summary)
  return { faults, counts, minutes, minutesByKind: byKind, agents: faults.reduce((n, f) => n + f.agents, 0), tokens: null, relays: relayLabels, summary }
}
const stop = async (status, why, extra = {}, cause = null) => {
  const kind = status === 'escalate' ? 'escalation' : status
  const last = lastFailed
  lastFailed = null
  const blocker = status === 'blocked' && triaged ? triaged : {}
  const ending = last
    ? { kind, step: last.step, phase: last.phase, what: why, detail: tail(`${last.what}: ${last.detail}`), start: last.start, end: last.end }
    : { kind, step: status, what: why, start: blocker.start || null, end: blocker.end || null }
  const causes = await account([cause ? { ...ending, cause, evidence: why } : ending])
  return {
    status,
    why,
    epic: epic.id,
    attempts: buildAttempts,
    // The run's token use: the workflow cannot see it; the session that ran it fills it from the completion notice.
    usage: null,
    ...(triaged ? { triage: triaged } : {}),
    loop: loopReport(),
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
// from a copy of the code, and taken on through watch.sh. fact says what run.sh decides from its output: red (a red
// run), last (its last line), or nothing.
const LONG = '--long'
const plainRun = (cmd, fact = null) => ({ command: cmd, mark: null, allowed: true, fact })
const watched = (cmd, cd = null, fact = null) => ({ command: `${cd || CHECKOUT}/${cmd}`, mark: LONG, allowed: COMMAND.test(cmd), fact })
// A word for the shell: as it is when nothing in it is special, else quoted.
const arg = (s) => (/^[A-Za-z0-9_.\/:=@%+-]+$/.test(s) ? s : quote(s))
// Where the checkout's runs keep their files: the run directory's runs/, by its absolute path.
const RUNS_ROOT = `${RUN_DIR}/runs`
// A path, absolute: as it is, or under the checkout.
const absolute = (p) => (String(p).startsWith('/') ? String(p) : `${prefix}${p}`)
// The relay's own rule for a filter that cuts long output: run.sh's commands go through `rtk bypass` where rtk is.
const BYPASS =
  'This machine may filter command output: first run `command -v rtk` once with the Bash tool. When it prints a path, run each run.sh command below as `rtk bypass <the command>`, exactly as written after the `rtk bypass `, so nothing cuts what it prints; when it prints nothing, run each exactly as written.'
// What run.sh writes, derived again from what a relay gives back, so a relay can neither drop, reorder nor invent a
// run, a stamp, a verdict or a fact: the bytes of a string as UTF-8, and the first 16 hex digits of its sha256.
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
// The loop's own faults, apart from the epic's (the result's loop section): each event the loop itself caused or
// suffered, {kind, step, label, at, end, detail, agents}: a relay rejected (rejected-relay), another relay on the same
// run (relay-retry), a hung or timed-out run run again (hung, timed-out), a run lost (runner-stop), a stop for the
// environment or the workflow itself (environment-stop, workflow-error), a folder moved aside (stale-folder), a test
// command in a form the loop does not run (forms-retry); at and end are run.sh's or the agent's stamps, agents the
// agent calls it cost. relayLabels: every relay agent's label, so its tokens can be attributed later.
const faults = []
const relayLabels = []
const fault = (kind, step, label, detail, span = {}, agents = 0) =>
  faults.push({ kind, step, label, at: span.start || null, end: span.end || null, detail: String(detail || '').slice(0, 300), agents })
// The digest of a command list as run.sh takes it (`red`, the red pattern, `notred`, the not-red pattern, `cpu`, the
// CPU source, `onstop`, the teardown, `checkout`, the checkout the commands run from (-C), then each
// mark, fact and command, every one followed by a NUL byte), and the sig of a result (t0, a newline, and the runs
// array exactly as run.sh prints it).
const listDigest = (pats, list) =>
  digest16(['red', pats.red, 'notred', pats.notRed, 'cpu', CPU, 'onstop', ON_STOP, 'checkout', CHECKOUT, ...list.flatMap((c) => [c.mark === LONG ? 'long' : 'plain', c.fact || 'none', c.command])].map((x) => `${x}\0`).join(''))
const runsSig = (t0, moved, runs) => digest16(`${t0}\n${moved}\n${JSON.stringify(runs)}`)
// A run.sh stamp: t0, a UTC time, and seconds after it.
const at = (t0, s) => new Date(new Date(t0).getTime() + s * 1000).toISOString().replace(/\.\d{3}Z$/, 'Z')
// The resume key. Each run's directory is named after its label and a short hash of every answer an agent other than a
// runner gave so far in this run (and the key its caller passed in, args.key): a resumed workflow replays the same
// answers from its cache, so its runs find their own directories and start nothing again; when an earlier agent ran
// fresh (its answer is new), every run after it gets a directory of its own and runs fresh too, so no result of an
// earlier tree passes for this one's. ask() is agent() for every agent but the runner, noting its answer.
const answered = []
const note = (label, v) => {
  answered.push(`${label}\0${JSON.stringify(v === undefined ? null : v)}`)
  return v
}
const runKey = () => digest16([String(args.key || ''), ...answered.slice().sort()].join('\n')).slice(0, 8)
const ask = async (prompt, opts) => note(opts.label, await agent(prompt, opts))
// One relay: start (idempotent: it starts nothing when the directory already holds the same list), then poll until
// final; it returns what the last poll printed, verbatim, and never writes a stamp, a status or a line of its own.
// Start prints the list's digest, which the prompt gives too: a start typed wrong (another list) is typed again at
// once, which stops the wrong run and moves it aside, instead of being caught only once that run ended.
const relay = (start, poll, digest, label, phase) =>
  agent(
    `The Bash tool's working directory may be anywhere: never cd. Every command below names its paths absolutely: run each exactly as written, with the Bash tool, each as its own call, in the foreground and never in the background. When the start or the poll command itself cannot run (exit 126 or 127, or "No such file or directory"), stop there and return final false, count 0, digest, t0 and sig empty, moved 0 and runs empty: invent nothing. ${BYPASS}\n\nFirst run this start command once. It runs under \`timeout\` and returns at once: it starts the workflow's commands through run.sh, detached, and they go on without you; when an earlier agent started them already it starts nothing and says so, which is fine. Its last line is \`digest <16 hex digits>\`, which must be digest ${digest}. When it prints another digest, the command was not run exactly as written: run the start command again at once, character for character as written here (it stops the run the other one started and moves it aside), at most twice more.\n\n${start}\n\nThen run \`${poll}\` again and again, each time as its own call, until the JSON it prints says "final": true. Each poll waits 9 minutes at most and ends on its own, under its own \`timeout\`; give each Bash tool call the tool's longest timeout (600000 ms), and poll again whenever it prints "final": false or nothing at all, or the tool stopped it: the commands go on regardless. Return final, count, digest, t0, moved, sig and runs exactly as the last poll printed them, every run's array unchanged. Add, drop or change nothing: never write a time, a status or a line yourself. Run nothing else, read no output, change nothing, and do not try to fix a failure.`,
    { label, phase, schema: RUNS, model: ROLES.runner.model, effort: ROLES.runner.effort },
  )
// Checks a relay's result against what run.sh wrote: {runs} when it is final, whole and this list's, else {why}. Each
// run comes back as {n, command, verdict, exit, start, end, load, fact, output_file, log}: its command the workflow's
// own, its stamps run.sh's, its output in output_file and log (both absolute).
const checked = (r, all, pats, dir) => {
  if (!r) return { why: 'the relay did not answer' }
  if (r.final !== true) return { why: "the relay's result was not final" }
  if (r.count === 0 && Array.isArray(r.runs) && !r.runs.length) return { why: 'the run directory held no run: the start never ran' }
  if (r.count !== all.length || r.digest !== listDigest(pats, all)) return { why: "the relay's result is not this command list's (count or digest)" }
  if (!Array.isArray(r.runs) || r.runs.length !== all.length) {
    return { why: `the run ended before its last command, or the relay dropped a run (${Array.isArray(r.runs) ? r.runs.length : 0} of ${all.length})` }
  }
  const shape = (x, i) =>
    Array.isArray(x) && x.length === 7 && x[0] === i + 1 && ['done', 'hung', 'timed out'].includes(x[1]) && [x[2], x[3], x[4]].every(Number.isInteger) && typeof x[5] === 'string' && typeof x[6] === 'string'
  if (!r.runs.every(shape)) return { why: "a run in the relay's result is not in run.sh's shape" }
  if (!/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(String(r.t0))) return { why: "the relay's t0 is not a time" }
  if (!Number.isInteger(r.moved)) return { why: "the relay's moved is not a number" }
  if (r.sig !== runsSig(r.t0, r.moved, r.runs)) return { why: "the relay changed a run's field (its sig does not match)" }
  return {
    runs: r.runs.map(([n, verdict, exit, s, e, load, fact], i) => ({
      n,
      command: all[i].command,
      verdict,
      exit,
      start: at(r.t0, s),
      end: at(r.t0, e),
      load,
      fact,
      output_file: `${dir}/out/${n}`,
      log: absolute(`${dir}/out/${n}`),
    })),
  }
}
// An environment verdict: the run never got to its end on its own (hung, timed out, killed).
const environmental = (x) => x.verdict !== 'done' || x.exit === 137
// A command as run.sh's start takes it: its mark, its fact, then the command line, quoted.
const entry = (c) => `${c.mark ? `${c.mark} ` : ''}${c.fact ? `--fact ${c.fact} ` : ''}${quote(c.command)}`
// One list of commands through run.sh, in a directory of its own under RUNS_ROOT named after its label and the resume
// key. Any run no relay saw to its end is stopped first, in the same list (run.sh stop), so no two runs of the check
// or the tests share the worktree. A relay only starts run.sh as the workflow wrote it and polls it until the result is
// final; the workflow, not the agent, checks it (checked). A result that is not valid is followed by another relay on
// the same directory, at most RELAYS times: its start starts nothing when the run is there already, and its poll is
// idempotent on a run that ended; then the run counts as lost (null), its directory unsettled. A relay's failure is
// the runner's, never an attempt's.
const runOnce = async (label, phase, list, runner = RUN) => {
  const stops = unsettled.map((dir) => ({ command: timed(LIMIT, `${RUN} stop ${dir}`), mark: null, fact: null, allowed: true }))
  const all = [...stops, ...list]
  const pats = all.some((c) => c.fact === 'red') ? RED_PATTERNS : { red: '', notRed: '' }
  const dir = `${RUNS_ROOT}/${label}-${runKey()}`
  const start = `timeout -k 1m ${LIMIT} ${runner} start ${arg(dir)} -C ${arg(CHECKOUT)}${pats.red ? ` --red ${quote(pats.red)} --not-red ${quote(pats.notRed)}` : ''}${CPU ? ` --cpu ${quote(CPU)}` : ''}${ON_STOP ? ` --on-stop ${quote(ON_STOP)}` : ''} -- ${all.map(entry).join(' ')}`
  const poll = `timeout -k 10s ${POLL_LIMIT} ${runner} poll ${arg(dir)}`
  const digest = listDigest(pats, all)
  for (let k = 0; k <= RELAYS; k++) {
    const relayLabel = k === 0 ? label : `${label}-relay-${k + 1}`
    relayLabels.push(relayLabel)
    if (k > 0) fault('relay-retry', label, relayLabel, 'another relay polls the same folder', {}, 1)
    const r = await relay(start, poll, digest, relayLabel, phase)
    const v = checked(r, all, pats, dir)
    if (v.runs) {
      if (r.moved) fault('stale-folder', label, relayLabel, `start moved an earlier ${dir} aside`)
      unsettled.length = 0
      const runs = v.runs.slice(stops.length)
      runs.forEach((x, i) => clock(runs.length === 1 ? label : `${label}-${i + 1}`, phase, x, ROLES.runner, { command: x.command, verdict: x.verdict, exit: x.exit, load: x.load || null }))
      relaySettled()
      return runs
    }
    if (r) fault('rejected-relay', label, relayLabel, v.why)
    relayFailed(relayLabel, phase, v.why, k === RELAYS)
  }
  fault('runner-stop', label, label, `no relay gave a valid result in ${RELAYS + 1} tries`)
  unsettled.push(dir)
  return null
}
// A runner's failure is a retry (the runner's cause), and the last one the try that ends the run; a valid result
// clears it.
const relayFailed = (label, phase, why, last) => (last ? lastTry : retry)(label, phase, why, '', null, null)
const relaySettled = () => {
  lastFailed = null
}
// A list of commands (run.sh), its environment verdicts run again once, under a label of its own, without counting an
// attempt; a second environment verdict stops the build with the cause environment: never a red run, a pass, a failed
// attempt or a fix round. A long command COMMAND does not allow is never given.
const run = async (label, phase, commands) => {
  const list = commands.map((c) => (typeof c === 'string' ? plainRun(c) : c))
  if (!list.every((c) => c.allowed)) return null
  const runs = await runOnce(label, phase, list)
  if (!runs || !runs.some(environmental)) return runs
  const why = runs.filter(environmental).map((x) => `${x.command} ${outcome(x)}`).join('; ')
  // One relay runs the whole list again: the faults share that one agent.
  runs.filter(environmental).forEach((x, i) => fault(x.verdict === 'hung' ? 'hung' : 'timed-out', label, label, `${x.command} ${outcome(x)}`, x, i === 0 ? 1 : 0))
  retry(label, phase, `an environment verdict, run again once: ${why}`, JSON.stringify(runs.map((x) => ({ command: x.command, verdict: x.verdict, exit: x.exit }))), runs[0].start, runs[runs.length - 1].end)
  const again = await runOnce(`${label}-rerun`, phase, list)
  if (again && again.some(environmental)) {
    halt('environment', `${label}: an environment verdict twice: ${again.filter(environmental).map((x) => `${x.command} ${outcome(x)}`).join('; ')}`)
  }
  return again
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
      : `${r.verdict === 'hung' ? 'hung (neither its output nor its CPU time moved for 5 minutes, or its processes ended with no exit status)' : `timed out (past its ${WATCH_LIMIT} limit)`} and was stopped${r.load ? `, under a load average of ${r.load}` : ''}: neither red nor a pass`
// A run as an agent is told of it: its command, its outcome, and the file that keeps its whole output, which the agent
// reads itself.
const shown = (r) => (r ? `\`${r.command}\` ${outcome(r)}; its whole output is in ${r.log}: read it with the Read tool` : '')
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
// paths}, each path a file or directory, a test name dropped); null when the run did not end done with exit 0.
const frozenPaths = (paths) => [...new Set(paths.map(norm))]
const hashCommand = (paths) => plainRun(timed(LIMIT, HASH.replace('{paths}', frozenPaths(paths).join(' '))))
const frozenOf = (r, paths) => (r && r.verdict === 'done' && r.exit === 0 ? { file: r.output_file, paths: frozenPaths(paths) } : null)
// The test files against their frozen hashes, by path and hash and in no order (COMPARE), its last line the fact:
// `same`, or `differs <n> touched <m>`, m the files that changed or went outside the paths named (--named). {same,
// differs, touched} when it ran (exit 0 same, 1 different), else null, which is the runner's failure, never changed
// tests.
const compareCommand = (against, paths, named = []) =>
  plainRun(timed(LIMIT, COMPARE.replace('{named}', named.map((p) => `--named ${p}`).join(' ')).replace('{frozen}', against.file).replace('{paths}', frozenPaths(paths).join(' ')).replace(/ +/g, ' ')), 'last')
const compared = (r) => {
  if (!r || r.verdict !== 'done') return null
  if (r.exit === 0 && r.fact === 'same') return { same: true, differs: 0, touched: 0, log: r.log }
  const m = r.exit === 1 ? String(r.fact).match(/^differs (\d+) touched (\d+)$/) : null
  return m ? { same: false, differs: Number(m[1]), touched: Number(m[2]), log: r.log } : null
}
// Whether a run ended done with exit 0.
const ok = (r) => !!r && r.verdict === 'done' && r.exit === 0
// The sha256 TREE_HASH printed (its fact), from a run that exited 0; else null.
const treeHash = (r) => {
  const m = r && r.verdict === 'done' && r.exit === 0 ? String(r.fact).match(/^([0-9a-f]{64})\b/) : null
  return m ? m[1] : null
}
// Red only when every run is, by run.sh's fact (RED_PATTERNS): a hung or timed-out run never is.
const isRed = (runs) => !!runs && runs.length > 0 && runs.every((r) => r.fact === 'red')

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
  const command = new RegExp(CONFIG.testAlone).test(path) ? CONFIG.testCommand.split('{id}').join(id) : null
  return command && COMMAND.test(command) ? command : null
}

// The red runs of a test author's tests, as {runs} or, when they could not be made, {error}. Before the build: the
// author's commands, in the checkout. Once the build has begun (scope given): only the narrowed tests, each run on
// its own by scope.commands, in a detached worktree at HEAD (the code before the build) holding the test files as they
// are now.
const redRuns = async (label, written, scope) => {
  if (!scope) {
    // One run per test, each red on its own: a run of two files where one fails is not two red tests.
    const each = [...new Set(written.tests.map(alone))]
    if (each.includes(null)) return { error: `a test the dev script cannot run alone: ${written.tests.filter((t) => !alone(t)).join(', ')}` }
    const runs = await run(label, 'Red', each.map((c) => watched(c, null, 'red')))
    return runs ? { runs } : { error: 'the runner did not report each command it was given' }
  }
  const rel = [...new Set(written.tests.map(norm))]
  const outside = rel.filter((p) => p.startsWith('/') || p.split('/').includes('..'))
  if (outside.length) return { error: `a test path is outside the checkout: ${outside.join(', ')}` }
  const paths = rel
  // Beside the checkout, named after the run, the label and the resume key: a resumed run's copy at the same path is
  // removed first (base.sh), and a fresh one gets its own.
  const dir = `${CHECKOUT}-${args.runDir.replace(/\/+$/, '').split('/').pop()}-${label}-${runKey()}`
  const fill = (t) => t.split('{dir}').join(dir).split('{paths}').join(paths.join(' '))
  const runs = await run(label, 'Red', [
    plainRun(timed(LIMIT, fill(BASE))),
    ...scope.commands.map((c) => watched(c, dir, 'red')),
    plainRun(timed(LIMIT, fill(UNBASE))),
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
const author = async (stage, task, scope = null) => {
  let written = null
  let runs = null
  let again = ''
  let formsAsked = false
  for (let round = 1; round <= RED_ATTEMPTS; round++) {
    const label = formsAsked === round ? `${stage}-${round}-forms` : `${stage}-${round}`
    written = await ask(`${task}\n\n${stamping()}${again}`, { label, phase: 'Tests', schema: TESTS, model: ROLES.author.model, effort: ROLES.author.effort })
    if (!written) return { why: 'the test author did not answer' }
    clock(label, 'Tests', written, ROLES.author)
    // A path written with a shell brace list (dir/{a,b}.rs) is one path per item: the freeze hashes plain paths only.
    written.tests = [...new Set(written.tests.flatMap(braces))]
    // A test command alone: the workflow runs it through run.sh, and on through watch.sh, itself.
    const odd = written.commands.filter((c) => !COMMAND.test(c))
    if (odd.length && formsAsked === false) {
      formsAsked = round
      fault('forms-retry', label, label, odd.join(' | '), written, 1)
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
    again = `\n\nYour last tests were not red on an assertion in every run: each test runs on its own, and each must fail on an assertion. Their runs (read each whole output with the Read tool):\n${runs.map((x) => `- ${shown(x)}${x.fact === 'red' ? ' (red)' : ' (not red)'}`).join('\n')}`
    const record = round < RED_ATTEMPTS ? retry : lastTry
    record(
      `${stage}-${round}`,
      'Tests',
      'the tests were not red on an assertion in every run',
      JSON.stringify(runs.map((x) => ({ command: x.command, verdict: x.verdict, exit: x.exit, red: x.fact === 'red', log: x.log }))),
      written.start,
      runs.length ? runs[runs.length - 1].end : written.end,
    )
  }
  return { why: 'the tests never failed on an assertion', tests: written, redRun: runs }
}

// The build itself. Whatever stops it gives a report, so the skill writes result.json on every stop: a halt (halt())
// with the cause it names, and any error the workflow throws with the cause workflow.
const main = async () => {
  // The run uses the loop's copy in its run directory, made by the skill before it launched this one from there.
  // Every command names the checkout's absolute path: one a shell would split or read otherwise is never given out.
  for (const p of [CHECKOUT, RUN_DIR]) {
    if (!/^\/[A-Za-z0-9_.\/:=+@,%~^-]+$/.test(p)) halt('workflow', `every command names the checkout and the run directory by their absolute paths, plain (letters, digits and _ . / : = + @ , % ~ ^ -), and ${p} is not one`)
  }
  if (LOOP !== `${RUN_DIR}/loop`) {
    halt('workflow', `feat runs from its run's copy of the loop: copy it with bin/freeze.sh ${RUN_DIR}/loop, then launch ${RUN_DIR}/loop/feat.js with configScript ${RUN_DIR}/loop/config.js (this run's config is ${args.configScript})`)
  }
if (!SIZES[epic.size]) return await stop('escalate', `the epic's size must be one of ${Object.keys(SIZES).join(', ')}, not ${epic.size}`)

// The triage reads the epic, the code its files list names and the code around it, and reports the size and the risk
// from that evidence. It stops the build, naming why, when the epic is bigger than M, its files list misses a file it
// must change, or its done check cannot hold against the code: each is the story's to settle, not the build's.
phase('Triage')
const TRIGGERS = TRIAGE.properties.triggers.items.properties.trigger.enum
const triage = await ask(
  `You triage one epic before anyone builds it, ${where}. ${rules} You only read: never edit, create or delete a file, and run nothing that changes the worktree, the index or a branch.\n\n${brief}\n\nRead the epic, the code its files list names and the code around it (what calls it, what it calls, its tests, the docs that describe it), then report from that evidence, never from the declared size alone:\n\n- The size. The files the change must touch, fixtures and docs aside as the stories index counts them (${CONFIG.sizeWhere}); each file it must change that its files list misses (none when the list names them all); the lines of code and the lines of tests it should change, apart; the parts it crosses (${CONFIG.sizeParts}). Then the size they make, by these rules: ${SIZE_RULE} Say why in size_evidence.\n- The risk: low, medium or high, by the harm a mistake in this change could do and how hard it would be to see or undo. Report each trigger you found, from this fixed list only, with where you found it: ${TRIGGERS.join('; ')}. Say why in risk_evidence.\n- The done check: whether it can hold against the code once this epic is built (holds false, with why, when it names something this change cannot make true: a command that does not exist and that the epic does not add, a file outside its reach, a state of another epic), and the commands that prove it on the branch at the end, one per run, each in one of these forms, alone and never joined, each as typed at the checkout's root, without the checkout's path in front (the workflow runs them from the checkout): ${CONFIG.doneForms}, with a command for each test or check run the done check names (a build whose commands leave one out stops); none only when the done check names no command (a person check).\n\n${stamping()}`,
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
const doneKind = (text) => [...String(text).matchAll(new RegExp(CONFIG.doneKinds, 'g'))].map((m) => m[1])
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
  `You are the test author for one epic, ${where}. ${rules}\n\n${brief}\n\nWrite the tests that prove this epic's done check and the story's \`test\` criteria this epic delivers, where the repository keeps them: ${CONFIG.testsWhere}.\n\n${SEAM}\n\nWrite no implementation: the tests must fail now, on an assertion or an expected failure, not on a compile error: drive the binary as a program, so a test of a command that does not exist yet still compiles and fails on what it asserts. Once red, your test files are frozen: the implementer may not touch them, so they must already pass the formatters and the static checks the project runs on tests (lint, types), every helper included; only the failures that wait on the implementation may remain. Report the test files you wrote, the commands that run exactly them, ${forms}, which criterion each proves, what you could not test and why (person criteria), and each stand-in you chose.`,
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
  const ruled = await ask(
    `You are the arbiter of objections to an epic's tests, ${where}. ${rules} You wrote neither the tests nor the code, and you only read: never edit, create or delete a file.\n\n${brief}\n\nThe tests are ${tests.tests.join(', ')}. ${label.startsWith('fix') ? 'A fixer' : 'The implementer'} objects to some of them:\n${JSON.stringify(raised, null, 2)}\n\nRule on each against the story and its epic: uphold an objection only when the story does not require what the test pins down and the simpler design it names would still meet every criterion and the done check; otherwise reject it. When unsure, reject: the tests stand. Give one ruling per objection, naming its test exactly as the objection does (its path, or path::name), with why.\n\n${stamping()}`,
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
    ? await run(`refreeze-${label}`, 'Objection', [...(frozen ? [compareCommand(frozen, narrowedPaths, named)] : []), hashCommand(narrowedPaths)])
    : []
  const refrozen = narrowedPaths.length ? frozenOf(refrozenRuns && refrozenRuns[refrozenRuns.length - 1], narrowedPaths) : null
  if (narrowedPaths.length && !refrozen) return { stop: await stop('escalate', 'the narrowed test files could not be hashed', { tests, objections }) }
  const against = frozen && narrowedPaths.length ? compared(refrozenRuns[0]) : { same: true, touched: 0 }
  if (!against) return { stop: await stop('escalate', 'the narrowed test files could not be compared with their frozen copies', { tests, objections }) }
  // A frozen file changed or gone outside the upheld rulings' paths; a new file is no frozen one.
  if (against.touched) {
    return { stop: await stop('escalate', `the narrowed tests changed ${against.touched} frozen file(s) no upheld ruling names (each is listed in ${against.log})`, { tests, objections, narrowed: narrowed.tests }) }
  }
  tests = narrowed.tests
  frozen = refrozen
  return {
    note: `\n\nThe arbiter ruled on the objections:\n${JSON.stringify(ruled.rulings, null, 2)}\nThe upheld ones went back to the test author, who narrowed them. The tests are now ${tests.tests.join(', ')}, frozen again; the work so far is in the working tree. Objections are closed for this build: make the code pass them.`,
  }
}

// What the implementer and the fixers must pass: the full check and every command the done check runs at the end.
const mustPass = [...new Set([CHECK, ...triage.done_check.commands])].map((c) => `\`${CHECKOUT}/${c}\``).join(', ')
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
    const built = await ask(
      `${task}\n\n${where}. ${rules} The test files ${tests.tests.join(', ') || '(none)'} are fixed: do not change them in any way.${challenge} Docs go in the same change. Work until ${mustPass} pass with no failure: the full check, and the commands the epic's done check runs on the branch at the end, which must hold too.\n\n${stamping()}${failure}`,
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
      plainRun(timed(LIMIT, TREE_HASH), 'last'),
      watched(CHECK),
      plainRun(timed(LIMIT, TREE_HASH), 'last'),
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
      : `\n\nThe last attempt did not pass: ${shown(checks)}`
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

// One review (review.js), in a directory of its own under the run directory, with the resume key so far (its runs'
// directories go on from it), feat's last passing check and the runs no relay saw to their end (review stops them
// first, and returns those it left). checksOnly runs its checks alone. Its result is noted for
// the resume key, as an agent's answer is.
const reviewOnce = async (dir, extra = {}) => {
  let r
  try {
    r = await workflow(
      { scriptPath: absolute(`${LOOP}/review.js`) },
      { checkout: args.checkout, runDir: `${args.runDir}/${dir}`, size: sized, risk: { level: triage.risk, triggers }, target: 'local', story: args.story, passed: lastPass, key: runKey(), loop: LOOP, config: CONFIG, unsettled: [...unsettled], ...extra },
    )
  } catch (e) {
    r = { error: String(e) }
  }
  // Review stops the runs feat left unsettled before its own, and hands back those it left: the next run stops them.
  if (r && Array.isArray(r.unsettled)) unsettled.splice(0, unsettled.length, ...r.unsettled)
  return note(dir, r)
}
const mergeTiming = (n, r) => {
  if (r && r.loop) {
    r.loop.faults.forEach((f) => faults.push({ ...f, step: `review-${n}:${f.step}` }))
    r.loop.relays.forEach((l) => relayLabels.push(`review-${n}:${l}`))
  }
  if (r && Array.isArray(r.timing)) r.timing.forEach((t) => timing.push({ ...t, step: `review-${n}:${t.step}`, phase: 'Review', part: t.phase }))
}
// A review whose checks gave no result (their relays failed) runs its checks alone once more (checksOnly), never its
// lenses, and never a fix round; review.js itself runs a check with an environment verdict again once, so a check
// that still has one stops the build with the cause environment: at most two full checks per review. An empty change
// after a build that passed is the workflow's to explain, never the code's: it stops the build with the cause
// workflow.
const review = async (n) => {
  const r = await reviewOnce(`review-${n}`)
  if (!r || r.error || !r.findings) return r
  if (r.assessment === 'nothing to review') {
    mergeTiming(n, r)
    halt('workflow', `review ${n} found no change against HEAD after a build that passed its checks: the build's files are missing from the working tree, or were committed by someone else`)
  }
  if (r.checks) {
    if (!r.checks.reused && environmental(r.checks)) {
      mergeTiming(n, r)
      halt('environment', `review ${n}'s check had an environment verdict twice: ${outcome(r.checks)}`)
    }
    return r
  }
  retry(`review-${n}`, 'Review', "the review's checks gave no result: they run again alone", '', null, null)
  mergeTiming(n, r)
  const c = await reviewOnce(`review-${n}-checks`, { checksOnly: true })
  mergeTiming(n, c)
  if (!c || c.error || !c.checks) return { ...r, timing: [], loop: null, error: `review ${n}'s checks gave no result twice${c && c.error ? `: ${c.error}` : ''}` }
  if (!c.checks.reused && environmental(c.checks)) halt('environment', `review ${n}'s check had an environment verdict twice: ${outcome(c.checks)}`)
  const kept = r.findings.filter((f) => f.kept)
  const assessment = c.checks.exit !== 0 || kept.some((f) => f.severity === 'critical' || f.severity === 'high') ? 'request changes' : r.notRun.length ? 'incomplete' : kept.length ? 'notes' : 'approve'
  return { ...r, timing: [], loop: null, checks: c.checks, assessment }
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
  mergeTiming(n, r)
  if (!r || r.error || !r.findings) return await stop('escalate', `review ${n} did not complete: ${r && r.error}`, { tests, build, reviews, fixes, objections })
  const kept = r.findings.filter((f) => f.kept)
  if (!kept.length && r.checks && r.checks.exit === 0) break
  if (n > rounds) {
    unfixed.push(...kept.map((f) => ({ review: n, ...f, why: 'no fix round was left' })))
    const serious = kept.filter((f) => risk.again.includes(f.severity))
    if (serious.length || !r.checks || r.checks.exit !== 0) {
      return await stop('escalate', `review ${n} still keeps ${serious.length} finding(s) at or above ${triage.risk} risk's threshold (${risk.again.join(', ')})${r.checks && r.checks.exit === 0 ? '' : ' and the checks fail'} after ${rounds} fix round(s), the most a size ${sized} epic of ${triage.risk} risk gets`, { tests, build, reviews, fixes, objections, unfixed })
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
  const now = treeHash(await sh('done-tree-hash', 'Done check', plainRun(timed(LIMIT, TREE_HASH), 'last')))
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
const measured = await sh('measure', 'Report', plainRun(timed(LIMIT, MEASURE, MEASURE_ARGS), 'last'))
const counted = measured && measured.exit === 0 ? String(measured.fact).match(/code files (\d+) lines (\d+) tests files (\d+) lines (\d+)/) : null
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
  usage: null,
  loop: loopReport(),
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
}
try {
  return await main()
} catch (e) {
  const known = e && typeof e === 'object' && e.stopCause
  fault(known && e.stopCause === 'environment' ? 'environment-stop' : 'workflow-error', 'stop', 'stop', known ? e.why : String(e && e.message ? e.message : e))
  return await stop('escalate', known ? e.why : `the workflow threw: ${e && e.message ? e.message : String(e)}`, {}, known ? e.stopCause : 'workflow')
}
