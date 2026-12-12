export const meta = {
  name: 'review',
  description: 'Reviews one change: read-only lenses chosen by its size and its risk run in parallel, one verifier keeps or drops each finding against the code, then the checks run',
  whenToUse: 'Called by /pinax:review and by the feat workflow; not run directly.',
  phases: [{ title: 'Diff' }, { title: 'Lenses' }, { title: 'Verify' }, { title: 'Checks' }],
}

// args: {checkout, runDir, size, risk, target, story?, passed?}
//   checkout, runDir, story: absolute paths. runDir exists and is empty; the diff is written there.
//   size: XS, S or M, the epic's size; it picks the size's lenses (LENSES).
//   risk: {level, triggers?}, as feat's triage rated it: level low, medium or high; triggers the risk triggers found
//   (each a string, from feat's fixed list, with where), none when omitted. Any trigger adds the risk's lenses
//   (RISK_LENSES): the review takes the union (M0.01d). Every lens is told the risk and its triggers.
//   target: "local" (uncommitted changes, untracked files included) or "<base>...<head>" (a committed range).
//   passed: from feat only, its last full check that passed ({label, hash}) and the working tree's hash (TREE_HASH)
//   it passed on. Review changes nothing: while the tree's hash is still that one, it reports that check as reused
//   instead of running it again (M0.01g); run alone, or on any other hash, it runs the check.
// The result gives, beside the findings and the checks, the timing of each lens, the verifier and each command run
// ({step, phase, start, end}, a command's exit, verdict and load too), which feat carries into its report (M0.01e).
// A bootstrap exception: M3.9 compiles the same review from a neutral definition, with this file as its golden
// target, and M5.3 runs it inside the verdict. Its rules are tested in tests/bootstrap/test_skills.py.

// The lenses by size, and those any risk trigger adds.
const LENSES = {
  XS: ['correctness'],
  S: ['correctness', 'docs'],
  M: ['correctness', 'docs', 'architecture'],
}
const RISK_LENSES = ['security']
const RISKS = ['low', 'medium', 'high']
const FOCUS = {
  correctness:
    'Does the change do what the story and its epic say, and nothing else? Wrong behaviour, missed cases, broken error paths, tests that pass without proving the criterion, and a done check that would not hold.',
  security:
    'Secrets printed, logged or passed where they should not be; commands built from untrusted input; files read or written outside the worktree; file system, process, clock or network calls outside an adapter crate; plaintext that could reach the git history of a store, or a commit gate, hook or check made weaker; anything that would let a PR change what judges it. Look hardest where the risk triggers point.',
  docs: 'Docs in the same change: every behaviour, command or file the change adds or alters is described in docs/ or the README, and nothing documented is now false.',
  architecture:
    'The change against AGENTS.md, docs/design/architecture/architecture.toml and the patterns: each context reads another only through its public surface and only as the declaration allows, the domain is free of I/O and reaches outside systems through ports with one adapter each, one purpose per change, ready-made crates before our own code, a failing fixture for every conformance check. Also whether a test forced a design the story did not ask for: a test that pins down an internal function, a call order or a private file where the story names only a command or the public API of a crate, and the code bent to fit it.',
}
const SEVERITIES = ['critical', 'high', 'medium', 'low']

const str = { type: 'string' }
const obj = (properties, required = Object.keys(properties)) => ({ type: 'object', properties, required })
// Each agent stamps its own start and end (STAMPING), and a command's run the load average after it (STAMP), since the
// Workflow runtime refuses a clock (M0.01e): the result's timing gives each lens's, the verifier's and the checks'.
const RUN = obj({ exit: { type: 'integer' }, output: str, start: str, end: str, load: str })
const DIFF = obj({
  head_before: str,
  head_after: str,
  diff_exit: { type: 'integer' },
  files: { type: 'array', items: str },
})
const FINDINGS = obj({
  findings: {
    type: 'array',
    items: obj(
      { severity: { type: 'string', enum: SEVERITIES }, file: str, line: { type: 'integer' }, what: str, why: str, evidence: str },
      ['severity', 'file', 'what', 'why', 'evidence'],
    ),
  },
  start: str,
  end: str,
})
const VERDICTS = obj({
  verdicts: {
    type: 'array',
    items: obj(
      { id: str, keep: { type: 'boolean' }, severity: { type: 'string', enum: SEVERITIES }, evidence: str },
      ['id', 'keep', 'evidence'],
    ),
  },
  start: str,
  end: str,
})

if (!LENSES[args.size]) throw new Error(`size must be XS, S or M, not ${args.size}`)
const risk = args.risk && typeof args.risk === 'object' ? args.risk : {}
if (!RISKS.includes(risk.level)) throw new Error(`risk.level must be ${RISKS.join(', ')}, not ${risk.level}`)
const triggers = Array.isArray(risk.triggers) ? risk.triggers.map(String) : []
const lenses = [...new Set([...LENSES[args.size], ...(triggers.length ? RISK_LENSES : [])])]
const riskNote = `Its risk is ${risk.level},${triggers.length ? `for these triggers: ${triggers.join('; ')}` : 'with no risk trigger found'}.`
const local = args.target === 'local'
if (!local && !/^[A-Za-z0-9._\/-]+\.\.\.[A-Za-z0-9._\/-]+$/.test(args.target)) {
  throw new Error(`target must be "local" or "<base>...<head>", not ${args.target}`)
}

const READ_ONLY =
  'You only read: run each command directly, never through bash -c or sh -c and never after a cd chain; never edit, create or delete a file, never run a command that changes the worktree, the index or a branch, and never start other agents. Read-only git, grep and file reads are fine.'

// Every command an agent runs, runs in the foreground under timeout: the checks for 30 minutes, anything else (the
// diff and its git calls) for 5; a minute past its limit, a command that ignored it is killed (timeout exits 124 or
// 137, a failed run).
const CHECK = 'scripts/dev check'
// The working tree's hash, as feat.js takes it (the same command): tracked and untracked files, tmp/ aside.
const TREE_HASH = '.claude/skills/pinax/workflows/bin/tree-hash.sh'
const TEST_LIMIT = '30m'
const LIMIT = '5m'
const TIMED_OUT = [124, 137]
// The Bash tool stops a foreground call at a limit of its own (2 minutes unless the call asks for more, 10 at most),
// which the checks can outlast: each call asks for the most, and a call the tool stopped before its command exited is
// reported as timed out (124), a failed run, never with the status the tool showed.
const TOOL_TIMEOUT =
  'Give each Bash tool call the longest timeout the tool allows (600000 ms), so the tool stops no command before its own `timeout` does; if the tool still stops a call before its command exits, report that run with exit 124, a run that timed out, whatever status the tool showed.'
const quote = (s) => `'${String(s).split("'").join("'\\''")}'`
// Every command is one plain command (a script under bin/ for anything longer), never through bash -c: a shell -c
// asks the person at the desk for approval, and an unattended build must not.
const timed = (limit, cmd) => {
  if (!/^[A-Za-z0-9_.\/:= -]+$/.test(cmd)) throw new Error(`not one plain command: ${cmd}`)
  return `timeout -k 1m ${limit} ${cmd}`
}
// The time and the load, as feat.js stamps them (the same command): the UTC time on its first line, the load average
// (1, 5 and 15 minutes) from /proc/loadavg on its second.
const STAMP = '.claude/skills/pinax/workflows/bin/stamp.sh'
const STAMPING = `Stamp your own time, since the workflow cannot read a clock: first of all, run \`${timed(LIMIT, STAMP)}\` with the Bash tool, in the foreground under its \`timeout\` and never in the background, and report the time it prints as start; last of all, once everything else is done, run it again and report the time it prints as end.`
// Each step's start and end ({step, phase, start, end}, and a command's exit and load), for the result's timing.
const timing = []
const clock = (step, phase, r, extra = {}) => {
  if (r && (r.start || r.end)) timing.push({ step, phase, start: r.start || null, end: r.end || null, ...extra })
}

// A command run exactly as given, by an agent that changes nothing else but for the stamps around it.
const sh = async (label, phase, cmd) => {
  const r = await agent(
    `From ${args.checkout}, run exactly this shell command once with the Bash tool, in the foreground: it runs under \`timeout\`, which ends it at its limit, so never run it in the background and never wait on a shell. ${TOOL_TIMEOUT} Report its exit code and the last 80 lines of its output verbatim. Stamp the time and the load around it, since the workflow cannot read a clock: run \`${timed(LIMIT, STAMP)}\` immediately before it and again immediately after it, each in the foreground; report the time the first stamp prints as start, the time the second prints as end, and the three numbers the second prints after its time as load. Run nothing else but the stamps, change no file, and do not try to fix a failure.\n\n${cmd}`,
    { label, phase, schema: RUN, effort: 'low', model: 'haiku' },
  )
  // Its verdict, as feat's runs give one: timed out when timeout stopped it (124) or killed it (137), else done.
  clock(label, phase, r, r ? { exit: r.exit, verdict: TIMED_OUT.includes(r.exit) ? 'timed out' : 'done', load: r.load || null } : {})
  return r
}

phase('Diff')
const diffFile = `${args.runDir}/diff.patch`
const diffCmd = local ? `.claude/skills/pinax/workflows/bin/diff.sh ${diffFile}` : `.claude/skills/pinax/workflows/bin/diff.sh ${diffFile} ${args.target}`
const head = timed(LIMIT, 'git rev-parse HEAD')
const diff = await agent(
  `From ${args.checkout}, run each shell command below with the Bash tool, in the foreground: each runs under \`timeout\`, which ends it at its limit, so never run one in the background and never wait on a shell. ${TOOL_TIMEOUT} First run \`${head}\` and keep it as head_before; then run exactly\n\n${timed(LIMIT, diffCmd)}\n\nthen \`${head}\` again as head_after, and list the changed paths (\`${timed(LIMIT, local ? 'git status --porcelain' : `git diff --name-only ${args.target}`)}\`). Report the diff command's exit code as diff_exit, and as files every path the status command prints (an untracked directory as it prints it), none left out. Run nothing else and change nothing but ${diffFile}.`,
  { label: 'diff', phase: 'Diff', schema: DIFF, effort: 'low', model: 'haiku' },
)
if (!diff) throw new Error('the diff was not taken')
if (diff.head_before !== diff.head_after) {
  throw new Error(`HEAD moved while the diff was taken (${diff.head_before} → ${diff.head_after}): review again`)
}
if (diff.diff_exit !== 0) throw new Error(`the diff command failed (exit ${diff.diff_exit}): nothing was reviewed`)
if (!diff.files.length) return { head: diff.head_after, size: args.size, risk: risk.level, triggers, lenses, findings: [], notRun: [], checks: null, assessment: 'nothing to review', timing }

phase('Lenses')
const story = args.story ? `The story it builds is ${args.story}; read it first.` : 'There is no story: judge the change on its own.'
const raw = await parallel(
  lenses.map((lens) => () =>
    agent(
      `You review one change through the ${lens} lens only. ${FOCUS[lens]}\n\n${story} ${riskNote} The change is the diff in ${diffFile}, in the checkout ${args.checkout}; its files are ${diff.files.join(', ')}. Read AGENTS.md there for the rules. ${READ_ONLY}\n\nReport only problems the change introduces or makes worse, each with the file and line, what is wrong, why it matters, and the evidence you read (a file:line, a rule, a test). No praise, no style preferences without a rule behind them, nothing outside the change. An empty list is a good answer.\n\n${STAMPING}`,
      { label: `lens:${lens}`, phase: 'Lenses', schema: FINDINGS, model: lens === 'docs' ? 'sonnet' : 'opus', effort: lens === 'docs' ? 'medium' : 'high' },
    ),
  ),
)
raw.forEach((r, i) => clock(`lens:${lenses[i]}`, 'Lenses', r))
const notRun = lenses.filter((_, i) => !raw[i])
const findings = []
raw.forEach((r, i) => (r ? r.findings : []).forEach((f) => findings.push({ id: `F${findings.length + 1}`, lens: lenses[i], ...f })))
log(`${findings.length} findings from ${lenses.length - notRun.length} of ${lenses.length} lenses`)

phase('Verify')
let verdicts = { verdicts: [] }
if (findings.length) {
  verdicts =
    (await agent(
      `You verify review findings against the code, one by one. ${READ_ONLY}\n\nThe change is the diff in ${diffFile}, in ${args.checkout}. ${story}\n\nFor each finding below, read the code it names and decide: keep it only when the problem is real, in this change, and the evidence holds; otherwise drop it. When unsure, drop it. You may lower or raise a kept finding's severity. Give the evidence you read for each verdict.\n\n${STAMPING}\n\n${JSON.stringify(findings, null, 2)}`,
      { label: 'verify', phase: 'Verify', schema: VERDICTS, effort: 'high', model: 'opus' },
    )) || { verdicts: [] }
  clock('verify', 'Verify', verdicts)
}
const byId = Object.fromEntries(verdicts.verdicts.map((v) => [v.id, v]))
const judged = findings.map((f) => {
  const v = byId[f.id]
  return v
    ? { ...f, kept: v.keep, severity: v.keep && v.severity ? v.severity : f.severity, verdict: v.evidence }
    : { ...f, kept: true, verdict: 'not verified: kept until someone checks it' }
})

phase('Checks')
// feat's last passing check is reused while the tree's hash is still the one it passed on; otherwise the check runs.
const passed = args.passed && /^[0-9a-f]{64}$/.test(String(args.passed.hash)) ? args.passed : null
const hashed = passed ? await sh('tree-hash', 'Checks', timed(LIMIT, TREE_HASH)) : null
const found = hashed && hashed.exit === 0 ? hashed.output.match(/\b[0-9a-f]{64}\b/) : null
const treeHash = found ? found[0] : null
const reused = !!passed && treeHash === passed.hash
const checks = reused
  ? { exit: 0, output: `reused: ${CHECK} passed in feat's ${passed.label} on this tree (hash ${treeHash})`, reused, hash: treeHash, from: passed.label }
  : await sh('checks', 'Checks', timed(TEST_LIMIT, CHECK))
const kept = judged.filter((f) => f.kept)
const blocking = kept.some((f) => f.severity === 'critical' || f.severity === 'high')
const assessment = !checks || checks.exit !== 0 || blocking ? 'request changes' : notRun.length ? 'incomplete' : kept.length ? 'notes' : 'approve'

return { head: diff.head_after, size: args.size, risk: risk.level, triggers, lenses, notRun, findings: judged, checks, assessment, timing }
